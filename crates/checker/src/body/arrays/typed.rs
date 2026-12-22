//! An array made from its class with the element type written on it, `Array[f64, 1].zeros(n)`,
//! checked as `Array.zeros(n, dtype=f64)` is.

use super::super::Body;
use super::super::calls::Arguments;
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// `Array[f64, 1].zeros(n)`, `Array[f64].zeros((n,))`, or the same with `ones` or `fill`:
    /// the element type written on the class instead of as `dtype`. `class` is the subscript.
    /// The array is the one `Array.zeros(n, dtype=f64)` makes, so lowering builds it the same
    /// way; a rank written on the class must match the shape's.
    pub(in crate::body) fn typed_array_function(
        &mut self,
        node: NodeId,
        class: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let written = self.lowerer.arguments(class);
        let written = match written.as_slice() {
            &[element] => {
                let element = self.lowerer.lower(element);
                Type::new(self.db, TypeKind::Array { element, rank: 1 })
            }
            _ => self.lowerer.lower(class),
        };
        // `Array[str, 1]` and `Array[int | None, 1]` are arrays of their own kinds; `zeros` of
        // either is checked as `Array.zeros(n, dtype=...)` is, which refuses it with a message,
        // where before lowering said it did not handle an array of its inner tuple (roadmap
        // 1.9.1213, Neon's issue #1732).
        let written = match written.kind(self.db) {
            TypeKind::TextArray => {
                let element = Type::new(self.db, TypeKind::Str);
                Type::new(self.db, TypeKind::Array { element, rank: 1 })
            }
            &TypeKind::OptionalArray(value) => {
                let element = Type::new(self.db, TypeKind::Optional(value));
                Type::new(self.db, TypeKind::Array { element, rank: 1 })
            }
            _ => written,
        };
        let &TypeKind::Array {
            element,
            rank: written_rank,
        } = written.kind(self.db)
        else {
            self.untyped(arguments);
            return written;
        };
        if let Some(refused) = self.other_dtype(name, arguments, element) {
            return refused;
        }
        let ty = self.array_function(node, name, arguments, Some(written));
        let ranked = self.lowerer.arguments(class).len() == 2;
        match ty.kind(self.db) {
            &TypeKind::Array { rank, .. } if ranked && rank != written_rank => {
                let message = format!(
                    "the shape gives {rank} dimension(s), but the class says {written_rank}"
                );
                self.lowerer.error(node, &message, "ranks differ", None)
            }
            _ => ty,
        }
    }
}
