//! `df.take(rows)`, `df.round(decimals)`, `df.equals(other)` and `df.to_string()` (roadmap
//! 4.2.6.21), the loops of `take` and `equals` in the library, `<std>/frame_everyday.byn`.

use crate::builder::Builder;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{BinaryOperator, Constant, ConstantValue, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node` of `method`, one of the four above, on the frame `frame` with the
    /// arguments `rest`, into `place`.
    pub(crate) fn everyday_method(
        &mut self,
        place: Place,
        method: &str,
        (frame, rest): (NodeId, &[NodeId]),
        node: NodeId,
    ) {
        let given = rest.first().map(|&given| self.keyword_value(given));
        match (method, given) {
            ("to_string", _) => self.frame_whole_text(place, frame, node),
            ("round", decimals) => self.frame_round(place, frame, decimals, node),
            ("take", Some(rows)) => self.frame_take(place, frame, rows, node),
            ("equals", Some(other)) => self.frame_equals(place, [frame, other], node),
            _ => self.unsupported(node, "this method of a `DataFrame`"),
        }
    }

    /// `df.to_string()`: the table as `print` writes it, with every row and column.
    ///
    /// Cost: one text for each cell, and the table, held at once.
    fn frame_whole_text(&mut self, place: Place, frame: NodeId, node: NodeId) {
        let Some(columns) = self.checked_columns(frame) else {
            return self.unsupported(node, "this frame as text");
        };
        let source = self.borrow(frame);
        let storage = self.ty(frame);
        let Some((text, made)) = self.table_text(columns, storage, (&source, true), node) else {
            return;
        };
        for local in made {
            self.drop_later(local);
        }
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(text))), node);
    }

    /// `df.take(rows)`: a new frame of the rows at the positions `rows`, a list or an array,
    /// in that order. A position the frame does not have panics.
    fn frame_take(&mut self, place: Place, frame: NodeId, rows: NodeId, node: NodeId) {
        let function = if matches!(self.ty(rows).kind(self.db), TypeKind::List(_)) {
            "listed_rows"
        } else {
            "given_rows"
        };
        let source = self.borrow(frame);
        let count = self.counted_rows(frame, &source, node);
        let rows = self.borrow(rows);
        let arguments = vec![Place::from(count), rows];
        self.taken_rows(place, frame, &source, (function, arguments), node);
    }

    /// `df.round(decimals)`: a new frame whose columns of numbers are rounded, to whole numbers
    /// when `decimals` is left out, and whose other columns are copied. Whole numbers stay as they
    /// are unless `decimals` is below 0, so their columns are copied too when it is written as a
    /// number from 0 on.
    fn frame_round(&mut self, place: Place, frame: NodeId, decimals: Option<NodeId>, node: NodeId) {
        let int = self.int_type();
        let Some(columns) = self.frame_columns(frame) else {
            return self.unsupported(node, "`round` of this frame");
        };
        let decimals = match decimals {
            Some(decimals) => self.operand_as(decimals, int),
            None => Operand::Constant(Constant::integer(int, 0)),
        };
        let keeps_whole = matches!(
            &decimals,
            Operand::Constant(Constant {
                value: ConstantValue::Integer(0..),
                ..
            })
        );
        let decimals = self.held(int, decimals, node);
        let source = self.borrow(frame);
        let mut made = Vec::with_capacity(columns.len());
        for (position, column) in (0_u32..).zip(columns) {
            let from = source.clone().project(Projection::Field(position));
            let stored = erase(self.db, column.array(self.db));
            let (element, gaps) = match *column.element.kind(self.db) {
                TypeKind::Optional(element) => (element, true),
                _ => (column.element, false),
            };
            if !self.rounds(element) || (keeps_whole && !self.is_a_float(element)) {
                made.push(self.column_copy(from, stored, node));
                continue;
            }
            let values = if gaps {
                from.clone().project(Projection::Field(VALUES))
            } else {
                from.clone()
            };
            let rounded = self.rounded_array(&values, self.array_of(element), decimals, node);
            let rounded = Operand::Move(Place::from(rounded));
            if !gaps {
                made.push(rounded);
                continue;
            }
            let bits = from.project(Projection::Field(VALIDITY));
            let bits = self.column_copy(bits, self.bitmap_type(), node);
            let whole = self.temporary(stored, node);
            let parts = Rvalue::Aggregate(stored, vec![rounded, bits]);
            self.assign(Place::from(whole), parts, node);
            made.push(Operand::Move(Place::from(whole)));
        }
        self.assign(place, Rvalue::Aggregate(self.ty(node), made), node);
    }

    /// Whether `round` changes a column of `element`s: one of floats or of whole numbers.
    fn rounds(&self, element: Type<'db>) -> bool {
        matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_) | Primitive::Integer(_))
        )
    }

    /// `df.equals(other)` of the two `frames`, which have one schema: whether every column holds
    /// the same values, a `None` equal to a `None` and a NaN to a NaN.
    ///
    /// Cost: one pass over each column, and a copy of each that may hold `None`.
    fn frame_equals(&mut self, place: Place, frames: [NodeId; 2], node: NodeId) {
        let Some(columns) = self.frame_columns(frames[0]) else {
            return self.unsupported(node, "`equals` of this frame");
        };
        let boolean = self.boolean_type();
        let sources = frames.map(|frame| self.borrow(frame));
        let counts = [0, 1].map(|at| self.counted_rows(frames[at], &sources[at], node));
        let same = Place::from(self.held_flag(true, node));
        for (position, column) in (0_u32..).zip(columns) {
            let mut sides = [0, 1].map(|at: usize| {
                let source: &Place = &sources[at];
                source.clone().project(Projection::Field(position))
            });
            let mut element = column.element;
            let mut asked = Vec::with_capacity(2);
            if let &TypeKind::Optional(inner) = element.kind(self.db) {
                element = inner;
                let [left, right] = [0, 1].map(|at: usize| {
                    let side: &Place = &sides[at];
                    side.clone().project(Projection::Field(VALIDITY))
                });
                let [count, other] = counts.map(Place::from);
                asked.push(("equal_gaps", Vec::new(), vec![left, right, count, other]));
                // What lies under a `None` is of no account, so it is made one value.
                for side in &mut sides {
                    let text = matches!(element.kind(self.db), TypeKind::Str).then(|| Constant {
                        ty: element,
                        value: ConstantValue::Str(String::new()),
                    });
                    let Some(filler) = text.or_else(|| self.filler(element)) else {
                        return self.unsupported(node, "`equals` of this column");
                    };
                    let filler = Operand::Constant(filler);
                    let Some(without) = self.none_filled(side, element, filler, node) else {
                        return;
                    };
                    let held = self.temporary(self.values_type(element), node);
                    self.assign(Place::from(held), Rvalue::Use(without), node);
                    self.drop_later(held);
                    *side = Place::from(held);
                }
            }
            let (function, types) = match element.kind(self.db) {
                TypeKind::Str => ("equal_texts", Vec::new()),
                TypeKind::Primitive(Primitive::Bool) => ("equal_flags", Vec::new()),
                _ => ("equal_numbers", vec![element]),
            };
            asked.push((function, types, sides.to_vec()));
            for (function, types, arguments) in asked {
                let Some(found) = self.frame_call(function, types, arguments, boolean, node) else {
                    return;
                };
                let both = Rvalue::Binary(
                    BinaryOperator::BitAnd,
                    Operand::Copy(same.clone()),
                    Operand::Copy(Place::from(found)),
                );
                self.assign(same.clone(), both, node);
            }
        }
        self.assign(place, Rvalue::Use(Operand::Copy(same)), node);
    }
}
