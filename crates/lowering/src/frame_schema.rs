//! Choosing and changing the columns of a frame (decision 0045, roadmap 3.13.4):
//! `df[["a", "b"]]`, `df.assign(name=values)`, `df.drop(columns=[...])` and
//! `df.rename(columns={...})`.
//!
//! The checker has worked out the columns of each result, so the work here is moving arrays
//! between two tuples. A column of `str` moves as the pair of buffers it is stored as.
//! `df[["a", "b"]]` borrows a frame that has a name and copies the columns picked; from one that
//! nothing else holds, such as `df[df.a > 0.0][["a", "b"]]`, they move. The three methods take
//! the frame: every column that stays moves into the result, which costs nothing however
//! long the columns are, and a column left out or replaced is freed when the statement ends.

use crate::builder::Builder;
use crate::frames::erase;
use mir::{Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};

impl Builder<'_> {
    /// `df[["a", "b"]]`, the subscript `node` of the frame `value`, into `place`: a new frame
    /// holding each column the list names, in the order written. The cost is one copy of those
    /// columns, or nothing when `value` is a call or another selection: the frame it makes has no
    /// name to be read by later, so the columns move out of it, and the statement frees the
    /// others. When that frame is `df[mask]`, `df[1:9]` or `df.sort_values("a")`, the columns left
    /// out are not copied in the first place (roadmap 3.13.48).
    pub(crate) fn frame_select(&mut self, place: Place, value: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let (Some(columns), Some(picked)) = (self.frame_columns(value), self.frame_columns(node))
        else {
            return self.unsupported(node, "these columns of a `DataFrame`");
        };
        if let Some((frame, index)) = self.chosen_rows(value) {
            return self.frame_rows(place, frame, index, node);
        }
        if let Some(frame) = self.sorted_frame(value) {
            return self.frame_sort(place, frame, value, node);
        }
        let kept = !self.is_made_here(value);
        let source = if kept {
            self.borrow(value)
        } else {
            self.held_frame(value)
        };
        let mut chosen = Vec::with_capacity(picked.len());
        for column in picked {
            let Some(position) = position(columns.iter().map(|from| &from.name), &column.name)
            else {
                return self.unsupported(node, "this column of a `DataFrame`");
            };
            let stored = erase(self.db, column.array(self.db));
            let from = source.clone().project(Projection::Field(position));
            chosen.push(if kept {
                self.column_copy(from, stored, node)
            } else {
                Operand::Move(from)
            });
        }
        self.assign(place, Rvalue::Aggregate(ty, chosen), node);
    }

    /// Whether the frame or column `value` is made where it is written, by a call or by choosing
    /// rows or columns of another frame, `df[mask]`, so that no variable, field or element holds it.
    /// `df["name"]` chooses too, but what it gives is the column itself, which the frame holds.
    pub(crate) fn is_made_here(&self, value: NodeId) -> bool {
        match self.tree.kind(value) {
            SyntaxKind::Call => true,
            SyntaxKind::Subscript => {
                let chosen = self.tree.child(value, Role::Value);
                chosen.is_some_and(|chosen| self.frame_columns(chosen).is_some())
                    && self.frame_columns(value).is_some()
            }
            _ => false,
        }
    }

    /// The frame and the mask or slice when `value` chooses rows, `df[mask]` or `df[1:9]`.
    fn chosen_rows(&self, value: NodeId) -> Option<(NodeId, NodeId)> {
        if self.tree.kind(value) != SyntaxKind::Subscript {
            return None;
        }
        let frame = self.tree.child(value, Role::Value)?;
        let index = self.tree.child(value, Role::Index)?;
        let rows = self.frame_columns(frame).is_some() && self.tree.kind(index) != SyntaxKind::List;
        rows.then_some((frame, index))
    }

    /// The frame that `value` sorts, when it is a call of `sort_values`.
    fn sorted_frame(&self, value: NodeId) -> Option<NodeId> {
        if self.tree.kind(value) != SyntaxKind::Call {
            return None;
        }
        let method = self.tree.child(value, Role::Function)?;
        let frame = self.tree.child(method, Role::Value)?;
        let name = self.tree.child(method, Role::Attribute)?;
        let sorts = self.frame_columns(frame).is_some() && self.text_of(name) == "sort_values";
        sorts.then_some(frame)
    }

    /// The frame `frame`, moved into a temporary whose columns can move out one by one. What is
    /// left of it is freed when the statement ends.
    fn held_frame(&mut self, frame: NodeId) -> Place {
        let held = self.temporary(self.ty(frame), frame);
        let moved = self.operand(frame);
        self.assign(Place::from(held), Rvalue::Use(moved), frame);
        self.drop_later(held);
        Place::from(held)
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
            let name = self.text_of(name);
            if self.is_list(value)
                && let Some(column) = kept.iter().find(|column| column.name == name)
            {
                let Some(new) = self.listed_column(value, column, value) else {
                    return;
                };
                given.push((name, value, new));
                continue;
            }
            let array = self.ty(value);
            let new = self.temporary(array, value);
            self.write(Place::from(new), array, value);
            given.push((name, value, new));
        }
        let held = self.held_frame(frame);
        let rows = self.counted_rows(frame, &held, node);
        for (name, value, new) in &mut given {
            // One value for every row becomes a column of the frame's length.
            if self.is_scalar(*value) {
                let Some(column) = kept.iter().find(|column| column.name == *name) else {
                    return self.unsupported(*value, "this column of a `DataFrame`");
                };
                self.drop_later(*new);
                let filled = self.filled_column(*new, column, rows, *value);
                let Some(filled) = filled else {
                    return;
                };
                *new = filled;
                continue;
            }
            let length = self.column_length(Place::from(*new), Some(self.local_type(*new)), *value);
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
                held.clone().project(Projection::Field(position))
            };
            result.push(Operand::Move(from));
        }
        self.assign(place.clone(), Rvalue::Aggregate(ty, result), node);
    }
}

/// The position of `name` among `names`, as the number of a tuple's item.
fn position<'a>(mut names: impl Iterator<Item = &'a String>, name: &str) -> Option<u32> {
    names
        .position(|candidate| candidate == name)
        .and_then(|position| u32::try_from(position).ok())
}
