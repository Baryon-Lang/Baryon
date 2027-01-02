//! Names that only `main` sets, read from another function.
//!
//! In a Python script a function reads the script's variables. Once the script's statements
//! stand in `main`, they are `main`'s own, and the function that read them finds nothing. The
//! error says where the name is and how to hand it on (roadmap 1.14.77).

use crate::walk::Walker;
use syntax::{NodeId, Role, SyntaxKind};

impl Walker<'_> {
    /// What to write for the undefined `name` when `main` sets it, or `None` when it does not.
    pub(crate) fn main_note(&self, name: &str) -> Option<String> {
        let main = self
            .tree
            .children(self.tree.root())
            .filter(|&id| self.tree.kind(id) == SyntaxKind::FunctionDefinition)
            .find(|&id| {
                let defined = self.tree.child(id, Role::Name);
                defined.is_some_and(|defined| self.name(defined) == "main")
            })?;
        let times = self.times_set(main, name);
        if times == 0 {
            return None;
        }
        let constant = self
            .constant_of(main, name)
            .filter(|_| times == 1)
            .map_or_else(String::new, |value| {
                format!(
                    "; or, for a constant, write `{name}: Final = {value}` above the functions, and \
                     not in `main`"
                )
            });
        Some(format!(
            "`main` sets `{name}`, and no other function sees it: add a parameter `{name}` here, \
             and pass it in the call{constant}"
        ))
    }

    /// How many statements in `node` assign to `name`, alone or among others, `rows, name = ...`.
    fn times_set(&self, node: NodeId, name: &str) -> usize {
        let count = |child| {
            let target = self.tree.node(child).role() == Role::Target;
            let found = match self.tree.kind(child) {
                SyntaxKind::Name => target && self.name(child) == name,
                SyntaxKind::Tuple if target => self.tree.children(child).any(|item| {
                    self.tree.kind(item) == SyntaxKind::Name && self.name(item) == name
                }),
                _ => false,
            };
            usize::from(found) + self.times_set(child, name)
        };
        self.tree.children(node).map(count).sum()
    }

    /// The text of the number or text that `main` assigns to `name`, when one statement at the
    /// top of its body does.
    fn constant_of(&self, main: NodeId, name: &str) -> Option<&str> {
        let mut assigned = self
            .tree
            .children_with(main, Role::Body)
            .filter(|&statement| {
                matches!(
                    self.tree.kind(statement),
                    SyntaxKind::Assign | SyntaxKind::AugmentedAssign
                ) && self
                    .tree
                    .children_with(statement, Role::Target)
                    .any(|target| {
                        self.tree.kind(target) == SyntaxKind::Name && self.name(target) == name
                    })
            });
        let value = self.tree.child(assigned.next()?, Role::Value)?;
        let literal = matches!(
            self.tree.kind(value),
            SyntaxKind::Integer | SyntaxKind::Float | SyntaxKind::StringLiteral
        );
        (literal && assigned.next().is_none()).then(|| self.name(value))
    }
}
