//! The state of lowering one function: the body being built, the block being filled, and what
//! each name of the function became.

use crate::frames::erase;
use crate::parallel::Passed;
use database::{Definition, File, Package, Resolution};
use diagnostics::Diagnostic;
use mir::{
    BlockId, Body, Local, LocalKind, Place, Statement, StatementKind, Terminator, TerminatorKind,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Integer, Item, Mode, Primitive, Signature, Type, TypeDb, TypeKind, TypedBody};

mod temporaries;

/// Lowers one function. The `statements`, `expressions` and `calls` modules add its methods.
pub(crate) struct Builder<'db> {
    /// The database.
    pub(crate) db: &'db dyn TypeDb,
    /// The package the function belongs to, which its names are resolved in.
    pub(crate) package: Package,
    /// The file that holds the function.
    pub(crate) file: File,
    /// The file's tree.
    pub(crate) tree: &'db SyntaxTree,
    /// The file's text.
    pub(crate) text: &'db str,
    /// What each name in the file refers to.
    resolution: &'db Resolution,
    /// The type checker's results for the function.
    pub(crate) typed: &'db TypedBody<'db>,
    /// The function's `FunctionDefinition` node.
    pub(crate) function: NodeId,
    /// The class a method belongs to; `None` for a function.
    pub(crate) class: Option<NodeId>,
    /// The function's return type, without its errors: `T` for `Raises[T, E]`.
    pub(crate) returns: Type<'db>,
    /// Whether the function is a `__getitem__` that returns `Borrow[T]`, whose compiled form
    /// returns the position of the element (the `borrowed_items` module).
    pub(crate) hands_out: bool,
    /// The body built so far.
    pub(crate) body: Body<'db>,
    /// The block statements are added to.
    current: BlockId,
    /// Whether control can reach the end of the current block. After `return`, `raise`,
    /// `break` and `continue` it cannot, and the next statement starts a new block.
    dead: bool,
    /// The local of each parameter and variable, by the `Name` node of its first binding.
    pub(crate) variables: BTreeMap<NodeId, Local>,
    /// For each statement being lowered, outermost first, the temporaries it made that own
    /// memory and were not moved, which it drops when it ends.
    temporaries: Vec<Vec<Local>>,
    /// The enclosing loops, innermost last.
    pub(crate) loops: Vec<Loop>,
    /// The `try` statements whose bodies are being lowered, innermost last: where an error
    /// raised inside one goes.
    pub(crate) handlers: Vec<Handler<'db>>,
    /// The `except` clauses whose bodies are being lowered, innermost last: what a bare `raise`
    /// raises again.
    pub(crate) caught: Vec<Clause<'db>>,
    /// The `with` blocks of context managers and the `try` statements with `finally` being
    /// lowered, innermost last: what each way out of one runs (the `managers` module).
    pub(crate) exits: Vec<crate::managers::Exit<'db>>,
    /// The `try` statements with `finally` among `exits`, innermost last, with the ways out
    /// that jump to each (the `finally` module).
    pub(crate) finallies: Vec<crate::finally::Finally<'db>>,
    /// One error per construct the first slice does not lower.
    diagnostics: Vec<Diagnostic>,
    /// In the outlined body of a `prange` loop, one entry per array it lists in `accumulate=`:
    /// the array's place in the body, then the parameter that adds into the running chunk's
    /// copy of it (the `accumulate` module). Empty elsewhere.
    pub(crate) accumulated: Vec<(Place, Local)>,
    /// The mask whose rows are being chosen from each column of a frame, with the array of
    /// the rows its blocks keep, counted once for them all (the `frame_choice` module).
    pub(crate) counted: Option<(Place, Local)>,
    /// Inside a `simd` loop that sums or multiplies floats, one entry per such variable: its
    /// local, then the lane the current iteration adds into (the `lanes` module). Empty
    /// elsewhere.
    pub(crate) lanes: Vec<(Local, Place)>,
    /// While a loop over a list or tuple of values that are not copied runs, the place each of
    /// its loop variables borrows, by binding, with the element's type: the element itself,
    /// which a read of the variable reads in place (the `loops` module). Empty elsewhere.
    pub(crate) aliases: BTreeMap<NodeId, (Place, Type<'db>)>,
    /// While a loop over a `str` runs, the locals that hold its characters, each a piece of the
    /// text: a value kept from one is a copy (roadmap 1.7.120). Empty elsewhere.
    pub(crate) characters: BTreeSet<Local>,
    /// Inside `__init__`, its `self` and the local of each field (the `initializers` module).
    pub(crate) initializer: Option<crate::initializers::Initializer>,
    /// A call being built as if it had another type, and that type: a reduction with
    /// `keepdims=True` builds the reduction without it first (the `kept_axes` module).
    pub(crate) retyped: Option<(NodeId, Type<'db>)>,
    /// The expression whose unit step is being built, so that it is applied once (the `units`
    /// module).
    pub(crate) converting: Option<NodeId>,
    /// A node read as a given place instead of what it names: the value inside a `T | None`
    /// checked present (the `optional_containment` module).
    pub(crate) substituted: Option<(NodeId, Place)>,
    /// The parts of a built-in's arguments computed before it, in source order, and where each
    /// is now (the `evaluation_order` module).
    pub(crate) evaluated: BTreeMap<NodeId, crate::evaluation_order::Evaluated>,
    /// The hidden last parameter that holds the caller's place in the source, as an `i64`,
    /// in a function that warns with `stacklevel=2` (decision 0082, rule 2); `None` elsewhere.
    pub(crate) caller: Option<Local>,
    /// Whether a value of each type asked about so far is copied (the `facts` module).
    pub(crate) copies: RefCell<HashMap<Type<'db>, bool>>,
}

/// One `try` statement whose body is being lowered.
pub(crate) struct Handler<'db> {
    /// Its `except` clauses, in source order.
    pub(crate) clauses: Vec<Clause<'db>>,
    /// How many temporary scopes were open when the `try` started. An error caught by it drops
    /// the temporaries of the scopes opened since.
    pub(crate) depth: usize,
}

/// One `except` clause of a `try`.
#[derive(Clone)]
pub(crate) struct Clause<'db> {
    /// The `ExceptHandler` node.
    pub(crate) node: NodeId,
    /// The error types it catches, in the order it names them.
    pub(crate) errors: Vec<Type<'db>>,
    /// Where each caught error is stored, by position in `errors`: the variable `as` binds for
    /// a clause of one type, otherwise a temporary of that error's type.
    pub(crate) locals: Vec<Local>,
    /// For a clause of several types, an `i64` local that says which one was caught, so a bare
    /// `raise` raises that one again.
    pub(crate) which: Option<Local>,
    /// The block its body starts in.
    pub(crate) block: BlockId,
}

/// Where `break` and `continue` go in one loop.
#[derive(Clone, Copy)]
pub(crate) struct Loop {
    /// Where `continue` goes: the condition of a `while`, the step of a `for`.
    pub(crate) next: BlockId,
    /// Where `break` goes: after the loop, past its `else`.
    pub(crate) end: BlockId,
    /// How many temporary scopes were open when the body started: `break` and `continue` drop
    /// the owning temporaries of every scope past these, such as the error an `except` clause
    /// with no name holds (roadmap 1.9.170).
    pub(crate) depth: usize,
}

impl<'db> Builder<'db> {
    /// A builder for the function `function`, of the class `class` when it is a method, with
    /// one local per parameter and per variable, and an empty entry block.
    pub(crate) fn new(
        db: &'db dyn TypeDb,
        item: Item<'db>,
        signature: &Signature<'db>,
        typed: &'db TypedBody<'db>,
        function: NodeId,
        class: Option<NodeId>,
    ) -> Self {
        let (package, file) = (item.package(db), item.file(db));
        let tree = db.parse(file).tree();
        let returns = match signature.returns.kind(db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => signature.returns,
        };
        let returns = erase(db, returns);
        // A `__getitem__` that hands out an element returns its position (decision 0101).
        let returns =
            crate::borrowed_items::compiled_return(db, item, signature).unwrap_or(returns);
        let mut body = Body::new(returns, tree.span(function));
        let mut variables = BTreeMap::new();
        let text = file.source(db).text();
        let initializer =
            crate::initializers::is_initializer(db, tree, text, (function, class), signature);
        let parameters = tree
            .child(function, Role::Parameters)
            .into_iter()
            .flat_map(|parameters| tree.children(parameters))
            .filter(|&parameter| tree.kind(parameter) == SyntaxKind::Parameter)
            .filter_map(|parameter| tree.child(parameter, Role::Name))
            .skip(usize::from(initializer));
        for (name, parameter) in parameters.zip(&signature.parameters) {
            let kind = LocalKind::Parameter {
                name: parameter.name.clone(),
                mode: parameter.mode,
            };
            let local = body.push_local(erase(db, parameter.ty), kind, tree.span(name));
            variables.insert(name, local);
        }
        // After the written parameters, so every call passes them as written and the place of
        // the call last; the name cannot be written, so nothing in the body can read it.
        let caller = typed.caller_location.then(|| {
            let kind = LocalKind::Parameter {
                name: "caller location".to_owned(),
                mode: Mode::Owned,
            };
            let int = Type::new(db, TypeKind::Primitive(Primitive::Integer(Integer::I64)));
            body.push_local(int, kind, tree.span(function))
        });
        for (key, &ty) in &typed.locals {
            if let std::collections::btree_map::Entry::Vacant(entry) = variables.entry(key.0) {
                let name = tree.text(key.0, text).to_owned();
                let ty = erase(db, ty);
                entry.insert(body.push_local(ty, LocalKind::Variable { name }, tree.span(key.0)));
            }
        }
        let span = body.span;
        let current = body.push_block(Terminator {
            kind: TerminatorKind::Unreachable,
            span,
        });
        let mut builder = Self {
            caller,
            db,
            package,
            file,
            tree,
            text,
            resolution: db.resolve(package, file),
            typed,
            function,
            class,
            returns,
            hands_out: signature.borrows,
            body,
            current,
            dead: false,
            variables,
            temporaries: vec![Vec::new()],
            loops: Vec::new(),
            handlers: Vec::new(),
            caught: Vec::new(),
            exits: Vec::new(),
            finallies: Vec::new(),
            diagnostics: Vec::new(),
            accumulated: Vec::new(),
            counted: None,
            lanes: Vec::new(),
            aliases: BTreeMap::new(),
            characters: BTreeSet::new(),
            initializer: None,
            retyped: None,
            converting: None,
            substituted: None,
            evaluated: BTreeMap::new(),
            copies: RefCell::default(),
        };
        if let (true, Some(class), Some(receiver)) = (
            initializer,
            class,
            crate::initializers::receiver(tree, function),
        ) {
            builder.start_initializer(class, receiver);
        }
        builder
    }

    /// A builder for the body that evaluates a default of a parameter of `item`, the function
    /// `function` declares, with `class` for a method: it takes no parameters and returns
    /// `returns`, the parameter's type. A default sees only module-level names (decision 0027),
    /// so the function's parameters and variables get no locals.
    pub(crate) fn for_default(
        db: &'db dyn TypeDb,
        item: Item<'db>,
        returns: Type<'db>,
        typed: &'db TypedBody<'db>,
        function: NodeId,
        class: Option<NodeId>,
    ) -> Self {
        let signature = Signature {
            type_parameters: Vec::new(),
            parameters: Vec::new(),
            returns,
            borrows: false,
        };
        let mut builder = Self::new(db, item, &signature, typed, function, class);
        builder.body.locals.truncate(1);
        builder.body.parameter_count = 0;
        builder.caller = None;
        builder.variables.clear();
        builder
    }

    /// A builder for the outlined body of the `prange` loop `statement` in the same function,
    /// which returns `None` and takes `parameters` in order. A parameter that stands for a
    /// variable reads and writes that variable; each variable first bound inside the loop, and
    /// each one in `rebound` that the loop assigns afresh, gets a local of its own.
    pub(crate) fn nested(
        &self,
        statement: NodeId,
        parameters: &[Passed<'db>],
        rebound: &BTreeSet<NodeId>,
    ) -> Self {
        let none = Type::new(self.db, TypeKind::None);
        let span = self.tree.span(statement);
        let mut body = Body::new(none, span);
        let mut variables = BTreeMap::new();
        for (name, ty, mode, binding) in parameters {
            let kind = LocalKind::Parameter {
                name: name.clone(),
                mode: *mode,
            };
            let local = body.push_local(*ty, kind, span);
            if let Some(binding) = binding {
                variables.insert(*binding, local);
            }
        }
        for (key, &ty) in &self.typed.locals {
            let binding = self.tree.span(key.0);
            let inside = binding.start() >= span.start() && binding.end() <= span.end();
            if (inside || rebound.contains(&key.0)) && !variables.contains_key(&key.0) {
                let name = self.text_of(key.0).to_owned();
                let kind = LocalKind::Variable { name };
                let ty = erase(self.db, ty);
                variables.insert(key.0, body.push_local(ty, kind, binding));
            }
        }
        let current = body.push_block(Terminator {
            kind: TerminatorKind::Unreachable,
            span,
        });
        Self {
            db: self.db,
            package: self.package,
            file: self.file,
            tree: self.tree,
            text: self.text,
            resolution: self.resolution,
            typed: self.typed,
            function: self.function,
            class: self.class,
            returns: none,
            hands_out: false,
            body,
            current,
            dead: false,
            variables,
            temporaries: vec![Vec::new()],
            loops: Vec::new(),
            handlers: Vec::new(),
            caught: Vec::new(),
            exits: Vec::new(),
            finallies: Vec::new(),
            diagnostics: Vec::new(),
            accumulated: Vec::new(),
            counted: None,
            lanes: Vec::new(),
            aliases: BTreeMap::new(),
            characters: BTreeSet::new(),
            initializer: None,
            retyped: None,
            converting: None,
            substituted: None,
            evaluated: BTreeMap::new(),
            copies: RefCell::default(),
            caller: None,
        }
    }

    /// Adds errors found while lowering an outlined body to this body's.
    pub(crate) fn report(&mut self, diagnostics: Vec<Diagnostic>) {
        self.diagnostics.extend(diagnostics);
    }

    /// How many errors lowering has reported so far; a caller compares two counts to tell
    /// whether a step it took reported one.
    pub(crate) fn reported(&self) -> usize {
        self.diagnostics.len()
    }

    /// The name of the variable or parameter `local`; empty for any other local.
    pub(crate) fn local_name(&self, local: Local) -> String {
        match &self.body.locals[local.index()].kind {
            LocalKind::Parameter { name, .. } | LocalKind::Variable { name } => name.clone(),
            LocalKind::Return | LocalKind::Temporary => String::new(),
        }
    }

    /// The finished body, or the constructs it could not lower.
    pub(crate) fn finish(mut self) -> Result<Body<'db>, Vec<Diagnostic>> {
        if self.diagnostics.is_empty() {
            self.empty_changed_slots();
            Ok(self.body)
        } else {
            Err(self.diagnostics)
        }
    }

    /// Reports that `node`, a `what`, is outside the first slice.
    pub(crate) fn unsupported(&mut self, node: NodeId, what: &str) {
        // A form on a type parameter's value is lowered for each instance instead
        // (`lower_instance`), so a program sees this only where an instance has no such body
        // either; the note says so, since the same form may build with a concrete type.
        let explanation = if self.holds_type_parameter(node) {
            "a type parameter's value reaches this form, which is not built for every type a \
             call gives it; give the value a concrete type for now"
        } else {
            "this is a gap in the compiler, not a mistake in the program: write this part another \
             way for now"
        };
        let diagnostic = Diagnostic::error(format!("the compiler cannot handle {what} yet"))
            .with_primary(self.tree.span(node), "not built yet")
            .with_note(explanation);
        self.diagnostics.push(diagnostic);
    }

    /// Whether `node`, its operands or their operands have a type that holds a type parameter:
    /// two levels down reach a call's arguments and a loop's iterable.
    fn holds_type_parameter(&self, node: NodeId) -> bool {
        let generic = |node: NodeId| self.is_generic(self.ty(node));
        generic(node)
            || self
                .tree
                .children(node)
                .any(|child| generic(child) || self.tree.children(child).any(generic))
    }

    /// What the name `node` refers to.
    pub(crate) fn definition(&self, node: NodeId) -> Option<&'db Definition> {
        self.resolution.definition(node)
    }

    /// The local of the variable or parameter the name `node` refers to.
    pub(crate) fn variable(&self, node: NodeId) -> Option<Local> {
        match self.definition(node)? {
            Definition::Local(binding) => self.variables.get(binding).copied(),
            _ => None,
        }
    }

    /// The type of the expression `node`, as the checker found it, with a frame as the tuple
    /// that stores it (the `frames` module); unknown if it has none.
    pub(crate) fn ty(&self, node: NodeId) -> Type<'db> {
        if let Some((_, ty)) = self.retyped.filter(|(retyped, _)| *retyped == node) {
            return ty;
        }
        match self.typed.expression(node) {
            Some(ty) => erase(self.db, ty),
            None => Type::new(self.db, TypeKind::Unknown),
        }
    }

    /// The type a local holds.
    pub(crate) fn local_type(&self, local: Local) -> Type<'db> {
        self.body.locals[local.index()].ty
    }

    /// Adds a statement that does `kind`, for `node`, to the current block.
    pub(crate) fn push(&mut self, kind: StatementKind<'db>, node: NodeId) {
        self.revive();
        let span = self.tree.span(node);
        self.body.blocks[self.current.index()]
            .statements
            .push(Statement { kind, span });
    }

    /// The block statements are being added to.
    pub(crate) fn current(&self) -> BlockId {
        self.current
    }

    /// Adds `place = rvalue`, for `node`.
    pub(crate) fn assign(&mut self, place: Place, rvalue: mir::Rvalue<'db>, node: NodeId) {
        self.push(StatementKind::Assign(place, rvalue), node);
    }

    /// A new empty block, to be filled later.
    pub(crate) fn new_block(&mut self) -> BlockId {
        let span = self.body.span;
        self.body.push_block(Terminator {
            kind: TerminatorKind::Unreachable,
            span,
        })
    }

    /// Ends the current block with `kind`, for `node`. Control cannot reach what follows until
    /// [`start`](Self::start) names the next block.
    pub(crate) fn terminate(&mut self, kind: TerminatorKind<'db>, node: NodeId) {
        self.revive();
        let span = self.tree.span(node);
        self.body.blocks[self.current.index()].terminator = Terminator { kind, span };
        self.dead = true;
    }

    /// Continues in `block`.
    pub(crate) fn start(&mut self, block: BlockId) {
        self.current = block;
        self.dead = false;
    }

    /// Ends the current block with `kind`, for `node`, and continues in a new block, the one
    /// `kind` names as `next`.
    pub(crate) fn then(&mut self, node: NodeId, kind: impl FnOnce(BlockId) -> TerminatorKind<'db>) {
        let next = self.new_block();
        self.terminate(kind(next), node);
        self.start(next);
    }

    /// Jumps to `target`, creating it the first time, unless control cannot reach here. Joins
    /// use it so a join no branch reaches is never made.
    pub(crate) fn jump(&mut self, target: &mut Option<BlockId>, node: NodeId) {
        if !self.dead {
            let block = *target.get_or_insert_with(|| self.new_block());
            self.terminate(TerminatorKind::Goto(block), node);
        }
    }

    /// Continues in the join `target` if a branch reached it; otherwise control cannot reach
    /// what follows.
    pub(crate) fn join(&mut self, target: Option<BlockId>) {
        match target {
            Some(block) => self.start(block),
            None => self.dead = true,
        }
    }

    /// Whether control can reach the current point.
    pub(crate) fn is_dead(&self) -> bool {
        self.dead
    }

    /// Starts a new block for code control cannot reach, after `return` and the like, so it
    /// never lands in a block that is already terminated.
    fn revive(&mut self) {
        if self.dead {
            let block = self.new_block();
            self.start(block);
        }
    }

    /// The variable local whose name `node` binds or reads, which an assignment target names.
    pub(crate) fn target_variable(&self, node: NodeId) -> Option<Local> {
        (self.tree.kind(node) == SyntaxKind::Name)
            .then(|| self.variable(node))
            .flatten()
    }

    /// The source text of `node`.
    pub(crate) fn text_of(&self, node: NodeId) -> &'db str {
        self.tree.text(node, self.text)
    }
}
