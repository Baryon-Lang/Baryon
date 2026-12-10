//! A call of a `Callable` value, such as the parameter `derivative` in `derivative(t, state)`
//! or a local that holds a function (decisions 0026 and 0077).
//!
//! Each argument is passed by the mode the `Callable` gives its parameter, as a direct call
//! passes it: borrowed, changed in place (`InOut`, through a copy for an array view, written
//! back after the call), or moved (`Owned`). Monomorphization turns the call into a direct
//! call of the function the instance received, whose signature has the same modes.

use crate::builder::Builder;
use mir::{Argument, Callee, Place, TerminatorKind};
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
        let callable = match self.ty(function).kind(self.db) {
            TypeKind::Function { callable, .. } => *callable,
            _ => self.ty(function),
        };
        let (parameters, modes): (Vec<Type<'db>>, Vec<Mode>) = match callable.kind(self.db) {
            TypeKind::Callable {
                parameters, modes, ..
            } => (parameters.clone(), modes.clone()),
            _ => (Vec::new(), Vec::new()),
        };
        let callee = self.operand(function);
        let mut passed = Vec::with_capacity(arguments.len());
        let mut changed = Vec::new();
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
                    passed.push(Argument::Owned(self.operand_as(argument, ty)));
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
}
