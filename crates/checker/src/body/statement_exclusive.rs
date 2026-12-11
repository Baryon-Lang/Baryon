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
        // Every place the statement's calls changed or moved claims, whatever syntax put it in
        // `claimed`: a call's argument or receiver, a struct called through `__call__`,
        // `acc(7)` or `h.acc(7)` (roadmap 1.9.415), or a variable moved into a list, tuple or
        // dict display an argument carries, `eat([xs])` (roadmap 1.9.413). Each belongs to the
        // innermost call around it. A place outside every call, an assignment's target, is
        // bound after the calls run and claims nothing here.
        let mut claims = Vec::new();
        for &(node, changed) in claimed {
            // A value moved outside every call, `n.kids = [n]`, is moved by the statement
            // itself, before its target is reached (roadmap 1.9.413).
            let Some(call) = self
                .innermost_call(node, &calls)
                .or((!changed).then_some(statement))
            else {
                continue;
            };
            for branch in self.branches(node) {
                if self.place(branch).is_some() {
                    claims.push((branch, call, changed));
                }
            }
        }
        let mut targets = Vec::new();
        for target in self.tree.children_with(statement, Role::Target) {
            self.target_places(target, &mut targets);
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
            // A part moved by one call, `take_text(cat.name, rename(cat))`, is not shared with
            // a call that changes the whole: Python passes the part as it was before the change
            // replaced it, and here the move happens when the call starts, after the change
            // (roadmap 1.9.414). The whole, `take(cat, rename(cat))`, is the same value in both.
            let moved_part = |argument: NodeId| {
                let length = |node| self.place(node).map_or(0, |(_, steps)| steps.len());
                claims
                    .iter()
                    .any(|&(other, _, changed)| other == used && !changed)
                    && length(used) > length(argument)
            };
            // The statement's own move of its value is no call, so it shares nothing:
            // `cats[rename(cat)] = cat` stores a `cat` the index changed.
            let shared = whole
                && claims
                    .iter()
                    .any(|&(argument, call, _)| argument == used && call != statement);
            let used_span = self.tree.span(used);
            let claim = claims.iter().find(|&&(argument, call, changed)| {
                let span = self.tree.span(call);
                // A move by the statement itself matters only to the place its target stores
                // into, `n.kids = [n]`, which would hold the value it is part of; a key or index
                // of the target, `d[cat.name] = cat`, is read before the value is stored.
                let inside = if call == statement {
                    !targets.contains(&used)
                } else {
                    span.start() <= used_span.start() && used_span.end() <= span.end()
                };
                let side_by_side = shared && changed && !moved_part(argument);
                !inside && !side_by_side && self.overlaps(argument, used)
            });
            if let Some(&(argument, call, changed)) = claim {
                let root = self.place(argument).map(|(root, _)| root);
                if reported.contains(&root) {
                    continue;
                }
                reported.push(root);
                if call == statement {
                    self.stored_into_itself(argument, used);
                } else {
                    self.shared_in_statement(argument, call, changed, used);
                }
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

    /// Collects the places the assignment target `node` stores into, through tuples and lists
    /// of targets.
    fn target_places(&self, node: NodeId, places: &mut Vec<NodeId>) {
        match self.tree.kind(node) {
            SyntaxKind::Tuple | SyntaxKind::List => {
                for item in self.tree.children(node) {
                    self.target_places(item, places);
                }
            }
            SyntaxKind::Starred => {
                if let Some(value) = self.tree.child(node, Role::Value) {
                    self.target_places(value, places);
                }
            }
            _ => places.push(node),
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

    /// The innermost of `calls` that holds `node`, a place one of them changed or moved: as
    /// an argument, as the receiver or callee, or inside an argument, such as an item of a
    /// display.
    fn innermost_call(&self, node: NodeId, calls: &[NodeId]) -> Option<NodeId> {
        let span = self.tree.span(node);
        calls
            .iter()
            .copied()
            .filter(|&call| {
                // A view, `m.reshape(2, 2)`, is a call and the place itself, not a call around it.
                let outer = self.tree.span(call);
                call != node && outer.start() <= span.start() && span.end() <= outer.end()
            })
            .min_by_key(|&call| {
                let span = self.tree.span(call);
                span.end() - span.start()
            })
    }

    /// Reports `target`, the place an assignment stores into, when it is part of `moved`, a
    /// variable the assigned value moved: `n.kids = [n]` would store `n` inside itself.
    fn stored_into_itself(&mut self, moved: NodeId, target: NodeId) {
        let name = self.tree.text(moved, self.text);
        let target_name = self.tree.text(target, self.text);
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is moved into the value and is also where it is stored"
        ))
        .with_primary(
            self.tree.span(target),
            format!("`{target_name}` is stored into here"),
        )
        .with_secondary(self.tree.span(moved), format!("`{name}` is moved here"))
        .with_note(format!(
            "a value cannot hold itself; store a copy: `{name}.copy()`"
        ));
        self.lowerer.diagnostics.push(diagnostic);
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
