//! `InOut` arguments that name a part a statement may not assign: a complex number's `z.real`
//! or `z.imag`, an element `y[i]` of a `VectorSpace` state, and an element of an array of text
//! or of an array with missing values (roadmap 1.9.1003, 1.9.1006 and 1.9.1007).
//!
//! A call that changes its `InOut` argument assigns it when it returns, so each is the error
//! the assignment `part = value` gets, worded for the call. Before, the checker let them
//! through: lowering changed a complex number's part in place, gave a state's element and a
//! text element a copy the callee's change never left, and leaked the text the callee wrote.

use super::Body;
use crate::traits::Trait;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Parameter, Type, TypeKind};

impl<'db> Body<'db> {
    /// Checks `argument`, given to the `InOut` parameter `parameter` with the type `changed`:
    /// first that it names a part that may be changed, then
    /// [`changed_exactly`](Self::changed_exactly).
    pub(super) fn in_out_argument(
        &mut self,
        argument: NodeId,
        parameter: &Parameter<'db>,
        changed: Type<'db>,
    ) {
        if !self.unchangeable_part(argument) && !self.device_slice_changed(argument, changed) {
            self.changed_exactly(argument, parameter, changed);
        }
    }

    /// Reports `argument` when it names a part an `InOut` call may not change, and returns
    /// whether it did.
    fn unchangeable_part(&mut self, argument: NodeId) -> bool {
        if self.complex_array_part_changed(argument) {
            return true;
        }
        let kind = self.tree.kind(argument);
        let Some(base) = self
            .tree
            .child(argument, Role::Value)
            .filter(|_| matches!(kind, SyntaxKind::Attribute | SyntaxKind::Subscript))
            .and_then(|value| self.typed.expression(value))
        else {
            return false;
        };
        let (message, hint) = if kind == SyntaxKind::Attribute {
            if self.complex(base).is_none() {
                return false;
            }
            (
                "the parts of a complex number cannot be changed by a call",
                "pass a variable and build a new number from it: `re = z.real`, then \
                 `z = complex(re, z.imag)`",
            )
        } else if self.trait_of(base) == Some(Trait::VectorSpace) {
            (
                "the elements of a `VectorSpace` state cannot be changed by a call",
                "build a new state with `+`, `-` and `*`, as `y + h * k`",
            )
        } else if matches!(base.kind(self.db), TypeKind::TextArray) {
            (
                "an element of an array of `str` cannot be changed by a call yet",
                "the elements are stored end to end; pass a variable and build a new array \
                 from a list, `Array(words)`",
            )
        } else if matches!(base.kind(self.db), TypeKind::OptionalArray(_)) {
            (
                "an element of an array with missing values cannot be changed by a call yet",
                "pass a variable and store it back: `x = values[i]`, then `values[i] = x`",
            )
        } else {
            return false;
        };
        self.lowerer
            .error(argument, message, "changed by this call", Some(hint));
        true
    }
}
