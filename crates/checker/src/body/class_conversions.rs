//! `float(x)`, `int(x)` and `bool(x)` of a struct of the program's own (decision 0110): each is a
//! call of the method Python names for it, `__float__`, `__int__` or `__bool__`, found before the
//! program runs. The method may raise, as `float(text)` does.

use super::Body;
use syntax::NodeId;
use types::{Float, Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `float(value)`, `int(value)` or `bool(value)` at the call `node` of the
    /// built-in `name`, after recording the call of the `__float__`, `__int__` or `__bool__` that
    /// the class of the value defines, which may raise. `None` for any other call.
    pub(super) fn class_conversion(
        &mut self,
        node: NodeId,
        name: &str,
        all: &[NodeId],
        types: &[Type<'db>],
    ) -> Option<Type<'db>> {
        let (&[value], &[ty]) = (all, types) else {
            return None;
        };
        let target = Primitive::from_name(name)?;
        let (method, wanted) = match target {
            Primitive::Float(Float::F64) => ("__float__", "float"),
            Primitive::Integer(Integer::I64) => ("__int__", "int"),
            Primitive::Bool => ("__bool__", "bool"),
            _ => return None,
        };
        let found = self.class_methods(ty, method).into_iter().next()?;
        if self.operator_value(&found.1) != Type::new(self.db, TypeKind::Primitive(target)) {
            return Some(self.wrong_result(node, method, wanted, &found));
        }
        Some(self.reading_call(node, method, found, &[(value, ty)]))
    }
}
