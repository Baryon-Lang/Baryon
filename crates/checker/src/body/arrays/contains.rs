//! `x in a` and `x not in a` on an `Array` of numbers or `bool`s (roadmap 1.14.25): whether
//! any element equals `x`, `NumPy`'s `(a == x).any()`, a single `bool`.
//!
//! `x` is a number or a `bool`; the two compare as `==` on them does, so `2 in a` finds `2.0`
//! and `NaN` is in no array. Lowering is in the lowering crate's `array_contains` module.

use crate::body::Body;
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `ty` is an `Array` of numbers or `bool`s, which `in` searches element by
    /// element.
    fn is_number_array(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Array { element, .. } => matches!(
                element.kind(self.db),
                TypeKind::Primitive(
                    Primitive::Integer(_)
                        | Primitive::Float(_)
                        | Primitive::Complex(_)
                        | Primitive::Bool
                )
            ),
            _ => false,
        }
    }

    /// Checks `value in array` at the comparison `node` when `array` is an `Array` of numbers
    /// or `bool`s: `value` must be a number or a `bool`. A `Fixed` is not searched yet. Any
    /// other right side is left alone.
    pub(in crate::body) fn array_contains(
        &mut self,
        node: NodeId,
        value: Type<'db>,
        array: Type<'db>,
    ) {
        let unknown = matches!(value.kind(self.db), TypeKind::Unknown);
        let number = matches!(
            value.kind(self.db),
            TypeKind::Primitive(
                Primitive::Integer(_)
                    | Primitive::Float(_)
                    | Primitive::Complex(_)
                    | Primitive::Bool
            )
        );
        if let &TypeKind::Array { element, .. } = array.kind(self.db)
            && !unknown
            && self.holds_no_such(node, value, (array, element))
        {
            return;
        }
        if matches!(array.kind(self.db), TypeKind::Fixed { .. }) && !unknown {
            let message = format!("`in` on a `{}` is not built yet", self.show(array));
            let hint = "ask each element: `any(item == wanted for item in values)`";
            self.lowerer
                .unbuilt(node, &message, "not built yet", Some(hint));
            return;
        }
        if unknown || number || !self.is_number_array(array) {
            return;
        }
        let message = format!(
            "`in` looks for a number or a `bool` in `{}`, found `{}`",
            self.show(array),
            self.show(value)
        );
        self.lowerer.error(node, &message, "not a number", None);
    }
}
