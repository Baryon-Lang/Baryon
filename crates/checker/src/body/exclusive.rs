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

use super::places::{Step, meet};
use super::{Body, relations};
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Mode, Parameter, Type, TypeKind};

/// One argument of a call, as passed: the receiver of a method call counts as one.
#[derive(Clone, Copy)]
pub(super) struct Passed<'db> {
    /// The argument's expression.
    pub(super) node: NodeId,
    /// How its parameter receives it.
    pub(super) mode: Mode,
    /// Its type, which says whether an `Owned` argument moves or is copied.
    pub(super) ty: Type<'db>,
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
        // The call borrows each variable a lambda among its arguments reads.
        let read: Vec<Passed<'db>> = passed
            .iter()
            .flat_map(|argument| self.read_by_lambda(argument.node))
            .collect();
        if !read.is_empty() {
            let all: Vec<Passed<'db>> = passed.iter().copied().chain(read).collect();
            return self.pass_all(&all, marked);
        }
        self.pass_all(passed, marked);
    }

    /// [`pass_marked`](Self::pass_marked) with the variables the call's lambdas read among
    /// `passed`.
    fn pass_all(&mut self, passed: &[Passed<'db>], marked: bool) {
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
                Mode::InOut if self.tuple_item_lent(argument.node) => {}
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
        // A claimed part of a conditional, `(a if c else b).name`, is refused by the
        // `conditionals` module, so only the other argument may be one of several places.
        let Some((root, steps)) = self.place(claimed.node) else {
            return false;
        };
        let others = self.places(other.node);
        let same = |(place, _): &&(NodeId, Vec<Step<'_>>)| *place == root;
        let Some((_, other_steps)) = (others.iter().filter(same))
            .find(|(_, other)| meet(&steps, other))
            .or_else(|| others.iter().find(same))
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
        if !(whole || meet(&steps, other_steps)) {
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
            _ if whole && !meet(&steps, other_steps) => format!(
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
                } else if self.moves(other.ty) && other.mode == Mode::InOut {
                    format!(
                        "a value this call {verb} cannot also be changed through another argument, \
                         and what it does to a copy would be lost; {}",
                        self.element_taken_out(claimed.node)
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

    /// What to write so that a call can change both the place `node` and the value it is part of:
    /// take the element of a list out, and put it back after the call. Any other part becomes a
    /// local variable first.
    fn element_taken_out(&self, node: NodeId) -> String {
        let parts = (self.tree.kind(node) == SyntaxKind::Subscript).then(|| {
            (
                self.tree.child(node, Role::Value),
                self.tree.child(node, Role::Index),
            )
        });
        match parts {
            Some((Some(list), Some(index))) => {
                let list = self.tree.text(list, self.text);
                let index = self.tree.text(index, self.text);
                format!(
                    "where it is a list, take the element out, `one = {list}.pop({index})`, pass \
                     `one`, and put it back: `{list}.insert({index}, one)`"
                )
            }
            _ => "change one of them in a function of its own, in a second call".to_owned(),
        }
    }

    /// Records that the place `node` is changed: an assignment target, the target of `+=`,
    /// an `InOut` argument or receiver. Reports it when an enclosing loop borrows it (the
    /// `loops` module), when it is part of a read-only parameter, or when it is a value a
    /// property gives, or part of one (the `properties` module).
    pub(super) fn change(&mut self, node: NodeId) {
        if self.property_value_changed(node) {
            return;
        }
        if let Some(root) = self.place_root(node)
            && let Some(&Definition::Local(binding)) = self.lowerer.definition(root)
            && self.captured_by_lambda((node, binding), "changed")
        {
            return;
        }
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
        } else if self.in_lambda() {
            "a `lambda` only reads a parameter the call lends it; to change a copy, define a \
             function with `def`"
                .to_owned()
        } else if standard {
            // A file or a generator has no copy; reading, writing or drawing changes it.
            format!(
                "take it as `InOut[{}]` to use the caller's",
                self.show(self.locals[&binding])
            )
        } else {
            self.changing_parameter(binding, name)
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
