//! `df["A"].isin(["x", "y"])`: which elements of an array equal one of a list of values
//! (roadmap 3.13.35), pandas's `Series.isin`, as an `Array[bool, 1]` to choose rows with.
//!
//! The array is of rank 1 and holds whole numbers, floats or text, any of which may be `None`,
//! and the values are a list or an array of the same type, so a value that could never match,
//! such as a text looked for among numbers, is an error when compiling.

use super::Body;
use super::calls::Arguments;
use super::relations;
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The call `node` of the method `name` with `arguments` on an array of type `base`: an
    /// `Array[bool, 1]` when it is `isin`, and `None`, with nothing checked, for any other
    /// method or type. An array `isin` does not search, and anything but one list or array of its
    /// elements, is an error.
    pub(super) fn array_isin(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let is_searched = matches!(
            base.kind(self.db),
            TypeKind::Array { .. } | TypeKind::TextArray | TypeKind::OptionalArray(_)
        );
        if name != "isin" || !is_searched {
            return None;
        }
        let element = match base.kind(self.db) {
            TypeKind::Array { element, rank: 1 } | TypeKind::OptionalArray(element) => {
                Some(*element)
            }
            TypeKind::TextArray => Some(Type::new(self.db, TypeKind::Str)),
            _ => None,
        };
        let element = element.filter(|element| {
            matches!(
                element.kind(self.db),
                TypeKind::Str | TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))
            )
        });
        let Some(element) = element else {
            self.untyped(arguments);
            let message = format!(
                "`isin` searches an array of rank 1 of numbers or `str`, found `{}`",
                self.show(base)
            );
            return Some(self.lowerer.error(node, &message, "not searched", None));
        };
        let (&[values], []) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) else {
            self.untyped(arguments);
            let hint = "for example `df[df[\"name\"].isin([\"a\", \"b\"])]`";
            let message = "`isin` takes one list or array of values";
            return Some(
                self.lowerer
                    .error(node, message, "wrong arguments", Some(hint)),
            );
        };
        let list = Type::new(self.db, TypeKind::List(element));
        let found = self.expression(values, Some(list));
        let same = match found.kind(self.db) {
            TypeKind::Array {
                element: given,
                rank: 1,
            } => *given == element,
            TypeKind::TextArray => matches!(element.kind(self.db), TypeKind::Str),
            _ => false,
        };
        if !same && !relations::is_unknown(self.db, found) {
            self.expect(values, list, found, "`isin` looks for");
        }
        let element = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        Some(Type::new(self.db, TypeKind::Array { element, rank: 1 }))
    }
}
