//! The number conversions, `f64(n)`, `int(x)` and `float(text)`: calls of a number type's name,
//! which give a number of that type from another number or from the text of one.

use super::Body;
use syntax::NodeId;
use types::{Float, Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `name(value)`, the conversion to the number type `target` that `name` names:
    /// of a number, or of the text of one.
    pub(super) fn number_conversion(
        &mut self,
        node: NodeId,
        name: &str,
        target: Primitive,
        all: &[NodeId],
        types: &[Type<'db>],
    ) -> Type<'db> {
        if let Some(ty) = self.complex_conversion(node, name, target, all, types) {
            return ty;
        }
        if types.len() != 1 {
            let message = format!("`{name}(...)` converts one value, found {}", types.len());
            return self
                .lowerer
                .error(node, &message, "wrong number of arguments", None);
        }
        if matches!(types[0].kind(self.db), TypeKind::Str) {
            return self.number_from_text(node, name, target);
        }
        if let Some(ty) = self.conversion_of_parameter(all[0], name, types[0]) {
            return ty;
        }
        Type::new(self.db, TypeKind::Primitive(target))
    }

    /// `int(text)` or `float(text)` (decision 0037): `Raises[int, ValueError]` or
    /// `Raises[float, ValueError]`, since text may not be a number. Another number type, such as
    /// `f32(text)`, is an error that names the two that read text.
    fn number_from_text(&mut self, node: NodeId, name: &str, target: Primitive) -> Type<'db> {
        if !matches!(
            target,
            Primitive::Integer(Integer::I64) | Primitive::Float(Float::F64)
        ) {
            let message = format!("`{name}(...)` cannot read a number from a `str`");
            return self.lowerer.error(
                node,
                &message,
                "not `int` or `float`",
                Some("read it with `int(text)` or `float(text)`, then convert the number"),
            );
        }
        let value = Type::new(self.db, TypeKind::Primitive(target));
        self.raises_library_error(node, value, "ValueError")
    }
}
