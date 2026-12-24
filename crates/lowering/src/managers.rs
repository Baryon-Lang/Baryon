//! `with` on a context manager (decision 0053): a value of a class that defines
//! `__enter__(self: Owned[Self]) -> Self` and `__exit__(self)`.
//!
//! `with Section("solve") as log: body` lowers to:
//!
//! 1. `log = Section("solve").__enter__()`, with `__enter__`'s error edge when it can fail;
//! 2. the body, with an [`Exit`] on [`Builder::exits`];
//! 3. `log.__exit__()` at the end of the body.
//!
//! Nothing unwinds (decision 0005), so every other way out of the body calls `__exit__` itself
//! before it jumps: `return` (after computing its value), `break` and `continue` (for the
//! blocks inside their loop), and an error (for the blocks inside the `try` that catches it,
//! or all of them when it leaves the function). Each runs the innermost block's `__exit__`
//! first. While one `__exit__` call is placed, the blocks and `try` statements inside its own
//! block are set aside, so an error from it goes where an error of the `with` statement goes,
//! and replaces the one in flight, as in Python. A `finally` block on the way out runs in its
//! turn, but once for all ways: see the `finally` module.
//!
//! Without `as`, a hidden temporary holds the value; when `__exit__` borrows it, the temporary
//! is dropped right after the call, on every path.

use crate::builder::Builder;
use crate::finally::Leaving;
use crate::frames::erase;
use mir::{Argument, FileMethod, Local, Operand, Place, Projection, StatementKind, TerminatorKind};
use syntax::{NodeId, Role};
use types::{Declaration, Item, Mode, Nominal, Signature, Type, TypeKind};

/// One block being lowered whose end runs on each way out of it: a `with` block, or a `try` with
/// `finally`.
#[derive(Clone)]
pub(crate) struct Exit<'db> {
    /// What runs.
    kind: ExitKind<'db>,
    /// How many loops enclosed the statement: `break` and `continue` leave the blocks entered
    /// since.
    loops: usize,
    /// How many `try` statements enclosed the statement: an error caught by one of them leaves
    /// the blocks entered since, and an error from the end goes to one of them.
    handlers: usize,
}

/// What an [`Exit`] runs.
#[derive(Clone)]
enum ExitKind<'db> {
    /// The end of a `with` block, which each way out places.
    With(WithEnd<'db>),
    /// A `finally` block, at this position in [`Builder::finallies`], which each way out jumps
    /// to (the `finally` module).
    Finally(usize),
}

/// The end of a `with` block of a context manager or a file: the `__exit__` call, or the file's
/// close.
#[derive(Clone)]
pub(crate) struct WithEnd<'db> {
    /// Where the value is: the variable after `as`, the part of it that holds the value when it
    /// was declared with a wider type, or the hidden temporary.
    holder: Place,
    /// `__exit__`, or `None` for a file `open` gave, which each way out of its block closes
    /// (roadmap 1.9.369).
    method: Option<Item<'db>>,
    /// The type arguments of the value's class, for a generic class.
    type_arguments: Vec<Type<'db>>,
    /// How `__exit__` takes `self`.
    mode: Mode,
    /// The errors `__exit__` can fail with, in its `Raises` order.
    errors: Vec<Type<'db>>,
    /// Whether the holder is dropped after the call: a hidden temporary that `__exit__` only
    /// borrows.
    drop_after: bool,
    /// The `with` item, for the call's source position.
    node: NodeId,
}

impl<'db> Builder<'db> {
    /// The `with` statement `statement` from its item `items[0]` on, when the checker recorded
    /// a call of `__enter__` for that item: enters it, lowers the rest of the items and the
    /// body inside it, and exits it. Returns `false`, doing nothing, for any other item.
    pub(crate) fn with_manager(&mut self, statement: NodeId, items: &[NodeId]) -> bool {
        let Some((&item, rest)) = items.split_first() else {
            return false;
        };
        if !matches!(
            self.typed.call(item).map(|call| &call.callee),
            Some(types::Callee::Method(_))
        ) {
            return false;
        }
        let Some(value) = self.tree.child(item, Role::Value) else {
            return true;
        };
        let ty = self.ty(value);
        let Some(exit) = self.exit_method(ty) else {
            self.unsupported(item, "this context manager");
            return true;
        };
        let entered = self.temporary(ty, item);
        self.enter();
        self.call(Place::from(entered), item);
        self.leave(item);
        let target = self.tree.child(item, Role::Target);
        let holder = match target {
            Some(target) => {
                let Some(variable) = self.target_variable(target) else {
                    self.unsupported(target, "this `with` target");
                    return true;
                };
                let wanted = self.local_type(variable);
                let value = self.coerce(Operand::Move(Place::from(entered)), ty, wanted);
                if self.needs_drop(wanted) {
                    self.push(StatementKind::Drop(Place::from(variable)), target);
                }
                self.assign(Place::from(variable), value, target);
                self.held_part(variable, ty)
            }
            None => Place::from(entered),
        };
        let (method, mode, errors) = exit;
        let type_arguments = match ty.kind(self.db) {
            TypeKind::Struct(nominal) => nominal
                .arguments
                .iter()
                .map(|&argument| erase(self.db, argument))
                .collect(),
            _ => Vec::new(),
        };
        let end = WithEnd {
            holder,
            method: Some(method),
            type_arguments,
            mode,
            errors,
            drop_after: target.is_none() && mode != Mode::Owned && self.needs_drop(ty),
            node: item,
        };
        self.enter_with(end);
        if !self.with_manager(statement, rest) {
            match rest {
                [] => self.block(statement, Role::Body),
                _ => self.unsupported(rest[0], "a file in the same `with` as a context manager"),
            }
        }
        self.leave_with();
        true
    }

    /// Starts the body of a `with` statement, whose end `end` runs on each way out of it.
    pub(crate) fn enter_with(&mut self, end: WithEnd<'db>) {
        self.exits.push(Exit {
            kind: ExitKind::With(end),
            loops: self.loops.len(),
            handlers: self.handlers.len(),
        });
    }

    /// Ends the body [`enter_with`](Self::enter_with) started, running its end where the body
    /// falls through.
    pub(crate) fn leave_with(&mut self) {
        if let Some(exit) = self.exits.pop()
            && let ExitKind::With(end) = &exit.kind
            && !self.is_dead()
        {
            self.with_end(end, exit.handlers);
        }
    }

    /// The place in `variable` of the value of type `ty` just bound to it: the whole of it, or
    /// the part inside when it was declared with a wider type, `g: Gate | None` (roadmap 1.7.31).
    /// The block holds the variable, so it keeps that value until the block's end.
    pub(crate) fn held_part(&self, variable: Local, ty: Type<'db>) -> Place {
        let place = Place::from(variable);
        let held = self.local_type(variable);
        if self.optional_value(held) == Some(ty) {
            return place.project(Projection::Value);
        }
        let member = self
            .union_members(held)
            .and_then(|members| members.iter().position(|&member| member == ty))
            .and_then(|position| u32::try_from(position).ok());
        match member {
            Some(position) => place.project(Projection::Member(position)),
            None => place,
        }
    }

    /// The method `name` the class of `ty` defines itself, and its signature. `None` for any
    /// other type, or when the class does not define it.
    pub(crate) fn dunder(&self, ty: Type<'db>, name: &str) -> Option<(Item<'db>, Signature<'db>)> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        let method = self.declared_method(nominal, name)?;
        let Declaration::Function(signature) = &self.db.declaration(method).declaration else {
            return None;
        };
        Some((method, signature.clone()))
    }

    /// The method `name` the struct `nominal` declares itself for its receiver: one written
    /// for its type arguments, `def get(self: Zeta[i64])`, or one that takes any. A class may
    /// declare one per receiver type, so the first of the name is not enough: it could read
    /// the struct as another type (roadmap 1.9.853 and 1.9.933, Neon's issues #1306 and #1289).
    pub(crate) fn declared_method(&self, nominal: &Nominal<'db>, name: &str) -> Option<Item<'db>> {
        self.declared_methods(nominal, name).next()
    }

    /// Every method `name` the struct `nominal` declares itself for its receiver, in the order
    /// written: a class may define `__getitem__` once for each type of index.
    pub(crate) fn declared_methods(
        &self,
        nominal: &Nominal<'db>,
        name: &str,
    ) -> impl Iterator<Item = Item<'db>> {
        let class = Item::new(self.db, self.package, nominal.file, nominal.name);
        let methods = match &self.db.declaration(class).declaration {
            Declaration::Struct { methods, .. } => methods.as_slice(),
            _ => &[],
        };
        methods.iter().copied().filter(move |&method| {
            item_name(self.db, method) == name && self.takes_receiver(method, nominal)
        })
    }

    /// Whether the method `method` takes `nominal` as its receiver: it takes any receiver of
    /// its class, or names `nominal`'s type arguments in its receiver's type.
    fn takes_receiver(&self, method: Item<'db>, nominal: &Nominal<'db>) -> bool {
        let Declaration::Function(signature) = &self.db.declaration(method).declaration else {
            return false;
        };
        let Some(receiver) = signature.parameters.first() else {
            return true;
        };
        match receiver.ty.kind(self.db) {
            TypeKind::Struct(written)
                if !written.arguments.is_empty()
                    && !written
                        .arguments
                        .iter()
                        .any(|&argument| self.is_generic(argument)) =>
            {
                nominal.arguments.is_empty() || nominal.arguments == written.arguments
            }
            _ => true,
        }
    }

    /// `__exit__` of the class of `ty`, how it takes `self`, and the errors it can fail with.
    /// `None` when the class has no `__exit__`, which the checker reported.
    fn exit_method(&self, ty: Type<'db>) -> Option<(Item<'db>, Mode, Vec<Type<'db>>)> {
        let (method, signature) = self.dunder(ty, "__exit__")?;
        let mode = signature.parameters.first()?.mode;
        let errors = match signature.returns.kind(self.db) {
            TypeKind::Fallible { errors, .. } => errors.clone(),
            _ => Vec::new(),
        };
        Some((method, mode, errors))
    }

    /// Calls `__exit__` for `exit`, whose block is no longer on [`exits`](Self::exits): the
    /// `try` statements inside it, past the first `outside`, are set aside, so its error goes
    /// where an error of its `with` statement goes.
    fn with_end(&mut self, exit: &WithEnd<'db>, outside: usize) {
        let handlers = self.handlers.split_off(outside.min(self.handlers.len()));
        let node = exit.node;
        let holder = exit.holder.clone();
        let Some(method) = exit.method else {
            let nothing = Type::new(self.db, TypeKind::None);
            let closed = self.temporary(nothing, node);
            let arguments = vec![Argument::Owned(Operand::Move(holder))];
            self.file_call(FileMethod::Close, arguments, Place::from(closed), node);
            self.handlers.extend(handlers);
            return;
        };
        let argument = match exit.mode {
            Mode::Borrow => Argument::Borrow(holder.clone()),
            Mode::InOut => Argument::InOut(holder.clone()),
            Mode::Owned => Argument::Owned(Operand::Move(holder.clone())),
        };
        let nothing = Type::new(self.db, TypeKind::None);
        let result = self.temporary(nothing, node);
        let edge = self.error_edge(&exit.errors, node);
        let next = self.new_block();
        // The call fails to `edge`'s block; the error is dispatched from `dispatch_edge`'s.
        let mut dispatch_edge = edge.clone();
        if exit.drop_after
            && let Some(dispatched) = dispatch_edge.as_mut()
        {
            // The hidden value is dropped whether `__exit__` returns or fails: on failure in the
            // call's error block, which then goes on to the dispatch. The builder goes back to
            // the block the call is made from (roadmap 1.9.160): the call left in the error
            // block would fail to itself and loop, and the error would skip the drop.
            let dispatch = self.new_block();
            let calling = self.current();
            self.start(dispatched.target);
            self.push(StatementKind::Drop(holder.clone()), node);
            self.terminate(TerminatorKind::Goto(dispatch), node);
            self.start(calling);
            dispatched.target = dispatch;
        }
        self.terminate(
            TerminatorKind::Call {
                callee: mir::Callee::Function {
                    item: method,
                    type_arguments: exit.type_arguments.clone(),
                },
                arguments: vec![argument],
                destination: Place::from(result),
                target: next,
                error: edge,
            },
            node,
        );
        if let Some(edge) = dispatch_edge {
            self.dispatch(&edge, &exit.errors, node);
        }
        self.start(next);
        if exit.drop_after {
            self.push(StatementKind::Drop(holder), node);
        }
        self.handlers.extend(handlers);
    }

    /// Calls `__exit__` for each block on [`exits`](Self::exits) from position `from` on,
    /// innermost first, before a jump out of them. Each call sees only the blocks outside its
    /// own, so an error from it runs those and no others. The blocks stay on the list
    /// afterwards: the code after the jump cannot be reached, and each block still ends where
    /// it was entered.
    ///
    /// Stops at the first `finally` on the way and returns its position in
    /// [`finallies`](Self::finallies): the caller jumps to its block, which runs the rest of
    /// the way (`run_finally`).
    #[must_use]
    pub(crate) fn exit_from(&mut self, from: usize) -> Option<usize> {
        let mut left = Vec::new();
        let mut finally = None;
        while self.exits.len() > from && finally.is_none() {
            let Some(exit) = self.exits.pop() else {
                break;
            };
            match &exit.kind {
                ExitKind::With(end) => self.with_end(end, exit.handlers),
                ExitKind::Finally(position) => finally = Some(*position),
            }
            left.push(exit);
        }
        self.exits.extend(left.into_iter().rev());
        finally
    }

    /// Whether a `return` here runs a `finally` block on its way out.
    pub(crate) fn leaves_finally(&self) -> bool {
        let is_finally = |exit: &Exit<'_>| matches!(exit.kind, ExitKind::Finally(_));
        self.exits.iter().any(is_finally)
    }

    /// `return value` inside a `with` block or a `try` with `finally`: computes the value first,
    /// as Python does, into a temporary an error from `__exit__` drops, then leaves the blocks
    /// and returns it (`return_held`).
    pub(crate) fn return_through_exits(&mut self, value: NodeId, statement: NodeId) {
        let returns = self.returns;
        let held = self.temporary(returns, value);
        self.enter();
        // A value that can raise part way through being built, `[make(i) for i in ...]`, is
        // marked before it is built, so the error drops what was built (roadmap 1.9.1001,
        // Neon's issue #1371); any other is marked once built, as `build_temporary` does.
        let raises = self.raises_while_built(value);
        if raises {
            self.drop_later(held);
        }
        // The value's own temporaries, such as the `str` that `f.read().strip()` strips, are
        // dropped once it is built, as a statement drops them.
        self.enter();
        self.write(Place::from(held), returns, value);
        self.leave(value);
        if !raises {
            self.drop_later(held);
        }
        self.return_held(Some(held), statement);
    }

    /// Leaves the function at `statement` with the value in `held`, or `None` without one: runs
    /// the end of every block, then moves the value into the return place, drops the rest and
    /// returns. Ends the scope of temporaries the caller entered for `held`, where an error on
    /// the way out drops it.
    pub(crate) fn return_held(&mut self, held: Option<Local>, statement: NodeId) {
        let finally = self.exit_from(0);
        self.forget();
        if let Some(finally) = finally {
            return self.run_finally(finally, Leaving::Return(held), statement);
        }
        match held {
            Some(held) => {
                let moved = mir::Rvalue::Use(Operand::Move(Place::from(held)));
                self.assign(Place::from(Local::RETURN), moved, statement);
            }
            None => self.return_none(statement),
        }
        self.drop_all(statement);
        self.terminate(TerminatorKind::Return, statement);
    }
}

impl WithEnd<'_> {
    /// The block of `with open(...) as file:`, the statement `node`, whose every way out
    /// closes `file`: the end of the body, `return`, `break`, `continue` and an error, as
    /// `__exit__` is called for a context manager (roadmap 1.9.369).
    pub(crate) fn close(file: Place, node: NodeId) -> Self {
        WithEnd {
            holder: file,
            method: None,
            type_arguments: Vec::new(),
            mode: Mode::Owned,
            errors: Vec::new(),
            drop_after: false,
            node,
        }
    }
}

impl Exit<'_> {
    /// The body and clauses of a `try` whose `finally` is at `position` in
    /// [`Builder::finallies`], inside `loops` loops and `handlers` `try` statements.
    pub(crate) fn finally(position: usize, loops: usize, handlers: usize) -> Self {
        Exit {
            kind: ExitKind::Finally(position),
            loops,
            handlers,
        }
    }

    /// How many loops enclosed the statement.
    pub(crate) fn loops(&self) -> usize {
        self.loops
    }

    /// How many `try` statements enclosed the statement.
    pub(crate) fn handlers(&self) -> usize {
        self.handlers
    }
}

/// The name of the method or function `item` as written, read from the file that declares it:
/// a struct's methods are in its own file, but the class functions of a struct that names
/// `Fields` are in the file the application wrote for it (decision 0096).
pub(crate) fn item_name<'db>(db: &'db dyn types::TypeDb, item: Item<'db>) -> &'db str {
    let file = item.file(db);
    db.parse(file)
        .tree()
        .text(item.name(db), file.source(db).text())
}
