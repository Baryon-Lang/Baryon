//! `Array.block([[a, b], [c, d]])`, `NumPy`'s `block` of a list of rows of arrays written out
//! (roadmap 1.14.83): each row joined side by side, and the rows one below the other.
//!
//! A row is `Array.hstack` of its arrays and the whole `Array.vstack` of its rows, so a rank-1
//! array is a piece of one line, as in `NumPy`. As for those two, the arrays are only read and the
//! lists are never built.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// How `Array.block` is called, for a hint.
const BLOCKS: &str = "for example `Array.block([[a, b], [c, d]])`";

impl<'db> Body<'db> {
    /// The type of the call `node` of `Array.block`: a matrix for rows of arrays, and the type of
    /// the arrays for one row, `Array.block([a, b])`. Reports arguments that are not arrays of one
    /// or two dimensions, written out so that each row is seen.
    pub(super) fn array_block(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let list = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[list], []) if self.is_row(list) => list,
            _ => {
                self.read_arrays(arguments);
                let message = "`Array.block` takes rows of arrays, written out in one list";
                return self
                    .lowerer
                    .error(node, message, "wrong arguments", Some(BLOCKS));
            }
        };
        let rows: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        let nested = rows.first().is_some_and(|&row| self.is_row(row));
        if !nested {
            return match self.block_row(list) {
                Some((ty, ..)) => ty,
                None => self.lowerer.unknown(),
            };
        }
        let mut first: Option<(Type<'db>, Type<'db>)> = None;
        let mut complete = true;
        for row in rows {
            if !self.is_row(row) {
                self.expression(row, None);
                let message = "`Array.block` takes rows that are all lists of arrays";
                self.lowerer.error(row, message, "not a list", Some(BLOCKS));
                complete = false;
                continue;
            }
            let Some((ty, element, _)) = self.block_row(row) else {
                complete = false;
                continue;
            };
            match first {
                Some((other, wanted)) if element != wanted => {
                    self.joined_mismatch(row, "Array.block", ty, other);
                    complete = false;
                }
                Some(_) => {}
                None => first = Some((ty, element)),
            }
        }
        match first.filter(|_| complete) {
            Some((_, element)) => Type::new(self.db, TypeKind::Array { element, rank: 2 }),
            None => self.lowerer.unknown(),
        }
    }

    /// Whether `node` is a list written out. `NumPy` refuses a tuple here, and so does this.
    fn is_row(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::List
    }

    /// The type, the element type and the rank of the arrays of `row`, a list of blocks that stand
    /// side by side, or `None` after reporting one that does not join the others.
    fn block_row(&mut self, row: NodeId) -> Option<(Type<'db>, Type<'db>, u32)> {
        let items: Vec<NodeId> = self.tree.children_with(row, Role::Item).collect();
        if items.is_empty() {
            let message = "`Array.block` needs at least one array in each row";
            self.lowerer.error(row, message, "no arrays", None);
            return None;
        }
        let (ty, element, rank, _) = self.joined_items("hstack", "Array.block", &items)?;
        if rank > 2 {
            let message = format!(
                "`Array.block` joins arrays of one or two dimensions, found `{}`",
                self.show(ty)
            );
            let advice = "join along the axis you mean: `Array.concatenate([a, b], axis=2)`";
            self.lowerer
                .error(row, &message, "more than two dimensions", Some(advice));
            return None;
        }
        Some((ty, element, rank))
    }
}
