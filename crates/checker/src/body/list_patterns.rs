//! Patterns on a list (language reference, "Syntax", "Patterns on lists"; roadmap 1.7.121.8):
//! `case []:`, `case [x, y]:` and `case ["go", *rest]:`. Without a `*rest` the pattern matches
//! lists of its own length, and with one every list that has room for the items around it.
//!
//! A capture of an item borrows it from the subject, as every capture does (the `captures`
//! module). `*rest` is a new list, as in Python, so its items are copied, and the rule of a list
//! slice holds: numbers, other copy types and texts are copied without being asked, and items
//! that own other memory are an error (roadmap 1.7.83).

use super::Body;
use super::exhaustive::Pattern;
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of the items when a subject of type `ty` is a list, or a `list[T] | None`.
    pub(super) fn listed_item(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            &TypeKind::List(item) => Some(item),
            TypeKind::Optional(held) => match held.kind(self.db) {
                &TypeKind::List(item) => Some(item),
                _ => None,
            },
            _ => None,
        }
    }

    /// `[a, b]` or `[a, *rest]` on a list of `item`s.
    pub(super) fn list_pattern(&mut self, node: NodeId, item: Type<'db>) -> Pattern {
        let written: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let mut front = Vec::new();
        let mut back = None;
        for part in written {
            if self.tree.kind(part) == SyntaxKind::PatternStar {
                self.rest_captured(part, item);
                back = Some(Vec::new());
                continue;
            }
            let pattern = self.pattern(part, item);
            back.as_mut().unwrap_or(&mut front).push(pattern);
        }
        Pattern::List { front, back }
    }

    /// Binds the name of `star`, `*rest`, to a new list of the `item`s it stands for. `*_` binds
    /// nothing.
    fn rest_captured(&mut self, star: NodeId, item: Type<'db>) {
        let Some(name) = self.tree.child(star, Role::Name) else {
            return;
        };
        if self.replaces_subject(name) {
            return;
        }
        let list = Type::new(self.db, TypeKind::List(item));
        self.forget_capture(name);
        self.rest_copied(star, list);
        self.bind(name, list, None);
        self.stored_capture(name);
    }
    /// Reports `name`, a `*rest`, when it is the variable that holds the list being matched, as
    /// in `match xs:` with `case [*xs, last]:`, and returns whether it did. The new list would
    /// free the old one while the pattern, or a later case after a guard, still reads it.
    /// A subject that is no place, such as `(xs, 1)` or `xs.copy()`, is a value of its own.
    fn replaces_subject(&mut self, name: NodeId) -> bool {
        let Some(subject) = self.subject else {
            return false;
        };
        let Some(&Definition::Local(binding)) = self.lowerer.definition(name) else {
            return false;
        };
        if !self.reads_in_place(subject, binding) {
            return false;
        }
        let text = self.tree.text(name, self.text);
        let diagnostic =
            Diagnostic::error(format!("`*{text}` would replace the list being matched"))
                .with_primary(self.tree.span(name), "the name of the matched variable")
                .with_secondary(self.tree.span(subject), "matched here")
                .with_note(format!(
                    "give it another name, such as `*rest`, or match a copy: `match {text}.copy():`"
                ));
        self.lowerer.diagnostics.push(diagnostic);
        true
    }

    /// Whether `subject`, matched where it is, is a place in the variable `binding`, or a
    /// conditional expression that may be: its chosen side is matched in place too.
    fn reads_in_place(&self, subject: NodeId, binding: NodeId) -> bool {
        if self.tree.kind(subject) == SyntaxKind::Conditional {
            return self
                .tree
                .children(subject)
                .any(|part| self.reads_in_place(part, binding));
        }
        let root = self.place_root(subject);
        let definition = root.and_then(|root| self.lowerer.definition(root));
        definition == Some(&Definition::Local(binding))
    }
}
