//! The names a function's or a class's body binds, collected before the body is walked: a name
//! bound anywhere in it is local to the whole of it (the `scopes` module).

use crate::items::imports;
use crate::scopes::Scope;
use crate::walk::Walker;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};

impl Walker<'_> {
    /// Adds to `scope` every name that the statements in the body of `node` bind, in source
    /// order, without entering nested functions or classes.
    pub(crate) fn collect_block(&mut self, node: NodeId, scope: &mut Scope) {
        for statement in self
            .tree
            .children_with(node, Role::Body)
            .collect::<Vec<_>>()
        {
            self.collect(statement, scope);
        }
    }

    /// Adds to `scope` every name that `node`, a statement or clause, binds.
    fn collect(&mut self, node: NodeId, scope: &mut Scope) {
        let kind = self.tree.kind(node);
        match kind {
            SyntaxKind::FunctionDefinition | SyntaxKind::ClassDefinition => {
                if let Some(name) = self.tree.child(node, Role::Name) {
                    scope.bind(self.name(name), Some(Definition::Local(name)));
                }
                return;
            }
            SyntaxKind::Import | SyntaxKind::ImportFrom => {
                for import in imports(self.tree, self.text, node) {
                    let result = self.importer.resolve(self.tree, &import);
                    let definition = self.settle(result);
                    scope.bind(&import.name, definition);
                }
                return;
            }
            _ => {}
        }
        for child in self.tree.children(node).collect::<Vec<_>>() {
            let role = self.tree.node(child).role();
            let child_kind = self.tree.kind(child);
            if role == Role::Target || role == Role::Name && kind == SyntaxKind::TypeAlias {
                self.collect_target(child, scope);
            } else if role == Role::Pattern {
                self.collect_pattern(child, scope);
            } else if !child_kind.is_expression() {
                self.collect(child, scope);
            }
        }
    }

    /// Adds the names a target binds to `scope`.
    fn collect_target(&self, node: NodeId, scope: &mut Scope) {
        match self.tree.kind(node) {
            SyntaxKind::Name if self.is_unused(node) => {}
            SyntaxKind::Name => scope.bind(self.name(node), Some(Definition::Local(node))),
            SyntaxKind::Tuple | SyntaxKind::List | SyntaxKind::Starred => {
                for item in self.tree.children(node) {
                    self.collect_target(item, scope);
                }
            }
            _ => {}
        }
    }

    /// Adds the names a pattern captures to `scope`.
    fn collect_pattern(&self, node: NodeId, scope: &mut Scope) {
        let kind = self.tree.kind(node);
        for child in self.tree.children(node) {
            match self.tree.node(child).role() {
                Role::Name if kind == SyntaxKind::PatternKeyword => {}
                Role::Name | Role::Rest => {
                    scope.bind(self.name(child), Some(Definition::Local(child)));
                }
                Role::Class | Role::Key | Role::Value => {}
                _ => self.collect_pattern(child, scope),
            }
        }
    }
}
