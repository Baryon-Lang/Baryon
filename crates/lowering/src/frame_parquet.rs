//! Parquet files read into a frame and written from one (decision 0045, roadmap 3.14.6.3
//! and 3.14.6.4): `DataFrame.read_parquet(path)` and `frame.to_parquet(path)`.
//!
//! The reader is Baryon code in the library, which knows nothing of the schema, so this
//! module calls it twice for the file and once or twice for each column the checker found in
//! the frame's type:
//!
//! 1. `parquet_plan(path, names)` of `<std>/frame_parquet.byn` reads the file's metadata
//!    and plans the reading of the columns `names`.
//! 2. `parquet_columns(plan, path, names, kinds)` of `<std>/frame_parquet_ahead.byn` reads
//!    the columns on every core, each into the type its kind numbers, and gives a list of
//!    them.
//! 3. For each column, the function of that file named after the type of its field, such as
//!    `parquet_take_f64`, takes it off the list as the frame stores it, a text array as its
//!    two buffers. For a column that may hold `None`, `parquet_take_valid` gives its validity
//!    bitmap first.
//! 4. The columns move into the frame's tuple.
//!
//! The first two calls can fail, and have the error edge of the `read_parquet` call. The
//! others cannot, so no column that is taken has to be freed on the way.
//!
//! Writing goes the other way. For each column, the function of
//! `<std>/frame_parquet_put.byn` for its type, `parquet_put_f64` or
//! `parquet_put_optional_str`, gives the column's compressed chunks, and `parquet_write` of
//! `<std>/frame_parquet_write.byn` lays them out with the schema, which it is told as one
//! number for each column, its kind.

use crate::builder::Builder;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use crate::text_arrays::{BYTES, OFFSETS};
use mir::{Argument, Constant, ConstantValue, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Complex, Float, Integer, Primitive, Type, TypeDb, TypeKind};

/// The name the library's Parquet functions use for a column whose elements are `element`s,
/// `f64` in `parquet_f64`. `None` for a type the reader does not have, which the checker has
/// refused.
pub(crate) fn suffix<'db>(db: &'db dyn TypeDb, element: Type<'db>) -> Option<&'static str> {
    Some(match element.kind(db) {
        TypeKind::Str => "str",
        TypeKind::Primitive(Primitive::Bool) => "bool",
        TypeKind::Primitive(Primitive::Float(Float::F64)) => "f64",
        TypeKind::Primitive(Primitive::Float(Float::F32)) => "f32",
        TypeKind::Primitive(Primitive::Complex(Complex::C128)) => "complex128",
        TypeKind::Primitive(Primitive::Complex(Complex::C64)) => "complex64",
        TypeKind::Primitive(Primitive::Integer(integer)) => match integer {
            Integer::I8 => "i8",
            Integer::I16 => "i16",
            Integer::I32 => "i32",
            Integer::I64 => "i64",
            Integer::U8 => "u8",
            Integer::U16 => "u16",
            Integer::U32 => "u32",
            Integer::U64 => "u64",
        },
        _ => return None,
    })
}

/// The kind `<std>/frame_parquet_write.byn` numbers a column of `element`s by. `None` for a
/// type the writer does not have, which the checker has refused.
fn kind<'db>(db: &'db dyn TypeDb, element: Type<'db>) -> Option<i128> {
    Some(match element.kind(db) {
        TypeKind::Primitive(Primitive::Bool) => 0,
        TypeKind::Primitive(Primitive::Integer(integer)) => match integer {
            Integer::I8 => 1,
            Integer::I16 => 2,
            Integer::I32 => 3,
            Integer::I64 => 4,
            Integer::U8 => 5,
            Integer::U16 => 6,
            Integer::U32 => 7,
            Integer::U64 => 8,
        },
        TypeKind::Primitive(Primitive::Float(Float::F32)) => 9,
        TypeKind::Primitive(Primitive::Float(Float::F64)) => 10,
        TypeKind::Str => 11,
        _ => return None,
    })
}

impl Builder<'_> {
    /// `frame.to_parquet(path)`, which gives nothing, into `place`: each column's chunks
    /// from the library, then the file written by its `parquet_write`.
    ///
    /// Cost at run time: every column's compressed chunks are held until the file is
    /// written.
    pub(crate) fn frame_to_parquet(
        &mut self,
        place: Place,
        frame: NodeId,
        path: NodeId,
        node: NodeId,
    ) {
        let Some(columns) = self.frame_columns(frame) else {
            return self.unsupported(node, "`to_parquet` of a value that is not a frame");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let int = self.int_type();
        let list = |item| Type::new(self.db, TypeKind::List(item));
        let chunk = vec![self.bitmap_type(), list(int)];
        let chunk = Type::new(self.db, TypeKind::Tuple(chunk));
        let first = match self.ty(frame).kind(self.db) {
            TypeKind::Tuple(stored) => stored.first().copied(),
            _ => None,
        };
        let stored = self.borrow(frame);
        let mut chunks = Vec::with_capacity(columns.len());
        let mut names = Vec::with_capacity(columns.len());
        let mut kinds = Vec::with_capacity(columns.len());
        for (position, column) in (0_u32..).zip(columns) {
            let at = stored.clone().project(Projection::Field(position));
            let (element, optional) = match column.element.kind(self.db) {
                TypeKind::Optional(value) => (*value, true),
                _ => (column.element, false),
            };
            let (Some(kind), Some(name)) = (kind(self.db, element), suffix(self.db, element))
            else {
                return self.unsupported(node, "`to_parquet` of a column of this type");
            };
            let kind = if optional { kind + 100 } else { kind };
            let part = |of: &Place, part| of.clone().project(Projection::Field(part));
            let values = if optional {
                part(&at, VALUES)
            } else {
                at.clone()
            };
            let mut given = if matches!(element.kind(self.db), TypeKind::Str) {
                vec![part(&values, BYTES), part(&values, OFFSETS)]
            } else {
                vec![values]
            };
            if optional {
                given.push(part(&at, VALIDITY));
            }
            let kind = Operand::Constant(Constant::integer(int, kind));
            given.push(Place::from(self.held(int, kind.clone(), node)));
            let function = if optional {
                format!("parquet_put_optional_{name}")
            } else {
                format!("parquet_put_{name}")
            };
            let Some(encoded) = self.frame_call(&function, Vec::new(), given, chunk, node) else {
                return;
            };
            chunks.push(Operand::Move(Place::from(encoded)));
            kinds.push(kind);
            names.push(Operand::Constant(Constant {
                ty: text,
                value: ConstantValue::Str(column.name.clone()),
            }));
        }
        let mut lists = Vec::with_capacity(3);
        for (item, values) in [(text, names), (int, kinds), (chunk, chunks)] {
            let held = self.temporary(list(item), node);
            self.assign(
                Place::from(held),
                Rvalue::Aggregate(list(item), values),
                node,
            );
            self.drop_later(held);
            lists.push(Place::from(held));
        }
        let rows = stored.project(Projection::Field(0));
        let rows = self.column_length(rows, first, node);
        let rows = Place::from(self.held(int, rows, node));
        let mut given = vec![self.borrow(path)];
        given.extend(lists);
        given.push(rows);
        let given = given.into_iter().map(Argument::Borrow).collect();
        self.csv_call("parquet_write", given, place, node);
    }

    /// `DataFrame.read_parquet(path)` into `place`, the frame's type being the call's own,
    /// which the checker took from the context.
    ///
    /// Cost at run time: the library reads the file's metadata, then for each column of the
    /// frame only that column's bytes, one row group at a time, each column on a core of its
    /// own. A column of the file that the frame's type does not name is never read.
    pub(crate) fn frame_read_parquet(&mut self, place: Place, path: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let Some(columns) = self.frame_columns(node) else {
            return self.unsupported(node, "`DataFrame.read_parquet` without the frame's type");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let int = self.int_type();
        let list = |item| Type::new(self.db, TypeKind::List(item));
        let name = |name: &str| Constant {
            ty: text,
            value: ConstantValue::Str(name.to_owned()),
        };
        let mut kinds = Vec::with_capacity(columns.len());
        let mut suffixes = Vec::with_capacity(columns.len());
        for column in columns {
            let (element, optional) = match column.element.kind(self.db) {
                TypeKind::Optional(value) => (*value, true),
                _ => (column.element, false),
            };
            let (Some(kind), Some(suffix)) = (kind(self.db, element), suffix(self.db, element))
            else {
                return self.unsupported(node, "`DataFrame.read_parquet` of a column of this type");
            };
            let kind = if optional { kind + 100 } else { kind };
            kinds.push(Operand::Constant(Constant::integer(int, kind)));
            suffixes.push(suffix);
        }
        let names = self.temporary(list(text), node);
        self.drop_later(names);
        let written = columns
            .iter()
            .map(|column| Operand::Constant(name(&column.name)))
            .collect();
        let written = Rvalue::Aggregate(list(text), written);
        self.assign(Place::from(names), written, node);
        let plan = self.temporary(list(int), node);
        let path = self.borrow(path);
        let given = [path.clone(), Place::from(names)];
        let given = given.into_iter().map(Argument::Borrow).collect();
        if !self.csv_call("parquet_plan", given, Place::from(plan), node) {
            return;
        }
        self.drop_later(plan);
        let numbered = self.temporary(list(int), node);
        self.drop_later(numbered);
        let kinds = Rvalue::Aggregate(list(int), kinds);
        self.assign(Place::from(numbered), kinds, node);
        let Some(ready) = self.library_class("frame_parquet_ahead", "Ready") else {
            return self.unsupported(node, "a Parquet file without the standard library");
        };
        let made = self.temporary(list(ready), node);
        let given = [
            Place::from(plan),
            path,
            Place::from(names),
            Place::from(numbered),
        ];
        let given = given.into_iter().map(Argument::Borrow).collect();
        if !self.csv_call("parquet_columns", given, Place::from(made), node) {
            return;
        }
        self.drop_later(made);
        // Nothing below can fail, so the columns need no owner until the frame takes them.
        let mut built = Vec::with_capacity(columns.len());
        for (column, suffix) in columns.iter().zip(suffixes) {
            let stored = erase(self.db, column.array(self.db));
            let optional = matches!(column.element.kind(self.db), TypeKind::Optional(_));
            // The parts of a column that may hold `None`, in the order they are stored.
            let parts = match stored.kind(self.db) {
                TypeKind::Tuple(parts) if optional => Some((parts[0], parts[1])),
                _ => None,
            };
            let valid = parts.map(|(_, bitmap)| self.temporary(bitmap, node));
            if let Some(valid) = valid {
                let given = vec![Argument::Borrow(Place::from(made))];
                self.csv_call("parquet_take_valid", given, Place::from(valid), node);
            }
            let values = self.temporary(parts.map_or(stored, |(values, _)| values), node);
            let given = vec![Argument::InOut(Place::from(made))];
            let function = format!("parquet_take_{suffix}");
            self.csv_call(&function, given, Place::from(values), node);
            let values = Operand::Move(Place::from(values));
            built.push(match valid {
                Some(valid) => {
                    let whole = self.temporary(stored, node);
                    let both = vec![values, Operand::Move(Place::from(valid))];
                    self.assign(Place::from(whole), Rvalue::Aggregate(stored, both), node);
                    Operand::Move(Place::from(whole))
                }
                None => values,
            });
        }
        self.assign(place, Rvalue::Aggregate(ty, built), node);
    }
}
