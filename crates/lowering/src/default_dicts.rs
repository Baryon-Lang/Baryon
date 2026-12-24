//! The value `list` or `int` stands for in `defaultdict(list)` (roadmap 1.7.112): the empty one of
//! the type the checker gave the name, which the `defaultdict` copies for each missing key.

use crate::builder::Builder;
use database::Definition;
use mir::{Constant, ConstantValue, Operand, Place, Rvalue};
use syntax::{NodeId, SyntaxKind};
use types::{Primitive, TypeKind};

impl<'db> Builder<'db> {
    /// The empty value the name `node` of a built-in type stands for, `[]`, `{}`,
    /// `set()`, `0`, `0.0`, `""` or `False`; `None` for any other expression.
    pub(crate) fn empty_value(&mut self, node: NodeId) -> Option<Operand<'db>> {
        if self.tree.kind(node) != SyntaxKind::Name {
            return None;
        }
        let Some(Definition::Builtin("list" | "dict" | "set" | "int" | "float" | "str" | "bool")) =
            self.definition(node)
        else {
            return None;
        };
        let ty = self.ty(node);
        let value = match ty.kind(self.db) {
            TypeKind::List(_) | TypeKind::Dict { .. } => {
                let empty = self.temporary(ty, node);
                let made = Rvalue::Aggregate(ty, Vec::new());
                self.assign(Place::from(empty), made, node);
                return Some(Operand::Move(Place::from(empty)));
            }
            TypeKind::Str => ConstantValue::Str(String::new()),
            TypeKind::Primitive(Primitive::Integer(_)) => ConstantValue::Integer(0),
            TypeKind::Primitive(Primitive::Float(_)) => ConstantValue::Float(0.0_f64.to_bits()),
            TypeKind::Primitive(Primitive::Bool) => ConstantValue::Bool(false),
            _ => return None,
        };
        Some(Operand::Constant(Constant { ty, value }))
    }
}
