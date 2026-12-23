//! Which variables are assigned after a loop (language reference, "Types", "Scope and definite
//! assignment").
//!
//! The body of most loops may run zero times, so what it assigns first is not assigned after
//! it. `while True:` is different: it ends only through a `break`, so after it a variable is
//! assigned when every `break` is reached with it assigned (roadmap 1.7.81). This is the usual
//! way to ask until the answer is good:
//!
//! ```python
//! while True:
//!     answer = input("How many? ")
//!     if answer.isdigit():
//!         break
//! print(answer)
//! ```

use super::Body;
use super::flow::{Skip, State};
use super::loop_moves::Jumps;
use syntax::{NodeId, Role, SyntaxKind};

impl<'db> Body<'db> {
    /// Whether the loop `statement` is a `while True:`, which only a `break` ends.
    pub(super) fn runs_forever(&self, statement: NodeId) -> bool {
        self.tree.kind(statement) == SyntaxKind::While
            && self
                .tree
                .child(statement, Role::Condition)
                .is_some_and(|condition| self.tree.kind(condition) == SyntaxKind::True)
    }

    /// Whether a `break` inside `node` ends the loop `node`, not a loop nested in it.
    pub(super) fn breaks(&self, node: NodeId) -> bool {
        self.tree
            .children(node)
            .any(|child| match self.tree.kind(child) {
                SyntaxKind::Break => true,
                SyntaxKind::For | SyntaxKind::While => false,
                kind if kind.is_expression() => false,
                _ => self.breaks(child),
            })
    }

    /// Updates which variables are assigned after the loop `statement`, given what was known
    /// at the end of its body, `inside`, and at its `break`s. A variable the loop assigns on
    /// some paths only is skipped by a path the error can point at: from `header`, when the
    /// body may run zero times, or from the first `break` that leaves without it.
    pub(super) fn assigned_after_loop(
        &mut self,
        statement: NodeId,
        header: NodeId,
        inside: &State<'db>,
        jumps: &Jumps<'db>,
    ) {
        if !self.runs_forever(statement) {
            for binding in inside.assigned.difference(&self.state.assigned) {
                self.state.skipped.entry(*binding).or_insert(Skip {
                    node: header,
                    label: "not assigned if the loop runs zero times",
                });
            }
            return;
        }
        let at_breaks = jumps.exits.iter().flat_map(|(_, assigned)| assigned);
        for &binding in at_breaks.chain(&jumps.assigned) {
            let without = jumps
                .exits
                .iter()
                .find(|(_, assigned)| !assigned.contains(&binding));
            if let Some(&(node, _)) = without {
                self.state.skipped.entry(binding).or_insert(Skip {
                    node,
                    label: "not assigned when this `break` ends the loop",
                });
            } else if !jumps.exits.is_empty() {
                self.state.assigned.insert(binding);
            }
        }
    }
}
