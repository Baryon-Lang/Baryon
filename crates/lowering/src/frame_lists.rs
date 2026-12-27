//! `DataFrame({...})`, a frame from its columns, and the columns it makes from something other
//! than an array (roadmap 3.13.36): a list, `DataFrame({"a": [1, 2, 3]})`, and one value for every
//! row, `DataFrame({"a": prices, "venue": "NYSE"})`.
//!
//! A list is read where it is written and stays usable, as in `Array(values)`. One value is
//! computed where it is written and becomes a column at the end, once the number of rows is
//! known, by the library functions `df.assign(fee=0.5)` uses.

use crate::builder::Builder;
use crate::frames::erase;
use mir::{Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role};
use types::{Column, TypeKind};

impl<'db> Builder<'db> {
    /// `DataFrame({"price": prices, "volume": volumes})` into `place`: the arrays move into
    /// the frame's tuple in the order written, then each column's length is checked against
    /// the first one's, so a frame never holds columns of two lengths. A column of another
    /// length panics, as arrays of two lengths do in arithmetic. A list is read into a new
    /// array, and one value is repeated for every row (the `frame_lists` module).
    pub(crate) fn frame_new(&mut self, place: &Place, table: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let Some(kept) = self.frame_columns(node) else {
            return self.unsupported(node, "this `DataFrame`");
        };
        let entries: Vec<NodeId> = self.tree.children_with(table, Role::Item).collect();
        let mut columns = Vec::with_capacity(entries.len());
        // The values to repeat, each with its place among the columns.
        let mut scalars = Vec::new();
        for (entry, column) in entries.into_iter().zip(kept) {
            let Some(value) = self.tree.child(entry, Role::Value) else {
                return self.unsupported(entry, "this column");
            };
            if self.is_scalar(value) {
                let scalar = self.temporary(self.ty(value), value);
                self.build_temporary(scalar, self.ty(value), value);
                scalars.push((columns.len(), scalar, column, value));
                columns.push(Operand::Copy(Place::from(scalar)));
            } else if self.is_list(value) {
                let Some(new) = self.listed_column(value, column, value) else {
                    return;
                };
                columns.push(Operand::Move(Place::from(new)));
            } else {
                columns.push(self.operand(value));
            }
        }
        // The checker has made sure that one column has a length of its own.
        let whole = (0..)
            .zip(kept)
            .find(|(at, _)| scalars.iter().all(|(taken, ..)| taken != at));
        if let Some((at, column)) = whole
            && !scalars.is_empty()
            && let Operand::Move(first) | Operand::Copy(first) = columns[at].clone()
        {
            let stored = erase(self.db, column.array(self.db));
            let rows = self.column_length(first, Some(stored), node);
            let rows = self.held(self.int_type(), rows, node);
            for (at, scalar, column, value) in scalars {
                let Some(new) = self.filled_column(scalar, column, rows, value) else {
                    return;
                };
                columns[at] = Operand::Move(Place::from(new));
            }
        }
        self.assign(place.clone(), Rvalue::Aggregate(ty, columns), node);
        let mut first = None;
        for (position, &column) in (0_u32..).zip(&self.stored_columns(ty)) {
            let field = place.clone().project(Projection::Field(position));
            let found = self.column_length(field, Some(column), node);
            match &first {
                Some(first) => self.same_length(0, Operand::clone(first), found, node),
                None => first = Some(found),
            }
        }
    }

    /// Whether the expression `node` is a list, which a frame reads into a column.
    pub(crate) fn is_list(&self, node: NodeId) -> bool {
        matches!(self.ty(node).kind(self.db), TypeKind::List(_))
    }

    /// The items of `list` as a new array that `column` holds, dropped when the statement ends
    /// unless it is moved. `None` after a report. Cost: one pass over the list, or two for text,
    /// and the array.
    pub(crate) fn listed_column(
        &mut self,
        list: NodeId,
        column: &Column<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let ty = self.ty(list);
        self.list_element(ty, node)?;
        let stored = erase(self.db, column.array(self.db));
        let source = self.borrow(list);
        let new = match column.element.kind(self.db) {
            TypeKind::Optional(element) => self.optional_parts((source, *element), stored, node)?,
            TypeKind::Str => {
                let new = self.temporary(stored, node);
                let length = self.length(&source, ty, 0, node);
                self.text_array_of(&Place::from(new), (&source, None), length, stored, node);
                new
            }
            _ => {
                let new = self.temporary(stored, node);
                self.numbers_from_list(&Place::from(new), (&source, ty), stored, node);
                new
            }
        };
        self.drop_later(new);
        Some(new)
    }

    /// A new array that `column` holds, of `rows` rows that all have the value in `value`, which
    /// `node` computed. The caller owns it. `None` after a report. Cost: the array.
    pub(crate) fn filled_column(
        &mut self,
        value: Local,
        column: &Column<'db>,
        rows: Local,
        node: NodeId,
    ) -> Option<Local> {
        let stored = erase(self.db, column.array(self.db));
        let scalar = self.ty(node);
        let arguments = vec![Place::from(rows), Place::from(value)];
        if self.is_object(scalar) {
            self.object_call(("repeated", stored), arguments, stored, node)
        } else if matches!(scalar.kind(self.db), TypeKind::Str) {
            self.frame_call("text_repeated", Vec::new(), arguments, stored, node)
        } else {
            self.frame_call("repeated", vec![scalar], arguments, stored, node)
        }
    }

    /// Whether the expression `value` is one value for every row of a frame, a number, with a
    /// unit or not, a `bool`, a `str`, a `Time` or a position, and not a column.
    pub(crate) fn is_scalar(&self, value: NodeId) -> bool {
        self.typed.expression(value).is_some_and(|ty| {
            let ty = erase(self.db, ty);
            match ty.kind(self.db) {
                TypeKind::Primitive(_) | TypeKind::Str => true,
                // One time holds a number, a column of times an array, and one of dates is one.
                TypeKind::Struct(class) => class
                    .arguments
                    .iter()
                    .all(|argument| matches!(argument.kind(self.db), TypeKind::Primitive(_))),
                _ => false,
            }
        })
    }
}
