//! Files written as Python scripts: statements one after another, outside any function.
//!
//! Most short Python programs are laid out so. Reporting each statement alone would print an
//! error for every line, and the advice for one variable, to mark it `Final`, is wrong for a
//! whole script. So such a file gets one error, which says to put its statements into
//! `def main():` (roadmap 1.14.77).

use crate::Checker;
use syntax::{NodeId, Role, SyntaxKind};

impl Checker<'_> {
    /// The first statement of a script, or `None` when the file is not one. A script defines no
    /// `main`, and some statement outside its functions computes: a call, a loop, or a variable
    /// that holds what a call gives. A file with only `LIMIT = 10` is a module that misses
    /// `Final`.
    ///
    /// Cost: a look at each statement at the top of the file, and at the values assigned there.
    pub(crate) fn script_start(&self) -> Option<NodeId> {
        let mut start = None;
        let mut computes = false;
        let mut previous = None;
        for id in self.tree.children(self.tree.root()) {
            if self.defines_main(id) {
                return None;
            }
            if self.is_script_statement(id, previous) {
                start = start.or(Some(id));
                computes = computes || self.computes(id);
            }
            previous = Some(id);
        }
        start.filter(|_| computes)
    }

    /// Whether `id`, a statement at the top of the file, belongs in a function: it is no
    /// definition, no import, no constant and no documentation. `previous` is the statement
    /// before it.
    pub(crate) fn is_script_statement(&self, id: NodeId, previous: Option<NodeId>) -> bool {
        match self.tree.kind(id) {
            SyntaxKind::Import
            | SyntaxKind::ImportFrom
            | SyntaxKind::FunctionDefinition
            | SyntaxKind::ClassDefinition
            | SyntaxKind::TypeAlias
            | SyntaxKind::Delete
            | SyntaxKind::Global
            | SyntaxKind::Nonlocal => false,
            SyntaxKind::ExpressionStatement => !self.is_documentation(id, previous),
            SyntaxKind::Assign => !(self.assigns_one_name(id) && self.is_typelike(id)),
            SyntaxKind::AnnotatedAssign => !self
                .tree
                .child(id, Role::Annotation)
                .is_some_and(|annotation| self.is_final(annotation)),
            _ => true,
        }
    }

    /// Reports the script whose first statement is `start`.
    pub(crate) fn report_script(&mut self, start: NodeId) {
        self.error(
            "a program's statements stand in a function",
            self.tree.span(start),
            "the first statement outside a function",
            &[
                "the program starts at its `main` function: write `def main():` above this line, \
                 and indent this line and every other statement that is not an import, a function \
                 or a class",
                "a function sees only what it is given: pass it what `main` works out, and keep a \
                 constant that several functions read above them, as `LIMIT: Final = 10`",
            ],
        );
    }

    /// Whether `id` is `def main`.
    fn defines_main(&self, id: NodeId) -> bool {
        self.tree.kind(id) == SyntaxKind::FunctionDefinition
            && self
                .tree
                .child(id, Role::Name)
                .is_some_and(|name| self.text(name) == "main")
    }

    /// Whether the statement `id` does more than name a value written out, such as
    /// `LIMIT = 10`: it is no assignment, or a call stands in what it assigns.
    fn computes(&self, id: NodeId) -> bool {
        match self.tree.kind(id) {
            SyntaxKind::Assign | SyntaxKind::AnnotatedAssign => self
                .tree
                .child(id, Role::Value)
                .is_some_and(|value| self.holds_call(value)),
            SyntaxKind::ExpressionStatement => self
                .tree
                .child(id, Role::Value)
                .is_some_and(|value| self.tree.kind(value) != SyntaxKind::StringLiteral),
            _ => true,
        }
    }

    /// Whether a call stands anywhere in the expression `id` but in a comprehension, such as the
    /// `range(3)` of a table written out, `{n: n * n for n in range(3)}`.
    fn holds_call(&self, id: NodeId) -> bool {
        match self.tree.kind(id) {
            SyntaxKind::Call => true,
            SyntaxKind::ListComprehension
            | SyntaxKind::DictionaryComprehension
            | SyntaxKind::SetComprehension => false,
            _ => self.tree.children(id).any(|child| self.holds_call(child)),
        }
    }
}
