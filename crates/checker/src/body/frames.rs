//! Frames in a function body (decision 0045): reading a column, `df.price` or
//! `df["price"]`, and the attributes `shape` and `columns`.
//!
//! A frame's type lists its columns, so every column name here is checked when compiling: a
//! name the frame does not have is an error that lists the names it has.

use super::calls::Arguments;
use super::{Body, pandas_names, relations};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// `df.name` on a frame: the attribute `shape` or `columns`, or else the column of that
    /// name, as in pandas, where an attribute hides a column of the same name and
    /// `df["shape"]` still reaches it. `None` when `base` is not a frame.
    pub(super) fn frame_attribute(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        Some(match name {
            // Rows, then columns.
            "shape" => Type::new(self.db, TypeKind::Tuple(vec![int, int])),
            "columns" => {
                let text = Type::new(self.db, TypeKind::Str);
                Type::new(self.db, TypeKind::List(text))
            }
            _ => match columns.iter().find(|column| column.name == name) {
                Some(column) => self.column_type(column),
                None => self.no_column(node, base, name),
            },
        })
    }

    /// `df["name"]` on a frame, the column of that name, or `df[i]`, row `i` as a value of the
    /// struct that names the frame's rows (decision 0045). `None` when `base` is not a frame.
    pub(super) fn frame_item(&mut self, node: NodeId, base: Type<'db>) -> Option<Type<'db>> {
        let TypeKind::DataFrame { columns, row } = base.kind(self.db) else {
            return None;
        };
        let index = self.tree.child(node, Role::Index)?;
        let Some(name) = self.literal_text(index) else {
            let chosen = self.frame_select(index, base);
            return Some(chosen.unwrap_or_else(|| self.frame_row(index, base, *row)));
        };
        let name = name.to_owned();
        let column = columns.iter().find(|column| column.name == name);
        Some(match column {
            Some(column) => self.column_type(column),
            None => self.no_column(index, base, &name),
        })
    }

    /// Whether `ty` is an array of whole numbers, which name rows for `take` and choose none in
    /// brackets.
    fn holds_numbers_of_rows(&self, ty: Type<'db>) -> bool {
        let TypeKind::Array { element, .. } = ty.kind(self.db) else {
            return false;
        };
        matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_))
        )
    }

    /// `df[index]` where `index` is not a column's name: a whole number gives that row, a new
    /// value of the struct `row` that names the rows of the frame type `base`. A frame whose
    /// columns the compiler worked out has no such struct, so its rows are reached by column.
    fn frame_row(&mut self, index: NodeId, base: Type<'db>, row: Option<Type<'db>>) -> Type<'db> {
        if self.chooses_rows(index, None) {
            return base;
        }
        let found = self.expression(index, None);
        if relations::is_unknown(self.db, found) {
            return found;
        }
        if self.chooses_rows(index, Some(found)) {
            return base;
        }
        if !matches!(
            found.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_))
        ) {
            let message = format!(
                "a `DataFrame` is indexed by a column's name, a row's number, a mask or a slice, \
                 found `{}`",
                self.show(found)
            );
            // A type parameter's value may stand for any type, and the frame's rows or columns
            // are chosen at the check (roadmap 1.9.444).
            let hint = if matches!(found.kind(self.db), TypeKind::Parameter { .. }) {
                "a type parameter may stand for another type; give the index the type `i64` or \
                 `Array[bool, 1]`, or write the column's name as a string literal"
            } else if self.holds_numbers_of_rows(found) {
                "rows are chosen by their numbers with `take`, `df.take(rows)`, and by a mask, an \
                 `Array[bool, 1]` such as `df[df.price > 100.0]`"
            } else {
                "write a column's name as a string literal, `df[\"price\"]`, a row's number, \
                 `df[0]`, a mask, an `Array[bool, 1]` such as `df[df.price > 100.0]`, or a \
                 slice, `df[1:3]`"
            };
            return self.lowerer.error(
                index,
                &message,
                "does not choose a column or rows",
                Some(hint),
            );
        }
        row.unwrap_or_else(|| {
            let message = format!("no struct names the rows of `{}`", self.show(base));
            self.lowerer.error(
                index,
                &message,
                "a row needs a type",
                Some(
                    "read the row's values by column, `df.price[0]`, or give the frame a schema: \
                     assign it to a variable declared `DataFrame[Trade]`, whose struct lists \
                     these columns",
                ),
            )
        })
    }

    /// Whether `node` reads a column of a frame, `df.price` or `df["price"]`: a place inside
    /// the frame, which can be borrowed but not moved out.
    pub(super) fn is_column_read(&self, node: NodeId) -> bool {
        let named = match self.tree.kind(node) {
            SyntaxKind::Attribute => !self.is_frame_attribute(node),
            // `df[i]` is a new struct, so keeping it moves nothing.
            SyntaxKind::Subscript => self
                .tree
                .child(node, Role::Index)
                .is_some_and(|index| self.literal_text(index).is_some()),
            _ => false,
        };
        named && self.reads_frame(node)
    }

    /// Whether `node` reads a row of a frame, `df[i]`: a new struct at each read.
    pub(super) fn is_frame_row(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript
            && self.reads_frame(node)
            && !self.is_column_read(node)
    }

    /// Whether `node` reads `shape` or `columns` of a frame: a value computed at each read,
    /// so keeping it moves nothing.
    pub(super) fn is_frame_attribute(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Attribute
            && self.reads_frame(node)
            && self
                .tree
                .child(node, Role::Attribute)
                .is_some_and(|name| matches!(self.tree.text(name, self.text), "shape" | "columns"))
    }

    /// Reports an assignment to `df.shape`, `df.columns` or a row, `df[i]`, at `target`, and
    /// returns whether it was one. The first two are computed from the frame: its shape
    /// changes only with its columns, and its column names are part of its type. A row is
    /// a new struct at each read, not a place in the frame, whose memory is its columns.
    pub(super) fn frame_attribute_assigned(&mut self, target: NodeId) -> bool {
        if self.is_frame_row(target) {
            self.lowerer.error(
                target,
                "rows of a `DataFrame` cannot be assigned",
                "whole rows",
                Some(
                    "assign their values by column: `df.price[0] = 1.0`, or \
                     `df.price[mask] = 1.0` for the rows a mask chooses",
                ),
            );
            return true;
        }
        if !self.is_frame_attribute(target) {
            return false;
        }
        let name = self
            .tree
            .child(target, Role::Attribute)
            .map_or("", |name| self.tree.text(name, self.text));
        let message = format!("`{name}` of a `DataFrame` cannot be assigned");
        self.lowerer.error(
            target,
            &message,
            "computed from the frame",
            Some(
                "a frame's column names and their number are part of its type; `rename`, \
                 `assign` and `drop` give a new frame (roadmap 3.13.4)",
            ),
        );
        true
    }

    /// Whether the value `node` reads from, the `df` of `df.price` or `df["price"]`, is a
    /// frame.
    fn reads_frame(&self, node: NodeId) -> bool {
        self.tree.child(node, Role::Value).is_some_and(|value| {
            self.typed
                .expressions
                .get(&types::Key(value))
                .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::DataFrame { .. }))
        })
    }

    /// Reports the column `node` moved out of its frame, which would leave the frame with a
    /// column missing.
    pub(super) fn moved_out_of_frame(&mut self, node: NodeId) {
        let hint = format!(
            "a column can be read, passed to a call or assigned to; to keep it on its own, copy \
             it: `{}.copy()`",
            self.tree.text(node, self.text)
        );
        self.lowerer.error(
            node,
            "a column cannot be moved out of its `DataFrame`",
            "moved out of the frame",
            Some(&hint),
        );
    }

    /// The type of a column read from a frame: an array of rank 1 of the column's elements,
    /// or a text array for a column of `str`.
    pub(super) fn column_type(&self, column: &Column<'db>) -> Type<'db> {
        column.array(self.db)
    }

    /// Reports `name` read from the frame type `base`, which has no such column, and lists
    /// the columns it has.
    pub(super) fn no_column(&mut self, node: NodeId, base: Type<'db>, name: &str) -> Type<'db> {
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return self.lowerer.unknown();
        };
        let names: Vec<String> = columns
            .iter()
            .map(|column| format!("`{}`", column.name))
            .collect();
        let message = format!("`{}` has no column `{name}`", self.show(base));
        let hint = pandas_names::attribute_note(name)
            .or_else(|| crate::astropy_names::table_attribute_note(name))
            .map(str::to_owned)
            .or_else(|| {
                let has = |name: &str| columns.iter().any(|column| column.name == name);
                crate::photutils_names::renamed_note(name, has)
            })
            .unwrap_or_else(|| format!("its columns are {}", names.join(", ")));
        self.lowerer
            .error(node, &message, "not a column", Some(&hint))
    }

    /// `df.method(arguments)`, the call `node`, on a frame of type `base`: `copy()`, a new
    /// frame with a copy of every column.
    pub(super) fn frame_method(
        &mut self,
        function: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if let Some(frame) = self.missing_method(function, base, callee, arguments) {
            return frame;
        }
        if let Some(rows) = self.rows_method(function, base, callee, arguments) {
            return rows;
        }
        if let Some(frame) = self.schema_method(function, base, callee, arguments) {
            return frame;
        }
        if let Some(nothing) = self.info_method(function, callee, arguments) {
            return nothing;
        }
        if let Some(frame) = self.reshape_method(function, base, callee, arguments) {
            return frame;
        }
        if let Some(frame) = self.sort_method(function, base, callee, arguments) {
            return frame;
        }
        if let Some(frame) = self.merge_method(function, base, callee, arguments) {
            return frame;
        }
        if let Some(frame) = self.distinct_method(function, base, callee, arguments) {
            return frame;
        }
        if let Some(frame) = self.describe_method(function, base, callee, arguments) {
            return frame;
        }
        if let Some(frame) = self.whole_method(function, base, callee, arguments) {
            return frame;
        }
        if let Some(nothing) = self.csv_method(function, base, callee, arguments) {
            return nothing;
        }
        if let Some(nothing) = self.parquet_method(function, base, callee, arguments) {
            return nothing;
        }
        if let Some(result) = self.short_method(function, base, callee, arguments) {
            return result;
        }
        if let Some(result) = self.everyday_method(function, base, callee, arguments) {
            return result;
        }
        let given = arguments.positional.len() + arguments.keywords.len();
        self.untyped(arguments);
        match (callee, given) {
            ("copy", 0) => base,
            ("copy", _) => self.lowerer.error(
                function,
                "`copy` of a `DataFrame` takes no arguments",
                "wrong arguments",
                None,
            ),
            ("groupby", _) => self.lowerer.error(
                function,
                "`groupby` is followed by a reduction, which says what to work out for each group",
                "groups with nothing worked out",
                Some(
                    "for example `df.groupby(\"symbol\").sum()` or \
                     `df.groupby(\"symbol\").agg(total=(\"volume\", \"sum\"))`",
                ),
            ),
            _ => {
                let message = format!("a `DataFrame` has no method `{callee}` yet");
                self.lowerer.error(
                    function,
                    &message,
                    "not defined yet",
                    Some(pandas_names::method_note(callee).or_else(|| crate::astropy_names::table_method_note(callee)).unwrap_or(
                        "a `DataFrame` has `copy`, `head`, `tail`, `itertuples`, `assign`, `drop`, \
                         `rename`, `take`, `round`, `equals`, `to_string`, `sort_values`, \
                         `groupby(...).agg(...)`, `merge`, `drop_duplicates`, `dropna`, `fillna` \
                         and `to_csv`, and `sum`, `min`, `max`, `count`, `mean`, `var`, `std`, \
                         `median` and `nunique` of every column, today; the rest of decision \
                         0045's methods come with roadmap items 3.13.6, 3.13.8 and 3.13.9",
                    )),
                )
            }
        }
    }
}
