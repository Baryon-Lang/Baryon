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
    /// `[...]` on a struct, by the `Name` node of the `__getitem__` it calls (decision 0101). The
    /// method may read, or hand out, any part of the struct, and its signature does not say
    /// which, so this step may reach the same value as any other step from the same struct.
    Item(NodeId),
}

impl Step<'_> {
    /// Whether the step reaches an element, `[...]`, rather than a field.
    pub(super) fn is_element(&self) -> bool {
        !matches!(self, Self::Field(_))
    }
}

impl<'db> Body<'db> {
    /// Applies what a call does to its arguments, `passed`, once they are all checked: reports
    /// any argument that overlaps one the call changes or moves, then marks each `InOut`
    /// argument as changed and each `Owned` one as moved. Moves come last, as they happen
    /// when the call starts, after every argument is read.
    pub(super) fn pass(&mut self, passed: &[Passed<'db>]) {
        self.pass_marked(passed, false);
    }

    /// [`pass`](Self::pass) for a call whose first argument the statement has already marked
    /// changed when `marked`, as the target of `a += b` is, so it is not marked again.
    pub(super) fn pass_marked(&mut self, passed: &[Passed<'db>], marked: bool) {
        let nodes: Vec<NodeId> = passed
            .iter()
            .flat_map(|argument| self.branches(argument.node))
            .collect();
        self.passed_arguments.extend(nodes);
        self.overlapping(passed);
        // A conditional built where it stands moves there (`early_moves`).
        let early = self.early_moves(passed);
        for (index, argument) in passed.iter().enumerate() {
            match argument.mode {
                Mode::InOut if marked && index == 0 => {}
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

    /// Reports any of the arguments `passed` that overlaps one the call changes or moves,
    /// without marking anything changed or moved: the first half of [`pass`](Self::pass), on
    /// its own for `a += b` on a struct, whose target the statement has already marked
    /// changed (the `struct_operators` module).
    pub(super) fn overlapping(&mut self, passed: &[Passed<'db>]) {
        for (index, first) in passed.iter().enumerate() {
            for second in &passed[index + 1..] {
                // Each argument that claims is checked against the other: when both do, the
                // second may be the move that takes a narrowed variable whole, so checking the
                // first alone missed `push(p.xs, p.a)` (roadmap 1.9.1097).
                let orders = [(first, second), (second, first)];
                // A conditional, `a if c else b`, may be either branch, so each is checked
                // (roadmap 1.9.111): `take_two(a, a if c else b)` would move `a` twice.
                'pairs: for (claimed, other) in orders {
                    if !self.claims(claimed) {
                        continue;
                    }
                    for node in self.branches(claimed.node) {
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
        }
        self.inner_moves_overlap(passed);
    }

    /// Reports any argument in `passed` that overlaps a place moved inside another one, into
    /// a list, tuple or dict display, `both(s, [s])`: the display goes where its argument goes,
    /// and a call that receives it may free what it holds while the other argument still
    /// refers to it (roadmap 1.9.413).
    ///
    /// A display passed as a read-only argument lives to the end of the statement, so what
    /// it holds outlives every read there: its places are no claim, of this call or of the
    /// statement, and are taken off `claimed`. They are `read_held` instead, since a change in the
    /// same statement would replace a value the display still holds (roadmap 1.9.417).
    fn inner_moves_overlap(&mut self, passed: &[Passed<'db>]) {
        for (index, argument) in passed.iter().enumerate() {
            if argument.mode == Mode::Borrow {
                // What the display holds is still read through it during the call.
                for node in self.lend(argument.node) {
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
        if claimed.mode == Mode::Owned && self.reads_new_value(claimed.node, claimed.ty) {
            return false;
        }
        let (Some((root, steps)), Some((other_root, other_steps))) =
            (self.place(claimed.node), self.place(other.node))
        else {
            return false;
        };
        // A field moved out of a narrowed variable, `ob.a` after `if ob is not None`, takes
        // the whole value out of the variable, so it overlaps every other place in it
        // (roadmap 1.9.931): `take_two(ob.a, ob.b)` moved `ob`'s value twice. So does one
        // narrowed inside the argument itself, `ob.a if ob is not None else ""` (1.9.1188).
        let whole = claimed.mode == Mode::Owned
            && !steps.is_empty()
            && self.narrowed_root(claimed.node, root);
        if !(self.overlaps(claimed.node, other.node) || whole && root == other_root) {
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
            _ if whole && !self.overlaps(claimed.node, other.node) => format!(
                "`{other_name}` is in `{}`, which moving `{name}` takes whole",
                self.tree.text(root, self.text)
            ),
            _ if view => format!("`{other_name}` shares its elements with `{name}`"),
            // Where only one of them is an item of a struct, its method may reach the other.
            _ if self.item_method(claimed.node).is_some()
                != self.item_method(other.node).is_some()
                && !steps.is_empty()
                && !other_steps.is_empty() =>
            {
                format!("`{other_name}` may be in `{name}`, or hold it")
            }
            std::cmp::Ordering::Less => format!("`{other_name}` is part of `{name}`"),
            std::cmp::Ordering::Greater => format!("`{other_name}` contains `{name}`"),
            std::cmp::Ordering::Equal if name == other_name => format!("`{name}` again"),
            std::cmp::Ordering::Equal if !steps.iter().any(Step::is_element) => {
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
                .with_note(if whole && other.mode == Mode::InOut {
                    // A copy of an argument the call changes would change nothing.
                    let root = self.tree.text(root, self.text);
                    format!(
                        "moving a field out of `{root}` after a check for `None` takes the whole value; to keep `{root}`, move a copy: `{name}.copy()`"
                    )
                } else if self.moves(other.ty) {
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
    /// one's steps are a prefix of the other's, or may be, where a struct's `x[i]` is one of them.
    /// Not a place, such as `x + 1`, overlaps nothing.
    pub(super) fn overlaps(&self, first: NodeId, second: NodeId) -> bool {
        let (Some((root, steps)), Some((other_root, other_steps))) =
            (self.place(first), self.place(second))
        else {
            return false;
        };
        let parted = steps.iter().zip(&other_steps).find(|(a, b)| a != b);
        // Where the places part at a struct's `x[i]`, the method may still reach the other's.
        root == other_root
            && parted.is_none_or(|(a, b)| matches!(a, Step::Item(_)) || matches!(b, Step::Item(_)))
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
            // element. A quantity's `q.value` is its number, the same place as `q` too
            // (roadmap 1.9.1106).
            SyntaxKind::Attribute if self.is_unchecked(node) || self.is_quantity_value(node) => {
                self.place(self.tree.child(node, Role::Value)?)
            }
            // A property, `b.key`, calls a getter that reads the whole receiver: it is no place
            // of its own, and its receiver is a use (roadmap 1.9.1101, Neon's issue #1516).
            // As a field step it overlapped nothing, and `d[b.key] = take(b.s)` read `b.s`
            // after the move freed it.
            SyntaxKind::Attribute if self.is_property_read(node) => None,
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
                let element = self.item_method(node).map_or(Step::Index, Step::Item);
                steps.push(column.map_or(element, Step::Field));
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
    /// access"), or on a quantity of one, whose number it reads (roadmap 1.9.1106, Neon's
    /// issue #1524).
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
                        self.unit_view(ty).0.kind(self.db),
                        TypeKind::Array { .. } | TypeKind::Fixed { .. }
                    )
                })
    }

    /// Records that the place `node` is changed: an assignment target, the target of `+=`,
    /// an `InOut` argument or receiver. Reports it when an enclosing loop borrows it (the
    /// `loops` module), or when it is part of a read-only parameter.
    pub(super) fn change(&mut self, node: NodeId) {
        if self.change_unlent(node) {
            return;
        }
        let Some(root) = self.place_root(node) else {
            return;
        };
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
            || relations::same_table(self.db, parameter.ty, found)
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
