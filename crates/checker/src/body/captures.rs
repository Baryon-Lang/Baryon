//! Captures in a `match` that borrow part of their subject (decision 0032): a `Copy` part is
//! copied, and any other part is a read-only borrow. In `match self.mask: case m:`, `m` is the
//! array inside `self.mask`, not a copy of it, so it can be read in the case but not moved or
//! changed:
//!
//! ```text
//! error: `m` borrows part of `self.mask`, so it cannot be moved
//! ```
//!
//! The same holds when the function owns the subject: a local variable, or a value the subject
//! computes, which lives until the `match` ends (roadmap 1.7.63). Such a variable stays usable
//! after the `match`, as in Python, and cannot be changed or moved inside a case whose capture
//! borrows from it. The checker records each borrowing capture in the typed body and lowering
//! reads that record (roadmap 1.9.357).

use super::{Body, relations};
use database::Definition;
use diagnostics::Diagnostic;
use std::collections::BTreeMap;
use syntax::{NodeId, SyntaxKind};
use types::{Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// Records the capture `name`, of type `ty`, as a borrow of the `match` subject when `ty`
    /// is not a copy type, whoever owns the subject. The decision goes into the typed body, where
    /// lowering reads it to name the part in place, so the checker and lowering cannot disagree
    /// about which captures borrow (roadmap 1.9.357).
    pub(super) fn borrowing_capture(&mut self, name: NodeId, ty: Type<'db>) {
        let Some(subject) = self.subject else {
            return;
        };
        if !self.moves(ty) {
            // Stored, so its case reads the variable, wherever else the name borrows (roadmap
            // 1.9.388).
            self.stored_capture(name);
            return;
        }
        if let Some(&Definition::Local(binding)) = self.lowerer.definition(name) {
            self.typed.borrowing_captures.insert(Key(name));
            self.captures.insert(binding, subject);
            // The case is kept whatever the variable's type, so a read after the `match` of a
            // capture into a wider variable, `last: Cat | None`, is refused (roadmap 1.9.358).
            // A name that holds another type is an error already reported where it is bound,
            // so its uses are not reported again (1.9.354).
            if let Some(case) = self.case {
                self.capture_cases.push((binding, case));
            }
            if self
                .locals
                .get(&binding)
                .is_some_and(|&held| !relations::compatible(self.db, held, ty))
            {
                self.mistyped_captures.insert(binding);
            }
        }
    }

    /// Records that the case being checked stores the capture `name` in its variable, so that it
    /// borrows nothing: a copy type, or the new list of a `*rest`.
    pub(super) fn stored_capture(&mut self, name: NodeId) {
        if let (Some(&Definition::Local(binding)), Some(case)) =
            (self.lowerer.definition(name), self.case)
        {
            self.stored_capture_cases.push((binding, case));
        }
    }

    /// Reports each use of a borrowing capture's name outside the cases that bind it (roadmap
    /// 1.9.329). The capture names the subject's part in place for its case and is never
    /// stored in the variable, so a read after the `match` read a variable that was never
    /// assigned, and a value assigned before it was still there after, where Python's capture
    /// assigns the variable. Storing it as Python does is not built yet. Run once, after the
    /// body is checked.
    pub(super) fn captures_outside_cases(&mut self) {
        if self.capture_cases.is_empty() {
            return;
        }
        let inside = |tree: &syntax::SyntaxTree, node: NodeId, case: NodeId| {
            let (span, case) = (tree.span(node), tree.span(case));
            case.start() <= span.start() && span.end() <= case.end()
        };
        // The first use outside, by position, of each capture used outside its cases.
        let mut first: BTreeMap<NodeId, NodeId> = BTreeMap::new();
        let mut open = vec![self.function];
        while let Some(node) = open.pop() {
            open.extend(self.tree.children(node));
            if self.tree.kind(node) != SyntaxKind::Name {
                continue;
            }
            let Some(&Definition::Local(binding)) = self.lowerer.definition(node) else {
                continue;
            };
            if self.mistyped_captures.contains(&binding) {
                continue;
            }
            let mut cases = self
                .capture_cases
                .iter()
                .filter(|&&(captured, _)| captured == binding)
                .peekable();
            if cases.peek().is_none() || cases.any(|&(_, case)| inside(self.tree, node, case)) {
                continue;
            }
            let stored = self
                .stored_capture_cases
                .iter()
                .any(|&(captured, case)| captured == binding && inside(self.tree, node, case));
            if stored {
                continue;
            }
            let start = self.tree.span(node).start();
            first
                .entry(binding)
                .and_modify(|earliest| {
                    if start < self.tree.span(*earliest).start() {
                        *earliest = node;
                    }
                })
                .or_insert(node);
        }
        for (binding, node) in first {
            // A use already reported there, as read before it is assigned, needs no second
            // error.
            let span = self.tree.span(node);
            let reported = self.lowerer.diagnostics.iter().any(|diagnostic| {
                diagnostic
                    .primary()
                    .is_some_and(|label| label.span() == span)
            });
            if reported {
                continue;
            }
            let name = self.tree.text(node, self.text);
            let keep = self.keep_advice(
                binding,
                name,
                "keep a copy to use after the `match`: `kept = ",
            );
            let diagnostic = Diagnostic::error(format!(
                "`{name}` is a capture that borrows part of its `match` subject; using it \
                 outside its `case` is not built yet"
            ))
            .with_primary(span, "used outside the case")
            .with_note(format!(
                "a capture of a part that is not a copy type names that part in place for its \
                 case (decision 0032) and is not stored in the variable yet; give the capture a \
                 name of its own, and {keep}"
            ));
            self.lowerer.diagnostics.push(diagnostic);
        }
    }

    /// How to keep what the capture `binding`, written `name`, holds: `lead` and then the
    /// expression that copies it, closed with a backtick, `x.copy()`. Where no copy builds, as for
    /// a value that holds a file, the advice is to read the parts needed inside the case.
    fn keep_advice(&self, binding: NodeId, name: &str, lead: &str) -> String {
        let Some(&ty) = self.locals.get(&binding) else {
            return format!("{lead}{name}.copy()`");
        };
        match self.copy_expression(name, ty) {
            Some(copy) => format!("{lead}{copy}`"),
            None => format!(
                "read the parts you need inside the case, as `{name}.copy()` is not built for \
                 `{}`",
                self.show(ty)
            ),
        }
    }

    /// Ends the borrows of the captures bound in `cases` when their `match` ends. A use of
    /// such a name after the `match` is then reported once, by `captures_outside_cases`, as
    /// using a capture outside its `case`, which is what refuses it; before, a loop or an
    /// assignment there was refused as changing a borrow the `match` had already ended
    /// (roadmap 1.9.384).
    pub(super) fn end_captures(&mut self, cases: &[NodeId]) {
        for &(binding, case) in &self.capture_cases {
            if cases.contains(&case) {
                self.captures.remove(&binding);
            }
        }
    }

    /// Ends the borrow an earlier capture `name` held, before a capture binds the name again:
    /// a later `case` of the same `match` (roadmap 1.9.328), a later `match` or a nested one
    /// (1.9.338). The new capture borrows afresh and never writes through the old borrow, so
    /// binding it changes nothing the old borrow protects; a use of the name outside every case
    /// that captures it is refused on its own (1.9.329).
    pub(super) fn forget_capture(&mut self, name: NodeId) {
        let Some(&Definition::Local(binding)) = self.lowerer.definition(name) else {
            return;
        };
        if self.captures.remove(&binding).is_some() {
            self.nested_capture(name, binding);
        }
    }

    /// Reports a capture that binds again a name an enclosing `case` still holds as a borrowing
    /// capture, as an inner `match` in that case would. Each capture names its part only inside
    /// its own case, so after the inner `match` the outer case would read its own part, where
    /// Python reads the inner one; giving the name the inner value there is not built yet.
    fn nested_capture(&mut self, name: NodeId, binding: NodeId) {
        let span = self.tree.span(name);
        let enclosing = self.capture_cases.iter().any(|&(captured, case)| {
            let case = self.tree.span(case);
            captured == binding
                && Some(case) != self.case.map(|own| self.tree.span(own))
                && case.start() <= span.start()
                && span.end() <= case.end()
        });
        if !enclosing {
            return;
        }
        let text = self.tree.text(name, self.text);
        let diagnostic = Diagnostic::error(format!(
            "`{text}` is already a capture of the enclosing `case`; capturing it again in a \
             nested `match` is not built yet"
        ))
        .with_primary(span, "captured again here")
        .with_note("give the inner capture a name of its own");
        self.lowerer.diagnostics.push(diagnostic);
    }

    /// Reports the place `node` being changed or moved, as `verb` says, inside a `case` with a
    /// capture that borrows part of it, and returns whether it did: `line = ""` in the body of
    /// `case other:` would free the text `other` names (roadmap 1.7.63). A read-only subject has
    /// no such change, and a capture ends with its `case`.
    pub(super) fn lent_to_capture(&mut self, node: NodeId, verb: &str) -> bool {
        let span = self.tree.span(node);
        let found = self.capture_cases.iter().find_map(|&(binding, case)| {
            let subject = *self.captures.get(&binding)?;
            let case = self.tree.span(case);
            let inside = case.start() <= span.start() && span.end() <= case.end();
            let taken =
                self.overlaps(node, subject) || verb == "moved" && self.takes_whole(node, subject);
            (inside && taken).then_some((binding, subject))
        });
        let Some((binding, subject)) = found else {
            return false;
        };
        let name = self.tree.text(binding, self.text);
        let subject_name = self.tree.text(subject, self.text);
        let advice = self.keep_advice(binding, name, "keep a copy to use after it: `kept = ");
        let diagnostic = Diagnostic::error(format!(
            "`{}` cannot be {verb} while `{name}` borrows part of `{subject_name}`",
            self.tree.text(node, self.text)
        ))
        .with_primary(span, format!("{verb} here"))
        .with_secondary(
            self.tree.span(subject),
            format!("`{name}` borrows from this subject until its `case` ends"),
        )
        .with_note(format!("do this after the `match`; {advice}"));
        self.lowerer.diagnostics.push(diagnostic);
        true
    }

    /// Reports the place `node` being changed or moved, as `verb` says, when it is a capture
    /// that borrows part of its `match` subject, and returns whether it did.
    pub(super) fn borrowed_by_capture(&mut self, node: NodeId, verb: &str) -> bool {
        let Some(root) = self.place_root(node) else {
            return false;
        };
        let Some(&Definition::Local(binding)) = self.lowerer.definition(root) else {
            return false;
        };
        let Some(&subject) = self.captures.get(&binding) else {
            return false;
        };
        let name = self.tree.text(root, self.text);
        let in_place = self.changed_by_a_method(subject);
        let subject = self.tree.text(subject, self.text);
        let put_back = if verb == "changed" {
            format!(
                "; a change to the copy stays in `{subject}` only if it is put back there after \
                 the `match`{in_place}"
            )
        } else {
            String::new()
        };
        let diagnostic = Diagnostic::error(format!(
            "`{name}` borrows part of `{subject}`, so it cannot be {verb}"
        ))
        .with_primary(self.tree.span(node), format!("{verb} here"))
        .with_note(format!(
            "a capture borrows from its subject (decision 0032); {}{put_back}",
            self.keep_advice(binding, name, "work on a copy: `")
        ));
        self.lowerer.diagnostics.push(diagnostic);
        true
    }

    /// The way to change the `match` subject `subject` where it is, when it is a variable, a
    /// field or an element that holds one of several classes: a method every one of them has may
    /// take `self: InOut[Self]` (language reference, "Unions of structs"). Empty otherwise.
    fn changed_by_a_method(&self, subject: NodeId) -> String {
        let held = self.typed.expression(subject).map(|ty| ty.kind(self.db));
        let Some(TypeKind::Union(members)) = held else {
            return String::new();
        };
        let classes =
            (members.iter()).all(|member| matches!(member.kind(self.db), TypeKind::Struct(_)));
        if !classes || self.place(subject).is_none() {
            return String::new();
        }
        let subject = self.tree.text(subject, self.text);
        format!(
            "; or give every class of `{subject}` the same method with `self: InOut[Self]`, \
             `def grow(self: InOut[Self])`: `{subject}.grow()` changes it in place"
        )
    }
}
