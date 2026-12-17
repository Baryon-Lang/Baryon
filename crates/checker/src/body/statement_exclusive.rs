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
    ///
    /// `held` are the places moved into a temporary a call only reads, a display passed
    /// read-only: they are no claim, but no change in the statement may touch them.
    pub(super) fn exclusive_statement(
        &mut self,
        statement: NodeId,
        claimed: &[(NodeId, bool)],
        (held, passed): (&[NodeId], &[NodeId]),
    ) {
        if claimed.is_empty() {
            return;
        }
        let mut calls = Vec::new();
        let mut uses = Vec::new();
        self.statement_parts(statement, true, &mut calls, &mut uses);
        if self.changed_while_held(statement, claimed, held, &calls) {
            return;
        }
        if self.changed_and_moved_unpassed(claimed, passed, &calls) {
            return;
        }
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
        if let Some((argument, call, target)) = self.store_after_whole_move(&claims, &targets) {
            self.whole_taken(argument, call, target);
            return;
        }
        if self.key_after_narrowed_move((statement, &calls), &claims, &targets, &uses) {
            return;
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
                // A narrowed field moved takes all its variable (roadmap 1.9.1096, 1.9.1100).
                let overlap =
                    self.overlaps(argument, used) || !changed && self.takes_whole(argument, used);
                !inside && !side_by_side && overlap
            });
            if let Some(&(argument, call, changed)) = claim {
                let root = self.place(argument).map(|(root, _)| root);
                if reported.contains(&root) {
                    continue;
                }
                reported.push(root);
                if call == statement {
                    self.stored_into_itself(argument, used);
                } else if self.overlaps(argument, used) {
                    self.shared_in_statement(argument, call, changed, used);
                } else {
                    self.whole_taken(argument, call, used);
                }
            }
        }
    }

    /// Reports a place in `claimed` as changed, by a call's `InOut` argument or receiver or
    /// by an assignment, that overlaps one of `held`, moved into a temporary that a call reads
    /// and that holds the value to the end of the statement, and returns whether it did.
    /// `xs.append(len_of([xs]))` would grow the list the display still holds, which then frees
    /// it again (roadmap 1.9.417). The change may be the call around the temporary: unlike a
    /// use, it is not the call's own business.
    fn changed_while_held(
        &mut self,
        statement: NodeId,
        claimed: &[(NodeId, bool)],
        held: &[NodeId],
        calls: &[NodeId],
    ) -> bool {
        for &kept in held {
            for &(node, changed) in claimed {
                let overlap = changed
                    && !self.copy_element_store(statement, node)
                    && !self.rebound_name(statement, node)
                    // A narrowed field held takes all its variable (roadmap 1.9.1095).
                    && self.branches(node).into_iter().any(|branch| self.reaches(kept, branch));
                if !overlap {
                    continue;
                }
                let name = self.tree.text(node, self.text);
                let kept_name = self.tree.text(kept, self.text);
                let reader = self.innermost_call(kept, calls).map_or_else(
                    || kept_name.to_owned(),
                    |call| self.tree.text(call, self.text).to_owned(),
                );
                let diagnostic = Diagnostic::error(format!(
                    "`{name}` is changed in this statement while a value made from it is held"
                ))
                .with_primary(self.tree.span(node), format!("`{name}` is changed here"))
                .with_secondary(
                    self.tree.span(kept),
                    format!("`{kept_name}` is moved into a value held to the end of the statement"),
                )
                .with_note(format!(
                    "the change would replace what that value still holds; compute it in a \
                     statement of its own: `value = {reader}`"
                ));
                self.lowerer.diagnostics.push(diagnostic);
                return true;
            }
        }
        false
    }

    /// Whether `node` is an element that `statement` stores a copy value into, `xs[0] = n` or
    /// `cat.lives[0] += n`: the store writes inside the buffer the held display shares, frees
    /// nothing and moves no buffer, so the display still holds what it held (roadmap 1.9.417).
    fn copy_element_store(&self, statement: NodeId, node: NodeId) -> bool {
        if self.tree.kind(node) != SyntaxKind::Subscript
            || !self
                .tree
                .children_with(statement, Role::Target)
                .any(|target| target == node)
        {
            return false;
        }
        let ty = (self.typed.expressions.get(&types::Key(node)).copied()).or_else(|| {
            let value = self.tree.child(statement, Role::Value)?;
            self.typed.expressions.get(&types::Key(value)).copied()
        });
        ty.is_some_and(|ty| !self.moves(ty))
    }

    /// Whether `node` is a plain variable that `statement` binds to its value, alone or in a
    /// tuple of targets, `best = longest([best, name])` or `for x in look([x]):`: the variable
    /// is bound after the value is made and changes nothing the display holds, which owns the
    /// old value (roadmap 1.9.422). An augmented assignment, `s += ...`, changes the value in
    /// place and is not a binding. A `with` item's `as` name is bound the same way, `with
    /// gate([name, g.label]) as g:` (roadmap 1.9.433).
    fn rebound_name(&self, statement: NodeId, node: NodeId) -> bool {
        if self.tree.kind(node) != SyntaxKind::Name {
            return false;
        }
        let holders: Vec<NodeId> = match self.tree.kind(statement) {
            SyntaxKind::Assign | SyntaxKind::AnnotatedAssign | SyntaxKind::For => vec![statement],
            SyntaxKind::With => self.tree.children_with(statement, Role::Item).collect(),
            _ => return false,
        };
        let mut targets = Vec::new();
        for target in holders
            .into_iter()
            .flat_map(|holder| self.tree.children_with(holder, Role::Target))
        {
            self.target_places(target, &mut targets);
        }
        targets.contains(&node)
    }

    /// Reports a place in `claimed` as changed by a call that skipped the one-call check, a
    /// built-in method such as `append` (its receiver is not in `passed`), when the same call
    /// also moves an overlapping place, as its argument or into a display inside it, and
    /// returns whether it did: `xs.append([xs][0][1])` grew the list it moved, and
    /// `n.kids.append(n)` stored `n` inside itself (roadmap 1.9.418). A user call's own
    /// arguments are `pass`'s; every call that skips it is checked here, so no built-in needs
    /// a rule of its own. Only the receiver counts as the changed place: a comprehension's
    /// loop variable, `[c for c in text]`, is bound afresh on each pass, not changed.
    fn changed_and_moved_unpassed(
        &mut self,
        claimed: &[(NodeId, bool)],
        passed: &[NodeId],
        calls: &[NodeId],
    ) -> bool {
        for &(changed_node, changed) in claimed {
            if !changed || passed.contains(&changed_node) {
                continue;
            }
            let Some(call) = self.innermost_call(changed_node, calls) else {
                continue;
            };
            let receiver = self
                .tree
                .child(call, Role::Function)
                .filter(|&function| self.tree.kind(function) == SyntaxKind::Attribute)
                .and_then(|function| self.tree.child(function, Role::Value));
            if receiver != Some(changed_node) {
                continue;
            }
            for &(moved, is_change) in claimed {
                // A narrowed field moved takes the receiver too (roadmap 1.9.1098).
                let same_call = !is_change
                    && moved != changed_node
                    && self.innermost_call(moved, calls) == Some(call);
                let overlap = same_call
                    && self
                        .branches(moved)
                        .into_iter()
                        .any(|branch| self.reaches(branch, changed_node));
                if !overlap {
                    continue;
                }
                let name = self.tree.text(changed_node, self.text);
                let moved_name = self.tree.text(moved, self.text);
                let diagnostic = Diagnostic::error(format!(
                    "`{name}` is changed by this call and also passed to it"
                ))
                .with_primary(
                    self.tree.span(moved),
                    format!("`{moved_name}` is moved here"),
                )
                .with_secondary(
                    self.tree.span(changed_node),
                    format!("`{name}` is changed here"),
                )
                .with_note(format!(
                    "the call would change a value it also takes; pass a copy: \
                             `{moved_name}.copy()`"
                ));
                self.lowerer.diagnostics.push(diagnostic);
                return true;
            }
        }
        false
    }

    /// Collects the calls and the places used in `node`, part of one statement: `top` is the
    /// statement itself. Nested statements, the bodies of `if`, `for` and the rest, are
    /// statements of their own, and a plain variable assigned to is bound, not used. A place
    /// collects whole, with the places inside its indices; the receiver of a method call is
    /// the place it uses.
    pub(super) fn statement_parts(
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

    /// Collects the parts of every link in the place `node`'s chain of fields, indices and
    /// array views but the link it is taken of: each index, `hs[rename(cat)].count` (roadmap
    /// 1.9.404), and each argument of a view, `m.reshape(rename(cat), 2)[0, 0]` (roadmap
    /// 1.9.419). A call there runs in the statement as any other does.
    fn index_parts(&self, node: NodeId, calls: &mut Vec<NodeId>, uses: &mut Vec<NodeId>) {
        let mut step = node;
        loop {
            // The next link of the chain: what a field or an index is taken of, or the array a
            // view, `m.reshape(n, 2)` or `m.T`, is made from (roadmap 1.9.419).
            let (next, skip) = match self.tree.kind(step) {
                SyntaxKind::Subscript | SyntaxKind::Attribute => {
                    (self.tree.child(step, Role::Value), None)
                }
                SyntaxKind::Call if self.is_array_view(step) => {
                    let function = self.tree.child(step, Role::Function);
                    (
                        function.and_then(|f| self.tree.child(f, Role::Value)),
                        function,
                    )
                }
                _ => (None, None),
            };
            let Some(next) = next else {
                return;
            };
            // Every other part of the link, an index or a view's argument, runs in the
            // statement as any other part does; a field's name is no part.
            if self.tree.kind(step) != SyntaxKind::Attribute {
                for child in self.tree.children(step) {
                    if child != next && Some(child) != skip {
                        self.statement_parts(child, false, calls, uses);
                    }
                }
            }
            step = next;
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
    pub(super) fn innermost_call(&self, node: NodeId, calls: &[NodeId]) -> Option<NodeId> {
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
