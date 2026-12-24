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
        let list = Type::new(self.db, TypeKind::List(item));
        self.forget_capture(name);
        self.rest_copied(star, list);
        self.bind(name, list, None);
        self.stored_capture(name);
    }
}
