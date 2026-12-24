//! The methods of a set that name an operator, `a.union(b)` for `a | b`, and `a.isdisjoint(b)`
//! (language reference, "Sets", roadmap 1.7.102).
//!
//! Each takes one other set of the same type. Python also takes any number of collections of any
//! kind, which is an error here that shows `set(xs)`.
//!
//! ```text
//! error: `union` takes a set, found `list[i64]`
//!  --> ids.byn:3:15
//!   |
//! 3 |     s.union(xs)
//!   |             ^^ not a set
//!   = note: make a set of it: `union(set(xs))`
//! ```

use super::Body;
use super::calls::Arguments;
use super::relations;
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

/// What a method that takes another set does with its receiver.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Named {
    /// Gives a new set, as `|`, `&`, `-` and `^` do.
    Combines,
    /// Answers `True` or `False`, as `<=` and `>=` do.
    Asks,
    /// Changes the receiver, as `&=`, `-=` and `^=` do.
    Changes,
}

/// What the method `name` does, or `None` for a name that is no such method. `update`, which
/// is `|=`, has a check of its own.
fn named(name: &str) -> Option<Named> {
    Some(match name {
        "union" | "intersection" | "difference" | "symmetric_difference" => Named::Combines,
        "issubset" | "issuperset" | "isdisjoint" => Named::Asks,
        "intersection_update" | "difference_update" | "symmetric_difference_update" => {
            Named::Changes
        }
        _ => return None,
    })
}

impl<'db> Body<'db> {
    /// The type of `receiver.name(other)` at `node`, where `receiver` is a set of type `base` and
    /// `name` one of the methods that take another set; `None` for any other method.
    pub(super) fn named_set_method(
        &mut self,
        node: NodeId,
        (receiver, base): (NodeId, Type<'db>),
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let named = named(name)?;
        let (&[other], []) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) else {
            self.untyped(arguments);
            let message = format!("`{name}` takes one set");
            let hint = match named {
                Named::Combines => format!("write one call for each: `a.{name}(b).{name}(c)`"),
                Named::Asks | Named::Changes => format!("write `a.{name}(b)`"),
            };
            return Some(self.lowerer.error(
                node,
                &message,
                "wrong number of arguments",
                Some(&hint),
            ));
        };
        let context = self.set_context(other, base);
        let found = self.expression(other, context);
        if self.maybe_none(other, found) || relations::is_unknown(self.db, found) {
            return Some(self.lowerer.unknown());
        }
        if found.set_item(self.db).is_none() {
            let message = format!("`{name}` takes a set, found `{}`", self.show(found));
            let written = self.tree.text(other, self.text);
            let hint = format!("make a set of it: `{name}(set({written}))`");
            return Some(
                self.lowerer
                    .error(other, &message, "not a set", Some(&hint)),
            );
        }
        self.expect(
            other,
            base,
            found,
            &format!("`{name}` takes a set of the same type,"),
        );
        Some(match named {
            Named::Combines => base,
            Named::Asks => Type::new(self.db, TypeKind::Primitive(Primitive::Bool)),
            Named::Changes => {
                self.set_changed_by((receiver, base), other);
                Type::new(self.db, TypeKind::None)
            }
        })
    }
}
