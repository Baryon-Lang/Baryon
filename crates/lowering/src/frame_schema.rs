//! Choosing and changing the columns of a frame (decision 0045, roadmap 3.13.4):
//! `df[["a", "b"]]`, `df.assign(name=values)`, `df.drop(columns=[...])` and
//! `df.rename(columns={...})`.
//!
//! The checker has worked out the columns of each result, so the work here is moving arrays
//! between two tuples. A column of `str` moves as the pair of buffers it is stored as.
//! `df[["a", "b"]]` borrows the frame and copies the columns named. The three methods take
//! the frame: every column that stays moves into the result, which costs nothing however
//! long the columns are, and a column left out or replaced is freed when the statement ends.

use crate::builder::Builder;
use crate::frames::erase;
use mir::{Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

impl Builder<'_> {
    /// `df[["a", "b"]]`, the subscript `node` of the frame `value`, into `place`: a new frame
    /// holding a copy of each column the list names, in the order written. The cost is one
    /// copy of those columns.
    pub(crate) fn frame_select(&mut self, place: Place, value: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let (Some(columns), Some(picked)) = (self.frame_columns(value), self.frame_columns(node))
        else {
            return self.unsupported(node, "these columns of a `DataFrame`");
        };
        let source = self.borrow(value);
        let mut copies = Vec::with_capacity(picked.len());
        for column in picked {
            let Some(position) = position(columns.iter().map(|from| &from.name), &column.name)
            else {
                return self.unsupported(node, "this column of a `DataFrame`");
            };
            let stored = erase(self.db, column.array(self.db));
            let from = source.clone().project(Projection::Field(position));
            copies.push(self.column_copy(from, stored, node));
        }
        self.assign(place, Rvalue::Aggregate(ty, copies), node);
    }

    /// The call `node` of `assign`, `drop` or `rename` on the frame `frame`, into `place`.
    /// `false`, with nothing lowered, for any other method.
    ///
    /// The arguments are computed before the frame is taken, since
    /// `df.assign(total=df.a + df.b)` reads the frame it then moves.
    pub(crate) fn schema_method(
        &mut self,
        place: &Place,
        method: &str,
        frame: NodeId,
        node: NodeId,
    ) -> bool {
        match method {
            // The tuple that stores the frame does not hold the names, so a renamed frame is
            // the same value under another type.
            "rename" => {
                let moved = self.operand(frame);
                self.assign(place.clone(), Rvalue::Use(moved), node);
            }
            "assign" => self.frame_rebuilt(place, frame, true, node),
            "drop" => self.frame_rebuilt(place, frame, false, node),
            _ => return false,
        }
        true
    }

    /// `df.assign(...)`, when `assigns`, or `df.drop(...)`, the call `node` on the frame
    /// `frame`, into `place`: the frame's columns that the result keeps move into it, and
    /// each column `assign` gives moves in after a check that it has the frame's number of
    /// rows, so the columns keep one length. A column of another length panics at its
    /// argument. One value in place of a column, `df.assign(fee=0.5)`, is computed where it
    /// is written and then made a column of the frame's length by the library's `repeated`,
    /// or `text_repeated` for a `str` (roadmap 3.13.18): one array of `n` elements. The one
    /// argument of `drop` names columns and computes nothing.
    fn frame_rebuilt(&mut self, place: &Place, frame: NodeId, assigns: bool, node: NodeId) {
        let ty = self.ty(node);
        let (Some(columns), Some(kept)) = (self.frame_columns(frame), self.frame_columns(node))
        else {
            return self.unsupported(node, "this method of a `DataFrame`");
        };
        let mut given: Vec<(&str, NodeId, Local)> = Vec::new();
        let written: Vec<NodeId> = self
            .tree
            .child(node, Role::Arguments)
            .into_iter()
            .flat_map(|list| self.tree.children_with(list, Role::Item))
            .filter(|&item| assigns && self.tree.kind(item) == SyntaxKind::Keyword)
            .collect();
        for argument in written {
            let name = self.tree.child(argument, Role::Name);
            let value = self.tree.child(argument, Role::Value);
            let (Some(name), Some(value)) = (name, value) else {
                continue;
            };
            let array = self.ty(value);
            let new = self.temporary(array, value);
            self.write(Place::from(new), array, value);
            given.push((self.text_of(name), value, new));
        }
        let held = self.temporary(self.ty(frame), frame);
        let moved = self.operand(frame);
        self.assign(Place::from(held), Rvalue::Use(moved), frame);
        self.drop_later(held);
        let rows = self.counted_rows(frame, &Place::from(held), node);
        for (name, value, new) in &mut given {
            // One value for every row becomes a column of the frame's length.
            if self.is_scalar(*value) {
                let Some(column) = kept.iter().find(|column| column.name == *name) else {
                    return self.unsupported(*value, "this column of a `DataFrame`");
                };
                let stored = erase(self.db, column.array(self.db));
                let scalar = self.ty(*value);
                self.drop_later(*new);
                let arguments = vec![Place::from(rows), Place::from(*new)];
                let filled = if self.is_object(scalar) {
                    self.object_call(("repeated", stored), arguments, stored, *value)
                } else if matches!(scalar.kind(self.db), TypeKind::Str) {
                    self.frame_call("text_repeated", Vec::new(), arguments, stored, *value)
                } else {
                    self.frame_call("repeated", vec![scalar], arguments, stored, *value)
                };
                let Some(filled) = filled else {
                    return;
                };
                *new = filled;
                continue;
            }
            let length = self.column_length(Place::from(*new), Some(self.ty(*value)), *value);
            let expected = Operand::Copy(Place::from(rows));
            self.same_length(0, expected, length, *value);
        }
        let mut result = Vec::with_capacity(kept.len());
        for column in kept {
            // The last value written for a name is the one pandas keeps.
            let new = given.iter().rev().find(|(name, ..)| *name == column.name);
            let from = if let Some(&(_, _, new)) = new {
                Place::from(new)
            } else {
                let Some(position) = position(columns.iter().map(|from| &from.name), &column.name)
                else {
                    return self.unsupported(node, "this column of a `DataFrame`");
                };
                Place::from(held).project(Projection::Field(position))
            };
            result.push(Operand::Move(from));
        }
        self.assign(place.clone(), Rvalue::Aggregate(ty, result), node);
    }
}

impl Builder<'_> {
    /// Whether the argument `value` of `assign` is one value for every row, a number, with
    /// a unit or not, a `bool`, a `str` or a `Time`, and not a column.
    fn is_scalar(&self, value: NodeId) -> bool {
        self.typed.expression(value).is_some_and(|ty| {
            let ty = erase(self.db, ty);
            match ty.kind(self.db) {
                TypeKind::Primitive(_) | TypeKind::Str => true,
                // One time holds a number, a column of times an array.
                TypeKind::Struct(class) => matches!(class.arguments.as_slice(), [argument]
                    if matches!(argument.kind(self.db), TypeKind::Primitive(_))),
                _ => false,
            }
        })
    }
}

/// The position of `name` among `names`, as the number of a tuple's item.
fn position<'a>(mut names: impl Iterator<Item = &'a String>, name: &str) -> Option<u32> {
    names
        .position(|candidate| candidate == name)
        .and_then(|position| u32::try_from(position).ok())
}
