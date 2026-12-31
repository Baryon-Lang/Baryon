//! CSV files read into a frame and written from one (decision 0045, roadmap 3.14.4):
//! `DataFrame.read_csv(path)` and `df.to_csv(path)`, each with `sep=` for the character
//! between fields, with `na_values=` and `na_rep=` for how a missing value is spelled,
//! `read_csv` with `skiprows=` and `nrows=` for the part of the file to read and with
//! `columns=` for a column whose name in the file is not its field's, and `to_csv`
//! with `header=` and `columns=` for the part of the frame to write (roadmap 3.14.4.2).
//!
//! The reader is Baryon code in `<std>/frame_csv.byn`, which knows nothing of the schema, so
//! this module calls it once for the file and once or more for each column the checker
//! found in the frame's type:
//!
//! 1. `csv_cells(path, names, sep, missing, skip, limit, comment, ahead)` reads the file and finds
//!    the cells of the columns `names`, after `skiprows=` lines and for `nrows=` rows at most.
//!    `ahead` names the columns of text and of numbers without `None` that it reads as it finds
//!    them (roadmap 3.14.11), which the functions of `<std>/frame_csv_ready.byn` then put
//!    together (the `csv_ahead` module).
//! 2. For any other column of numbers or `bool`s, `csv_floats`, `csv_integers` or `csv_bools` reads
//!    its cells, or the function of a narrower number type in `<std>/frame_csv_types.byn`.
//!    With `thousands=` or `decimal=`, `csv_plain_numbers` first writes the cells of a column
//!    of numbers in the form these read (the `csv_marks` module).
//!    For a column of `str`, `csv_text_offsets` and `csv_text_bytes` give the two buffers of
//!    a text array. For a column that may hold `None`, `csv_validity` gives the bitmap that
//!    goes beside the values.
//! 3. The columns move into the frame's tuple.
//!
//! The first two steps can fail, so each call has the error edge of the `read_csv` call. A
//! column that is built stays an owning temporary until the last call that can fail has
//! returned, so an error in a later column frees the earlier ones.
//!
//! `to_csv` goes the other way, in the `frame_csv_write` module.

use crate::builder::Builder;
use crate::dates::Dated;
use crate::frames::erase;
use mir::{Argument, Callee, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Column, Float, Integer, Primitive, Type, TypeDb, TypeKind};

/// The function of the library that reads a column of numbers or `bool`s whose elements are
/// `element`s from a CSV file: one for each type, since each checks its own range. `None`
/// for a type the reader does not have, which the checker has refused.
fn reader<'db>(db: &'db dyn TypeDb, element: Type<'db>) -> Option<&'static str> {
    let TypeKind::Primitive(primitive) = element.kind(db) else {
        return None;
    };
    Some(match primitive {
        Primitive::Bool => "csv_bools",
        Primitive::Float(Float::F64) => "csv_floats",
        Primitive::Float(Float::F32) => "csv_f32",
        Primitive::Integer(Integer::I8) => "csv_i8",
        Primitive::Integer(Integer::I16) => "csv_i16",
        Primitive::Integer(Integer::I32) => "csv_i32",
        Primitive::Integer(Integer::I64) => "csv_integers",
        Primitive::Integer(Integer::U8) => "csv_u8",
        Primitive::Integer(Integer::U16) => "csv_u16",
        Primitive::Integer(Integer::U32) => "csv_u32",
        Primitive::Integer(Integer::U64) => "csv_u64",
        Primitive::Complex(_) => return None,
    })
}

impl<'db> Builder<'db> {
    /// `DataFrame.read_csv(path)` into `place`, the frame's type being the call's own, which
    /// the checker took from the context.
    pub(crate) fn frame_read_csv(&mut self, place: Place, path: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let Some(columns) = self.frame_columns(node) else {
            return self.unsupported(node, "`DataFrame.read_csv` without the frame's type");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let int = self.int_type();
        let list = |item| Type::new(self.db, TypeKind::List(item));
        let names = self.temporary(list(text), node);
        self.drop_later(names);
        let renamed = self.renamed_columns(node);
        let mut written = Vec::with_capacity(columns.len());
        for column in columns {
            let Some(name) = self.name_in_file(column, &renamed, node) else {
                return;
            };
            written.push(name);
        }
        let written = Rvalue::Aggregate(list(text), written);
        self.assign(Place::from(names), written, node);
        let mut found = vec![self.bitmap_type(), self.csv_bounds_type()];
        found.extend(self.csv_part_types());
        let cells = self.temporary(Type::new(self.db, TypeKind::Tuple(found)), node);
        let path = self.borrow(path);
        let sep = self.csv_character(node, "sep", ",");
        let comment = self.csv_character(node, "comment", "");
        let Some(missing) = self.csv_spellings(node) else {
            return;
        };
        let skip = self.csv_count(node, "skiprows", 0);
        let limit = self.csv_count(node, "nrows", i128::from(i64::MAX));
        let wanted = Place::from(names);
        let ahead: String = columns
            .iter()
            .map(|column| {
                self.csv_ahead(column, node)
                    .map_or('-', |(letter, _)| letter)
            })
            .collect();
        let some = ahead.contains(|letter| letter != '-');
        let ahead = self.csv_text(&ahead, node);
        let given = [path, wanted, sep, missing, skip, limit, comment, ahead];
        let given = given.into_iter().map(Argument::Borrow).collect();
        if !self.csv_call("csv_cells", given, Place::from(cells), node) {
            return;
        }
        self.drop_later(cells);
        let read_ahead = if some {
            let Some(shared) = self.csv_read_ahead(cells, node) else {
                return;
            };
            Some(shared)
        } else {
            None
        };
        let count = i128::try_from(columns.len()).unwrap_or(i128::MAX);
        let count = Operand::Constant(Constant::integer(int, count));
        let count = Place::from(self.held(int, count, node));
        // The columns are owning temporaries of this scope while a later one may fail, and
        // the frame's once none can.
        self.enter();
        let mut built = Vec::with_capacity(columns.len());
        for (position, column) in (0_i128..).zip(columns) {
            let position = Operand::Constant(Constant::integer(int, position));
            let position = self.held(int, position, node);
            let label = Place::from(names).project(Projection::Index(vec![position]));
            let at = (Place::from(position), count.clone());
            let built_ahead = read_ahead.zip(self.csv_ahead(column, node));
            let Some(column) = (match built_ahead {
                Some((shared, (_, fill))) => {
                    self.csv_ready_column(shared, at, (label, column, fill), node)
                }
                None => self.csv_column(cells, at, (label, column), node),
            }) else {
                self.forget();
                return;
            };
            self.drop_later(column);
            built.push(Operand::Move(Place::from(column)));
        }
        self.forget();
        self.assign(place, Rvalue::Aggregate(ty, built), node);
    }

    /// The type of the bounds of a file's cells, `Array[i64, 2]`, as
    /// `<std>/frame_csv_parts.byn` lays them out.
    pub(crate) fn csv_bounds_type(&self) -> Type<'db> {
        let element = self.int_type();
        Type::new(self.db, TypeKind::Array { element, rank: 2 })
    }

    /// One column of the file whose cells `cells` holds, as the frame stores it: the column
    /// at `at.0` of the `at.1` columns asked for, of `column`'s type and named, for an error, by
    /// the text at `label`. `None` after reporting a type the reader does not have, which the
    /// checker has refused. `cells` holds the file's bytes and the bounds of its cells first, as
    /// `csv_cells` and `ecsv_cells` give them.
    pub(crate) fn csv_column(
        &mut self,
        cells: Local,
        at: (Place, Place),
        (label, column): (Place, &Column<'db>),
        node: NodeId,
    ) -> Option<Local> {
        let data = Place::from(cells).project(Projection::Field(0));
        let bounds = Place::from(cells).project(Projection::Field(1));
        let (element, optional) = match column.element.kind(self.db) {
            TypeKind::Optional(value) => (*value, true),
            _ => (column.element, false),
        };
        let places = vec![bounds.clone(), at.0, at.1];
        let values = if matches!(element.kind(self.db), TypeKind::Str) {
            let kind = self.array_of(self.int_type());
            let offsets =
                self.frame_call("csv_text_offsets", Vec::new(), places.clone(), kind, node)?;
            let mut given = vec![data, bounds.clone(), Place::from(offsets)];
            given.extend(places.iter().skip(1).cloned());
            let bytes = self.frame_call(
                "csv_text_bytes",
                Vec::new(),
                given,
                self.bitmap_type(),
                node,
            )?;
            let stored = erase(self.db, Type::new(self.db, TypeKind::TextArray));
            let parts = [bytes, offsets].map(|part| Operand::Move(Place::from(part)));
            let values = self.temporary(stored, node);
            let parts = Rvalue::Aggregate(stored, parts.to_vec());
            self.assign(Place::from(values), parts, node);
            values
        } else {
            let dated = self.dated(element) == Some(Dated::Moment);
            let function = reader(self.db, element).or(dated.then_some("csv_moments"));
            let Some(function) = function else {
                self.unsupported(node, "`DataFrame.read_csv` of a column of this type");
                return None;
            };
            let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
            let gaps = Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(optional),
            });
            let gaps = Place::from(self.held(boolean, gaps, node));
            // What `csv_numbers` makes is dropped once the column is read.
            self.enter();
            let read = (places[1].clone(), places[2].clone());
            let read = self.csv_numbers(cells, read, (label.clone(), element), node)?;
            let mut given = read.to_vec();
            given.extend([gaps, label]);
            let given = given.into_iter().map(Argument::Borrow).collect();
            let values = self.temporary(self.array_of(element), node);
            let called = self.csv_call(function, given, Place::from(values), node);
            self.leave(node);
            if !called {
                return None;
            }
            values
        };
        if !optional {
            return Some(values);
        }
        let bits = self.frame_call("csv_validity", Vec::new(), places, self.bitmap_type(), node)?;
        let stored = erase(self.db, column.array(self.db));
        let parts = [values, bits].map(|part| Operand::Move(Place::from(part)));
        let whole = self.temporary(stored, node);
        self.assign(
            Place::from(whole),
            Rvalue::Aggregate(stored, parts.to_vec()),
            node,
        );
        Some(whole)
    }

    /// The place of the character that the call `node` of `read_csv` or `to_csv` gives as the
    /// keyword `name`, `sep`, `comment`, `thousands` or `decimal`, which the checker has seen
    /// written out, and of the text `without` when it is not written.
    pub(crate) fn csv_character(&mut self, node: NodeId, name: &str, without: &str) -> Place {
        if let Some(written) = self.keyword_of(node, name) {
            return self.borrow(written);
        }
        self.csv_text(without, node)
    }

    /// The place of the constant `text`, held for the call `node`.
    pub(crate) fn csv_text(&mut self, text: &str, node: NodeId) -> Place {
        let ty = Type::new(self.db, TypeKind::Str);
        let text = Operand::Constant(Constant {
            ty,
            value: ConstantValue::Str(text.to_owned()),
        });
        Place::from(self.held(ty, text, node))
    }

    /// The place of the list of texts that the call `node` of `read_csv` reads as missing
    /// cells, besides the empty one: what `na_values=` gives, a list or one text that the
    /// library's `csv_spelling` puts in a list, and an empty list without it. `None` after
    /// reporting that the library is missing.
    fn csv_spellings(&mut self, node: NodeId) -> Option<Place> {
        let text = Type::new(self.db, TypeKind::Str);
        let list = Type::new(self.db, TypeKind::List(text));
        let Some(written) = self.keyword_of(node, "na_values") else {
            let empty = self.temporary(list, node);
            self.assign(
                Place::from(empty),
                Rvalue::Aggregate(list, Vec::new()),
                node,
            );
            self.drop_later(empty);
            return Some(Place::from(empty));
        };
        let given = self.borrow(written);
        if !matches!(self.ty(written).kind(self.db), TypeKind::Str) {
            return Some(given);
        }
        let one = self.frame_call("csv_spelling", Vec::new(), vec![given], list, node)?;
        self.drop_later(one);
        Some(Place::from(one))
    }

    /// The place of the whole number the call `node` of `read_csv` gives as the keyword
    /// `name`, `skiprows` or `nrows`, and of `without` when it is not written.
    fn csv_count(&mut self, node: NodeId, name: &str, without: i128) -> Place {
        if let Some(written) = self.keyword_of(node, name) {
            return self.borrow(written);
        }
        let int = self.int_type();
        let without = Operand::Constant(Constant::integer(int, without));
        Place::from(self.held(int, without, node))
    }

    /// Calls the function `name` of the library's files for CSV or Parquet, which can fail
    /// with the errors of the `read_csv`, `to_csv` or `read_parquet` call `node`, its result
    /// written into `result`. `false` after
    /// reporting that the library's file or the function is missing.
    pub(crate) fn csv_call(
        &mut self,
        name: &str,
        arguments: Vec<Argument<'db>>,
        result: Place,
        node: NodeId,
    ) -> bool {
        self.csv_call_of(name, Vec::new(), arguments, result, node)
    }

    /// A call of the library function `name` with the type arguments `type_arguments`.
    pub(crate) fn csv_call_of(
        &mut self,
        name: &str,
        type_arguments: Vec<Type<'db>>,
        arguments: Vec<Argument<'db>>,
        result: Place,
        node: NodeId,
    ) -> bool {
        let Some(item) = self.frame_function(name) else {
            self.unsupported(node, "a CSV file without the standard library");
            return false;
        };
        let callee = Callee::Function {
            item,
            type_arguments,
        };
        self.raising_callee(callee, arguments, result, node);
        true
    }
}
