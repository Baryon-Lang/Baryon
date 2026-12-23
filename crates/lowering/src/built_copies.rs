//! `x.copy()` where the backend writes the copy (roadmap 1.9.60 and 1.9.428, decision 0066): of
//! a list, a `dict` or a struct with no `copy` of its own, whose elements and fields each need a
//! copy of theirs, and of a value whose type is a type parameter, since a generic body is
//! lowered once and cannot choose among the copies each type has.
//!
//! Lowering writes one [`Builtin::Copy`] into a local of its own. Monomorphization sends it to a
//! struct's own `copy` method where the type is a type parameter that an instance makes such a
//! struct, and the backend writes it for every other type.

use crate::builder::Builder;
use mir::{Argument, Builtin, Callee, Operand, Place, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::Type;

impl<'db> Builder<'db> {
    /// `value.copy()` into `place`: a [`Builtin::Copy`] that borrows the value into a new local,
    /// which then moves into `place`.
    ///
    /// Cost: one pass over what the value owns, and one allocation for each `str`, list and
    /// `dict` in it.
    pub(crate) fn built_copy(&mut self, place: Place, value: NodeId, node: NodeId) {
        let ty = self.ty(value);
        let source = self.borrow(value);
        let copied = self.built_copy_of(source, ty, node);
        self.assign(place, Rvalue::Use(Operand::Move(copied)), node);
    }

    /// A new local that owns a copy of the value of type `ty` at `source`.
    ///
    /// Cost: as [`Self::built_copy`].
    pub(crate) fn built_copy_of(&mut self, source: Place, ty: Type<'db>, node: NodeId) -> Place {
        let copied = self.temporary(ty, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Copy),
                arguments: vec![Argument::Borrow(source)],
                destination: copied.into(),
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
        copied.into()
    }
}
