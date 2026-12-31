//! CSV files read into a frame and written from one (decision 0045, roadmap 3.14.4):
//! `DataFrame.read_csv(path)` and `df.to_csv(path)`.
//!
//! A compiled program cannot learn a file's columns when it runs, so the schema comes from
//! the context, as the rank of `Array.loadtxt` does (decision 0043):
//!
//! ```text
//! trades: DataFrame[Trade] = DataFrame.read_csv("trades.csv")
//! ```
//!
//! The file's header names its columns; each column of the schema is read from the column
//! of that name, wherever it stands, and columns the schema does not name are skipped. A
//! column of floats, of whole numbers, of `bool` or of `str` is read, and one of those that
//! may be `None`, where an empty cell is `None`. The call can fail with `OSError`, when the
//! file cannot be read, and with `ValueError`, when the header lacks a column or a cell is
//! not a value of its column's type.
//!
//! `df.to_csv(path)` writes a frame as such a file, the bytes
//! `pandas.DataFrame.to_csv(path, index=False)` writes: a frame has no row index (decision
//! 0045), so no index column is written. It can fail with `OSError`.
//!
//! Each takes the path and `sep=`, the character between fields; `read_csv` takes
//! `na_values=`, more cells to read as missing, `nrows=`, `skiprows=`, `comment=`,
//! `thousands=` and `decimal=`, and `to_csv` takes
//! `na_rep=`, the text to write for a missing value, `header=` and `columns=` (roadmap
//! 3.14.4.2). Every other keyword pandas has is an error that names it, never silently
//! ignored.

use super::calls::Arguments;
use super::{Body, pandas_names, relations};
use crate::frames::ColumnClass;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Integer, Key, Primitive, Type, TypeKind};

/// How a call is written, for the hints.
const EXAMPLE: &str = "for example `trades: DataFrame[Trade] = DataFrame.read_csv(\"trades.csv\")`";

/// What a plain file is read into, for the hint of an error about a column of another type.
pub(super) const PLAIN_READ: &str = "a column of floats, of whole numbers, of `bool` or of `str` \
    is read, and one of those that may be `None`";
/// What a FITS table is read into, for the hint of an error about a column of another type.
pub(super) const TABLE_READ: &str = "a column of floats, of whole numbers, of complex numbers, of \
    `bool` or of `str` is read, and one of those that may be `None`";
/// What a FITS table is written from, for the hint of an error about a column of another type.
pub(super) const TABLE_WRITTEN: &str = "a column of floats, of whole numbers, of complex numbers, \
    of `bool` or of `str` is written, and one of those that may be `None`";
/// What a plain file is written from, for the hint of an error about a column of another type.
pub(super) const PLAIN_WRITTEN: &str = "a column of floats, of whole numbers, of `bool` or of \
    `str` is written, and one of those that may be `None`";

impl<'db> Body<'db> {
    /// The call `node` of `DataFrame.name(...)`, a function found on the built-in name
    /// `DataFrame`: `read_csv` here, and `read_parquet` in its own module. `expected` is the
    /// type the context needs.
    pub(super) fn frame_function(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        if name == "read_parquet" {
            return self.read_parquet(node, arguments, expected);
        }
        if name != "read_csv" {
            self.untyped(arguments);
            let message = format!("`DataFrame` has no function `{name}`");
            let hint = pandas_names::function_note(name).unwrap_or(
                "a frame is made with `DataFrame({...})`, `DataFrame(rows)`, \
                 `DataFrame.read_csv(path)` or `DataFrame.read_parquet(path)`",
            );
            return self
                .lowerer
                .error(node, &message, "not defined", Some(hint));
        }
        let &[path] = arguments.positional.as_slice() else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`DataFrame.read_csv` takes the path of the file",
                "wrong arguments",
                Some(EXAMPLE),
            );
        };
        let frame = expected.filter(|ty| matches!(ty.kind(self.db), TypeKind::DataFrame { .. }));
        // The path is checked before the keywords, as the call computes it first (roadmap
        // 1.9.1143).
        let str = Type::new(self.db, TypeKind::Str);
        let found = self.expression(path, Some(str));
        self.expect(path, str, found, "a path is");
        // The keywords are recorded in the call too, so lowering computes every argument in the
        // order it is written before it reads them by name (roadmap 1.9.1175, Neon's issue
        // #1606); of `columns=`, its names are.
        let mut given = vec![path];
        if let Err(refused) = self.csv_keywords(true, frame, arguments, &mut given) {
            return refused;
        }
        let Some(frame) = frame else {
            return self.lowerer.error(
                node,
                "`DataFrame.read_csv` needs the frame's type from the context",
                "which columns, of which types?",
                Some(
                    "a compiled program cannot learn the columns from the file: write the \
                     schema as a struct and annotate the variable, \
                     `trades: DataFrame[Trade] = DataFrame.read_csv(path)`",
                ),
            );
        };
        let TypeKind::DataFrame { columns, .. } = frame.kind(self.db) else {
            return self.lowerer.unknown();
        };
        for column in columns {
            if !self.is_csv_element(column.element) {
                let message = format!(
                    "`DataFrame.read_csv` cannot read the column `{}` of type `{}` yet",
                    column.name,
                    self.show(column.element)
                );
                return self.lowerer.error(
                    node,
                    &message,
                    "not built yet",
                    Some(self.plain_columns_hint(column.element, PLAIN_READ)),
                );
            }
        }
        let call = Call {
            callee: Callee::Builtin("DataFrame.read_csv".to_owned()),
            type_arguments: Vec::new(),
            arguments: given.into_iter().map(|node| Some(Key(node))).collect(),
        };
        self.typed.calls.insert(Key(node), call);
        self.raises_library_errors(node, frame, &["OSError", "ValueError"])
    }

    /// Checks the keyword arguments of `read_csv` when `reading`, or else of `to_csv`, on a
    /// frame of type `frame`, which `read_csv` may still lack (roadmap 3.14.4.2), and adds to
    /// `given` the nodes lowering computes. Eleven are built. `sep=`, on both, is the character
    /// between fields. `na_values=` of `read_csv` is a `str` or a `list[str]`: the cells
    /// read as missing besides the empty one. Its `nrows=` and `skiprows=` are each an
    /// `int`: how many rows to read at most, and how many lines to pass over before the
    /// header, and its `columns=` a dict from a field to the name its column has in the file, as
    /// `renamed_columns` checks it; the `csv_marks` module checks its `comment=`, `thousands=` and
    /// `decimal=`. `na_rep=` of `to_csv` is the `str` written for a missing value, its
    /// `header=` a `bool` that says whether the header row is written, and its `columns=`
    /// the columns to write, as `written_columns` checks them. `Err`, with the unknown type
    /// and every argument marked untyped, after reporting a keyword that is not built yet
    /// or a separator that is not one character.
    fn csv_keywords(
        &mut self,
        reading: bool,
        frame: Option<Type<'db>>,
        arguments: &Arguments,
        given: &mut Vec<NodeId>,
    ) -> Result<(), Type<'db>> {
        let function = if reading {
            "`DataFrame.read_csv`"
        } else {
            "`to_csv`"
        };
        let str = Type::new(self.db, TypeKind::Str);
        for &(keyword, value) in &arguments.keywords {
            match (self.tree.text(keyword, self.text), reading) {
                ("sep", _) => self.csv_separator(function, value, arguments)?,
                (name @ ("comment" | "thousands" | "decimal"), true) => {
                    self.csv_mark(name, value, arguments)?;
                }
                ("na_values", true) => {
                    let found = self.expression(value, None);
                    let list = Type::new(self.db, TypeKind::List(str));
                    if !relations::compatible(self.db, list, found) {
                        self.expect(value, str, found, "`na_values` is a `list[str]` or a");
                    }
                }
                (name @ ("nrows" | "skiprows"), true) => {
                    let int = TypeKind::Primitive(Primitive::Integer(Integer::I64));
                    let int = Type::new(self.db, int);
                    let found = self.expression(value, Some(int));
                    self.expect(value, int, found, &format!("`{name}` is"));
                }
                ("header", false) => {
                    let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
                    let found = self.expression(value, Some(boolean));
                    self.expect(value, boolean, found, "`header` is");
                }
                ("columns", true) => {
                    if let Some(frame) = frame {
                        self.renamed_columns(value, frame, "DataFrame.read_csv", given);
                    }
                    continue;
                }
                ("columns", false) => self.written_columns(value, frame),
                // A frame has no index, so none is written, which pandas's programs ask for.
                ("index", false) if self.tree.kind(value) == SyntaxKind::False => continue,
                ("index", false) => {
                    self.untyped(arguments);
                    return Err(self.lowerer.error(
                        keyword,
                        "`to_csv` writes no index column",
                        "a frame has no index",
                        Some(
                            "leave `index` out or write `index=False`; to write the row numbers, \
                             give the frame a column: `df.assign(row=Array.arange(len(df)))`",
                        ),
                    ));
                }
                ("na_rep", false) => {
                    let found = self.expression(value, Some(str));
                    self.expect(value, str, found, "`na_rep` is");
                }
                (name, _) => {
                    let message = format!("{function} does not take `{name}` yet");
                    self.untyped(arguments);
                    let hint =
                        if let Some(note) = pandas_names::read_csv_note(name).filter(|_| reading) {
                            note
                        } else if reading {
                            "this version takes the path, `sep=`, `na_values=`, `nrows=`, \
                         `skiprows=`, `columns=`, `comment=`, `thousands=` and `decimal=`, for a \
                         file with a header row"
                        } else {
                            "this version takes the path, `sep=`, `na_rep=`, `header=` and \
                         `columns=`, and writes no index column"
                        };
                    return Err(self
                        .lowerer
                        .error(keyword, &message, "not built yet", Some(hint)));
                }
            }
            given.push(value);
        }
        if reading {
            self.csv_marks_differ(arguments)?;
        }
        Ok(())
    }

    /// Checks `value`, the `columns=` of `to_csv` on a frame of type `frame`: a list, written
    /// out, of one or more of the frame's column names, each a string literal and none
    /// twice, since the columns of the file are settled when compiling. Anything else is
    /// reported.
    fn written_columns(&mut self, value: NodeId, frame: Option<Type<'db>>) {
        let list = self.tree.kind(value) == SyntaxKind::List;
        let listed = list && self.tree.children_with(value, Role::Item).next().is_some();
        match frame {
            Some(frame) if listed => {
                self.column_names(value, frame);
            }
            _ => {
                // An empty list has no type to report, only no names.
                if !list {
                    self.expression(value, None);
                }
                self.lowerer.error(
                    value,
                    "`columns` of `to_csv` is a list of column names, written out",
                    "not a list of names",
                    Some("for example `columns=[\"symbol\", \"price\"]`"),
                );
            }
        }
    }

    /// Checks `value`, the `sep=` of the call of `function` whose arguments are `arguments`:
    /// a string literal of one character, since a file split by a text the program works
    /// out could not be checked here, and `to_csv` would gain a way to fail. `Err`, as
    /// `csv_keywords` gives it, after reporting a separator that is not one character.
    fn csv_separator(
        &mut self,
        function: &str,
        value: NodeId,
        arguments: &Arguments,
    ) -> Result<(), Type<'db>> {
        let written = self.literal_text(value);
        let one = written.is_some_and(|text| {
            text == "\\t"
                || (text.len() == 1 && !matches!(text, "\\" | "\"" | "'") && text.is_ascii())
        });
        if !one {
            self.untyped(arguments);
            let message = format!("`sep` of {function} is one character, written out");
            let hint = "for example `sep=\";\"` or `sep=\"\\t\"`; a quote, a backslash and a \
                        character outside ASCII cannot split fields";
            return Err(self
                .lowerer
                .error(value, &message, "not one character", Some(hint)));
        }
        let str = Type::new(self.db, TypeKind::Str);
        self.expression(value, Some(str));
        Ok(())
    }

    /// The hint of an error about a column of `element`s that a plain file, CSV, Parquet or a
    /// FITS binary table, does not take: `plain`, which says what it does take, or for a column
    /// with a unit, of times or of positions what keeps them (decision 0100, rule 4).
    pub(super) fn plain_columns_hint(
        &self,
        element: Type<'db>,
        plain: &'static str,
    ) -> &'static str {
        if self.quantity_parts(element).is_some() {
            "a column here has no unit: `Table.read` and `Table.write` of `astrobaryon.table` \
             keep units, in an ECSV file"
        } else {
            match ColumnClass::of(self.db, element) {
                Some(ColumnClass::Time) => {
                    "a column here holds no times, whose scale would be lost: `Table.read` and \
                     `Table.write` of `astrobaryon.table` keep it, in an ECSV file"
                }
                Some(ColumnClass::SkyCoord) => {
                    "a column here holds no positions, whose frame would be lost: write their \
                     angles as columns of numbers, `df.assign(ra=df.place.ra.degree)`"
                }
                Some(ColumnClass::Moment) => {
                    "a column of `datetime`s is written by `to_csv` and read by `read_csv` today; \
                     here make it text first, `df.assign(when=[str(t) for t in df.when])`"
                }
                Some(ColumnClass::Span) => {
                    "a column here holds no spans of time: make it one of numbers, \
                     `df.assign(hours=df.gap / timedelta(hours=1))`"
                }
                None => plain,
            }
        }
    }

    /// Whether `read_csv` reads, and `to_csv` writes, a column whose elements are `element`s:
    /// one that every kind of file takes, or a `datetime`.
    pub(super) fn is_csv_element(&self, element: Type<'db>) -> bool {
        self.is_plain_element(element)
            || ColumnClass::of(self.db, element) == Some(ColumnClass::Moment)
    }

    /// Whether every kind of file takes a column whose elements are `element`s: a float, a whole
    /// number, a `bool` or a `str`, or one of them or `None`.
    pub(super) fn is_plain_element(&self, element: Type<'db>) -> bool {
        let element = match element.kind(self.db) {
            TypeKind::Optional(value) => *value,
            _ => element,
        };
        matches!(
            element.kind(self.db),
            TypeKind::Str
                | TypeKind::Primitive(
                    Primitive::Bool | Primitive::Float(_) | Primitive::Integer(_)
                )
        )
    }

    /// Whether a column of `element`s goes into a FITS table and the files of `Table`: what
    /// [`Self::is_plain_element`] takes, and complex numbers, each one or `None`.
    pub(super) fn is_table_element(&self, element: Type<'db>) -> bool {
        let value = match element.kind(self.db) {
            TypeKind::Optional(value) => *value,
            _ => element,
        };
        self.is_plain_element(element)
            || matches!(
                value.kind(self.db),
                TypeKind::Primitive(Primitive::Complex(_))
            )
    }

    /// The call `node` of `to_csv` on a frame of type `base`: nothing, after checking the
    /// path and that every column is of a type the writer has, a number that is not
    /// complex, a `bool` or a `str`, or one of them or `None`. `None`, with nothing
    /// checked, for any other method.
    pub(super) fn csv_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if callee != "to_csv" {
            return None;
        }
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let &[path] = arguments.positional.as_slice() else {
            self.untyped(arguments);
            return Some(self.lowerer.error(
                node,
                "`to_csv` takes the path of the file to write",
                "wrong arguments",
                Some("for example `trades.to_csv(\"trades.csv\")`"),
            ));
        };
        // The path is checked before the keywords, as the call computes it first (roadmap
        // 1.9.1143).
        let str = Type::new(self.db, TypeKind::Str);
        let found = self.expression(path, Some(str));
        self.expect(path, str, found, "a path is");
        if let Err(refused) = self.csv_keywords(false, Some(base), arguments, &mut Vec::new()) {
            return Some(refused);
        }
        for column in columns {
            if !self.is_csv_element(column.element) {
                let message = format!(
                    "`to_csv` cannot write the column `{}` of type `{}` yet",
                    column.name,
                    self.show(column.element)
                );
                return Some(self.lowerer.error(
                    node,
                    &message,
                    "not built yet",
                    Some(self.plain_columns_hint(column.element, PLAIN_WRITTEN)),
                ));
            }
        }
        let nothing = Type::new(self.db, TypeKind::None);
        Some(self.raises_library_error(node, nothing, "OSError"))
    }
}
