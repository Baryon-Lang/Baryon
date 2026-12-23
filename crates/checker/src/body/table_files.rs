//! Astronomy tables read into a frame and written from one (decision 0100, roadmap 4.2.6):
//! `Table.read(path)` and `Table.write(frame, path)` of `astrobaryon.table`.
//!
//! The file names its own columns, but a compiled program must know a frame's columns before
//! it runs, so, as with `DataFrame.read_csv`, the frame's type comes from the context:
//! `stars: DataFrame[Star] = Table.read("stars.ecsv")`. A column may have a unit here, which
//! the file says too: the library checks the two against each other when the program runs, and
//! converts. Each call can fail with `OSError` and with `ValueError`.

use super::Body;
use super::calls::Arguments;
use crate::frames::is_time;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Key, Primitive, Type, TypeKind};

/// The keywords each function takes, for the hint of an error about another.
const READ_KEYWORDS: &str = "it takes the path, `format=` and `columns=`";
/// See [`READ_KEYWORDS`].
const WRITE_KEYWORDS: &str = "it takes the frame, the path, `format=`, `overwrite=` and `columns=`";

impl<'db> Body<'db> {
    /// The call `node` of `Table.name(arguments)` when `class` is the library's `Table` and
    /// `name` is `read` or `write`, the two functions whose types depend on the frame's schema.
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
        if !matches!(name, "read" | "write")
            || self.library_class_in("astrobaryon.table", "Table") != Some(class)
        {
            return None;
        }
        Some(if name == "read" {
            self.table_read(node, arguments, expected)
        } else {
            self.table_write(node, arguments)
        })
    }

    /// `Table.read(path, format=, columns=)`: the frame `expected` names.
    fn table_read(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let &[path] = arguments.positional.as_slice() else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`Table.read` takes the path of the file",
                "wrong arguments",
                Some("for example `stars: DataFrame[Star] = Table.read(\"stars.ecsv\")`"),
            );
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
            return self.lowerer.error(
                node,
                "`Table.read` needs the frame's type from the context",
                "which columns, of which types?",
                Some(
                    "a compiled program must know the columns before it reads the file: write \
                     them as the fields of a struct and annotate the variable, \
                     `stars: DataFrame[Star] = Table.read(path)`",
                ),
            );
        };
        let mut given = vec![path];
        if !self.table_keywords(frame, arguments, "Table.read", &mut given)
            || !self.table_columns(node, frame, "Table.read")
        {
            return self.lowerer.unknown();
        }
        self.record_table(node, "Table.read", &given);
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

    /// Checks the keywords of `function`, `Table.read` or `Table.write`, on the frame type
    /// `frame`, and adds what each gives to `given`, in the order written. False after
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
        for &(keyword, value) in &arguments.keywords {
            match self.tree.text(keyword, self.text) {
                "format" => {
                    let found = self.expression(value, Some(text));
                    self.expect(value, text, found, "`format` is");
                    given.push(value);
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
                    let hint = if writes {
                        WRITE_KEYWORDS
                    } else {
                        READ_KEYWORDS
                    };
                    self.lowerer
                        .error(keyword, &message, "not a keyword it has", Some(hint));
                    complete = false;
                }
            }
        }
        complete
    }

    /// Checks `value`, the `columns=` of `function` on the frame type `frame`: a dict written
    /// out, from a field's name, a string literal, to the name its column has in the file,
    /// which may be any text, one worked out when the program runs included. Adds each name to
    /// `given`. False after reporting a mistake.
    fn renamed_columns(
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

    /// Whether `function` reads or writes every column of `frame`: a real number, a `bool` or a
    /// `str`, one of them or `None`, or a float with a unit. Reports the first other at `node`.
    fn table_columns(&mut self, node: NodeId, frame: Type<'db>, function: &str) -> bool {
        let TypeKind::DataFrame { columns, .. } = frame.kind(self.db) else {
            return false;
        };
        for column in columns {
            if self.is_csv_element(column.element)
                || self.quantity_parts(column.element).is_some()
                || is_time(self.db, column.element)
            {
                continue;
            }
            let message = format!(
                "`{function}` does not take the column `{}` of type `{}` yet",
                column.name,
                self.show(column.element)
            );
            self.lowerer.error(
                node,
                &message,
                "not built yet",
                Some(
                    "a column holds floats, with a unit or without, whole numbers, `bool` or \
                     `str`, and one without a unit may hold `None`",
                ),
            );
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
