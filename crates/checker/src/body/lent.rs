//! Displays lent to a call that only reads them (roadmap 1.9.413, 1.9.417 and 1.9.420).
//!
//! A variable moved into a list, tuple or dict display that a read-only parameter takes stays
//! alive in the display until the statement ends, so a read of it beside the call is sound and
//! claims nothing. A change of it in the same statement is not: it would replace a value the
//! display still holds, and the display would free it again. A built-in that only reads its
//! arguments, such as `len` or `sorted`, lends them the same way, so `print(len(xs),
//! len([xs, ys]))` is checked exactly as `print(len(xs), look([xs, ys]))` is.
//!
//! A `match` guard is the exception: its display is dropped when the guard ends, before the
//! next case reads the subject, so a guard may not lend the subject (roadmap 1.9.1158).

use super::Body;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};

impl Body<'_> {
    /// Lends the displays inside the argument `node` to a call that only reads it: takes the
    /// places moved into them off `claimed`, since they outlive every read in the statement,
    /// records them in `read_held`, since nothing in the statement may change them, and returns
    /// them. A conditional item's branches are recorded as moved with it.
    pub(super) fn lend(&mut self, node: NodeId) -> Vec<NodeId> {
        let moved = self.inner_moves(node);
        let read: Vec<NodeId> = moved.iter().flat_map(|&node| self.branches(node)).collect();
        self.claimed
            .retain(|&(node, changed)| changed || !(moved.contains(&node) || read.contains(&node)));
        let built = self.built_per_pass(node);
        self.read_held
            .extend(read.iter().copied().filter(|place| !built.contains(place)));
        read
    }

    /// Lends the displays in `arguments` when the built-in `name` only reads them, `len`, `list`,
    /// `sorted`, `sum`, `any`, `all`, `min`, `max`, `str` or `print`, as a read-only parameter of a
    /// user function lends them, so the two follow one rule (roadmap 1.9.420).
    pub(super) fn lend_to_builtin(&mut self, name: &str, arguments: &[NodeId]) {
        if matches!(
            name,
            "len"
                | "list"
                | "sorted"
                | "sum"
                | "any"
                | "all"
                | "min"
                | "max"
                | "str"
                | "repr"
                | "print"
        ) {
            for &argument in arguments {
                self.lend(argument);
            }
        }
    }

    /// The nodes inside the value of each comprehension in `node`, `c` in `[c for c in text]`:
    /// a place moved there is moved afresh on each pass of the comprehension's loop, by a
    /// variable that loop binds, so it is not held by the display; the loop's binding of the
    /// variable is no change of it.
    fn built_per_pass(&self, node: NodeId) -> Vec<NodeId> {
        let mut built = Vec::new();
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            let comprehension = matches!(
                self.tree.kind(node),
                SyntaxKind::ListComprehension
                    | SyntaxKind::SetComprehension
                    | SyntaxKind::DictionaryComprehension
                    | SyntaxKind::Generator
            );
            if comprehension {
                let mut values: Vec<NodeId> = (self.tree.children_with(node, Role::Value))
                    .chain(self.tree.children_with(node, Role::Key))
                    .collect();
                while let Some(value) = values.pop() {
                    built.push(value);
                    values.extend(self.tree.children(value));
                }
            }
            stack.extend(self.tree.children(node));
        }
        built
    }

    /// The places moved inside the argument `node` while it was checked, an item of a display
    /// nested at any depth or a conditional whose branches are places, not counting `node`
    /// itself or what a call inside it receives, which that call's own check covers.
    pub(super) fn inner_moves(&self, node: NodeId) -> Vec<NodeId> {
        let mut moved = Vec::new();
        if self.tree.kind(node) == SyntaxKind::Call {
            return moved;
        }
        let mut stack: Vec<NodeId> = self.tree.children(node).collect();
        while let Some(node) = stack.pop() {
            if self.tree.kind(node) == SyntaxKind::Call {
                continue;
            }
            let place = self
                .branches(node)
                .into_iter()
                .any(|branch| self.place(branch).is_some());
            if place && self.claimed.contains(&(node, false)) {
                moved.push(node);
                continue;
            }
            stack.extend(self.tree.children(node));
        }
        moved
    }

    /// Reports a place a `case` guard of the `match` statement moves into a value the guard
    /// holds and that reaches the statement's subject, and returns whether it did: a place in
    /// `held`, moved into a display the guard lends to a call, `if len([u]) == 0:` in
    /// `match u:`, or a place in `claimed` the guard moves outside every call,
    /// `if (u, 1)[1] == 0:`. The value is dropped when the guard ends, so a false guard leaves
    /// the later cases reading a subject that was freed (roadmap 1.9.1158, 1.9.1164, Neon's
    /// issues #1583 and #1592). A narrowed field moved takes its whole variable, so it reaches
    /// every other field of it (`reaches`, roadmap 1.9.1163, issue #1591). A guard that moves
    /// the subject into a call is refused as a use beside a move already.
    pub(super) fn guard_lends_subject(
        &mut self,
        statement: NodeId,
        claimed: &[(NodeId, bool)],
        held: &[NodeId],
    ) -> bool {
        if self.tree.kind(statement) != SyntaxKind::Match {
            return false;
        }
        let Some(subject) = self.tree.child(statement, Role::Value) else {
            return false;
        };
        let guards: Vec<_> = self
            .tree
            .children_with(statement, Role::Case)
            .filter_map(|case| self.tree.child(case, Role::Condition))
            .map(|guard| self.tree.span(guard))
            .collect();
        let mut calls = Vec::new();
        let mut uses = Vec::new();
        self.statement_parts(statement, true, &mut calls, &mut uses);
        let moved = claimed
            .iter()
            .filter(|&&(node, changed)| !changed && self.innermost_call(node, &calls).is_none())
            .flat_map(|&(node, _)| self.branches(node))
            .filter(|&branch| self.place(branch).is_some());
        let lent = held.iter().copied().chain(moved).find(|&kept| {
            let span = self.tree.span(kept);
            guards
                .iter()
                .any(|guard| guard.start() <= span.start() && span.end() <= guard.end())
                && self.reaches(kept, subject)
        });
        let Some(kept) = lent else {
            return false;
        };
        let name = self.tree.text(kept, self.text);
        let subject_name = self.tree.text(subject, self.text);
        // A narrowed field moved takes its whole variable, and the guard drops all of it.
        let dropped = if self.overlaps(kept, subject) {
            format!("`{name}`")
        } else {
            format!("all of `{}`", name.split('.').next().unwrap_or(name))
        };
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is moved into a value a `case` guard holds, and the `match` reads it again"
        ))
        .with_primary(self.tree.span(kept), format!("`{name}` is moved here"))
        .with_secondary(
            self.tree.span(subject),
            format!("`{subject_name}` is read by every later case"),
        )
        .with_note(format!(
            "the guard's value is dropped when the guard ends, and {dropped} with it, before \
             the next case reads `{subject_name}`; give the guard a copy made before the `match`"
        ));
        self.lowerer.diagnostics.push(diagnostic);
        true
    }
}
