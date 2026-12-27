//! `df.to_csv(path)`: a frame written as a CSV file (decision 0045, roadmap 3.14.4 and 3.14.12),
//! by the Baryon code in `<std>/frame_csv_write.byn`. The `frame_csv` module reads such files.
//!
//! The library knows nothing of the schema, so this module calls it in a loop over groups of
//! 65,536 rows: once for each column, which adds the column's cells of those rows to a table by
//! the column's type, and once for the group's lines, which `csv_lines` joins from the table and
//! adds to those before. So only one group's cells take memory at a time. `csv_write` then writes
//! the header and the lines, and only this last call can fail.

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{
    Argument, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue, TerminatorKind,
};
use syntax::NodeId;
use types::{Column, Float, Primitive, Type, TypeKind};

/// A call that adds a column's cells to a table: the library function, its type arguments, and its
/// arguments after the table and the group of rows.
type PartCall<'db> = (&'static str, Vec<Type<'db>>, Vec<Place>);

impl<'db> Builder<'db> {
    /// `frame.to_csv(path)`, which gives nothing, into `place`: the lines of the file, then the
    /// file written by the library's `csv_write`.
    ///
    /// Cost at run time: one text for each cell of 65,536 rows at a time, and the text of the
    /// whole file, held until it is written.
    pub(crate) fn frame_to_csv(&mut self, place: Place, frame: NodeId, path: NodeId, node: NodeId) {
        let Some(columns) = self.frame_columns(frame) else {
            return self.unsupported(node, "`to_csv` of a value that is not a frame");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let list = Type::new(self.db, TypeKind::List(text));
        let int = self.int_type();
        let first = match self.ty(frame).kind(self.db) {
            TypeKind::Tuple(stored) => stored.first().copied(),
            _ => None,
        };
        let stored = self.borrow(frame);
        let sep = self.csv_character(node, "sep", ",");
        let Some(missing) = self.csv_missing(&sep, node) else {
            return;
        };
        let mut calls = Vec::with_capacity(columns.len());
        let mut names = Vec::with_capacity(columns.len());
        let Some(chosen) = self.csv_chosen(columns, node) else {
            return self.unsupported(node, "`to_csv` of a column the frame lacks");
        };
        for (position, column) in chosen {
            let at = stored.clone().project(Projection::Field(position));
            let (element, optional) = match column.element.kind(self.db) {
                TypeKind::Optional(value) => (*value, true),
                _ => (column.element, false),
            };
            let mut given = if optional {
                [VALUES, VALIDITY]
                    .map(|part| at.clone().project(Projection::Field(part)))
                    .to_vec()
            } else {
                vec![at]
            };
            // A cell of NaN or of `None` is the text for a missing value.
            if optional
                || matches!(
                    element.kind(self.db),
                    TypeKind::Primitive(Primitive::Float(_))
                )
            {
                given.push(missing.clone());
            }
            // Text is quoted where it holds the separator, so its cells need it.
            if matches!(element.kind(self.db), TypeKind::Str) {
                given.push(sep.clone());
            }
            let (function, types) = match (element.kind(self.db), optional) {
                (TypeKind::Str, false) => ("csv_text_part", Vec::new()),
                (TypeKind::Str, true) => ("csv_optional_text_part", Vec::new()),
                (TypeKind::Primitive(Primitive::Float(Float::F64)), false) => {
                    ("csv_float_part", Vec::new())
                }
                (TypeKind::Primitive(Primitive::Float(Float::F64)), true) => {
                    ("csv_optional_float_part", Vec::new())
                }
                (TypeKind::Primitive(Primitive::Float(Float::F32)), false) => {
                    ("csv_single_part", Vec::new())
                }
                (TypeKind::Primitive(Primitive::Float(Float::F32)), true) => {
                    ("csv_optional_single_part", Vec::new())
                }
                (TypeKind::Struct(_), _) => {
                    // How a moment is written depends on every moment of the column.
                    let whole = given.clone();
                    let Some(form) =
                        self.frame_call("csv_moment_form", Vec::new(), whole, int, node)
                    else {
                        return;
                    };
                    given.push(Place::from(form));
                    ("csv_moment_part", Vec::new())
                }
                (_, false) => ("csv_plain_part", vec![element]),
                (_, true) => ("csv_optional_plain_part", vec![element]),
            };
            calls.push((function, types, given));
            names.push(Operand::Constant(Constant {
                ty: text,
                value: ConstantValue::Str(column.name.clone()),
            }));
        }
        let headings = self.temporary(list, node);
        self.assign(Place::from(headings), Rvalue::Aggregate(list, names), node);
        self.drop_later(headings);
        let rows = stored.project(Projection::Field(0));
        let rows = self.column_length(rows, first, node);
        let rows = Place::from(self.held(int, rows, node));
        let Some(lines) = self.csv_lines(&calls, (&rows, &sep), node) else {
            return;
        };
        let path = self.borrow(path);
        let header = self.csv_header(node);
        let given = [path, Place::from(headings), Place::from(lines), sep, header];
        let given = given.into_iter().map(Argument::Borrow).collect();
        self.csv_call("csv_write", given, place, node);
    }

    /// The lines of a CSV file of `rows` rows split by `sep`, as a list of texts that the caller's
    /// scope drops: for each group of rows, `calls` adds each column's cells to a table, by the
    /// library function, its type arguments and its arguments, and `csv_lines` joins them.
    fn csv_lines(
        &mut self,
        calls: &[PartCall<'db>],
        (rows, sep): (&Place, &Place),
        node: NodeId,
    ) -> Option<Local> {
        let text = Type::new(self.db, TypeKind::Str);
        let list = Type::new(self.db, TypeKind::List(text));
        let part = Type::new(self.db, TypeKind::List(list));
        let table = Type::new(self.db, TypeKind::List(part));
        let int = self.int_type();
        let groups = self.frame_call("csv_groups", Vec::new(), vec![rows.clone()], int, node)?;
        let table = self.frame_call("csv_table", Vec::new(), Vec::new(), table, node)?;
        self.drop_later(table);
        let lines = self.temporary(list, node);
        self.assign(
            Place::from(lines),
            Rvalue::Aggregate(list, Vec::new()),
            node,
        );
        self.drop_later(lines);
        let grown = |place: Local| Argument::InOut(Place::from(place));
        let lent = |places: &[Place]| places.iter().cloned().map(Argument::Borrow).collect();
        let mut called = true;
        self.counted_loop(
            node,
            (node, groups),
            &mut |builder, group| {
                let group = Argument::Borrow(Place::from(group));
                for (function, types, given) in calls {
                    let mut arguments = vec![grown(table), group.clone()];
                    let given: Vec<_> = lent(given);
                    arguments.extend(given);
                    called &= builder.csv_add(function, types.clone(), arguments, node);
                }
                let mut arguments = vec![grown(table), grown(lines), group];
                let given: Vec<_> = lent(&[rows.clone(), sep.clone()]);
                arguments.extend(given);
                called &= builder.csv_add("csv_lines", Vec::new(), arguments, node);
            },
            &mut |builder, next, _| builder.terminate(TerminatorKind::Goto(next), node),
        );
        called.then_some(lines)
    }

    /// A call of the library function `name`, which gives nothing, with the type
    /// arguments `types`.
    fn csv_add(
        &mut self,
        name: &str,
        types: Vec<Type<'db>>,
        arguments: Vec<Argument<'db>>,
        node: NodeId,
    ) -> bool {
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.csv_call_of(name, types, arguments, Place::from(nothing), node)
    }

    /// The columns the call `node` of `to_csv` writes, of the frame's `columns`, each with
    /// its position in the tuple that stores the frame: the ones `columns=` lists by name,
    /// in its order, and all of them without it. `None` when a name is no column, which
    /// the checker has refused.
    fn csv_chosen(
        &self,
        columns: &'db [Column<'db>],
        node: NodeId,
    ) -> Option<Vec<(u32, &'db Column<'db>)>> {
        let Some(listed) = self.keyword_of(node, "columns") else {
            return Some((0..).zip(columns).collect());
        };
        self.listed(listed)
            .into_iter()
            .map(|name| self.named_column(columns, name))
            .collect()
    }

    /// The place of the `bool` that says whether the call `node` of `to_csv` writes the
    /// header row: what `header=` gives, and true without it.
    fn csv_header(&mut self, node: NodeId) -> Place {
        if let Some(written) = self.keyword_of(node, "header") {
            return self.borrow(written);
        }
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let written = Operand::Constant(Constant {
            ty: boolean,
            value: ConstantValue::Bool(true),
        });
        Place::from(self.held(boolean, written, node))
    }

    /// The place of the cell that the call `node` of `to_csv` writes for a missing value, in
    /// a file split by `sep`: what `na_rep=` gives, quoted by the library's `csv_missing`
    /// where it must be, and an empty text without it. `None` after reporting that the
    /// library is missing.
    fn csv_missing(&mut self, sep: &Place, node: NodeId) -> Option<Place> {
        let text = Type::new(self.db, TypeKind::Str);
        let Some(written) = self.keyword_of(node, "na_rep") else {
            let empty = Operand::Constant(Constant {
                ty: text,
                value: ConstantValue::Str(String::new()),
            });
            return Some(Place::from(self.held(text, empty, node)));
        };
        let given = vec![self.borrow(written), sep.clone()];
        let cell = self.frame_call("csv_missing", Vec::new(), given, text, node)?;
        self.drop_later(cell);
        Some(Place::from(cell))
    }
}
