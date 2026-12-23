//! A call of a `Callable` value, such as the parameter `derivative` in `derivative(t, state)`
//! or a local that holds a function (decisions 0026 and 0077).
//!
//! Each argument is passed by the mode the `Callable` gives its parameter, as a direct call
//! passes it: borrowed, changed in place (`InOut`, through a copy for an array view, written
//! back after the call), or moved (`Owned`). Monomorphization turns the call into a direct
//! call of the function the instance received, whose signature has the same modes.

use crate::builder::Builder;
use mir::{Argument, Callee, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Mode, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node` of a `Callable` value with `arguments`, into `place`. A function that
    /// raises raises through the call, as a direct call of it does. A `*args` argument is an
    /// [`Argument::Spread`] of its tuple, or its fields borrowed; the checker allows a spread
    /// only into read-only borrows.
    pub(crate) fn value_call(&mut self, place: Place, arguments: &[NodeId], node: NodeId) {
        let Some(function) = self.tree.child(node, Role::Function) else {
            return self.unsupported(node, "this call");
        };
        let (parameters, modes) = self.callable_parts(function);
        let callee = self.called_function(function);
        let mut passed = Vec::with_capacity(arguments.len());
        let mut changed = Vec::new();
        let mut owned = Vec::new();
        for (position, &argument) in arguments.iter().enumerate() {
            let starred = self.tree.kind(argument) == SyntaxKind::Starred;
            match (modes.get(position), parameters.get(position)) {
                (Some(Mode::InOut), Some(&ty)) if !starred => {
                    let Some(changed_place) = self.changed_place(argument) else {
                        return;
                    };
                    changed.push((passed.len(), ty, argument));
                    passed.push(Argument::InOut(changed_place));
                }
                (Some(Mode::Owned), Some(&ty)) if !starred => {
                    let deferred = self.owned_argument(passed.len(), argument, ty, &mut owned);
                    passed.push(deferred);
                }
                // A read-only argument is converted to the parameter's type first, as a direct
                // call's is: a member where a union is expected, or a value or `None` where an
                // optional is (roadmap 1.9.340). The callee reads it as that type.
                (Some(Mode::Borrow), Some(&ty)) if !starred => {
                    passed.push(Argument::Borrow(self.borrow_as(argument, ty)));
                }
                _ => self.pass_to_value(argument, &mut passed),
            }
        }
        self.convert_owned(&mut passed, &owned);
        let views = self.copy_views(&mut passed, changed);
        let errors = self.typed.errors(node).to_vec();
        let edge = self.error_edge(&errors, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Value(callee),
                arguments: passed,
                destination: place,
                target: next,
                error: edge.clone(),
            },
            node,
        );
        if let Some(mut edge) = edge {
            if !views.is_empty() {
                // The callee's changes reach the views whether it returns or raises.
                let dispatch = self.new_block();
                self.start(edge.target);
                self.copy_back(&views, node);
                self.terminate(TerminatorKind::Goto(dispatch), node);
                edge.target = dispatch;
            }
            self.dispatch(&edge, &errors, node);
        }
        self.start(next);
        self.copy_back(&views, node);
    }

    /// The function the call of `function` calls, as an operand. One read from an element, as
    /// in `pairs[k][0](x)`, is copied into a temporary first: the call becomes a direct one,
    /// which reads no place, and `k` must still be checked (roadmap 1.9.495). So is one read
    /// through a struct's field, as in `b.v[0](x)`: monomorphization knows the types of a
    /// tuple's fields but not those of a struct's (roadmap 1.9.1380).
    pub(crate) fn called_function(&mut self, function: NodeId) -> Operand<'db> {
        let callee = self.operand(function);
        let (Operand::Copy(place) | Operand::Move(place)) = &callee else {
            return callee;
        };
        if place
            .projections
            .iter()
            .all(|projection| matches!(projection, Projection::Field(_)))
            && !self.reads_a_field(function)
        {
            return callee;
        }
        let temporary = self.temporary(self.ty(function), function);
        self.assign(Place::from(temporary), Rvalue::Use(callee), function);
        Operand::Copy(Place::from(temporary))
    }

    /// Whether `node`, items of a value such as `b.v[0]`, are read from a field.
    fn reads_a_field(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Attribute => true,
            SyntaxKind::Subscript => self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.reads_a_field(value)),
            _ => false,
        }
    }

    /// The `Owned` argument `argument` for the parameter type `to`, at `index` among the
    /// arguments passed, computed where it stands but not yet moved into a temporary: its
    /// conversion to `to`, or the branch a conditional chooses, is built by
    /// [`convert_owned`](Self::convert_owned) once every argument is computed. A conditional
    /// whose branches are names, fields or literals has its condition computed here, so a
    /// later argument cannot change which branch it takes; any other conditional is built
    /// here, and so is one the checker gave a unit step, so that its unit conversion is
    /// applied (roadmap 1.9.461).
    pub(crate) fn owned_argument(
        &mut self,
        index: usize,
        argument: NodeId,
        to: Type<'db>,
        owned: &mut Vec<Owned<'db>>,
    ) -> Argument<'db> {
        if let (SyntaxKind::Conditional, Some(condition), Some(value), Some(other)) = (
            self.tree.kind(argument),
            self.tree.child(argument, Role::Condition),
            self.tree.child(argument, Role::Value),
            self.tree.child(argument, Role::Else),
        ) && self.plain_branch(value)
            && self.plain_branch(other)
            && self.unit_step(argument).is_none()
        {
            let computed = self.operand(condition);
            let decided = self.temporary(self.boolean_type(), condition);
            self.assign(Place::from(decided), Rvalue::Use(computed), condition);
            owned.push(Owned {
                index,
                argument,
                to,
                decided: Some(Operand::Copy(Place::from(decided))),
            });
            return Argument::Owned(Operand::Copy(Place::from(decided)));
        }
        owned.push(Owned {
            index,
            argument,
            to,
            decided: None,
        });
        Argument::Owned(self.operand(argument))
    }

    /// Whether `node` reads a value and runs nothing: a name, a field of one, or a literal. A
    /// property, `b.prop`, runs its getter, so it is built where it stands, before a later
    /// argument can move what it reads (roadmap 1.9.1102, Neon's issue #1517).
    fn plain_branch(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Name => true,
            SyntaxKind::Attribute if self.is_struct_operator(node) => false,
            SyntaxKind::Attribute => self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.plain_branch(value)),
            _ => self.is_literal(node),
        }
    }

    /// Converts each `Owned` argument in `owned`, by its index in `passed`, its node and its
    /// parameter's type, once every argument is computed. A conversion moves the value into a
    /// temporary that a failing later argument would drop, freeing the caller's variable,
    /// while an owned argument moves only when the call starts (the checker's `pass`). So a
    /// later argument that fails leaves the variable whole, as in Python (roadmap 1.9.403).
    pub(crate) fn convert_owned(&mut self, passed: &mut [Argument<'db>], owned: &[Owned<'db>]) {
        for deferred in owned {
            let Some(Argument::Owned(operand)) = passed.get(deferred.index) else {
                continue;
            };
            let (argument, to) = (deferred.argument, deferred.to);
            let branches = (
                self.tree.child(argument, Role::Value),
                self.tree.child(argument, Role::Else),
            );
            let built = if let (Some(decided), (Some(value), Some(other))) =
                (&deferred.decided, branches)
            {
                let temporary = self.temporary(to, argument);
                let place = Place::from(temporary);
                self.decided(place.clone(), to, decided.clone(), (value, other), argument);
                self.drop_later(temporary);
                self.take(place, to)
            } else {
                let from = self.ty(argument);
                self.convert(operand.clone(), from, to, argument)
            };
            if let Some(slot) = passed.get_mut(deferred.index) {
                *slot = Argument::Owned(built);
            }
        }
    }
}

/// An `Owned` argument whose temporary [`Builder::convert_owned`] builds once every argument is
/// computed.
pub(crate) struct Owned<'db> {
    /// Its index among the arguments passed.
    index: usize,
    /// Its node.
    argument: NodeId,
    /// Its parameter's type.
    to: Type<'db>,
    /// For a conditional of plain branches, its condition, computed where it stands.
    decided: Option<Operand<'db>>,
}

impl<'db> Builder<'db> {
    /// The parameter types and modes of the `Callable` value `function` holds, or of the one a
    /// function's type carries; empty for any other value.
    fn callable_parts(&self, function: NodeId) -> (Vec<Type<'db>>, Vec<Mode>) {
        let callable = match self.ty(function).kind(self.db) {
            TypeKind::Function { callable, .. } => *callable,
            _ => self.ty(function),
        };
        match callable.kind(self.db) {
            TypeKind::Callable {
                parameters, modes, ..
            } => (parameters.clone(), modes.clone()),
            _ => (Vec::new(), Vec::new()),
        }
    }

    /// How the call `node`, whose callee the checker recorded as `callee`, takes each argument,
    /// in order: what a parallel loop reads to find the variables the call changes. A
    /// `Callable` value's `InOut` parameter changes its argument as a function's does (roadmap
    /// 1.9.990); before, `f(xs[i])` passed `xs` to the loop's body read-only, and the writes
    /// were lost. `None` for a callee whose arguments are not modes the loop reads.
    pub(crate) fn call_modes(
        &self,
        callee: &types::Callee<'db>,
        node: NodeId,
    ) -> Option<Vec<Mode>> {
        match *callee {
            types::Callee::Function(item) | types::Callee::Method(item) => {
                let types::Declaration::Function(signature) =
                    &self.db.declaration(item).declaration
                else {
                    return None;
                };
                Some(
                    signature
                        .parameters
                        .iter()
                        .map(|parameter| parameter.mode)
                        .collect(),
                )
            }
            types::Callee::Value => Some(
                self.tree
                    .child(node, Role::Function)
                    .map(|function| self.callable_parts(function).1)
                    .unwrap_or_default(),
            ),
            _ => None,
        }
    }
}
