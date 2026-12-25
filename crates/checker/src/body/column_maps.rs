//! `df["code"].map({"a": 1.0, "b": 2.5})`: what a dict holds for each element of an array
//! (roadmap 3.13.63), pandas's `Series.map` with a dict.
//!
//! An element that is no key has no value, so the result may hold `None` where pandas has NaN: it
//! is the column that a left join with a table of the dict's keys and values would give, with the
//! same type. The checker records the call as the built-in `Array.map`.

use super::Body;
use super::calls::Arguments;
use super::relations;
use syntax::{NodeId, SyntaxKind};
use types::{Primitive, Type, TypeKind};

/// The hint for a function given to `map`.
const FOR_FUNCTIONS: &str = "call a function for each element: `Array([f(x) for x in a])`";

impl<'db> Body<'db> {
    /// The call `node` of the method `name` with `arguments` on an array of type `base`: an array
    /// that may hold `None`, of the dict's values, when it is `map`. `None`, with nothing checked,
    /// for any other method and for an array whose elements are no keys. Anything but one dict
    /// whose keys have the elements' type and whose values a column holds is an error.
    pub(super) fn array_map(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if name != "map" {
            return None;
        }
        let element = match base.kind(self.db) {
            TypeKind::Array { element, rank: 1 } | TypeKind::OptionalArray(element) => *element,
            TypeKind::TextArray => Type::new(self.db, TypeKind::Str),
            _ => return None,
        };
        if !matches!(
            element.kind(self.db),
            TypeKind::Str | TypeKind::Primitive(Primitive::Integer(_) | Primitive::Bool)
        ) {
            return None;
        }
        let (&[values], []) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) else {
            self.untyped(arguments);
            let message = "`map` of an array takes one dict";
            let hint = "for example `df[\"code\"].map({\"a\": 1.0, \"b\": 2.5})`";
            return Some(
                self.lowerer
                    .error(node, message, "wrong arguments", Some(hint)),
            );
        };
        // A lambda would be reported for its own types, which are not what is wrong here.
        if self.tree.kind(values) == SyntaxKind::Lambda {
            let message = "`map` of an array takes a dict, found a `lambda`";
            return Some(
                self.lowerer
                    .error(values, message, "no dict", Some(FOR_FUNCTIONS)),
            );
        }
        let found = self.expression(values, None);
        if relations::is_unknown(self.db, found) {
            return Some(self.lowerer.unknown());
        }
        let &TypeKind::Dict { key, value } = found.kind(self.db) else {
            let message = format!(
                "`map` of an array takes a dict, found `{}`",
                self.show(found)
            );
            return Some(
                self.lowerer
                    .error(values, &message, "no dict", Some(FOR_FUNCTIONS)),
            );
        };
        if key != element {
            let message = format!(
                "`map` looks up each `{}` of the array, found a dict with keys of type `{}`",
                self.show(element),
                self.show(key)
            );
            return Some(
                self.lowerer
                    .error(values, &message, "keys of another type", None),
            );
        }
        if !matches!(
            value.kind(self.db),
            TypeKind::Str
                | TypeKind::Primitive(
                    Primitive::Integer(_) | Primitive::Float(_) | Primitive::Bool
                )
        ) {
            let message = format!(
                "`map` gives an array of the dict's values, which cannot hold `{}`",
                self.show(value)
            );
            let hint = "the values are numbers, `bool` or `str`";
            return Some(self.lowerer.error(
                values,
                &message,
                "values of another type",
                Some(hint),
            ));
        }
        Some(Type::new(self.db, TypeKind::OptionalArray(value)))
    }
}
