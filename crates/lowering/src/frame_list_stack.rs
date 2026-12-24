//! `concat(frames)` of a list the program made, `[DataFrame.read_csv(path) for path in paths]`
//! (roadmap 3.13.47): the rows of every frame of the list end to end, as a new frame.
//!
//! How many frames there are is known only when the program runs, so each column of the result is
//! allocated once, for the rows of all of them, and filled by a loop over the frames with a loop
//! over the rows inside. A list written out is stacked frame by frame instead (`frame_stack.rs`),
//! since its frames may be borrowed variables. Cost: one pass over the list for the lengths, and
//! one copy of every column.

use crate::builder::Builder;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use crate::text_arrays::{BYTES, OFFSETS};
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Integer, Primitive, Type, TypeKind};

/// A list of frames being stacked.
struct Listed<'db> {
    /// The list, borrowed.
    list: Place,
    /// How many frames it has.
    frames: Operand<'db>,
    /// The rows of all of them together.
    rows: Local,
    /// The rows of each, an array of `i64`.
    lengths: Local,
}

impl<'db> Builder<'db> {
    /// The call `node`, `concat(list)` with `list` a list of frames, into `place`. Panics when the
    /// program runs on a list of no frames, where pandas raises `ValueError`.
    pub(crate) fn frames_of_list(&mut self, place: Place, list: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let Some(columns) = self.frame_columns(node) else {
            return self.unsupported(node, "this `concat`");
        };
        let Some(listed) = self.listed_frames(list, columns, node) else {
            return;
        };
        let mut made = Vec::with_capacity(columns.len());
        for (position, column) in (0_u32..).zip(columns) {
            let whole = match column.element.kind(self.db) {
                TypeKind::Str => self.texts_of_list(&listed, &[position], node),
                TypeKind::Optional(element) => {
                    self.gaps_of_list(&listed, (position, *element), column, node)
                }
                _ => Some(self.numbers_of_list(&listed, &[position], column.element, node)),
            };
            let Some(whole) = whole else {
                return;
            };
            made.push(Operand::Move(Place::from(whole)));
        }
        self.assign(place, Rvalue::Aggregate(ty, made), node);
    }

    /// `left operator right` in a new local of type `int`.
    fn worked_out(
        &mut self,
        operator: BinaryOperator,
        left: Local,
        right: Operand<'db>,
        node: NodeId,
    ) -> Local {
        let result = self.temporary(self.int_type(), node);
        let left = Operand::Copy(Place::from(left));
        self.assign(
            Place::from(result),
            Rvalue::Binary(operator, left, right),
            node,
        );
        result
    }

    /// The list `list` of frames of the columns `columns`, borrowed and measured. `None` after a
    /// report.
    fn listed_frames(
        &mut self,
        list: NodeId,
        columns: &[Column<'db>],
        node: NodeId,
    ) -> Option<Listed<'db>> {
        let first = columns.first()?;
        let stored = erase(self.db, first.array(self.db));
        let (int, positions) = (self.int_type(), self.positions_type());
        let ty = self.ty(list);
        let source = self.borrow(list);
        let frames = self.length(&source, ty, 0, node);
        let lengths = self.temporary(positions, node);
        self.assign(
            Place::from(lengths),
            Rvalue::NewArray(positions, vec![frames.clone()]),
            node,
        );
        self.loop_nest(
            std::slice::from_ref(&frames),
            &mut Vec::new(),
            node,
            &mut |builder, frame| {
                let column = source
                    .clone()
                    .project(Projection::Index(frame.to_vec()))
                    .project(Projection::Field(0));
                let length = builder.column_length(column, Some(stored), node);
                let slot = Place::from(lengths).project(Projection::Index(frame.to_vec()));
                builder.assign(slot, Rvalue::Use(length), node);
            },
        );
        self.drop_later(lengths);
        let read = vec![Place::from(lengths)];
        let rows = self.frame_call("stacked_lengths", Vec::new(), read, int, node)?;
        Some(Listed {
            list: source,
            frames,
            rows,
            lengths,
        })
    }

    /// The part `path` of every frame of `listed`, a column of `element`s or the values of one that
    /// may hold `None`, end to end in a new array.
    fn numbers_of_list(
        &mut self,
        listed: &Listed<'db>,
        path: &[u32],
        element: Type<'db>,
        node: NodeId,
    ) -> Local {
        let array = self.array_of(element);
        let whole = self.temporary(array, node);
        let rows = vec![Operand::Copy(Place::from(listed.rows))];
        self.assign(Place::from(whole), Rvalue::NewArray(array, rows), node);
        self.each_listed_row(listed, node, &mut |builder, frame, row, at| {
            let from = part(&listed.list, frame, path).project(Projection::Index(vec![row]));
            let to = Place::from(whole).project(Projection::Index(vec![at]));
            builder.assign(to, Rvalue::Use(Operand::Copy(from)), node);
        });
        whole
    }

    /// Runs `each` for every row of every frame of `listed`, with the frame's place in the list,
    /// the row's in the frame and the row's among those of all the frames.
    fn each_listed_row(
        &mut self,
        listed: &Listed<'db>,
        node: NodeId,
        each: &mut dyn FnMut(&mut Self, Local, Local, Local),
    ) {
        let int = self.int_type();
        let before = self.temporary(int, node);
        let zero = Operand::Constant(Constant::integer(int, 0));
        self.assign(Place::from(before), Rvalue::Use(zero), node);
        let frames = [listed.frames.clone()];
        self.loop_nest(&frames, &mut Vec::new(), node, &mut |builder, frame| {
            let length = Place::from(listed.lengths).project(Projection::Index(frame.to_vec()));
            let count = builder.temporary(int, node);
            builder.assign(Place::from(count), Rvalue::Use(Operand::Copy(length)), node);
            let count = Operand::Copy(Place::from(count));
            let rows = [count.clone()];
            builder.loop_nest(&rows, &mut Vec::new(), node, &mut |builder, row| {
                let start = Operand::Copy(Place::from(before));
                let at = builder.worked_out(BinaryOperator::Add, row[0], start, node);
                each(builder, frame[0], row[0], at);
            });
            let sum = Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(Place::from(before)),
                count,
            );
            builder.assign(Place::from(before), sum, node);
        });
    }

    /// The text at the part `path` of every frame of `listed`, end to end as a new column of text.
    fn texts_of_list(&mut self, listed: &Listed<'db>, path: &[u32], node: NodeId) -> Option<Local> {
        let positions = self.positions_type();
        let int = self.int_type();
        let one = Operand::Constant(Constant::integer(int, 1));
        // The bytes of each text, which the library adds up to the offsets.
        let sizes = self.temporary(positions, node);
        let rows = vec![Operand::Copy(Place::from(listed.rows))];
        self.assign(Place::from(sizes), Rvalue::NewArray(positions, rows), node);
        self.each_listed_row(listed, node, &mut |builder, frame, row, at| {
            let offsets = part(&listed.list, frame, path).project(Projection::Field(OFFSETS));
            let next = builder.worked_out(BinaryOperator::Add, row, one.clone(), node);
            let end = builder.temporary(int, node);
            let read = offsets.clone().project(Projection::Index(vec![next]));
            builder.assign(Place::from(end), Rvalue::Use(Operand::Copy(read)), node);
            let start = Operand::Copy(offsets.project(Projection::Index(vec![row])));
            let size = builder.worked_out(BinaryOperator::Subtract, end, start, node);
            let to = Place::from(sizes).project(Projection::Index(vec![at]));
            let size = Rvalue::Use(Operand::Copy(Place::from(size)));
            builder.assign(to, size, node);
        });
        self.drop_later(sizes);
        let read = vec![Place::from(sizes)];
        let offsets = self.frame_call("text_offsets", Vec::new(), read, positions, node)?;
        let byte = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        );
        let bytes_type = self.array_of(byte);
        let total = self.temporary(int, node);
        let last = Operand::Copy(Place::from(listed.rows));
        let last = self.held(int, last, node);
        let last = Place::from(offsets).project(Projection::Index(vec![last]));
        self.assign(Place::from(total), Rvalue::Use(Operand::Copy(last)), node);
        let bytes = self.temporary(bytes_type, node);
        let shape = vec![Operand::Copy(Place::from(total))];
        self.assign(
            Place::from(bytes),
            Rvalue::NewArray(bytes_type, shape),
            node,
        );
        self.each_listed_row(listed, node, &mut |builder, frame, row, at| {
            let text = part(&listed.list, frame, path);
            let begin = builder.temporary(int, node);
            let read = text
                .clone()
                .project(Projection::Field(OFFSETS))
                .project(Projection::Index(vec![row]));
            builder.assign(Place::from(begin), Rvalue::Use(Operand::Copy(read)), node);
            let to = builder.temporary(int, node);
            let read = Place::from(offsets).project(Projection::Index(vec![at]));
            builder.assign(Place::from(to), Rvalue::Use(Operand::Copy(read)), node);
            let size = builder.temporary(int, node);
            let read = Place::from(sizes).project(Projection::Index(vec![at]));
            builder.assign(Place::from(size), Rvalue::Use(Operand::Copy(read)), node);
            let size = [Operand::Copy(Place::from(size))];
            builder.loop_nest(&size, &mut Vec::new(), node, &mut |builder, step| {
                let step = Operand::Copy(Place::from(step[0]));
                let from = builder.worked_out(BinaryOperator::Add, begin, step.clone(), node);
                let to = builder.worked_out(BinaryOperator::Add, to, step, node);
                let from = text
                    .clone()
                    .project(Projection::Field(BYTES))
                    .project(Projection::Index(vec![from]));
                let to = Place::from(bytes).project(Projection::Index(vec![to]));
                builder.assign(to, Rvalue::Use(Operand::Copy(from)), node);
            });
        });
        let stored = self.values_type(Type::new(self.db, TypeKind::Str));
        let whole = self.temporary(stored, node);
        let buffers = vec![
            Operand::Move(Place::from(bytes)),
            Operand::Move(Place::from(offsets)),
        ];
        self.assign(Place::from(whole), Rvalue::Aggregate(stored, buffers), node);
        Some(whole)
    }

    /// The column at `position` of every frame of `listed`, `column`, which may hold `None` and
    /// otherwise `element`s, end to end as a new column.
    fn gaps_of_list(
        &mut self,
        listed: &Listed<'db>,
        (position, element): (u32, Type<'db>),
        column: &Column<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let path = [position, VALUES];
        let values = if matches!(element.kind(self.db), TypeKind::Str) {
            self.texts_of_list(listed, &path, node)?
        } else {
            self.numbers_of_list(listed, &path, element, node)
        };
        // One byte for each row that says whether its value is there, packed by the library.
        let int = self.int_type();
        let positions = self.positions_type();
        let marks = self.temporary(positions, node);
        let rows = vec![Operand::Copy(Place::from(listed.rows))];
        self.assign(Place::from(marks), Rvalue::NewArray(positions, rows), node);
        let whole = |value| Operand::Constant(Constant::integer(int, value));
        self.each_listed_row(listed, node, &mut |builder, frame, row, at| {
            let eighth = builder.worked_out(BinaryOperator::ShiftRight, row, whole(3), node);
            let bit = builder.worked_out(BinaryOperator::BitAnd, row, whole(7), node);
            let bits = part(&listed.list, frame, &[position, VALIDITY]);
            let bits = bits.project(Projection::Index(vec![eighth]));
            let byte = builder.temporary(int, node);
            let read = Rvalue::Convert(Operand::Copy(bits), int);
            builder.assign(Place::from(byte), read, node);
            let bit = Operand::Copy(Place::from(bit));
            let moved = builder.worked_out(BinaryOperator::ShiftRight, byte, bit, node);
            let mark = builder.worked_out(BinaryOperator::BitAnd, moved, whole(1), node);
            let to = Place::from(marks).project(Projection::Index(vec![at]));
            let mark = Rvalue::Use(Operand::Copy(Place::from(mark)));
            builder.assign(to, mark, node);
        });
        self.drop_later(marks);
        let read = vec![Place::from(marks)];
        let bitmap = self.bitmap_type();
        let bits = self.frame_call("packed_marks", Vec::new(), read, bitmap, node)?;
        let stored = erase(self.db, column.array(self.db));
        let made = self.temporary(stored, node);
        let parts = vec![
            Operand::Move(Place::from(values)),
            Operand::Move(Place::from(bits)),
        ];
        self.assign(Place::from(made), Rvalue::Aggregate(stored, parts), node);
        Some(made)
    }
}

/// The part `path`, a column's position and then a field of how it is stored, of the frame at
/// `frame` in the list of frames `list`.
fn part(list: &Place, frame: Local, path: &[u32]) -> Place {
    let frame = list.clone().project(Projection::Index(vec![frame]));
    path.iter().fold(frame, |place, &field| {
        place.project(Projection::Field(field))
    })
}
