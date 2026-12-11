//! The statement-level exclusivity rule (decision 0075; language reference, "Values and
//! references", "One statement, one change").
//!
//! The one-call check (the `exclusive` module) keeps a call's arguments apart. This rule keeps a
//! call apart from the rest of its statement: when a call changes or moves a place, no other part
//! of the statement may use an overlapping place, since the use could see the value before the
//! call replaced it or after, read past the end of an array the call shortened, or store through
//! an address worked out before the call ran:
//!
//! ```text
//! error: `a` is changed by a call in this statement and is also used in it
//!   --> main.byn:3:11
//!    |
//!  3 |     print(a[5] + f64(shrink(a)))
//!    |           ^^^^ `a[5]` is used here
//! ```

use super::Body;
use super::exclusive::Step;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};

impl Body<'_> {
    /// Applies the statement-level rule of decision 0075 once `statement` is checked, given
    /// `claimed`, the places changed or moved while it was checked: when a call in the
    /// statement changes or moves a place passed to it, as an argument or as the receiver of
    /// a method, no other part of the statement outside that call may use an overlapping
    /// place. The call may run before or after that use, and either way the use would see a
    /// value the call has replaced, read past a shortened array, or write through a stale
    /// address. The places the call's own arguments name are the one-call rule's (`pass`).
    /// Another call that changes or moves the variable or field is not a use: the calls run
    /// left to right, each on the whole of it. A plain variable assigned the statement's value is
    /// bound after every call has run, so it is not a use either.
    pub(super) fn exclusive_statement(&mut self, statement: NodeId, claimed: &[(NodeId, bool)]) {
        if claimed.is_empty() {
            return;
        }
        let mut calls = Vec::new();
        let mut uses = Vec::new();
        self.statement_parts(statement, true, &mut calls, &mut uses);
        let mut claims = Vec::new();
        for call in calls {
            for argument in self.own_arguments(call) {
                let changed = claimed.iter().find(|&&(node, _)| node == argument);
                if let Some(&(_, changed)) = changed {
                    for branch in self.branches(argument) {
                        if self.place(branch).is_some() {
                            claims.push((branch, call, changed));
                        }
                    }
                }
            }
        }
        // One report for each variable is enough to point at the statement to split.
        let mut reported = Vec::new();
        for used in uses {
            // Two calls that each change the same variable, or the same field, run one
            // after the other, left to right, so each sees it whole (decision 0075,
            // point 4). An element is worked out before the calls run, so it stays a use.
            // A call that moves the value leaves nothing for the other call, so a move is
            // never shared (roadmap 1.9.121): `two(s, eats(s))` would free `s` twice.
            let whole = self
                .place(used)
                .is_some_and(|(_, steps)| !steps.contains(&Step::Index));
            let shared = whole && claims.iter().any(|&(argument, _, _)| argument == used);
            let used_span = self.tree.span(used);
            let claim = claims.iter().find(|&&(argument, call, changed)| {
                let span = self.tree.span(call);
                let inside = span.start() <= used_span.start() && used_span.end() <= span.end();
                let side_by_side = shared && changed;
                !inside && !side_by_side && self.overlaps(argument, used)
            });
            if let Some(&(argument, call, changed)) = claim {
                let root = self.place(argument).map(|(root, _)| root);
                if reported.contains(&root) {
                    continue;
                }
                reported.push(root);
                self.shared_in_statement(argument, call, changed, used);
            }
        }
    }

    /// Collects the calls and the places used in `node`, part of one statement: `top` is the
    /// statement itself. Nested statements, the bodies of `if`, `for` and the rest, are
    /// statements of their own, and a plain variable assigned to is bound, not used. A place
    /// collects whole, with the places inside its indices; the receiver of a method call is
    /// the place it uses.
    fn statement_parts(
        &self,
        node: NodeId,
        top: bool,
        calls: &mut Vec<NodeId>,
        uses: &mut Vec<NodeId>,
    ) {
        let kind = self.tree.kind(node);
        if (!top && kind.is_statement()) || kind == SyntaxKind::FunctionDefinition {
            return;
        }
        if top && matches!(kind, SyntaxKind::Assign | SyntaxKind::AnnotatedAssign) {
            let targets: Vec<NodeId> = self.tree.children_with(node, Role::Target).collect();
            for child in self.tree.children(node) {
                if targets.contains(&child) {
                    self.target_parts(child, calls, uses);
                } else {
                    self.statement_parts(child, false, calls, uses);
                }
            }
            return;
        }
        match kind {
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript
                if self.place(node).is_some() =>
            {
                uses.push(node);
                self.index_parts(node, calls, uses);
                return;
            }
            SyntaxKind::Call => {
                calls.push(node);
                if let Some(function) = self.tree.child(node, Role::Function)
                    && self.tree.kind(function) == SyntaxKind::Attribute
                {
                    if let Some(receiver) = self.tree.child(function, Role::Value) {
                        self.statement_parts(receiver, false, calls, uses);
                    }
                    if let Some(arguments) = self.tree.child(node, Role::Arguments) {
                        self.statement_parts(arguments, false, calls, uses);
                    }
                    return;
                }
            }
            _ => {}
        }
        for child in self.tree.children(node) {
            self.statement_parts(child, false, calls, uses);
        }
    }

    /// Collects the parts of each index in the place `node`'s chain of fields and indices,
    /// `hs[rename(cat)].count`: the call in the index runs in the statement as any other does
    /// (roadmap 1.9.404). Before, only a place that ended in an index had its indices walked,
    /// so a call under a field access could change a value the statement also reads.
    fn index_parts(&self, node: NodeId, calls: &mut Vec<NodeId>, uses: &mut Vec<NodeId>) {
        let mut step = node;
        loop {
            let Some(value) = self.tree.child(step, Role::Value) else {
                return;
            };
            if self.tree.kind(step) == SyntaxKind::Subscript {
                for child in self.tree.children(step) {
                    if child != value {
                        self.statement_parts(child, false, calls, uses);
                    }
                }
            }
            if !matches!(
                self.tree.kind(value),
                SyntaxKind::Attribute | SyntaxKind::Subscript
            ) {
                return;
            }
            step = value;
        }
    }

    /// Collects the parts of an assignment target `node`: a plain variable, alone or in a
    /// tuple or list of targets, is bound after the value is computed, so it is not a use.
    fn target_parts(&self, node: NodeId, calls: &mut Vec<NodeId>, uses: &mut Vec<NodeId>) {
        match self.tree.kind(node) {
            SyntaxKind::Name => {}
            SyntaxKind::Tuple | SyntaxKind::List => {
                for item in self.tree.children(node) {
                    self.target_parts(item, calls, uses);
                }
            }
            SyntaxKind::Starred => {
                if let Some(value) = self.tree.child(node, Role::Value) {
                    self.target_parts(value, calls, uses);
                }
            }
            _ => self.statement_parts(node, false, calls, uses),
        }
    }

    /// The expressions a call passes: its receiver, when it calls a method, and each
    /// argument, a keyword argument's value included.
    fn own_arguments(&self, call: NodeId) -> Vec<NodeId> {
        let receiver = self
            .tree
            .child(call, Role::Function)
            .filter(|&function| self.tree.kind(function) == SyntaxKind::Attribute)
            .and_then(|function| self.tree.child(function, Role::Value));
        let arguments = self
            .tree
            .child(call, Role::Arguments)
            .into_iter()
            .flat_map(|arguments| self.tree.children(arguments))
            .filter_map(|argument| match self.tree.kind(argument) {
                SyntaxKind::Keyword => self.tree.child(argument, Role::Value),
                _ => Some(argument),
            });
        receiver.into_iter().chain(arguments).collect()
    }

    /// Reports `used`, a place outside `call` that overlaps `argument`, which the call
    /// changes, when `changed`, or moves.
    fn shared_in_statement(&mut self, argument: NodeId, call: NodeId, changed: bool, used: NodeId) {
        let name = self.tree.text(argument, self.text);
        let used_name = self.tree.text(used, self.text);
        let call_text = self.tree.text(call, self.text);
        let (past, verb) = if changed {
            ("changed", "changes")
        } else {
            ("moved", "moves")
        };
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is {past} by a call in this statement and is also used in it"
        ))
        .with_primary(self.tree.span(used), format!("`{used_name}` is used here"))
        .with_secondary(self.tree.span(call), format!("this call {verb} `{name}`"))
        .with_note(format!(
            "the rest of the statement may see `{name}` before or after the call; compute \
             one of them in a statement of its own: `value = {call_text}`"
        ));
        self.lowerer.diagnostics.push(diagnostic);
    }
}
