//! The columns of a CSV file whose numbers are read while their cells are found (roadmap 3.14.11).
//!
//! `DataFrame.read_csv` finds the cells of a file and then reads each column's cells (the
//! `frame_csv` module). For a column of numbers the two are one pass over the file's bytes:
//! this module tells `csv_cells` of `<std>/frame_csv.byn` which columns those are, and then asks
//! `<std>/frame_csv_ready.byn` for the numbers it found.

use crate::builder::Builder;
use mir::{Argument, Constant, ConstantValue, Local, Operand, Place, Projection};
use syntax::NodeId;
use types::{Column, Float, Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// How the library reads `column` ahead, while it finds the file's cells (roadmap 3.14.11): the
    /// letter that asks `csv_cells` for it and the function that then gives the column. `None` for
    /// a type it does not read so, one that may hold `None` included, and when the call `node`
    /// says that numbers are written with marks, which `csv_plain_numbers` takes out first.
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
        let TypeKind::Primitive(primitive) = column.element.kind(self.db) else {
            return None;
        };
        Some(match primitive {
            Primitive::Float(Float::F64) => ('f', "csv_ready_floats"),
            Primitive::Float(Float::F32) => ('f', "csv_ready_singles"),
            Primitive::Integer(Integer::I64) => ('i', "csv_ready_integers"),
            Primitive::Integer(Integer::I8) => ('b', "csv_ready_i8"),
            Primitive::Integer(Integer::I16) => ('h', "csv_ready_i16"),
            Primitive::Integer(Integer::I32) => ('j', "csv_ready_i32"),
            Primitive::Integer(Integer::U8) => ('B', "csv_ready_u8"),
            Primitive::Integer(Integer::U16) => ('H', "csv_ready_u16"),
            Primitive::Integer(Integer::U32) => ('J', "csv_ready_u32"),
            Primitive::Integer(Integer::U64) | Primitive::Bool | Primitive::Complex(_) => {
                return None;
            }
        })
    }

    /// `csv_column` for a column that `csv_cells` was asked to read ahead, which the library's
    /// function `reader` gives.
    pub(crate) fn csv_ready_column(
        &mut self,
        cells: Local,
        at: (Place, Place),
        (label, column, reader): (Place, &Column<'db>, &str),
        node: NodeId,
    ) -> Option<Local> {
        let [data, bounds, ready] =
            [0, 1, 2].map(|part| Place::from(cells).project(Projection::Field(part)));
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let gaps = Operand::Constant(Constant {
            ty: boolean,
            value: ConstantValue::Bool(false),
        });
        let gaps = Place::from(self.held(boolean, gaps, node));
        let given = [data, bounds, at.0, at.1, gaps, label, ready];
        let given = given.into_iter().map(Argument::Borrow).collect();
        let values = self.temporary(self.array_of(column.element), node);
        self.csv_call(reader, given, Place::from(values), node)
            .then_some(values)
    }

    /// The type of the floats a file's cells gave ahead, `Array[f64, 2]`, as
    /// `<std>/frame_csv_parts.byn` lays them out.
    pub(crate) fn csv_floats_type(&self) -> Type<'db> {
        let element = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        Type::new(self.db, TypeKind::Array { element, rank: 2 })
    }
}
