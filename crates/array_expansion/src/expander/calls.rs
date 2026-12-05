//! Calls in the loops a whole-array expression becomes: the built-in calls other parts of the
//! expander make, and a function called once for each element, `sin(a)` (decision 0073).

use super::Expander;
use super::broadcast::Broadcast;
use crate::leaves::ArrayLeaf;
use mir::{Argument, Callee, ElementCall, Local, Operand, Place, Rvalue, TerminatorKind};
use types::Type;

impl<'db> Expander<'_, '_, 'db> {
    /// Computes one element of `call` at `indices`: each argument's element, converted to its
    /// parameter's type, passed to the callee, whose value is converted to the node's result
    /// type and returned with it. A
    /// built-in takes its arguments `Owned`, as lowering passes them to `sin(x)` on a number; a
    /// function takes them borrowed, its parameters' default mode. The functions called here
    /// have no `Raises`, so the call has no error edge.
    pub(super) fn element_call(
        &mut self,
        call: &ElementCall<'db>,
        leaves: &[ArrayLeaf<'db>],
        indices: &[Local],
        indexing: (&Broadcast<'db>, bool),
    ) -> (Operand<'db>, Type<'db>) {
        let mut arguments = Vec::with_capacity(call.arguments.len());
        for (argument, &parameter) in call.arguments.iter().zip(&call.parameters) {
            let (value, ty) = self.element(argument, leaves, indices, indexing);
            let value = self.convert(value, ty, parameter);
            arguments.push(match call.callee {
                Callee::Builtin(_) => Argument::Owned(value),
                Callee::Function { .. } | Callee::Value(_) => {
                    Argument::Borrow(self.held(value, parameter))
                }
            });
        }
        let returned = self.local(call.returns);
        self.call(call.callee.clone(), arguments, Place::from(returned));
        let returned = Operand::Copy(Place::from(returned));
        (
            self.convert(returned, call.returns, call.result),
            call.result,
        )
    }

    /// A place of type `ty` that holds `value`: its own place when it reads a whole local, or
    /// a new temporary otherwise, so a borrowed argument never points into an array.
    fn held(&mut self, value: Operand<'db>, ty: Type<'db>) -> Place {
        if let Operand::Copy(place) = &value
            && place.projections.is_empty()
        {
            return place.clone();
        }
        let local = self.local(ty);
        self.assign(Place::from(local), Rvalue::Use(value));
        Place::from(local)
    }

    /// Ends the block being written with a call of `callee`, which cannot fail, and continues
    /// in a new block after it.
    pub(super) fn call(
        &mut self,
        callee: Callee<'db>,
        arguments: Vec<Argument<'db>>,
        destination: Place,
    ) {
        let next = self.new_block();
        self.finish(
            TerminatorKind::Call {
                callee,
                arguments,
                destination,
                target: next,
                error: None,
            },
            next,
        );
    }
}
