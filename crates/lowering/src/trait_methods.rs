//! The methods a type parameter has through the trait that bounds it (decision 0031), for the calls
//! that lowering makes itself. A loop over `x: S`, where the trait `Series` lists `__len__` and
//! `__getitem__`, calls both on every instance's own class (decision 0101, point 5).
//!
//! The call names the trait's method and the type parameter, and monomorphization turns it into
//! a call of the method that the type standing for the parameter defines.

use crate::builder::Builder;
use crate::managers::item_name;
use database::Definition;
use syntax::{Role, SyntaxKind};
use types::{Declaration, Item, Signature, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The methods `name` of a value of type `ty`, each with its signature: those its class
    /// declares, one for each type of argument, or the one that the trait bounding the type
    /// parameter `ty` lists, itself or through a trait it requires.
    pub(crate) fn methods_named(
        &self,
        ty: Type<'db>,
        name: &str,
    ) -> Vec<(Item<'db>, Signature<'db>)> {
        let items: Vec<Item<'db>> = match ty.kind(self.db) {
            TypeKind::Struct(nominal) => self.declared_methods(nominal, name).collect(),
            TypeKind::Parameter { .. } => self.trait_method(ty, name).into_iter().collect(),
            _ => Vec::new(),
        };
        items
            .into_iter()
            .filter_map(|item| match &self.db.declaration(item).declaration {
                Declaration::Function(signature) => Some((item, signature.clone())),
                _ => None,
            })
            .collect()
    }

    /// The method `name` that the trait bounding the type parameter `ty` lists.
    fn trait_method(&self, ty: Type<'db>, name: &str) -> Option<Item<'db>> {
        let TypeKind::Parameter {
            name: parameter, ..
        } = ty.kind(self.db)
        else {
            return None;
        };
        let bound = self.written_bound(*parameter)?;
        let bound = match self.tree.kind(bound) {
            SyntaxKind::Attribute => self.tree.child(bound, Role::Attribute)?,
            _ => bound,
        };
        let Some(&Definition::Item(file, class)) = self.definition(bound) else {
            return None;
        };
        // A trait that requires itself is an error, so the walk ends.
        let mut pending = vec![Item::new(self.db, self.package, file, class)];
        while let Some(next) = pending.pop() {
            let Declaration::Trait { requires, methods } = &self.db.declaration(next).declaration
            else {
                continue;
            };
            let listed = |&&method: &&Item<'db>| item_name(self.db, method) == name;
            if let Some(&method) = methods.iter().find(listed) {
                return Some(method);
            }
            pending.extend(requires.iter().rev());
        }
        None
    }
}
