//! Errors (language reference, "Errors and panics", and decision 0005): which error types each
//! call and `raise` can fail with, and whether a `try` or the function's `Raises` covers each.
//!
//! A call to a function that returns `Raises[T, E]` has the type `T`; its error `E` passes on
//! to the caller unless a `try` around the call names `E` in an `except`. Every error type that
//! is not caught must be listed in the enclosing function's `Raises`; the error names the type
//! that is not, and how to cover it:
//!
//! ```text
//! error: `solve` can fail with `ConvergenceError`, which is not handled here
//! ```

use super::Body;
use super::flow::{End, Skip};
use super::relations;
use crate::outline::{Base, Kind, outline};
use database::Definition;
use diagnostics::Diagnostic;
use std::collections::BTreeMap;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of a call's value: the `T` of a call that returns `Raises[T, E]`, after
    /// checking that each `E` is handled; any other type unchanged.
    pub(super) fn fallible(&mut self, call: NodeId, ty: Type<'db>) -> Type<'db> {
        let TypeKind::Fallible { value, errors } = ty.kind(self.db) else {
            return ty;
        };
        let (value, errors) = (*value, errors.clone());
        self.typed.errors.insert(Key(call), errors.clone());
        let callee = self
            .tree
            .child(call, Role::Function)
            .map_or("this call", |function| self.tree.text(function, self.text))
            .to_owned();
        self.propagate(call, &format!("`{callee}` can fail with"), &errors);
        value
    }

    /// Records that the statement `node`, which is not a call, can fail with the errors of
    /// `ty`, a `Raises` type, and checks that each is handled. `what` starts the message.
    pub(super) fn fallible_at(&mut self, node: NodeId, ty: Type<'db>, what: &str) {
        let TypeKind::Fallible { errors, .. } = ty.kind(self.db) else {
            return;
        };
        let errors = errors.clone();
        self.typed.errors.insert(Key(node), errors.clone());
        self.propagate(node, what, &errors);
    }

    /// `raise E(...)`, or a bare `raise` inside an `except`, which raises the error it caught.
    pub(super) fn raise(&mut self, statement: NodeId) {
        if let Some(cause) = self.tree.child(statement, Role::Cause) {
            self.expression(cause, None);
        }
        let Some(value) = self.tree.child(statement, Role::Value) else {
            match self.caught.last().cloned() {
                Some((.., node)) if self.tree.kind(node) == SyntaxKind::Try => {
                    self.lowerer.error(
                        statement,
                        "a bare `raise` cannot be in a `finally` block",
                        "Python would raise whichever error is on its way out",
                        Some("an error on its way out goes on by itself after the block"),
                    );
                }
                Some((errors, name, handler)) => {
                    match name {
                        Some(name) => self.raised_again(statement, name, handler),
                        None => self.raised_unnamed(statement, handler),
                    }
                    self.typed.errors.insert(Key(statement), errors.clone());
                    self.propagate(statement, "this `raise` passes on", &errors);
                }
                None => {
                    self.lowerer.error(
                        statement,
                        "a bare `raise` must be inside an `except` block",
                        "nothing to raise again",
                        Some("raise an error value: `raise SolverError(...)`"),
                    );
                }
            }
            return;
        };
        let ty = self.expression(value, None);
        if matches!(ty.kind(self.db), TypeKind::Unknown) {
            return;
        }
        if self.is_error(ty) {
            // The raised value moves into the error's way out, as lowering builds it, so it is
            // consumed as a returned value is, before the handlers that may catch it see what
            // has moved (roadmap 1.9.929). Before, a borrowed parameter, a list element or a
            // field of a struct with `__del__` raised this way was freed twice.
            self.consume(value, ty);
            self.typed.errors.insert(Key(statement), vec![ty]);
            self.propagate(value, "this `raise` fails with", &[ty]);
        } else {
            let message = format!("`raise` needs an error, found `{}`", self.show(ty));
            self.lowerer.error(
                value,
                &message,
                "not an error type",
                Some("an error type is a class with the base `Exception`"),
            );
        }
    }

    /// A bare `raise`, `statement`, in an `except` block whose error is named `name`: it
    /// raises the error that name holds, so it moves it, as `raise e` does. After a move of
    /// the error or a field of it, it is the error `raise e` gets. Before, the bare form
    /// raised the moved error, which the handler that caught it then read after it was freed
    /// (roadmap 1.9.147).
    ///
    /// After the block assigns `e` a new value, a bare `raise` would raise that value where
    /// Python raises the error caught, so it is an error (card 107): write `raise e`, or give
    /// the new value another name.
    fn raised_again(&mut self, statement: NodeId, name: NodeId, handler: NodeId) {
        let Some(&Definition::Local(binding)) = self.lowerer.definition(name) else {
            return;
        };
        if let Some(assigned) = self.assigned_before(handler, binding, statement) {
            let text = self.tree.text(name, self.text);
            let diagnostic = Diagnostic::error(format!(
                "`{text}` is assigned a new value before this bare `raise`"
            ))
            .with_primary(
                self.tree.span(statement),
                "Python would raise the error caught, not the new value",
            )
            .with_secondary(
                self.tree.span(assigned),
                format!("`{text}` is assigned a new value here"),
            )
            .with_note(format!(
                "write `raise {text}` to raise the new value, or give the new value another name"
            ));
            self.lowerer.diagnostics.push(diagnostic);
            return;
        }
        // The bare `raise` moves `e` into the error it raises, as lowering builds it: an outer
        // handler that catches it frees it, so `e` is moved after the statement (roadmap
        // 1.9.887, Neon's issue #1344).
        let Some(&site) = self.state.moved.get(&binding) else {
            self.state.moved.insert(binding, statement);
            return;
        };
        let text = self.tree.text(name, self.text);
        let diagnostic = Diagnostic::error(format!("`{text}` was moved"))
            .with_primary(
                self.tree.span(statement),
                format!("`raise` raises `{text}` again after the move"),
            )
            .with_secondary(self.tree.span(site), format!("`{text}` moved here"))
            .with_note(format!(
                "a bare `raise` raises the error `{text}` holds; {}",
                self.copy_advice(site, "to keep both, move a copy")
            ));
        self.lowerer.diagnostics.push(diagnostic);
    }

    /// A bare `raise`, `statement`, in the `except` block `handler`, which names no variable:
    /// it moves the error the block holds, as `raise e` would, so a second one on the same
    /// path, after a `try` inside the block caught the first, raises an error already freed
    /// (roadmap 1.9.1129, Neon's issue #1547). The move is kept under the handler's node.
    fn raised_unnamed(&mut self, statement: NodeId, handler: NodeId) {
        let Some(&site) = self.state.moved.get(&handler) else {
            self.state.moved.insert(handler, statement);
            return;
        };
        let diagnostic = Diagnostic::error("the error this `except` caught was already raised")
            .with_primary(
                self.tree.span(statement),
                "`raise` raises it again after the move",
            )
            .with_secondary(self.tree.span(site), "it is raised here")
            .with_note(
                "a bare `raise` moves the error caught, so one can run on each path; raise a \
                 new error the second time",
            );
        self.lowerer.diagnostics.push(diagnostic);
    }

    /// The first target in the body of the `except` clause `handler`, before `statement`,
    /// that assigns the variable `binding`: `e = ...`, `e += ...`, a `for e in` or an
    /// unpacking that names `e`. Written order, not paths: an assignment in a branch counts.
    fn assigned_before(
        &self,
        handler: NodeId,
        binding: NodeId,
        statement: NodeId,
    ) -> Option<NodeId> {
        let before = self.tree.span(statement).start();
        let mut stack: Vec<NodeId> = self.tree.children_with(handler, Role::Body).collect();
        stack.reverse();
        while let Some(node) = stack.pop() {
            if self.tree.span(node).start() >= before {
                continue;
            }
            if let Some(target) = self.tree.child(node, Role::Target)
                && matches!(
                    self.tree.kind(node),
                    SyntaxKind::Assign
                        | SyntaxKind::AnnotatedAssign
                        | SyntaxKind::AugmentedAssign
                        | SyntaxKind::For
                )
                && let Some(found) = self.names_binding(target, binding)
            {
                return Some(found);
            }
            let mut children: Vec<NodeId> = self.tree.children(node).collect();
            children.reverse();
            stack.extend(children);
        }
        None
    }

    /// The `Name` in the assignment target `target`, itself or inside a tuple or list, that
    /// refers to the variable `binding`.
    fn names_binding(&self, target: NodeId, binding: NodeId) -> Option<NodeId> {
        match self.tree.kind(target) {
            SyntaxKind::Name => matches!(
                self.lowerer.definition(target),
                Some(&Definition::Local(found)) if found == binding
            )
            .then_some(target),
            SyntaxKind::Tuple | SyntaxKind::List => self
                .tree
                .children(target)
                .find_map(|item| self.names_binding(item, binding)),
            _ => None,
        }
    }

    /// The body and the `except` clauses of the `try` `statement`; the `finally` module checks
    /// the rest. The errors the clauses name are handled in the `try` body; each clause's body
    /// runs with its name bound to the error it caught. Returns whether control can pass them:
    /// when the body or any clause falls through.
    pub(super) fn try_clauses(&mut self, statement: NodeId) -> bool {
        let handlers: Vec<NodeId> = self.tree.children_with(statement, Role::Handler).collect();
        let caught: Vec<Vec<Type<'db>>> = handlers
            .iter()
            .map(|&handler| self.except_types(handler))
            .collect();
        // A handler may run after the body stopped part way, so what the body assigns is
        // unknown in it.
        self.forget_assigned(statement);
        let entry = self.state.clone();
        let mut ends = Vec::new();
        self.handled.push(caught.concat());
        self.raised.push(BTreeMap::new());
        self.try_loops.push((self.loops.len(), self.held.len()));
        if self.block(statement, Role::Body) {
            let first = self.tree.children_with(statement, Role::Body).next();
            let label = "not assigned when the `try` body succeeds";
            ends.push(End {
                state: self.state.clone(),
                skip: Skip {
                    node: first.unwrap_or(statement),
                    label,
                },
            });
        }
        self.handled.pop();
        let raised = self.raised.pop().unwrap_or_default();
        self.try_loops.pop();
        for (handler, errors) in handlers.into_iter().zip(caught) {
            self.state.clone_from(&entry);
            // The body stopped at a call or `raise` that failed, after the moves before it
            // (roadmap 1.9.110).
            for (&binding, &site) in &raised {
                self.state.moved.entry(binding).or_insert(site);
            }
            let name = self.tree.child(handler, Role::Name);
            if let Some(name) = name {
                // A tuple `except` binds the union of its errors, which no read may use yet
                // (`mixed_errors`), but which every stage can lay out (roadmap 1.9.315).
                let ty = match errors.as_slice() {
                    [only] => *only,
                    [] => self.lowerer.unknown(),
                    _ => types::union(self.db, errors.iter().copied()),
                };
                self.bind(name, ty, None);
                if errors.len() > 1 {
                    let binding = match self.lowerer.definition(name) {
                        Some(&Definition::Local(binding)) => binding,
                        _ => name,
                    };
                    self.mixed_errors.insert(binding);
                }
            }
            // Each run of the handler holds a new error (roadmap 1.9.1129).
            self.state.moved.remove(&handler);
            self.caught.push((errors, name, handler));
            if self.block(handler, Role::Body) {
                let label = "not assigned when this handler runs";
                ends.push(End {
                    state: self.state.clone(),
                    skip: Skip {
                        node: self.tree.child(handler, Role::Type).unwrap_or(handler),
                        label,
                    },
                });
            }
            self.caught.pop();
        }
        self.block(statement, Role::Else);
        self.merge(entry, &ends)
    }

    /// The error types an `except` names, one or a parenthesized tuple of them, reporting any
    /// that is not an error type. An unknown type was reported where it is written.
    fn except_types(&mut self, handler: NodeId) -> Vec<Type<'db>> {
        let Some(written) = self.tree.child(handler, Role::Type) else {
            return Vec::new();
        };
        let nodes: Vec<NodeId> = if self.tree.kind(written) == SyntaxKind::Tuple {
            self.tree.children_with(written, Role::Item).collect()
        } else {
            vec![written]
        };
        let mut errors = Vec::new();
        for node in nodes {
            let ty = self.lowerer.lower(node);
            if self.is_error(ty) {
                // A type named twice, `except (Big, Big) as e:`, is caught once, so `e` has
                // that one type (roadmap 1.9.351).
                if !errors.contains(&ty) {
                    errors.push(ty);
                }
            } else if !relations::is_unknown(self.db, ty) {
                let message = format!("`{}` is not an error type", self.show(ty));
                self.lowerer.error(
                    node,
                    &message,
                    "expected an error type",
                    Some("an error type is a class with the base `Exception`"),
                );
            }
        }
        errors
    }

    /// Checks that each of `errors`, which `node` can fail with, is caught by an enclosing
    /// `try` or listed in the function's `Raises`. `what` starts the message, such as
    /// "`solve` can fail with".
    pub(super) fn propagate(&mut self, node: NodeId, what: &str, errors: &[Type<'db>]) {
        let (value, allowed) = match self.signature.returns.kind(self.db) {
            TypeKind::Fallible { value, errors } => (*value, errors.clone()),
            _ => (self.signature.returns, Vec::new()),
        };
        // Inside a `prange` body only a `try` inside the body counts: an error cannot leave a
        // parallel loop (the `parallel` module).
        let parallel = self.parallel.last().map(|parallel| parallel.handled);
        self.raise_here(errors);
        if let Some(raising) = &mut self.raising {
            raising.extend(errors.iter().copied());
        }
        for &error in errors {
            let frames = self
                .handled
                .get(parallel.unwrap_or(0)..)
                .unwrap_or_default();
            let covered = matches!(error.kind(self.db), TypeKind::Unknown)
                || (parallel.is_none() && allowed.contains(&error))
                || frames.iter().any(|frame| frame.contains(&error));
            if covered {
                continue;
            }
            let shown = self.show(error);
            if parallel.is_some() {
                let noun = self
                    .parallel
                    .last()
                    .map_or("", |parallel| parallel.kind.noun());
                let message = format!("{what} `{shown}`, which is not handled inside this {noun}");
                let hint = format!(
                    "catch it with `try:` and `except {shown}:` inside the loop body: an error cannot leave a {noun}"
                );
                let label = format!("can fail with `{shown}`");
                self.lowerer.error(node, &message, &label, Some(&hint));
                continue;
            }
            let listed: Vec<String> = allowed
                .iter()
                .chain([&error])
                .map(|&ty| self.show(ty))
                .collect();
            let message = format!("{what} `{shown}`, which is not handled here");
            if self.field_default_fails(node, &message, &shown) {
                continue;
            }
            // `__init__` returns nothing; the call of the class gives the struct (decision 0068).
            let returned = if self.initializer.is_some() {
                "None".to_owned()
            } else {
                self.show(value)
            };
            let hint = format!(
                "catch it with `try:` and `except {shown}:`, or let it pass on by declaring `-> Raises[{returned}, {}]`",
                listed.join(" | ")
            );
            let label = format!("can fail with `{shown}`");
            self.lowerer.error(node, &message, &label, Some(&hint));
        }
    }

    /// Records the error edge of a call or `raise` here that can fail with `errors`: what is
    /// moved here goes with each enclosing `try` that handles one of them, and the ends of
    /// the `with` blocks the error leaves run (`leave_blocks`). Inside a `prange` body only a
    /// `try` inside the body counts.
    pub(super) fn raise_here(&mut self, errors: &[Type<'db>]) {
        let start = self.parallel.last().map_or(0, |parallel| parallel.handled);
        self.raise_moves(start..usize::MAX, errors);
        self.leave_blocks(self.raised.len(), self.block_ends.len(), errors);
    }

    /// Records again, from here, the error edge of each call inside `node` that can fail,
    /// which runs later than where it was checked: the place of an assignment, checked
    /// before the value but run after it (roadmap 1.9.402).
    pub(super) fn raise_again(&mut self, node: NodeId) {
        let mut stack = vec![node];
        let mut errors = Vec::new();
        while let Some(node) = stack.pop() {
            if let Some(found) = self.typed.errors.get(&Key(node)) {
                errors.extend(found.iter().copied());
            }
            stack.extend(self.tree.children(node));
        }
        if !errors.is_empty() {
            self.raise_here(&errors);
        }
    }

    /// Records what is moved here with each enclosing `try` among `tries`, counted from the
    /// outermost, that handles one of `errors`, which a call or `raise` here can fail with: its
    /// handler runs with those moved.
    ///
    /// A loop inside that `try` stops at the failure too, so each variable that borrows its
    /// element holds none in the handler: it gets the mark the loop's end gives it, and a read
    /// there is reported as a read after its loop ended, whatever the variable held before the
    /// loop, moved or not. A `with` block inside it ends too, closing its file or passing its
    /// value to `__exit__` as `Owned`, so that name gets the block's end mark (roadmap
    /// 1.9.368).
    ///
    /// The innermost `finally` among `tries` takes the error on from there: its block runs
    /// before any `try` further out sees the error (the `finally` module).
    pub(super) fn raise_moves(&mut self, tries: std::ops::Range<usize>, errors: &[Type<'db>]) {
        let mut inside = tries.start..tries.end.min(self.raised.len());
        if let Some((index, position)) = self.finally_among(&inside) {
            inside.start = position + 1;
            self.fails_through(index, inside.clone(), errors);
        }
        for index in inside {
            let catches = errors.iter().any(|error| {
                matches!(error.kind(self.db), TypeKind::Unknown)
                    || self.handled[index].contains(error)
            });
            if catches {
                let ended = self.ended_inside(index);
                let frame = &mut self.raised[index];
                for (&binding, &site) in &self.state.moved {
                    frame.entry(binding).or_insert(site);
                }
                frame.extend(ended);
            }
        }
    }

    /// Whether `ty` is an error type: a class with the base `Exception`.
    fn is_error(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Struct(nominal) => matches!(
                outline(self.db, nominal.file).get(nominal.name).map(|entry| &entry.kind),
                Some(Kind::Class(class)) if class.base == Base::Error
            ),
            _ => false,
        }
    }

    /// Reports the read `node` of `binding` when an `except` naming more than one error type
    /// bound it with `as`: lowering gives such a variable no type yet, so the read is an error
    /// here rather than a stop in the backend (roadmap 1.9.154). `None` for any other variable.
    pub(super) fn mixed_error_read(&mut self, node: NodeId, binding: NodeId) -> Option<Type<'db>> {
        if !self.mixed_errors.contains(&binding) {
            return None;
        }
        let name = self.tree.text(node, self.text);
        let message =
            format!("`{name}` may hold one of several error types, which is not built yet");
        let hint = format!(
            "catch each error type in its own `except` clause to use the error, or drop `as {name}`"
        );
        Some(self.lowerer.error(
            node,
            &message,
            "caught by an `except` naming several types",
            Some(&hint),
        ))
    }
}
