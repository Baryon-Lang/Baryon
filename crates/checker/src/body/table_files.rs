//! Astronomy tables read into a frame and written from one (decision 0100, roadmap 4.2.6):
//! `Table.read(path)` and `Table.write(frame, path)` of `astrobaryon.table`.
//!
//! The file names its own columns, but a compiled program must know a frame's columns before
//! it runs, so, as with `DataFrame.read_csv`, the frame's type comes from the context:
//! `stars: DataFrame[Star] = Table.read("stars.ecsv")`. A column may have a unit here, which
//! the file says too: the library checks the two against each other when the program runs, and
//! converts. Each call can fail with `OSError` and with `ValueError`.
//!
//! `TimeSeries.read(path, format="tess.fits")` of `astrobaryon.timeseries` (roadmap 4.2.6.10) is
//! typed in the same way: it gives a frame too, from a light curve.

use super::Body;
use super::calls::Arguments;
use crate::frames::ColumnClass;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Integer, Key, Primitive, Type, TypeKind};

/// `Table.read`, as errors and the recorded call name it.
const READ: &str = "Table.read";
/// `TimeSeries.read`, as errors and the recorded call name it.
const READ_SERIES: &str = "TimeSeries.read";
/// The keywords each function takes, for the hint of an error about another.
const READ_KEYWORDS: &str =
    "it takes the path, `format=`, `columns=`, `readme=`, `hdu=` and `table_id=`";
/// See [`READ_KEYWORDS`].
const READ_SERIES_KEYWORDS: &str = "it takes the path, `format=` and `columns=`";
/// See [`READ_KEYWORDS`].
const WRITE_KEYWORDS: &str = "it takes the frame, the path, `format=`, `overwrite=` and `columns=`";

impl<'db> Body<'db> {
    /// The call `node` of `Table.name(arguments)` when `class` is the library's `Table` and
    /// `name` is `read` or `write`, or of `TimeSeries.read`: the functions whose types depend on
    /// the frame's schema.
    /// `None`, with nothing checked, for any other call. `expected` is the type the context
    /// needs, which names the frame `read` gives.
    pub(super) fn table_function(
        &mut self,
        node: NodeId,
        class: Type<'db>,
        name: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        if !matches!(name, "read" | "write") {
            return None;
        }
        if self.library_class_in("astrobaryon.table", "Table") == Some(class) {
            return Some(if name == "read" {
                self.table_read(node, READ, arguments, expected)
            } else {
                self.table_write(node, arguments)
            });
        }
        let series = self.library_class_in("astrobaryon.timeseries", "TimeSeries");
        (name == "read" && series == Some(class))
            .then(|| self.table_read(node, READ_SERIES, arguments, expected))
    }

    /// `Table.read(path, format=, columns=, readme=, hdu=, table_id=)`, or `TimeSeries.read` of the
    /// path, `format=` and `columns=`, whichever `function` names: the frame `expected` names.
    /// `TimeSeries.read` needs its `format=`, since no file's name says that it is a light curve.
    fn table_read(
        &mut self,
        node: NodeId,
        function: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let &[path] = arguments.positional.as_slice() else {
            self.untyped(arguments);
            let example = if function == READ {
                "for example `stars: DataFrame[Star] = Table.read(\"stars.ecsv\")`"
            } else {
                "for example `curve: DataFrame[Light] = \
                 TimeSeries.read(path, format=\"tess.fits\")`"
            };
            let message = format!("`{function}` takes the path of the file");
            return self
                .lowerer
                .error(node, &message, "wrong arguments", Some(example));
        };
        self.table_path(path);
        let frame = expected.filter(|ty| matches!(ty.kind(self.db), TypeKind::DataFrame { .. }));
        let Some(frame) = frame else {
            for &(_, value) in &arguments.keywords {
                if self.tree.kind(value) != SyntaxKind::Dictionary {
                    self.expression(value, None);
                }
            }
            // A schema with a mistake of its own is reported where it is written.
            if expected.is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Unknown)) {
                return self.lowerer.unknown();
            }
            let message = format!("`{function}` needs the frame's type from the context");
            let example = if function == READ {
                "`stars: DataFrame[Star] = Table.read(path)`"
            } else {
                "`curve: DataFrame[Light] = TimeSeries.read(path, format=\"tess.fits\")`"
            };
            let hint = format!(
                "a compiled program must know the columns before it reads the file: write \
                 them as the fields of a struct and annotate the variable, {example}"
            );
            let label = "which columns, of which types?";
            return self.lowerer.error(node, &message, label, Some(&hint));
        };
        let mut given = vec![path];
        if !self.table_keywords(frame, arguments, function, &mut given)
            || !self.table_columns(node, frame, function)
        {
            return self.lowerer.unknown();
        }
        let named =
            |&(keyword, _): &(NodeId, NodeId)| self.tree.text(keyword, self.text) == "format";
        if function == READ_SERIES && !arguments.keywords.iter().any(named) {
            return self.lowerer.error(
                node,
                "`TimeSeries.read` needs `format=`",
                "which telescope's file?",
                Some("write `format=\"tess.fits\"` or `format=\"kepler.fits\"`, as in AstroPy"),
            );
        }
        self.record_table(node, function, &given);
        self.raises_library_errors(node, frame, &["OSError", "ValueError"])
    }

    /// `Table.write(frame, path, format=, overwrite=, columns=)`, which borrows the frame and
    /// gives nothing.
    fn table_write(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let &[data, path] = arguments.positional.as_slice() else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`Table.write` takes the frame, then the path of the file",
                "wrong arguments",
                Some("for example `Table.write(stars, \"stars.ecsv\", overwrite=True)`"),
            );
        };
        let frame = self.expression(data, None);
        self.table_path(path);
        match frame.kind(self.db) {
            TypeKind::DataFrame { .. } => {}
            TypeKind::Unknown => return self.lowerer.unknown(),
            _ => {
                let message = format!("`Table.write` writes a `DataFrame`, found `{}`", {
                    self.show(frame)
                });
                return self
                    .lowerer
                    .error(data, &message, "not a `DataFrame`", None);
            }
        }
        let mut given = vec![data, path];
        if !self.table_keywords(frame, arguments, "Table.write", &mut given)
            || !self.table_columns(node, frame, "Table.write")
        {
            return self.lowerer.unknown();
        }
        self.record_table(node, "Table.write", &given);
        let nothing = Type::new(self.db, TypeKind::None);
        self.raises_library_errors(node, nothing, &["OSError", "ValueError"])
    }

    /// Types `path`, which must be a `str`.
    fn table_path(&mut self, path: NodeId) {
        let text = Type::new(self.db, TypeKind::Str);
        let found = self.expression(path, Some(text));
        self.expect(path, text, found, "a path is");
    }

    /// Checks the keywords of `function`, `Table.read`, `TimeSeries.read` or `Table.write`, on the
    /// frame type `frame`, and adds what each gives to `given`, in the order written. False after
    /// reporting a keyword the function does not take or a mistake in `columns=`.
    fn table_keywords(
        &mut self,
        frame: Type<'db>,
        arguments: &Arguments,
        function: &str,
        given: &mut Vec<NodeId>,
    ) -> bool {
        let text = Type::new(self.db, TypeKind::Str);
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let writes = function == "Table.write";
        let mut complete = true;
        let mut chosen = false;
        for &(keyword, value) in &arguments.keywords {
            match self.tree.text(keyword, self.text) {
                "format" => {
                    let found = self.expression(value, Some(text));
                    self.expect(value, text, found, "`format` is");
                    given.push(value);
                }
                "readme" if function == READ => {
                    let found = self.expression(value, Some(text));
                    self.expect(value, text, found, "`readme` is");
                    given.push(value);
                }
                "hdu" | "table_id" if function == READ => {
                    complete &= self.table_chosen(keyword, value, chosen, given);
                    chosen = true;
                }
                "overwrite" if writes => {
                    let found = self.expression(value, Some(boolean));
                    self.expect(value, boolean, found, "`overwrite` is");
                    given.push(value);
                }
                "columns" => complete &= self.renamed_columns(value, frame, function, given),
                name => {
                    let message = format!("`{function}` does not take `{name}`");
                    self.expression(value, None);
                    let hint = match function {
                        READ => READ_KEYWORDS,
                        READ_SERIES => READ_SERIES_KEYWORDS,
                        _ => WRITE_KEYWORDS,
                    };
                    self.lowerer
                        .error(keyword, &message, "not a keyword it has", Some(hint));
                    complete = false;
                }
            }
        }
        complete
    }

    /// Types `value`, the `hdu=` or the `table_id=` of `Table.read`, as `keyword` says: which table
    /// of a FITS file or of a `VOTable` is read, an `int` or the `str` that names it. Adds it to
    /// `given`. False after reporting a value of another type, or a call that has `chosen` with the
    /// other keyword already.
    fn table_chosen(
        &mut self,
        keyword: NodeId,
        value: NodeId,
        chosen: bool,
        given: &mut Vec<NodeId>,
    ) -> bool {
        given.push(value);
        let found = self.expression(value, None);
        let name = self.tree.text(keyword, self.text);
        if chosen {
            self.lowerer.error(
                keyword,
                "`hdu` and `table_id` are not given together",
                "a second choice of the table",
                Some("`hdu=` chooses a table of a FITS file, and `table_id=` one of a VOTable"),
            );
            return false;
        }
        let integer = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        if found == integer || matches!(found.kind(self.db), TypeKind::Str | TypeKind::Unknown) {
            return true;
        }
        let message = format!(
            "`{name}` is a number or a name, found `{}`",
            self.show(found)
        );
        let hint = if name == "hdu" {
            "for example `hdu=2`, the first HDU being 0, or `hdu=\"STARS\"`"
        } else {
            "for example `table_id=1`, the first table being 0, or `table_id=\"stars\"`, its `ID`"
        };
        self.lowerer
            .error(value, &message, "not an `int` or a `str`", Some(hint));
        false
    }

    /// Checks `value`, the `columns=` of `function` on the frame type `frame`: a dict written
    /// out, from a field's name, a string literal, to the name its column has in the file,
    /// which may be any text, one worked out when the program runs included. Adds each name to
    /// `given`. False after reporting a mistake.
    pub(super) fn renamed_columns(
        &mut self,
        value: NodeId,
        frame: Type<'db>,
        function: &str,
        given: &mut Vec<NodeId>,
    ) -> bool {
        const EXAMPLE: &str = "for example `columns={\"b_v\": \"B-V\"}`, for a field `b_v`";
        if self.tree.kind(value) != SyntaxKind::Dictionary {
            self.expression(value, None);
            let message = format!("`columns` of `{function}` is a dict, written out");
            self.lowerer
                .error(value, &message, "not a dict of names", Some(EXAMPLE));
            return false;
        }
        let text = Type::new(self.db, TypeKind::Str);
        let mut complete = true;
        let mut seen: Vec<String> = Vec::new();
        let entries: Vec<NodeId> = self.tree.children_with(value, Role::Item).collect();
        for entry in entries {
            let key = self.tree.child(entry, Role::Key);
            let name = self.tree.child(entry, Role::Value);
            let (Some(key), Some(name)) = (key, name) else {
                let message = format!("`**` cannot give the `columns` of `{function}`");
                self.lowerer
                    .error(entry, &message, "unpacks a dict", Some(EXAMPLE));
                complete = false;
                continue;
            };
            match self.column_name(key, frame) {
                Some(field) if seen.contains(&field) => {
                    let message = format!("`columns` names the field `{field}` twice");
                    self.lowerer.error(key, &message, "a second time", None);
                    complete = false;
                }
                Some(field) => seen.push(field),
                None => complete = false,
            }
            let found = self.expression(name, Some(text));
            self.expect(name, text, found, "a column's name is");
            given.push(name);
        }
        complete
    }

    /// Whether `function` reads or writes every column of `frame`: a number, a `bool` or a
    /// `str`, one of them or `None`, or a float with a unit, or times or positions. Reports the
    /// first other at `node`.
    fn table_columns(&mut self, node: NodeId, frame: Type<'db>, function: &str) -> bool {
        let TypeKind::DataFrame { columns, .. } = frame.kind(self.db) else {
            return false;
        };
        for column in columns {
            if self.is_table_element(column.element)
                || self.quantity_parts(column.element).is_some()
                || match ColumnClass::of(self.db, column.element) {
                    Some(ColumnClass::Time) => true,
                    // A light curve is a FITS file, which holds no positions yet.
                    Some(ColumnClass::SkyCoord) => function != READ_SERIES,
                    Some(ColumnClass::Moment | ColumnClass::Span) | None => false,
                }
            {
                continue;
            }
            let message = format!(
                "`{function}` does not take the column `{}` of type `{}` yet",
                column.name,
                self.show(column.element)
            );
            let held = if function == READ_SERIES {
                "a column holds floats, with a unit or without, whole numbers, complex numbers, \
                 `bool` or `str`, any of which may hold `None` when it has no unit, or `Time`s"
            } else {
                "a column holds floats, with a unit or without, whole numbers, complex numbers, \
                 `bool` or `str`, any of which may hold `None` when it has no unit, `Time`s or `SkyCoord`s"
            };
            self.lowerer
                .error(node, &message, "not built yet", Some(held));
            return false;
        }
        true
    }

    /// Records the call `node` of the built-in `name` with `given`, every value it computes in
    /// the order written; lowering finds which keyword each belongs to in the syntax.
    fn record_table(&mut self, node: NodeId, name: &str, given: &[NodeId]) {
        let call = Call {
            callee: Callee::Builtin(name.to_owned()),
            type_arguments: Vec::new(),
            arguments: given.iter().map(|&value| Some(Key(value))).collect(),
        };
        self.typed.calls.insert(Key(node), call);
    }
}
