//! The columns of a CSV file that are read ahead, while the file's cells are found (roadmap 3.14.11
//! and 3.14.18).
//!
//! `DataFrame.read_csv` finds the cells of a file and then reads each column's cells (the
//! `frame_csv` module). For a column of numbers and one of text the two are one pass over the
//! file's bytes: this module tells `csv_cells` of `<std>/frame_csv.byn` which columns those are.
//! Each part of the file then has its rows of the column in arrays of its own, and the functions of
//! `<std>/frame_csv_ready.byn` put them together, one part on each core at a time, in the loop that
//! `built_in_blocks` of the `frame_choice` module makes.
//!
//! In a file with a cell that is no number of its column nothing is read ahead, and each column is
//! read as any other, which raises the error. Which of the two it is, `csv_was_ready` says when the
//! program runs, so both are built.

use crate::builder::Builder;
use crate::dates::Dated;
use crate::frames::erase;
use mir::{Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Float, Integer, Primitive, Type, TypeKind};

/// What the columns read ahead of one `read_csv` share.
#[derive(Clone, Copy)]
pub(crate) struct ReadAhead {
    /// What `csv_cells` gave: a tuple whose first two are the file's bytes and the bounds of the
    /// cells only found, and whose last three are the arrays of the parts.
    cells: Local,
    /// Whether the file was read ahead, a `bool`.
    ready: Local,
    /// The first row of each part, as `csv_first_rows` gives them.
    firsts: Local,
}

/// Where the arrays of a file's parts are in what `csv_cells` gives: those of whole numbers and
/// places, of floats, and of the bytes of text.
const WHOLES: u32 = 2;
/// See [`WHOLES`].
const FLOATS: u32 = 3;
/// See [`WHOLES`].
const TEXTS: u32 = 4;

impl<'db> Builder<'db> {
    /// The letter that asks `csv_cells` to read `column` ahead, while it finds the file's cells
    /// (roadmap 3.14.11), and the function that then puts a part's rows of it in their places,
    /// empty for a column of text, which has two. `None` for a type it does not read so, one of
    /// numbers that may hold `None` included, and when the call `node` says that numbers are
    /// written with marks, which `csv_plain_numbers` takes out first.
    pub(crate) fn csv_ahead(
        &self,
        column: &Column<'db>,
        node: NodeId,
    ) -> Option<(char, &'static str)> {
        if ["thousands", "decimal"]
            .iter()
            .any(|name| self.keyword_of(node, name).is_some())
        {
            return None;
        }
        let primitive = match column.element.kind(self.db) {
            TypeKind::Str => return Some(('s', "")),
            TypeKind::Optional(value) if matches!(value.kind(self.db), TypeKind::Str) => {
                return Some(('s', ""));
            }
            TypeKind::Primitive(primitive) => primitive,
            _ if self.dated(column.element) == Some(Dated::Moment) => {
                return Some(('t', "csv_moment_block"));
            }
            _ => return None,
        };
        Some(match primitive {
            Primitive::Float(Float::F64) => ('f', "csv_float_block"),
            Primitive::Float(Float::F32) => ('f', "csv_single_block"),
            Primitive::Integer(Integer::I64) => ('i', "csv_whole_block"),
            Primitive::Integer(Integer::I8) => ('b', "csv_i8_block"),
            Primitive::Integer(Integer::I16) => ('h', "csv_i16_block"),
            Primitive::Integer(Integer::I32) => ('j', "csv_i32_block"),
            Primitive::Integer(Integer::U8) => ('B', "csv_u8_block"),
            Primitive::Integer(Integer::U16) => ('H', "csv_u16_block"),
            Primitive::Integer(Integer::U32) => ('J', "csv_u32_block"),
            Primitive::Integer(Integer::U64) | Primitive::Bool | Primitive::Complex(_) => {
                return None;
            }
        })
    }

    /// What the columns read ahead share, from the `cells` that `csv_cells` gave. `None` after
    /// reporting that the library is missing.
    pub(crate) fn csv_read_ahead(&mut self, cells: Local, node: NodeId) -> Option<ReadAhead> {
        let wholes = vec![Place::from(cells).project(Projection::Field(WHOLES))];
        let boolean = self.boolean_type();
        let ready = self.frame_call("csv_was_ready", Vec::new(), wholes.clone(), boolean, node)?;
        let positions = self.array_of(self.int_type());
        let firsts = self.frame_call("csv_first_rows", Vec::new(), wholes, positions, node)?;
        self.drop_later(firsts);
        Some(ReadAhead {
            cells,
            ready,
            firsts,
        })
    }

    /// `csv_column` for a column that `csv_cells` was asked to read ahead, which the library's
    /// function `fill` puts together from the parts `ahead` holds, when there are any.
    pub(crate) fn csv_ready_column(
        &mut self,
        ahead: ReadAhead,
        at: (Place, Place),
        (label, column, fill): (Place, &Column<'db>, &str),
        node: NodeId,
    ) -> Option<Local> {
        let returns = match column.element.kind(self.db) {
            TypeKind::Str => erase(self.db, Type::new(self.db, TypeKind::TextArray)),
            TypeKind::Optional(_) => erase(self.db, column.array(self.db)),
            _ => self.array_of(column.element),
        };
        let position = at.0.clone();
        let ready = if fill == "csv_moment_block" {
            // Dates in a rare form are read later, in a file whose other columns are read ahead.
            let wholes = Place::from(ahead.cells).project(Projection::Field(WHOLES));
            let boolean = self.boolean_type();
            let given = vec![wholes, position.clone()];
            self.frame_call("csv_was_dated", Vec::new(), given, boolean, node)?
        } else {
            ahead.ready
        };
        self.either(
            Operand::Copy(Place::from(ready)),
            returns,
            node,
            |builder| {
                if fill.is_empty() {
                    return builder.csv_ready_text(ahead, position, column, node);
                }
                let mut read = builder.csv_pieces(ahead, WHOLES, position);
                if ["csv_float_block", "csv_single_block"].contains(&fill) {
                    read.insert(0, builder.csv_part_arrays(ahead, FLOATS));
                }
                let element = column.element;
                builder.built_in_blocks(element, (fill, Vec::new()), read, ahead.firsts, node)
            },
            |builder| builder.csv_column(ahead.cells, at, (label, column), node),
        )
    }

    /// The column of text `position` of the file whose parts `ahead` holds, of `column`'s type, as
    /// the frame stores it: the bytes and the offsets of a text array, and beside it the validity
    /// bitmap when it may hold `None`.
    fn csv_ready_text(
        &mut self,
        ahead: ReadAhead,
        position: Place,
        column: &Column<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let int = self.int_type();
        let positions = self.array_of(int);
        let wholes = Place::from(ahead.cells).project(Projection::Field(WHOLES));
        self.enter();
        let given = vec![wholes.clone(), position.clone()];
        let bytes = self.frame_call("csv_first_bytes", Vec::new(), given, positions, node)?;
        self.drop_later(bytes);
        let ends = self.frame_call("csv_first_ends", Vec::new(), vec![wholes], positions, node)?;
        self.drop_later(ends);
        let mut read = self.csv_pieces(ahead, WHOLES, position.clone());
        read.push((Place::from(bytes), positions));
        let offsets = self.built_in_blocks(int, ("csv_end_block", Vec::new()), read, ends, node)?;
        let mut read = self.csv_pieces(ahead, WHOLES, position);
        read.insert(0, self.csv_part_arrays(ahead, TEXTS));
        let letter = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        );
        let data =
            self.built_in_blocks(letter, ("csv_byte_block", Vec::new()), read, bytes, node)?;
        self.leave(node);
        let optional = matches!(column.element.kind(self.db), TypeKind::Optional(_));
        let bits = if optional {
            let given = vec![Place::from(offsets)];
            Some(self.frame_call(
                "csv_text_validity",
                Vec::new(),
                given,
                self.bitmap_type(),
                node,
            )?)
        } else {
            None
        };
        let text = erase(self.db, Type::new(self.db, TypeKind::TextArray));
        let values = self.csv_joined(text, [data, offsets], node);
        match bits {
            Some(bits) => {
                let whole = erase(self.db, column.array(self.db));
                Some(self.csv_joined(whole, [values, bits], node))
            }
            None => Some(values),
        }
    }

    /// The value of type `ty` that holds the two `parts`, which move into it.
    fn csv_joined(&mut self, ty: Type<'db>, parts: [Local; 2], node: NodeId) -> Local {
        let parts = parts.map(|part| Operand::Move(Place::from(part)));
        let joined = self.temporary(ty, node);
        self.assign(
            Place::from(joined),
            Rvalue::Aggregate(ty, parts.to_vec()),
            node,
        );
        joined
    }

    /// The arrays of the parts at `field` of what `csv_cells` gave, one of [`WHOLES`], [`FLOATS`]
    /// and [`TEXTS`], with their type.
    fn csv_part_arrays(&self, ahead: ReadAhead, field: u32) -> (Place, Type<'db>) {
        let place = Place::from(ahead.cells).project(Projection::Field(field));
        (place, self.csv_part_types()[field as usize - 2])
    }

    /// [`csv_part_arrays`](Self::csv_part_arrays) and which wanted column is asked for.
    fn csv_pieces(&self, ahead: ReadAhead, field: u32, position: Place) -> Vec<(Place, Type<'db>)> {
        vec![
            self.csv_part_arrays(ahead, field),
            (position, self.int_type()),
        ]
    }

    /// The types of the last three things that `csv_cells` gives, the lists of the parts' arrays
    /// that `<std>/frame_csv_pieces.byn` describes.
    pub(crate) fn csv_part_types(&self) -> [Type<'db>; 3] {
        let float = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        [
            self.array_of(self.int_type()),
            self.array_of(float),
            self.bitmap_type(),
        ]
        .map(|array| Type::new(self.db, TypeKind::List(array)))
    }
}
