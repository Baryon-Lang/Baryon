//! The characters a loop over a `str` gives, `for c in text:` (roadmap 1.7.120).
//!
//! Each is a piece of the text it is read from, which the loop variable borrows, and no element
//! that `text` holds as a value of its own. So keeping one, `found.append(c)` or
//! `[c for c in text if c.isdigit()]`, makes a new `str` of it, as `text[i]` does, where keeping
//! an element of a list asks for the `.copy()` it costs.

use super::Body;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

impl Body<'_> {
    /// The variables among the names of the loop target `target` that hold a character of a
    /// `str` in a loop over `iterator`: the text itself, or one inside `enumerate`, `zip` or
    /// `reversed`.
    pub(super) fn loop_characters(
        &self,
        target: Option<NodeId>,
        iterator: Option<NodeId>,
    ) -> Vec<NodeId> {
        let mut found = Vec::new();
        if let (Some(target), Some(iterator)) = (target, iterator) {
            self.characters_of(target, iterator, &mut found);
        }
        found
    }

    /// Adds to `found` the variables of `target` that hold a character of `sequence`.
    fn characters_of(&self, target: NodeId, sequence: NodeId, found: &mut Vec<NodeId>) {
        let calls = |name| self.calls_builtin(sequence, name);
        if calls("reversed") || calls("enumerate") || calls("zip") {
            let sequences = self.arguments(sequence).positional;
            let targets: Vec<NodeId> = if calls("reversed") {
                vec![target]
            } else if !matches!(self.tree.kind(target), SyntaxKind::Tuple | SyntaxKind::List) {
                return;
            } else {
                let items = self.tree.children_with(target, Role::Item);
                items.skip(usize::from(calls("enumerate"))).collect()
            };
            for (target, sequence) in targets.into_iter().zip(sequences) {
                self.characters_of(target, sequence, found);
            }
            return;
        }
        let text = self
            .typed
            .expression(sequence)
            .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Str));
        if text && let Some(&Definition::Local(binding)) = self.lowerer.definition(target) {
            found.push(binding);
        }
    }

    /// Whether `node` names a loop variable that holds a character of a `str`.
    pub(super) fn is_loop_character(&self, node: NodeId) -> bool {
        let Some(&Definition::Local(binding)) = self.lowerer.definition(node) else {
            return false;
        };
        self.loops
            .iter()
            .rev()
            .find(|found| found.elements.iter().any(|&(name, _)| name == binding))
            .is_some_and(|found| found.characters.contains(&binding))
    }
}
