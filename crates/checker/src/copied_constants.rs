//! Constants whose value is another name's (row 1.9.2288): `MODE: Final = DEFAULT_MODE`, where the
//! other constant is text, a truth value or an enum's member, and `START: Final = Side.LEFT`.
//!
//! A number is computed while checking and kept in the constant's declaration. These have only
//! their type there, as `MEAN: Final = "mean"` has: lowering follows the names to the value.

use crate::lower::Lowerer;
use crate::outline::{Base, Kind, outline};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Nominal, Primitive, Type, TypeKind};

impl<'db> Lowerer<'db> {
    /// The type of the constant that `value` names when it is one without a number: text, a truth
    /// value or a member of an enum. `None` for any other expression.
    pub(crate) fn copied_constant(&self, value: NodeId) -> Option<Type<'db>> {
        if !matches!(
            self.tree.kind(value),
            SyntaxKind::Name | SyntaxKind::Attribute
        ) {
            return None;
        }
        let Some(&Definition::Item(file, name)) = self.definition(value) else {
            return self.enum_member(value);
        };
        let entry = outline(self.db, file).get(name)?;
        if entry.kind != Kind::Constant {
            return None;
        }
        let item = Item::new(self.db, self.package, file, name);
        match &self.db.declaration(item).declaration {
            Declaration::Constant { ty, value: None } => matches!(
                ty.kind(self.db),
                TypeKind::Str | TypeKind::Primitive(Primitive::Bool) | TypeKind::Enum(_)
            )
            .then_some(*ty),
            _ => None,
        }
    }

    /// The enum that `value`, `Side.LEFT` or `sides.Side.LEFT`, names a member of.
    fn enum_member(&self, value: NodeId) -> Option<Type<'db>> {
        let class = self.tree.child(value, Role::Value)?;
        let member = self.tree.child(value, Role::Attribute)?;
        let &Definition::Item(file, name) = self.definition(class)? else {
            return None;
        };
        let Kind::Class(class) = &outline(self.db, file).get(name)?.kind else {
            return None;
        };
        if class.base != Base::Enum {
            return None;
        }
        let item = Item::new(self.db, self.package, file, name);
        let Declaration::Enum { variants, .. } = &self.db.declaration(item).declaration else {
            return None;
        };
        let wanted = self.tree.text(member, self.text);
        variants.iter().any(|variant| variant == wanted).then(|| {
            let arguments = Vec::new();
            Type::new(
                self.db,
                TypeKind::Enum(Nominal {
                    file,
                    name,
                    arguments,
                }),
            )
        })
    }
}
