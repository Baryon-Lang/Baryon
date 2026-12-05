//! `Array.concatenate([a, b, …])` and `Array.stack([a, b, …])` (roadmap 1.14.9): `NumPy`'s
//! `concatenate` and `stack` of rank-1 arrays, called through `Array` as every `NumPy`
//! function that makes an array is (decision 0043).
//!
//! The arrays are written out in a list, as the frames of `concat` are, and only read: the
//! list is never built, so no array moves into it and each can be used afterwards. They have
//! one element type, a number type or `bool`, since Baryon mixes no element types on its own;
//! `astype` converts one first. `concatenate` gives an array of the same type, and `stack` a
//! matrix with one row for each array.

use crate::body::calls::Arguments;
use crate::body::{Body, relations};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The call `node` of `Array.concatenate` or `Array.stack`, the function `name`: the type
    /// of the first array of its list, or a matrix of its elements, after checking that every
    /// item is a rank-1 array of numbers or `bool`s of that same type.
    pub(super) fn array_joined(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let list = match (arguments.positional.as_slice(), arguments.keywords.len()) {
            (&[list], 0) if self.tree.kind(list) == SyntaxKind::List => list,
            _ => {
                // The arrays of a list are read here too, so that none is reported as moved.
                let given = arguments.positional.iter().copied();
                let given = given.chain(arguments.keywords.iter().map(|&(_, value)| value));
                for argument in given.collect::<Vec<_>>() {
                    if self.tree.kind(argument) == SyntaxKind::List {
                        let items: Vec<NodeId> =
                            self.tree.children_with(argument, Role::Item).collect();
                        for item in items {
                            self.expression(item, None);
                        }
                    } else {
                        self.expression(argument, None);
                    }
                }
                let message =
                    format!("`Array.{name}` takes the arrays to join, written out in a list");
                let hint = format!("for example `Array.{name}([a, b])`; `axis=` is not built");
                return self
                    .lowerer
                    .error(node, &message, "wrong arguments", Some(&hint));
            }
        };
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        if items.is_empty() {
            let message = format!("`Array.{name}` needs at least one array");
            return self.lowerer.error(list, &message, "no arrays", None);
        }
        let mut first: Option<Type<'db>> = None;
        let mut complete = true;
        for item in items {
            let found = self.expression(item, first);
            if relations::is_open(self.db, found) {
                complete = false;
                continue;
            }
            let joins = matches!(
                found.kind(self.db),
                TypeKind::Array { element, rank: 1 }
                    if matches!(element.kind(self.db), TypeKind::Primitive(_))
            );
            if !joins {
                let message = format!(
                    "`Array.{name}` joins rank-1 arrays of numbers, found `{}`",
                    self.show(found)
                );
                self.lowerer.error(item, &message, "not joined", None);
                complete = false;
                continue;
            }
            let Some(first) = first else {
                first = Some(found);
                continue;
            };
            if found != first {
                let message = format!(
                    "`Array.{name}` joins arrays of one element type: this array is `{}`, the \
                     first is `{}`",
                    self.show(found),
                    self.show(first)
                );
                self.lowerer.error(
                    item,
                    &message,
                    "another element type",
                    Some("convert one first, as in `b.astype(f64)`"),
                );
                complete = false;
            }
        }
        match first.map(|first| (first, first.kind(self.db))) {
            Some((first, _)) if complete && name == "concatenate" => first,
            Some((_, &TypeKind::Array { element, .. })) if complete => {
                Type::new(self.db, TypeKind::Array { element, rank: 2 })
            }
            _ => self.lowerer.unknown(),
        }
    }
}
