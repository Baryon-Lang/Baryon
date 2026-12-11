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
use crate::embed;
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Mode, Parameter, Type, TypeKind};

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
pub(super) enum Step<'text> {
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
                        if self.overlap(&claimed, &other, None) {
                            break 'pairs;
                        }
                    }
                }
            }
        }
        self.inner_moves_overlap(passed);
        // A conditional built where it stands moves there (`early_moves`).
        let early = self.early_moves(passed);
        for (index, argument) in passed.iter().enumerate() {
            match argument.mode {
                Mode::InOut => {
                    // A narrowed variable stays narrowed: the exact-type rule
                    // (`changed_exactly`) lets it through only where the parameter has the
                    // narrowed type, which cannot hold `None`, so the call cannot store one
                    // (roadmap 1.9.337).
                    self.change(argument.node);
                }
                Mode::Owned if early.contains(&index) => {}
                Mode::Owned => self.consume(argument.node, argument.ty),
                Mode::Borrow => {}
            }
        }
    }

    /// Reports any argument in `passed` that overlaps a place moved inside another one, into
    /// a list, tuple or dict display, `both(s, [s])`: the display goes where its argument goes,
    /// and a call that receives it may free what it holds while the other argument still
    /// refers to it (roadmap 1.9.413).
    ///
    /// A display passed as a read-only argument lives to the end of the statement, so what
    /// it holds outlives every use there: its places are no claim, of this call or of the
    /// statement, and are taken off `claimed`.
    fn inner_moves_overlap(&mut self, passed: &[Passed<'db>]) {
        for (index, argument) in passed.iter().enumerate() {
            if argument.mode == Mode::Borrow {
                let moved = self.inner_moves(argument.node);
                // A conditional's branches are recorded as moved with it.
                let read: Vec<NodeId> =
                    moved.iter().flat_map(|&node| self.branches(node)).collect();
                self.claimed.retain(|&(node, changed)| {
                    changed || !(moved.contains(&node) || read.contains(&node))
                });
                // What the display holds is still read through it during the call.
                for node in read {
                    let read = Passed { node, ..*argument };
                    self.overlaps_a_claim(passed, index, &read);
                }
                continue;
            }
            let moved: Vec<NodeId> = (self.inner_moves(argument.node).into_iter())
                .flat_map(|node| self.branches(node))
                .collect();
            for moved in moved {
                let claimed = Passed {
                    node: moved,
                    mode: Mode::Owned,
                    ty: argument.ty,
                };
                let label = format!(
                    "`{}` is moved into this argument",
                    self.tree.text(moved, self.text)
                );
                'pairs: for (other_index, other) in passed.iter().enumerate() {
                    if other_index == index {
                        continue;
                    }
                    for node in self.branches(other.node) {
                        if self.overlap(&claimed, &Passed { node, ..*other }, Some(&label)) {
                            break 'pairs;
                        }
                    }
                }
            }
        }
    }

    /// Reports `read`, a place inside the argument at `index` of `passed`, when it overlaps
    /// another argument that the call changes or moves.
    fn overlaps_a_claim(&mut self, passed: &[Passed<'db>], index: usize, read: &Passed<'db>) {
        for (other_index, other) in passed.iter().enumerate() {
            if other_index == index || !self.claims(other) {
                continue;
            }
            for node in self.branches(other.node) {
                if self.overlap(&Passed { node, ..*other }, read, None) {
                    return;
                }
            }
        }
    }

    /// The places moved inside the argument `node` while it was checked, an item of a display
    /// nested at any depth or a conditional whose branches are places, not counting `node`
    /// itself or what a call inside it receives, which that call's own check covers.
    fn inner_moves(&self, node: NodeId) -> Vec<NodeId> {
        let mut moved = Vec::new();
        if self.tree.kind(node) == SyntaxKind::Call {
            return moved;
        }
        let mut stack: Vec<NodeId> = self.tree.children(node).collect();
        while let Some(node) = stack.pop() {
            if self.tree.kind(node) == SyntaxKind::Call {
                continue;
            }
            let place = self
                .branches(node)
                .into_iter()
                .any(|branch| self.place(branch).is_some());
            if place && self.claimed.contains(&(node, false)) {
                moved.push(node);
                continue;
            }
            stack.extend(self.tree.children(node));
        }
        moved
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
    pub(super) fn branches(&self, node: NodeId) -> Vec<NodeId> {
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
    /// moves, and returns whether it did. `secondary` labels the claimed place when it is not an
    /// argument itself.
    fn overlap(
        &mut self,
        claimed: &Passed<'db>,
        other: &Passed<'db>,
        secondary: Option<&str>,
    ) -> bool {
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
                    secondary.map_or_else(|| format!("`{name}` is passed as `{mode}`"), str::to_owned),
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
    pub(super) fn place(&self, node: NodeId) -> Option<(NodeId, Vec<Step<'_>>)> {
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
            // `a.unchecked[i]` is `a[i]` with no bounds check: the same element, so the same
            // place (roadmap 1.9.143, Neon's 1.9.975). As a field step it overlapped nothing,
            // and `f(a[0], a.unchecked[0])` gave the backend two `noalias` pointers to one
            // element.
            SyntaxKind::Attribute if self.is_unchecked(node) => {
                self.place(self.tree.child(node, Role::Value)?)
            }
            SyntaxKind::Attribute => {
                let value = self.tree.child(node, Role::Value)?;
                let (root, mut steps) = self.place(value)?;
                // A field found through embedded fields (decision 0031) is spelled out, so
                // `o.items` is `o.inner.items` (roadmap 1.9.148).
                steps.extend(self.promoted(node, value).into_iter().map(Step::Field));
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

    /// The names of the embedded fields the attribute `node` on `value` was found through,
    /// outermost first: `["inner"]` for `o.items` with `inner: Embed[Inner]`, and none for a
    /// struct's own field.
    pub(super) fn promoted(&self, node: NodeId, value: NodeId) -> Vec<&'db str> {
        let path = self.typed.promotion(node);
        if path.is_empty() {
            return Vec::new();
        }
        let Some(TypeKind::Struct(nominal)) =
            self.typed.expression(value).map(|ty| ty.kind(self.db))
        else {
            return Vec::new();
        };
        embed::embedded_names(self.db, self.lowerer.package, nominal, path).unwrap_or_default()
    }

    /// Whether `node` is `a.unchecked` on an `Array` or a `Fixed` (the reference, "Unchecked
    /// access").
    pub(super) fn is_unchecked(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Attribute)
            .is_some_and(|name| self.tree.text(name, self.text) == "unchecked")
            && self
                .tree
                .child(node, Role::Value)
                .and_then(|value| self.typed.expression(value))
                .is_some_and(|ty| {
                    matches!(
                        ty.kind(self.db),
                        TypeKind::Array { .. } | TypeKind::Fixed { .. }
                    )
                })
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
            .is_some_and(|&ty| matches!(ty.kind(self.db), TypeKind::Standard(_)));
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
        if found == parameter.ty && matches!(found.kind(self.db), TypeKind::None) {
            // A variable of type `None` has no storage to change, and the backend stopped on
            // the call (roadmap 1.9.351). Only where the types match: a `None` given to a
            // wider parameter, `InOut[Cat | None]`, is the mismatch below, reported once
            // (1.9.359).
            self.lowerer.error(
                argument,
                "an `InOut` argument of type `None` is not built yet",
                "type `None`",
                Some("declare the variable optional, `x: T | None = None`, to change it"),
            );
            return;
        }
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
        let name = self.tree.text(argument, self.text);
        let hint = if self.narrowed_local(argument).is_some() {
            // The variable has the parameter's type, but a check narrowed it here.
            Some(format!(
                "a check narrowed `{name}` to `{}`, and the function may give it any `{}`; \
                 pass it where it is not narrowed, and check it after the call",
                self.show(found),
                self.show(parameter.ty)
            ))
        } else {
            (self.tree.kind(argument) == SyntaxKind::Name).then(|| {
                format!(
                    "the function may give it any `{}`; declare the variable with that type: \
                     `{name}: {}`",
                    self.show(parameter.ty),
                    self.show(parameter.ty)
                )
            })
        };
        self.lowerer
            .error(argument, &message, &label, hint.as_deref());
    }
}
