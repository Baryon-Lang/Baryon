//! Fields that only `__init__` names, as Python's classes have them: the error is reported there, once.

use super::Body;
use crate::outline::{Base, Kind, outline};
use database::File;
use syntax::{NodeId, Role, SyntaxKind};

impl Body<'_> {
    /// Whether the `__init__` of the struct `name` of `file` sets `self.<wanted>`,
    /// where `self` is whatever its first parameter is called. For a field
    /// the struct does not declare, `__init__` reports that, so nothing else needs to. The
    /// `__init__` of an error type is a method like any other, whose uses are reported one by one.
    pub(super) fn set_by_initializer(&self, file: File, name: NodeId, wanted: &str) -> bool {
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        let Some(class) = outline(self.db, file)
            .get(name)
            .filter(|entry| matches!(&entry.kind, Kind::Class(class) if class.base == Base::Struct))
            .map(|entry| entry.statement)
        else {
            return false;
        };
        let Some(initializer) = tree.children_with(class, Role::Body).find(|&method| {
            tree.kind(method) == SyntaxKind::FunctionDefinition
                && tree
                    .child(method, Role::Name)
                    .is_some_and(|name| tree.text(name, text) == "__init__")
        }) else {
            return false;
        };
        let Some(receiver) = tree
            .child(initializer, Role::Parameters)
            .and_then(|parameters| tree.children(parameters).next())
            .and_then(|first| tree.child(first, Role::Name))
            .map(|name| tree.text(name, text))
        else {
            return false;
        };
        let mut pending = vec![initializer];
        while let Some(node) = pending.pop() {
            if tree.kind(node) == SyntaxKind::Assign
                && tree.children_with(node, Role::Target).any(|target| {
                    tree.kind(target) == SyntaxKind::Attribute
                        && tree
                            .child(target, Role::Value)
                            .is_some_and(|value| tree.text(value, text) == receiver)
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
