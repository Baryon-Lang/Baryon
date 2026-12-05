//! `Array(values)`: an array with the elements of a list.
//!
//! A list of a copy type gives a rank-1 `Array`, a list of `str` a text array (decision 0045),
//! and a list whose items may be `None` an array with missing values.
//!
//! `Array([[1.0, 2.0], [3.0, 4.0]])` gives an array of rank 2 or more from nested list
//! displays (roadmap 1.14.10), as `NumPy` users write `np.array([[...], [...]])`. The rank
//! is the depth of the nesting and the shape is read from the literal, so the example is an
//! `Array[f64, 2]` of shape `(2, 2)`. The elements follow the rules of a rank-1
//! `Array(values)`: their type is the list display's, or the one the context needs, so
//! `a: Array[f64, 2] = Array([[1, 2], [3, 4]])` holds floats.
//!
//! Every level must be a list display written out, and every list at one depth must have the
//! same length. A ragged literal is a compile error here, where `NumPy` raises `ValueError`
//! when the program runs. Building from a list variable that holds lists, `Array(rows)` with
//! `rows: list[list[f64]]`, is a current limit and reported as one.

use crate::body::Body;
use crate::body::calls::Arguments;
use crate::body::relations;
use crate::forms::is_copy;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The message and the note on the current limit that an array of rank 2 or more is built
/// from list displays only.
const LITERALS_ONLY: (&str, &str) = (
    "`Array(...)` builds an array of rank 2 or more only from lists written out at every \
     level, not yet from lists held in variables",
    "write the lists out, or create it with `Array.zeros((rows, columns))` and fill it in a loop",
);

impl<'db> Body<'db> {
    /// `Array(values)`: a rank-1 array with the elements of a list, or an array of rank 2 or
    /// more from nested list displays.
    pub(in crate::body) fn array_from_list(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let wanted = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { element, rank: 1 }) => {
                Some(Type::new(self.db, TypeKind::List(*element)))
            }
            Some(TypeKind::TextArray) => {
                let text = Type::new(self.db, TypeKind::Str);
                Some(Type::new(self.db, TypeKind::List(text)))
            }
            Some(TypeKind::OptionalArray(element)) => {
                let item = Type::new(self.db, TypeKind::Optional(*element));
                Some(Type::new(self.db, TypeKind::List(item)))
            }
            _ => None,
        };
        let [values] = arguments.positional.as_slice() else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`Array(...)` takes one list",
                "wrong arguments",
                Some("for example `Array(values)` with `values: list[f64]`"),
            );
        };
        if self.is_nested_array(*values, expected) {
            return self.nested_array(*values, expected);
        }
        let found = self.expression(*values, wanted);
        match found.kind(self.db) {
            TypeKind::List(element) if is_copy(self.db, *element) => Type::new(
                self.db,
                TypeKind::Array {
                    element: *element,
                    rank: 1,
                },
            ),
            // A list whose items may be `None` gives an array with missing values.
            TypeKind::List(item) if self.lowerer.optional_element(*item).is_some() => {
                let element = self.lowerer.optional_element(*item).unwrap_or(*item);
                Type::new(self.db, TypeKind::OptionalArray(element))
            }
            // A list of `str` gives a text array (decision 0045), which reads the list.
            TypeKind::List(element) if matches!(element.kind(self.db), TypeKind::Str) => {
                Type::new(self.db, TypeKind::TextArray)
            }
            TypeKind::List(element)
                if matches!(element.kind(self.db), TypeKind::List(_))
                    && self.tree.kind(*values) != SyntaxKind::List =>
            {
                self.nested_list_variable(*values)
            }
            TypeKind::List(element) => {
                let message = format!(
                    "an array's elements must be a copy type, found `{}`",
                    self.show(*element)
                );
                self.lowerer
                    .error(*values, &message, "not a copy type", None)
            }
            _ if relations::is_open(self.db, found) => self.lowerer.unknown(),
            _ => {
                let message = format!("`Array(...)` takes a list, found `{}`", self.show(found));
                self.lowerer.error(*values, &message, "not a list", None)
            }
        }
    }

    /// Whether `values`, the argument of `Array(values)`, is a list display with a list
    /// display among its items, or the context needs an array of rank 2 or more: either way the
    /// call builds a nested array. Any other context, such as the rank-1 hint the right side of
    /// `a @ b` gets, leaves a nested display nested, and a wrong rank is reported where the
    /// array is used. Where the context needs a text array or an array with missing values, or
    /// its type was itself an error, the rank-1 rules report what is wrong.
    fn is_nested_array(&self, values: NodeId, expected: Option<Type<'db>>) -> bool {
        let wanted_rank = match expected.map(|ty| (ty, ty.kind(self.db))) {
            Some((_, TypeKind::TextArray | TypeKind::OptionalArray(_))) => return false,
            Some((ty, _)) if relations::is_open(self.db, ty) => return false,
            Some((_, TypeKind::Array { rank, .. })) => *rank >= 2,
            _ => false,
        };
        let nested_display = self.tree.kind(values) == SyntaxKind::List
            && self
                .tree
                .children_with(values, Role::Item)
                .any(|item| self.tree.kind(item) == SyntaxKind::List);
        wanted_rank || nested_display
    }

    /// `Array(values)` with `values` nested list displays: an `Array` whose rank is the depth
    /// of the nesting, after checking that every level is written out and rectangular.
    fn nested_array(&mut self, values: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let wanted = match expected.map(|ty| ty.kind(self.db)) {
            Some(&TypeKind::Array { element, rank }) if rank >= 2 => {
                Some((0..rank).fold(element, |inner, _| {
                    Type::new(self.db, TypeKind::List(inner))
                }))
            }
            _ => None,
        };
        let found = self.expression(values, wanted);
        if relations::is_open(self.db, found) {
            return self.lowerer.unknown();
        }
        let (mut element, mut rank) = (found, 0_u32);
        while let TypeKind::List(inner) = element.kind(self.db) {
            (element, rank) = (*inner, rank + 1);
        }
        if rank == 0 {
            let message = format!("`Array(...)` takes a list, found `{}`", self.show(found));
            return self.lowerer.error(values, &message, "not a list", None);
        }
        if !is_copy(self.db, element) {
            let message = format!(
                "an array built from nested lists holds a copy type such as `f64`, found `{}`",
                self.show(element)
            );
            return self
                .lowerer
                .error(values, &message, "not a copy type", None);
        }
        if !self.rectangular(values, rank) {
            return self.lowerer.unknown();
        }
        Type::new(self.db, TypeKind::Array { element, rank })
    }

    /// The error for `Array(rows)` with `rows` a list of lists held in a variable, which
    /// builds no array yet.
    fn nested_list_variable(&mut self, values: NodeId) -> Type<'db> {
        self.lowerer.error(
            values,
            LITERALS_ONLY.0,
            "a list of lists",
            Some(LITERALS_ONLY.1),
        )
    }

    /// Whether the nested list display `values`, `rank` levels deep, is written out at every
    /// level and has the same length at every list of one depth, after reporting where not.
    /// The lengths are those of the first list at each depth.
    fn rectangular(&mut self, values: NodeId, rank: u32) -> bool {
        let mut shape = Vec::new();
        let mut level = Some(values);
        for _ in 0..rank {
            let Some(list) = level.filter(|&list| self.tree.kind(list) == SyntaxKind::List) else {
                break;
            };
            shape.push(self.tree.children_with(list, Role::Item).count());
            level = self.tree.children_with(list, Role::Item).next();
        }
        self.rectangular_level(values, &shape, rank)
    }

    /// Checks the list `node` against `shape`, the lengths from its depth down, `depth` levels
    /// of lists deep.
    fn rectangular_level(&mut self, node: NodeId, shape: &[usize], depth: u32) -> bool {
        if self.tree.kind(node) != SyntaxKind::List {
            // An item that is not a list at all has been reported as a list item of the wrong
            // type; one that is a list held in a variable or made by a call meets the limit.
            let typed = self.typed.expressions.get(&types::Key(node)).copied();
            if typed.is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::List(_))) {
                self.lowerer.error(
                    node,
                    LITERALS_ONLY.0,
                    "not a list written out",
                    Some(LITERALS_ONLY.1),
                );
            }
            return false;
        }
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let length = shape.first().copied().unwrap_or(0);
        if items.len() != length {
            let message = format!(
                "the lists that make an array must all have the same length at each depth: \
                 this one has {}, the first at its depth has {length}",
                plural(items.len()),
            );
            self.lowerer.error(
                node,
                &message,
                &format!("expected {}", plural(length)),
                Some(
                    "`NumPy` raises `ValueError` for a ragged list when the program runs; \
                     Baryon checks the shape when it compiles",
                ),
            );
            return false;
        }
        if depth <= 1 {
            return true;
        }
        let inner = shape.get(1..).unwrap_or_default();
        items
            .into_iter()
            .all(|item| self.rectangular_level(item, inner, depth - 1))
    }
}

/// `count` items, as a message says it: "1 item", "3 items".
fn plural(count: usize) -> String {
    if count == 1 {
        "1 item".to_owned()
    } else {
        format!("{count} items")
    }
}
