//! The writes a `prange` or `simd` loop body makes to its shared variables (the `parallel`
//! module): which variables a statement or call writes, and whether as a reduction, a write at
//! the loop variable's elements, or an add into an array listed in `accumulate=`. The finished body
//! then says which other variables it changes ([`lend_what_changes`]).

use crate::accumulate::Listed;
use crate::builder::Builder;
use crate::operators::arithmetic;
use crate::parallel::Use;
use database::Definition;
use mir::{Argument, BinaryOperator, Body, Local, LocalKind, ReductionOperator};
use std::collections::BTreeSet;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Mode, TypeKind};

/// The built-in methods that change their receiver, by the name the checker gives the call:
/// the methods lowering passes their receiver `InOut`. A new one belongs here too, or a
/// `prange` body that calls it on a shared value gets that value read-only.
const CHANGES_RECEIVER: &[&str] = &[
    "list.append",
    "list.insert",
    "list.extend",
    "list.pop",
    "list.remove",
    "list.clear",
    "list.sort",
    "list.reverse",
    "dict.pop",
    "dict.setdefault",
    "dict.update",
    "dict.clear",
    "Array.fill",
    "Fixed.fill",
    "Philox.uniform",
    "h5by.create_dataset",
];

/// Makes `InOut` each parameter of `body`, the outlined body of a `prange` loop, that the body
/// changes and its `arguments` lend read-only. The body's parameters after the first take the
/// arguments in order.
///
/// [`Builder::writes`] reads which variables the loop writes from the program's text, which does
/// not show every change: `-counters[i]` changes `counters` when `__neg__` takes its value
/// `InOut`. A small value lent read-only reaches the body as a copy, so such a change was lost
/// (roadmap 1.9.2279, issue #3993). Cost: one walk over the body.
pub(crate) fn lend_what_changes<'db>(body: &mut Body<'db>, arguments: &mut [Argument<'db>]) {
    let mut changed: BTreeSet<Local> = BTreeSet::new();
    for block in &body.blocks {
        let statements = block.statements.iter();
        let places = statements.flat_map(|statement| statement.kind.changed());
        let places = places.chain(block.terminator.kind.changed());
        changed.extend(places.map(|place| place.local));
    }
    let parameters = body.locals.iter_mut().enumerate().skip(2);
    for (argument, (index, parameter)) in arguments.iter_mut().zip(parameters) {
        if let Argument::Borrow(place) = argument
            && let LocalKind::Parameter { mode, .. } = &mut parameter.kind
            && changed.iter().any(|local| local.index() == index)
        {
            *mode = Mode::InOut;
            *argument = Argument::InOut(place.clone());
        }
    }
}

impl<'db> Builder<'db> {
    /// The variables, by binding, that the statement or call `node` writes, and how: an
    /// in-place operator on a number variable reduces into it; any other assignment, in-place
    /// operator or `InOut` argument writes into the variable it starts from. `loop_start` is
    /// where the `prange` loop begins, so a variable bound inside its body is private to the
    /// iteration and may be assigned again, as may one in `rebound`. `None` after reporting a
    /// write lowering does not handle.
    pub(crate) fn writes(
        &mut self,
        node: NodeId,
        loop_start: u32,
        rebound: &BTreeSet<NodeId>,
    ) -> Option<Vec<(NodeId, Use)>> {
        let mut writes = Vec::new();
        match self.tree.kind(node) {
            SyntaxKind::Assign | SyntaxKind::AnnotatedAssign => {
                let mut targets = Vec::new();
                for target in self.tree.children_with(node, Role::Target) {
                    self.target_leaves(target, &mut targets);
                }
                for target in targets {
                    let number = self.variable(target).is_some_and(|local| {
                        matches!(
                            self.local_type(local).kind(self.db),
                            TypeKind::Primitive(_) | TypeKind::Parameter { .. }
                        )
                    });
                    if self.tree.kind(target) == SyntaxKind::Name
                        && number
                        && self.is_shared_name(target, loop_start, rebound)
                    {
                        // The checker allows only `x = min(x, e)` and `x = max(x, e)` here.
                        let Some(operator) = self.min_max_reduction(node) else {
                            self.unsupported(node, "this write to a shared variable");
                            return None;
                        };
                        writes.extend(
                            self.root(target)
                                .map(|binding| (binding, Use::Reduce(operator))),
                        );
                        continue;
                    }
                    writes.extend(self.root(target).map(|binding| (binding, Use::Write)));
                }
            }
            SyntaxKind::AugmentedAssign => {
                let target = self.tree.child(node, Role::Target)?;
                let Some(binding) = self.root(target) else {
                    return Some(writes);
                };
                if self.tree.kind(target) == SyntaxKind::Name && self.is_number(target) {
                    let operator = match arithmetic(self.tree.node(node).operator()) {
                        Some(BinaryOperator::Add | BinaryOperator::Subtract) => {
                            ReductionOperator::Add
                        }
                        Some(BinaryOperator::Multiply) => ReductionOperator::Multiply,
                        _ => {
                            self.unsupported(node, "this reduction");
                            return None;
                        }
                    };
                    writes.push((binding, Use::Reduce(operator)));
                } else {
                    writes.push((binding, Use::Write));
                }
            }
            // A loop's target is written on every pass, `for f[i] in values:`, as an
            // assignment's is (roadmap 1.9.469, issue #1621): before, an element of a shared
            // array written there was not marked, and every write was lost. `del d[k]` changes
            // its dictionary too, which was passed to the loop's body as read-only (roadmap
            // 1.9.1033, issue #1428).
            SyntaxKind::For | SyntaxKind::Delete => {
                let mut targets = Vec::new();
                if let Some(target) = self.tree.child(node, Role::Target) {
                    self.target_leaves(target, &mut targets);
                }
                for target in targets {
                    writes.extend(self.root(target).map(|binding| (binding, Use::Write)));
                }
                if let Some(iterator) = self.tree.child(node, Role::Iterator)
                    && self.iteration_changes(node, iterator)
                {
                    writes.extend(self.root(iterator).map(|binding| (binding, Use::Write)));
                }
            }
            SyntaxKind::Call => {
                let Some(call) = self.typed.call(node) else {
                    return Some(writes);
                };
                // A built-in has no signature to read modes from: one that changes its
                // receiver writes it (roadmap 1.9.470, issue #1624). Before, the receiver's
                // variable was passed to the body read-only, and the body wrote through it.
                let modes = match &call.callee {
                    types::Callee::Builtin(name) if CHANGES_RECEIVER.contains(&name.as_str()) => {
                        vec![Mode::InOut]
                    }
                    callee => match self.call_modes(callee, node) {
                        Some(modes) => modes,
                        None => return Some(writes),
                    },
                };
                for (argument, mode) in call.arguments.iter().zip::<Vec<Mode>>(modes) {
                    if mode == Mode::InOut
                        && let Some(argument) = argument
                    {
                        writes.extend(self.root(argument.0).map(|binding| (binding, Use::Write)));
                    }
                }
            }
            _ => {}
        }
        Some(writes)
    }

    /// Whether the loop `statement` changes the value it iterates, `iterator`: a value of the
    /// program's own class whose `__next__` the loop calls on it, or whose `__iter__` takes it
    /// `InOut`. `for x in iters[i]:` then writes `iters` (roadmap 1.9.1192, Neon's issue
    /// #1644): before, `iters` was passed to a `prange` body read-only, and every change the
    /// iterator made to itself was lost or written through a read-only pointer.
    fn iteration_changes(&self, statement: NodeId, iterator: NodeId) -> bool {
        let ty = self.ty(iterator);
        let iterable = matches!(
            self.typed.call(statement).map(|call| &call.callee),
            Some(types::Callee::Method(_))
        );
        if iterable {
            self.dunder(ty, "__iter__").is_some_and(|(_, signature)| {
                signature
                    .parameters
                    .first()
                    .is_some_and(|parameter| parameter.mode == Mode::InOut)
            })
        } else {
            self.dunder(ty, "__next__").is_some()
        }
    }

    /// The targets an assignment's target `target` writes, onto `leaves`: each item of a
    /// tuple target such as `a[i], b[i] = ...`, however nested, the name behind a star, and any
    /// other target itself.
    /// A tuple target names no variable of its own, so each item is a write of the variable it
    /// starts from (roadmap 1.9.1038, Neon's issue #1435).
    fn target_leaves(&self, target: NodeId, leaves: &mut Vec<NodeId>) {
        match self.tree.kind(target) {
            SyntaxKind::Tuple | SyntaxKind::List => {
                for item in self.tree.children_with(target, Role::Item) {
                    self.target_leaves(item, leaves);
                }
            }
            SyntaxKind::Starred => {
                if let Some(name) = self.tree.child(target, Role::Value) {
                    self.target_leaves(name, leaves);
                }
            }
            _ => leaves.push(target),
        }
    }

    /// Whether `node` is an in-place operator on an element of an array the loop lists in
    /// `accumulate=`, by its variable and field names: an add the accumulator takes, not a
    /// write to the variable.
    pub(crate) fn adds_into(&self, node: NodeId, accumulated: &[Listed<'db>]) -> bool {
        if self.tree.kind(node) != SyntaxKind::AugmentedAssign {
            return false;
        }
        let Some(mut target) = self.tree.child(node, Role::Target) else {
            return false;
        };
        while self.tree.kind(target) == SyntaxKind::Subscript {
            match self.tree.child(target, Role::Value) {
                Some(value) => target = value,
                None => return false,
            }
        }
        self.field_path(target).is_some_and(|(binding, fields)| {
            accumulated
                .iter()
                .any(|listed| listed.binding == binding && listed.fields == fields)
        })
    }

    /// Whether the expression `node` is a number.
    fn is_number(&self, node: NodeId) -> bool {
        matches!(
            self.ty(node).kind(self.db),
            TypeKind::Primitive(_) | TypeKind::Parameter { .. }
        )
    }

    /// The binding of the variable a place such as `atoms.forces[i]` starts from.
    fn root(&self, mut node: NodeId) -> Option<NodeId> {
        while matches!(
            self.tree.kind(node),
            SyntaxKind::Attribute | SyntaxKind::Subscript
        ) {
            node = self.tree.child(node, Role::Value)?;
        }
        match self.definition(node)? {
            &Definition::Local(binding) => Some(binding),
            _ => None,
        }
    }
}
