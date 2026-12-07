//! Exclusivity and read-only parameters (language reference, "Values and references", "The
//! exclusivity check" and "Parameters").
//!
//! While a call can change a value, no other argument of the same call may refer to it. That
//! guarantee is what lets the compiler tell LLVM that arrays never alias. A *place* is a
//! variable followed by `.field` and `[...]` steps, and two places overlap when they start at
//! the same variable and one's steps are a prefix of the other's, where any `[...]` matches any
//! other: indices are never compared. A view, `a.T` or `a.reshape(...)`, is the place of its
//! array, since it shares every element of it. Each call is checked on its own, because a
//! borrow ends where its call ends:
//!
//! ```text
//! error: `atoms` is changed by this call and also passed to it
//!   --> md.byn:40:22
//!    |
//! 40 |     integrate(atoms, atoms.forces)
//!    |               -----  ^^^^^^^^^^^^ `atoms.forces` is part of `atoms`
//!    |               |
//!    |               `atoms` is passed as `InOut`
//! ```
//!
//! A read-only parameter, the default mode, belongs to the caller and is never changed: not
//! assigned, not the target of `+=`, not passed as `InOut`, and not changed by a method. One
//! of a copy type is the exception: it is passed by value, so the function holds its own copy,
//! and may change it without the caller seeing.

use super::{Body, relations};
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Mode, Parameter, Type};

/// One argument of a call, as passed: the receiver of a method call counts as one.
pub(super) struct Passed<'db> {
    /// The argument's expression.
    pub(super) node: NodeId,
    /// How its parameter receives it.
    pub(super) mode: Mode,
    /// Its type, which says whether an `Owned` argument moves or is copied.
    pub(super) ty: Type<'db>,
}

/// One step of a place after its variable.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step<'text> {
    /// `.name`.
    Field(&'text str),
    /// `[...]`, whatever the indices.
    Index,
}

impl<'db> Body<'db> {
    /// Applies what a call does to its arguments, `passed`, once they are all checked: reports
    /// any argument that overlaps one the call changes or moves, then marks each `InOut`
    /// argument as changed and each `Owned` one as moved. Moves come last, as they happen
    /// when the call starts, after every argument is read.
    pub(super) fn pass(&mut self, passed: &[Passed<'db>]) {
        for (index, first) in passed.iter().enumerate() {
            for second in &passed[index + 1..] {
                let (claimed, other) = if self.claims(first) {
                    (first, second)
                } else if self.claims(second) {
                    (second, first)
                } else {
                    continue;
                };
                // A conditional, `a if c else b`, may be either branch, so each is checked
                // (roadmap 1.9.111): `take_two(a, a if c else b)` would move `a` twice.
                'pairs: for node in self.branches(claimed.node) {
                    for other_node in self.branches(other.node) {
                        let claimed = Passed { node, ..*claimed };
                        let other = Passed {
                            node: other_node,
                            ..*other
                        };
                        if self.overlap(&claimed, &other) {
                            break 'pairs;
                        }
                    }
                }
            }
        }
        for argument in passed {
            match argument.mode {
                Mode::InOut => self.change(argument.node),
                Mode::Owned => self.consume(argument.node, argument.ty),
                Mode::Borrow => {}
            }
        }
    }

    /// Whether the call changes or moves `argument`, so that no other argument may refer to
    /// it. An `Owned` copy type is copied, which leaves the caller's value alone.
    fn claims(&self, argument: &Passed<'db>) -> bool {
        match argument.mode {
            Mode::InOut => true,
            Mode::Owned => self.moves(argument.ty),
            Mode::Borrow => false,
        }
    }

    /// The expressions `node` may be: the branches of a conditional, `a if c else b`, each
    /// followed into any conditional it holds, or `node` itself.
    fn branches(&self, node: NodeId) -> Vec<NodeId> {
        if self.tree.kind(node) != SyntaxKind::Conditional {
            return vec![node];
        }
        [Role::Value, Role::Else]
            .into_iter()
            .filter_map(|role| self.tree.child(node, role))
            .flat_map(|branch| self.branches(branch))
            .collect()
    }

    /// Reports `other` when its place overlaps that of `claimed`, which the call changes or
    /// moves, and returns whether it did.
    fn overlap(&mut self, claimed: &Passed<'db>, other: &Passed<'db>) -> bool {
        let (Some((_, steps)), Some((_, other_steps))) =
            (self.place(claimed.node), self.place(other.node))
        else {
            return false;
        };
        if !self.overlaps(claimed.node, other.node) {
            return false;
        }
        let name = self.tree.text(claimed.node, self.text);
        let other_name = self.tree.text(other.node, self.text);
        let (verb, mode) = if claimed.mode == Mode::InOut {
            ("changes", "InOut")
        } else {
            ("moves", "Owned")
        };
        let past = if claimed.mode == Mode::InOut {
            "changed"
        } else {
            "moved"
        };
        let view = self.is_array_view(claimed.node) || self.is_array_view(other.node);
        let label = match steps.len().cmp(&other_steps.len()) {
            _ if view => format!("`{other_name}` shares its elements with `{name}`"),
            std::cmp::Ordering::Less => format!("`{other_name}` is part of `{name}`"),
            std::cmp::Ordering::Greater => format!("`{other_name}` contains `{name}`"),
            std::cmp::Ordering::Equal if name == other_name => format!("`{name}` again"),
            std::cmp::Ordering::Equal if !steps.contains(&Step::Index) => {
                format!("`{other_name}` is the same as `{name}`")
            }
            std::cmp::Ordering::Equal => {
                format!("`{other_name}` may be the same as `{name}`: indices are not compared")
            }
        };
        let diagnostic =
            Diagnostic::error(format!("`{name}` is {past} by this call and also passed to it"))
                .with_primary(self.tree.span(other.node), label)
                .with_secondary(
                    self.tree.span(claimed.node),
                    format!("`{name}` is passed as `{mode}`"),
                )
                .with_note(if self.moves(other.ty) {
                    format!(
                        "a value this call {verb} cannot also be read through another argument; pass a copy: `{other_name}.copy()`"
                    )
                } else {
                    format!(
                        "a value this call {verb} cannot also be read through another argument; read it into a variable first: `value = {other_name}`"
                    )
                });
        self.lowerer.diagnostics.push(diagnostic);
        true
    }

    /// Whether the places `first` and `second` overlap: they start at the same variable, and
    /// one's steps are a prefix of the other's. Not a place, such as `x + 1`, overlaps
    /// nothing.
    pub(super) fn overlaps(&self, first: NodeId, second: NodeId) -> bool {
        let (Some((root, steps)), Some((other_root, other_steps))) =
            (self.place(first), self.place(second))
        else {
            return false;
        };
        root == other_root && steps.iter().zip(&other_steps).all(|(a, b)| a == b)
    }

    /// The variable a place such as `atoms.forces[i]` starts at, and its steps; `None` when
    /// `node` is not a place, such as `x + 1`.
    fn place(&self, node: NodeId) -> Option<(NodeId, Vec<Step<'_>>)> {
        if self.is_array_view(node) {
            // `a.T` and `a.reshape(...)` share every element of `a`, in another order, so a
            // view is the place of its base: it overlaps whatever `a` overlaps.
            let attribute = match self.tree.kind(node) {
                SyntaxKind::Call => self.tree.child(node, Role::Function)?,
                _ => node,
            };
            return self.place(self.tree.child(attribute, Role::Value)?);
        }
        match self.tree.kind(node) {
            SyntaxKind::Name => match self.lowerer.definition(node) {
                Some(&Definition::Local(binding)) => Some((binding, Vec::new())),
                _ => None,
            },
            SyntaxKind::Attribute => {
                let (root, mut steps) = self.place(self.tree.child(node, Role::Value)?)?;
                let field = self.tree.child(node, Role::Attribute)?;
                steps.push(Step::Field(self.tree.text(field, self.text)));
                Some((root, steps))
            }
            SyntaxKind::Subscript => {
                let (root, mut steps) = self.place(self.tree.child(node, Role::Value)?)?;
                // `df["price"]` is the same column as `df.price`, so both are one field step
                // (roadmap 1.9.109).
                let column = self
                    .is_column_read(node)
                    .then(|| self.tree.child(node, Role::Index))
                    .flatten()
                    .and_then(|index| self.literal_text(index));
                steps.push(column.map_or(Step::Index, Step::Field));
                Some((root, steps))
            }
            _ => None,
        }
    }

    /// Records that the place `node` is changed: an assignment target, the target of `+=`,
    /// an `InOut` argument or receiver. Reports it when an enclosing loop borrows it (the
    /// `loops` module), or when it is part of a read-only parameter.
    pub(super) fn change(&mut self, node: NodeId) {
        self.claimed.push((node, true));
        // Changing a conditional is reported by lowering as not built yet (roadmap 1.9.24),
        // which says more than the lending error of the `conditionals` module would.
        if self.tree.kind(node) == SyntaxKind::Conditional {
            self.kept.insert(node);
        }
        if self.environ_changed(node) {
            return;
        }
        if self.loop_variable_changed(node) {
            return;
        }
        // A `simd` loop inside a `prange` loop: the write counts for both.
        for parallel in &mut self.parallel {
            parallel.writes.insert(node);
        }
        let Some(root) = self.place_root(node) else {
            return;
        };
        if self.borrowed_by_loop(node, "changed") || self.borrowed_by_capture(node, "changed") {
            return;
        }
        let Some(&Definition::Local(binding)) = self.lowerer.definition(root) else {
            return;
        };
        // A copy type is passed by value, so the function holds its own copy, and changing
        // it is invisible to the caller.
        let copied = self.locals.get(&binding).is_none_or(|&ty| !self.moves(ty));
        if self.modes.get(&binding) != Some(&Mode::Borrow) || copied {
            return;
        }
        let name = self.tree.text(root, self.text);
        let message = format!("`{name}` is a read-only parameter, so it cannot be changed");
        let standard = self
            .locals
            .get(&binding)
            .is_some_and(|&ty| matches!(ty.kind(self.db), types::TypeKind::Standard(_)));
        let hint = if name == "self" {
            "to change the struct, declare the method's first parameter `self: InOut[Self]`"
                .to_owned()
        } else if standard {
            // A file or a generator has no copy; reading, writing or drawing changes it.
            format!(
                "take it as `InOut[{}]` to use the caller's",
                self.show(self.locals[&binding])
            )
        } else {
            format!(
                "take it as `InOut[...]` to change the caller's value, or change a copy: `work = {name}.copy()`"
            )
        };
        self.lowerer
            .error(node, &message, "changed here", Some(&hint));
    }

    /// Applies the statement-level rule of decision 0075 once `statement` is checked, given
    /// `claimed`, the places changed or moved while it was checked: when a call in the
    /// statement changes or moves a place passed to it, as an argument or as the receiver of
    /// a method, no other part of the statement outside that call may use an overlapping
    /// place. The call may run before or after that use, and either way the use would see a
    /// value the call has replaced, read past a shortened array, or write through a stale
    /// address. The places the call's own arguments name are the one-call rule's (`pass`).
    /// Another call that changes or moves the variable or field is not a use: the calls run
    /// left to right, each on the whole of it. A plain variable assigned the statement's value is
    /// bound after every call has run, so it is not a use either.
    pub(super) fn exclusive_statement(&mut self, statement: NodeId, claimed: &[(NodeId, bool)]) {
        if claimed.is_empty() {
            return;
        }
        let mut calls = Vec::new();
        let mut uses = Vec::new();
        self.statement_parts(statement, true, &mut calls, &mut uses);
        let mut claims = Vec::new();
        for call in calls {
            for argument in self.own_arguments(call) {
                let changed = claimed.iter().find(|&&(node, _)| node == argument);
                if let Some(&(_, changed)) = changed {
                    for branch in self.branches(argument) {
                        if self.place(branch).is_some() {
                            claims.push((branch, call, changed));
                        }
                    }
                }
            }
        }
        // One report for each variable is enough to point at the statement to split.
        let mut reported = Vec::new();
        for used in uses {
            // Two calls that each change or move the same variable, or the same field, run
            // one after the other, left to right, so each sees it whole (decision 0075,
            // point 4). An element is worked out before the calls run, so it stays a use.
            let whole = self
                .place(used)
                .is_some_and(|(_, steps)| !steps.contains(&Step::Index));
            if whole && claims.iter().any(|&(argument, _, _)| argument == used) {
                continue;
            }
            let used_span = self.tree.span(used);
            let claim = claims.iter().find(|&&(argument, call, _)| {
                let span = self.tree.span(call);
                let inside = span.start() <= used_span.start() && used_span.end() <= span.end();
                !inside && self.overlaps(argument, used)
            });
            if let Some(&(argument, call, changed)) = claim {
                let root = self.place(argument).map(|(root, _)| root);
                if reported.contains(&root) {
                    continue;
                }
                reported.push(root);
                self.shared_in_statement(argument, call, changed, used);
            }
        }
    }

    /// Collects the calls and the places used in `node`, part of one statement: `top` is the
    /// statement itself. Nested statements, the bodies of `if`, `for` and the rest, are
    /// statements of their own, and a plain variable assigned to is bound, not used. A place
    /// collects whole, with the places inside its indices; the receiver of a method call is
    /// the place it uses.
    fn statement_parts(
        &self,
        node: NodeId,
        top: bool,
        calls: &mut Vec<NodeId>,
        uses: &mut Vec<NodeId>,
    ) {
        let kind = self.tree.kind(node);
        if (!top && kind.is_statement()) || kind == SyntaxKind::FunctionDefinition {
            return;
        }
        if top && matches!(kind, SyntaxKind::Assign | SyntaxKind::AnnotatedAssign) {
            let targets: Vec<NodeId> = self.tree.children_with(node, Role::Target).collect();
            for child in self.tree.children(node) {
                if targets.contains(&child) {
                    self.target_parts(child, calls, uses);
                } else {
                    self.statement_parts(child, false, calls, uses);
                }
            }
            return;
        }
        match kind {
            SyntaxKind::Name | SyntaxKind::Attribute if self.place(node).is_some() => {
                uses.push(node);
                return;
            }
            SyntaxKind::Subscript if self.place(node).is_some() => {
                uses.push(node);
                let value = self.tree.child(node, Role::Value);
                for child in self.tree.children(node) {
                    if Some(child) != value {
                        self.statement_parts(child, false, calls, uses);
                    }
                }
                return;
            }
            SyntaxKind::Call => {
                calls.push(node);
                if let Some(function) = self.tree.child(node, Role::Function)
                    && self.tree.kind(function) == SyntaxKind::Attribute
                {
                    if let Some(receiver) = self.tree.child(function, Role::Value) {
                        self.statement_parts(receiver, false, calls, uses);
                    }
                    if let Some(arguments) = self.tree.child(node, Role::Arguments) {
                        self.statement_parts(arguments, false, calls, uses);
                    }
                    return;
                }
            }
            _ => {}
        }
        for child in self.tree.children(node) {
            self.statement_parts(child, false, calls, uses);
        }
    }

    /// Collects the parts of an assignment target `node`: a plain variable, alone or in a
    /// tuple or list of targets, is bound after the value is computed, so it is not a use.
    fn target_parts(&self, node: NodeId, calls: &mut Vec<NodeId>, uses: &mut Vec<NodeId>) {
        match self.tree.kind(node) {
            SyntaxKind::Name => {}
            SyntaxKind::Tuple | SyntaxKind::List => {
                for item in self.tree.children(node) {
                    self.target_parts(item, calls, uses);
                }
            }
            SyntaxKind::Starred => {
                if let Some(value) = self.tree.child(node, Role::Value) {
                    self.target_parts(value, calls, uses);
                }
            }
            _ => self.statement_parts(node, false, calls, uses),
        }
    }

    /// The expressions a call passes: its receiver, when it calls a method, and each
    /// argument, a keyword argument's value included.
    fn own_arguments(&self, call: NodeId) -> Vec<NodeId> {
        let receiver = self
            .tree
            .child(call, Role::Function)
            .filter(|&function| self.tree.kind(function) == SyntaxKind::Attribute)
            .and_then(|function| self.tree.child(function, Role::Value));
        let arguments = self
            .tree
            .child(call, Role::Arguments)
            .into_iter()
            .flat_map(|arguments| self.tree.children(arguments))
            .filter_map(|argument| match self.tree.kind(argument) {
                SyntaxKind::Keyword => self.tree.child(argument, Role::Value),
                _ => Some(argument),
            });
        receiver.into_iter().chain(arguments).collect()
    }

    /// Reports `used`, a place outside `call` that overlaps `argument`, which the call
    /// changes, when `changed`, or moves.
    fn shared_in_statement(&mut self, argument: NodeId, call: NodeId, changed: bool, used: NodeId) {
        let name = self.tree.text(argument, self.text);
        let used_name = self.tree.text(used, self.text);
        let call_text = self.tree.text(call, self.text);
        let (past, verb) = if changed {
            ("changed", "changes")
        } else {
            ("moved", "moves")
        };
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is {past} by a call in this statement and is also used in it"
        ))
        .with_primary(self.tree.span(used), format!("`{used_name}` is used here"))
        .with_secondary(self.tree.span(call), format!("this call {verb} `{name}`"))
        .with_note(format!(
            "the rest of the statement may see `{name}` before or after the call; compute \
             one of them in a statement of its own: `value = {call_text}`"
        ));
        self.lowerer.diagnostics.push(diagnostic);
    }

    /// Reports an `InOut` argument whose type only fits its parameter's, as a `str` fits a
    /// `str | None` or a `Circle` fits a `Circle | Square`. The function may assign the
    /// parameter any value of its own type, `None` or a `Square`, which the caller's variable
    /// cannot hold, and the two types are laid out differently, so the caller's value would be
    /// overwritten with the wrong shape (roadmap 1.9.29). Frames with the same columns are one
    /// layout and pass.
    pub(super) fn changed_exactly(
        &mut self,
        argument: NodeId,
        parameter: &Parameter<'db>,
        found: Type<'db>,
    ) {
        if found == parameter.ty
            || relations::is_unknown(self.db, found)
            || relations::holds_frame(self.db, found)
        {
            return;
        }
        let message = format!(
            "`{}` is changed by the call, so it must have type `{}`, found `{}`",
            parameter.name,
            self.show(parameter.ty),
            self.show(found)
        );
        let label = format!("type `{}`", self.show(found));
        let hint = (self.tree.kind(argument) == SyntaxKind::Name).then(|| {
            format!(
                "the function may give it any `{}`; declare the variable with that type: `{}: {}`",
                self.show(parameter.ty),
                self.tree.text(argument, self.text),
                self.show(parameter.ty)
            )
        });
        self.lowerer
            .error(argument, &message, &label, hint.as_deref());
    }
}
