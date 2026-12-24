//! Notes and quiet for classes written as Python's are: an exception with only `pass` that is
//! raised with a message, `type(value)`, and fields that only `__init__` names.

use super::Body;
use crate::outline::outline;
use database::File;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Declaration, TypeKind};

impl<'db> Body<'db> {
    /// What to write where a class without fields, the call's `target`, is given an argument:
    /// a field for an exception's message, and what stands in for `type(value)`. `None` for any
    /// other callee.
    pub(super) fn no_field_note(&self, target: &Callee<'db>) -> Option<&'static str> {
        let Callee::Constructor(item) = *target else {
            return None;
        };
        let class = self.library_class("type");
        if let Some(TypeKind::Struct(class)) = class.map(|class| class.kind(self.db))
            && (class.file, class.name) == (item.file(self.db), item.name(self.db))
        {
            return Some(
                "a variable's type is known when the program is compiled; write the class's name, \
                 or `match` on a union of classes",
            );
        }
        match &self.db.declaration(item).declaration {
            Declaration::Struct {
                fields,
                error: true,
                ..
            } if fields.is_empty() => {
                Some("give the class a field for its message: `message: str` in place of `pass`")
            }
            _ => None,
        }
    }

    /// Whether the `__init__` of the class `name` of `file` sets `self.<wanted>`. For a field
    /// the class does not declare, `__init__` reports that, so nothing else needs to.
    pub(super) fn set_by_initializer(&self, file: File, name: NodeId, wanted: &str) -> bool {
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        let Some(class) = outline(self.db, file)
            .get(name)
            .map(|entry| entry.statement)
        else {
            return false;
        };
        let mut pending: Vec<NodeId> = tree
            .children_with(class, Role::Body)
            .filter(|&method| {
                tree.kind(method) == SyntaxKind::FunctionDefinition
                    && tree
                        .child(method, Role::Name)
                        .is_some_and(|name| tree.text(name, text) == "__init__")
            })
            .collect();
        while let Some(node) = pending.pop() {
            if tree.kind(node) == SyntaxKind::Assign
                && tree.children_with(node, Role::Target).any(|target| {
                    tree.kind(target) == SyntaxKind::Attribute
                        && tree
                            .child(target, Role::Value)
                            .is_some_and(|value| tree.text(value, text) == "self")
                        && tree
                            .child(target, Role::Attribute)
                            .is_some_and(|field| tree.text(field, text) == wanted)
                })
            {
                return true;
            }
            pending.extend(tree.children(node));
        }
        false
    }
}
