//! What to write instead of an index by arrays that is not built (roadmap 1.14.36): `NumPy`'s
//! choices along the second axis, `a[:, j]`, of one element a row, `a[i, j]`, and by positions
//! in two dimensions, `a[table]`. Reading, the note writes each with a choice along the first
//! axis, which is built; that choice is a new array, so for a store the note writes a loop.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

/// The note for every index by arrays that has none of its own.
const ONE_ARRAY: &str = "an `Array` takes one array: a mask of `bool`s of its shape, \
                         `a[a > 0.0]`, or a rank-1 mask or `i64` positions choosing along its \
                         first axis, `a[order]`";

/// An index that chooses elements.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    /// `i64` positions in an array of this rank, or in a list, whose rank is 1.
    Positions(u32),
    /// A mask of `bool`s, an array of one dimension.
    Mask,
}

/// An index of a matrix written another way: its rows and columns, as the note writes them.
enum Written {
    /// `a[i, :]`: the rows chosen by `i`, which needs no slice beside it.
    Rows(String),
    /// `a[:, j]`: the columns chosen by `j`, and `j` as a loop goes over it.
    Columns(String, String),
    /// `a[i, j]`: one element for each pair, both as a loop goes over them.
    Pairs(String, String),
    /// `a[i, 2]` or `a[i, 1:3]`: the rows chosen by `i`, `i` as a loop goes over it, and the
    /// number or slice.
    RowsAt(String, String, String),
}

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
            && matches!(self.choice(table), Some(Choice::Positions(2..)))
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
        let (2, &[rows, columns]) = (rank, indices) else {
            return ONE_ARRAY.to_owned();
        };
        match self.rewritten(rows, columns) {
            Some(Written::Rows(rows)) => {
                format!("rows are chosen with one index: `{array}[{rows}]`")
            }
            Some(Written::Columns(_, each)) if stored => {
                in_a_loop("c", &each, &format!("{array}[:, c]"))
            }
            Some(Written::Columns(columns, _)) => {
                format!("columns are the rows of the transpose: `{array}.T[{columns}].T`")
            }
            Some(Written::Pairs(rows, columns)) if stored => in_a_loop(
                "r, c",
                &format!("zip({rows}, {columns})"),
                &format!("{array}[r, c]"),
            ),
            Some(Written::Pairs(rows, columns)) => format!(
                "read one element for each pair: \
                 `Array([{array}[r, c] for r, c in zip({rows}, {columns})])`"
            ),
            Some(Written::RowsAt(_, each, at)) if stored => {
                in_a_loop("r", &each, &format!("{array}[r, {at}]"))
            }
            Some(Written::RowsAt(rows, _, at)) => {
                format!("choose the rows first: `{array}[{rows}][:, {at}]`")
            }
            None => ONE_ARRAY.to_owned(),
        }
    }

    /// The matrix index `rows, columns` written another way, or `None` when no form here does
    /// its work.
    fn rewritten(&self, rows: NodeId, columns: NodeId) -> Option<Written> {
        let whole = |index: NodeId| self.tree.text(index, self.text) == ":";
        if whole(rows) {
            let each = self.each_position(columns)?;
            return Some(Written::Columns(self.quoted(columns), each));
        }
        let each = self.each_position(rows)?;
        if whole(columns) {
            return Some(Written::Rows(self.quoted(rows)));
        }
        if let Some(columns) = self.each_position(columns) {
            return Some(Written::Pairs(each, columns));
        }
        let number = matches!(
            self.recorded(columns).map(|ty| ty.kind(self.db)),
            Some(TypeKind::Primitive(Primitive::Integer(_)))
        );
        (number || self.tree.kind(columns) == SyntaxKind::Slice)
            .then(|| Written::RowsAt(self.quoted(rows), each, self.quoted(columns)))
    }

    /// The positions `index` chooses, as a loop goes over them: a mask stands for the positions
    /// where it is true. `None` when `index` is no choice in one dimension.
    fn each_position(&self, index: NodeId) -> Option<String> {
        match self.choice(index)? {
            Choice::Positions(1) => Some(self.quoted(index)),
            Choice::Positions(_) => None,
            Choice::Mask => Some(format!("{}.nonzero()[0]", self.quoted_value(index))),
        }
    }

    /// What `index` chooses, when its type is one that chooses elements.
    fn choice(&self, index: NodeId) -> Option<Choice> {
        let is = |element: Type<'db>, primitive: Primitive| matches!(element.kind(self.db), TypeKind::Primitive(found) if *found == primitive);
        let position = Primitive::Integer(Integer::I64);
        match self.recorded(index)?.kind(self.db) {
            TypeKind::Array { element, rank } if is(*element, position) => {
                Some(Choice::Positions(*rank))
            }
            TypeKind::List(element) if is(*element, position) => Some(Choice::Positions(1)),
            TypeKind::Array { element, rank: 1 } if is(*element, Primitive::Bool) => {
                Some(Choice::Mask)
            }
            _ => None,
        }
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

/// The note for a store that is not built: go over `each` with the name or names `variable`,
/// and store in `element`.
fn in_a_loop(variable: &str, each: &str, element: &str) -> String {
    format!("store in a loop, `for {variable} in {each}:`, with `{element}` as the target")
}
