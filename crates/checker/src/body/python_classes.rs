//! Fields that only `__init__` names, as Python's classes have them: the error is reported there, once.

use super::Body;
use crate::outline::outline;
use database::File;
use syntax::{NodeId, Role, SyntaxKind};

impl Body<'_> {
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
