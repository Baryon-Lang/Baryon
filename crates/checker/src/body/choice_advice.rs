//! What to write instead of an index by arrays that is not built (roadmap 1.14.36): `NumPy`'s
//! choice by positions in two dimensions, `a[table]`. Reading, the note writes it with a choice by
//! a rank-1 array, which is built; that choice is a new array, so for a store the note writes a
//! loop.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

/// The note for every index by arrays that has none of its own.
const ONE_ARRAY: &str = "an `Array` takes a mask of `bool`s of its shape, \
                         `a[a > 0.0]`, or rank-1 masks or `i64` positions, each for one dimension, \
                         `a[order]` or `a[:, order]`";

impl<'db> Body<'db> {
    /// How to choose elements of the array `node` indexes, of type `base`, or how to store in
    /// them when `node` is assigned to, when `indices` hold an array in a way that is not built.
    pub(super) fn choice_advice(
        &self,
        node: NodeId,
        base: Type<'db>,
        indices: &[NodeId],
    ) -> String {
        let rank = match base.kind(self.db) {
            TypeKind::Array { element, rank }
                if matches!(element.kind(self.db), TypeKind::Primitive(_)) =>
            {
                *rank
            }
            _ => return ONE_ARRAY.to_owned(),
        };
        let array = match self.tree.child(node, Role::Value) {
            Some(array) => self.quoted_value(array),
            None => "a".to_owned(),
        };
        let stored = self.is_stored(node);
        if let &[table] = indices
            && self.is_table(table)
        {
            let table = self.quoted_value(table);
            if stored {
                let slices: String = (1..rank).map(|_| ", :").collect();
                return in_a_loop(
                    "k",
                    &format!("{table}.flatten()"),
                    &format!("{array}[k{slices}]"),
                );
            }
            return format!(
                "choose with the positions in one row, then give the result its shape: \
                 `{array}[{table}.flatten()].copy().reshape(...)`"
            );
        }
        ONE_ARRAY.to_owned()
    }

    /// Whether `index` is an array of `i64` positions in two dimensions or more.
    fn is_table(&self, index: NodeId) -> bool {
        let Some(&TypeKind::Array { element, rank }) =
            self.recorded(index).map(|ty| ty.kind(self.db))
        else {
            return false;
        };
        let position = TypeKind::Primitive(Primitive::Integer(Integer::I64));
        rank > 1 && *element.kind(self.db) == position
    }

    /// Whether the program stores in `node`: it is the target of an assignment, or one of a
    /// target's items, `a[i, j], n = 1, 2`.
    fn is_stored(&self, node: NodeId) -> bool {
        let is_target = |id: NodeId| self.tree.node(id).role() == Role::Target;
        is_target(node)
            || self.tree.nodes().iter().any(|holder| {
                holder.role() == Role::Target
                    && matches!(holder.kind(), SyntaxKind::Tuple | SyntaxKind::List)
                    && holder.start() <= self.tree.node(node).start()
                    && self.tree.node(node).end() <= holder.end()
            })
    }
}

/// The note for a store that is not built: go over `each` with the name `variable`,
/// and store in `element`.
fn in_a_loop(variable: &str, each: &str, element: &str) -> String {
    format!("store in a loop, `for {variable} in {each}:`, with `{element}` as the target")
}
