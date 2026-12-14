//! The receiver of a method found through embedded fields (decision 0031): `ion.energy()`
//! passes `ion.particle` as `self` when `energy` belongs to the embedded `Particle`.

use crate::builder::Builder;
use mir::{Argument, Place, Projection};
use syntax::{NodeId, Role};
use types::Mode;

impl<'db> Builder<'db> {
    /// The receiver of the method call `node` when the checker found the method through
    /// embedded fields (decision 0031): the receiver `argument`'s place, stepped into each
    /// embedded field, so `ion.energy()` passes `ion.particle` as `self`. `None` for any other
    /// call, and for a callable field, which reading the field already finds. The checker
    /// rejects a promoted method that takes `self` as `Owned`.
    pub(crate) fn promoted_receiver(
        &mut self,
        argument: NodeId,
        mode: Mode,
        node: NodeId,
    ) -> Option<Argument<'db>> {
        let function = self.tree.child(node, Role::Function)?;
        // A struct field called through `__call__`, `o.acc(8)`, is its own receiver: reading
        // `o.acc` already steps into the embedded field, and stepping again would pass a field
        // of `acc` as `self` (roadmap 1.9.890, Neon's issue #1348).
        if argument == function {
            return None;
        }
        let path = self.typed.promotion(function).to_vec();
        if path.is_empty() {
            return None;
        }
        let project = |base: Place| {
            path.iter().fold(base, |place, &field| {
                place.project(Projection::Field(field))
            })
        };
        Some(match mode {
            Mode::Borrow => Argument::Borrow(project(self.borrow(argument))),
            Mode::InOut => Argument::InOut(project(self.changed_place(argument)?)),
            Mode::Owned => {
                self.unsupported(argument, "moving an embedded field out of its struct");
                return None;
            }
        })
    }
}
