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
//!
//! A loop's `else` runs when the loop ends without a `break`, so after `for` or `while` with an
//! `else`, a variable is assigned when the `else` and every `break` assign it (roadmap 1.7.64).

use super::Body;
use super::flow::{End, Skip, State};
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

    /// Continues after the loop `statement`, from the state in which it runs out: through its
    /// `else`, if it has one, and from each `break`, which `jumps` recorded. `entry` is what was
    /// known before the loop, and `inside` what is known at the end of its body.
    ///
    /// A variable the loop assigns on some paths only is skipped by a path the error can point
    /// at: from `header`, when the body may run zero times, or from the first `break` that
    /// leaves without it. Returns whether any path gets past the loop.
    pub(super) fn after_loop(
        &mut self,
        (statement, header): (NodeId, NodeId),
        entry: State<'db>,
        inside: &State<'db>,
        jumps: Jumps<'db>,
    ) -> bool {
        let forever = self.runs_forever(statement);
        let ran_none = Skip {
            node: header,
            label: "not assigned if the loop runs zero times",
        };
        if !forever {
            for &binding in inside.assigned.difference(&self.state.assigned) {
                self.state.skipped.entry(binding).or_insert(ran_none);
            }
        }
        let mut ends = Vec::new();
        for (node, exit) in jumps.exits {
            let skip = Skip {
                node,
                label: "not assigned when this `break` ends the loop",
            };
            let mut state = self.state.clone();
            state.assigned.extend(exit.assigned);
            state.narrowed.extend(exit.narrowed);
            for &binding in &jumps.assigned {
                state.skipped.entry(binding).or_insert(skip);
            }
            let State {
                assigned, skipped, ..
            } = &mut state;
            skipped.retain(|binding, _| !assigned.contains(binding));
            for (&binding, &site) in &jumps.breaks {
                state.moved.entry(binding).or_insert(site);
            }
            ends.push(End { state, skip });
        }
        let otherwise = self.tree.child(statement, Role::Else);
        let falls = self.block(statement, Role::Else);
        if falls && !forever {
            let skip = otherwise.map_or(ran_none, |node| Skip {
                node,
                label: "not assigned in this `else`",
            });
            ends.push(End {
                state: self.state.clone(),
                skip,
            });
        }
        self.merge(entry, &ends)
    }
}
