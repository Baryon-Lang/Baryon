//! Building a frame (decision 0045): `DataFrame({"price": prices, "volume": volumes})` from its
//! columns, each an array, a list or one value for every row (roadmap 3.13.36), and
//! `DataFrame(rows)` from a list of structs.

use super::calls::Arguments;
use super::frame_schema::is_value;
use super::{Body, relations};
use crate::frames::{COLUMN_TYPES, ColumnClass, column_element, is_column};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Type, TypeKind};

impl<'db> Body<'db> {
    /// `DataFrame({"price": prices, "volume": volumes})`: a frame whose columns are the arrays,
    /// which move into it, named by the keys, in the order written. The names are string
    /// literals, since they become part of the frame's type. When the context expects a frame
    /// with these columns, such as `trades: DataFrame[Trade] = DataFrame({...})`, the result
    /// is that type, so its rows are that struct.
    pub(super) fn frame_new(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let wanted = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::DataFrame { columns, .. }) => columns.clone(),
            _ => Vec::new(),
        };
        let table = match (arguments.positional.as_slice(), arguments.keywords.len()) {
            (&[table], 0) if self.tree.kind(table) == SyntaxKind::Dictionary => table,
            (&[rows], 0) => return self.frame_from_rows(rows, expected),
            _ => {
                self.untyped(arguments);
                return self.lowerer.error(
                    node,
                    "`DataFrame(...)` takes a dict of its columns or a list of its rows",
                    "wrong arguments",
                    Some(
                        "for example `DataFrame({\"price\": prices, \"volume\": volumes})`, or \
                         `DataFrame(trades)` with `trades: list[Trade]`",
                    ),
                );
            }
        };
        let mut columns: Vec<Column<'db>> = Vec::new();
        let mut complete = true;
        let mut has_rows = false;
        let entries: Vec<NodeId> = self.tree.children_with(table, Role::Item).collect();
        for entry in entries {
            let column = self.frame_entry(entry, &wanted);
            complete &= column.is_some();
            let value = self.tree.child(entry, Role::Value);
            let value = value.and_then(|value| self.typed.expression(value));
            has_rows |= !value.is_some_and(|ty| is_value(self.db, ty));
            let Some(column) = column else { continue };
            if columns.iter().any(|earlier| earlier.name == column.name) {
                let message = format!("the column `{}` is given twice", column.name);
                self.lowerer.error(entry, &message, "a second time", None);
                complete = false;
            } else {
                columns.push(column);
            }
        }
        if !complete {
            return self.lowerer.unknown();
        }
        if columns.is_empty() {
            return self.lowerer.error(
                table,
                "a `DataFrame` needs at least one column",
                "no columns",
                None,
            );
        }
        // pandas's "If using all scalar values, you must pass an index".
        if !has_rows {
            return self.lowerer.error(
                table,
                "a `DataFrame` of single values has no number of rows",
                "no array or list",
                Some("write one of the values as a list: `DataFrame({\"a\": [1], \"b\": 2})`"),
            );
        }
        match expected {
            Some(expected) if wanted == columns => expected,
            _ => Type::new(self.db, TypeKind::DataFrame { columns, row: None }),
        }
    }

    /// `DataFrame(rows)`: a frame with one row for each struct of the list `rows`, in order,
    /// and one column for each field of the struct, which is the frame's schema. The list is
    /// read, not moved: each field is copied into its column. The context's row struct gives
    /// an empty list, `DataFrame([])`, its type.
    fn frame_from_rows(&mut self, rows: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let wanted = match expected.map(|ty| ty.kind(self.db)) {
            Some(&TypeKind::DataFrame { row: Some(row), .. }) => {
                Some(Type::new(self.db, TypeKind::List(row)))
            }
            _ => None,
        };
        let found = self.expression(rows, wanted);
        match found.kind(self.db) {
            &TypeKind::List(row) => self.lowerer.frame_of(rows, row),
            _ if relations::is_open(self.db, found) => self.lowerer.unknown(),
            _ => {
                let message = format!(
                    "`DataFrame(...)` takes a dict of its columns or a list of its rows, found \
                     `{}`",
                    self.show(found)
                );
                self.lowerer.error(
                    rows,
                    &message,
                    "neither a dict of columns nor a list of rows",
                    Some(
                        "for example `DataFrame({\"price\": prices, \"volume\": volumes})`, or \
                         `DataFrame(trades)` with `trades: list[Trade]`",
                    ),
                )
            }
        }
    }

    /// One `"name": values` entry of the dict a frame is built from: the column it gives, or
    /// `None` after an error. `wanted` holds the columns the context expects, which give a
    /// literal such as `Array([1, 2])` its element type.
    fn frame_entry(&mut self, entry: NodeId, wanted: &[Column<'db>]) -> Option<Column<'db>> {
        let key = self.tree.child(entry, Role::Key);
        let value = self.tree.child(entry, Role::Value);
        let (Some(key), Some(value)) = (key, value) else {
            for child in self.tree.children(entry).collect::<Vec<_>>() {
                self.expression(child, None);
            }
            self.lowerer.error(
                entry,
                "`**` cannot give the columns of a `DataFrame`",
                "unpacks a dict",
                Some("write each column: `DataFrame({\"price\": prices})`"),
            );
            return None;
        };
        let name = self.literal_text(key).map(str::to_owned);
        if name.is_none() {
            self.expression(key, None);
            self.lowerer.error(
                key,
                "a column's name is written as a string literal",
                "not a string literal",
                Some(
                    "a `DataFrame`'s type lists its columns, so each name must be known when \
                     compiling",
                ),
            );
        }
        let context = name.as_ref().and_then(|name| {
            let column = wanted.iter().find(|column| column.name == *name)?;
            Some(column)
        });
        // The context in the form the value is written in: a list, one number, or an array.
        let context = context.map(|column| match self.tree.kind(value) {
            SyntaxKind::List => Type::new(self.db, TypeKind::List(column.element)),
            SyntaxKind::Integer | SyntaxKind::Float | SyntaxKind::UnaryOperation => column.element,
            _ => self.column_type(column),
        });
        let mut found = self.expression(value, context);
        // Values in another unit of the column's kind are converted, as when a column is
        // assigned (decision 0100).
        if let Some(wanted) = context
            && self.quantity_parts(wanted).is_some()
            && self.quantity_parts(found).is_some()
        {
            self.expect(value, wanted, found, "the column holds");
            found = wanted;
        }
        // A list is read into the column, as `Array(values)` reads it, so it stays usable.
        if !matches!(found.kind(self.db), TypeKind::List(_)) {
            self.consume(value, found);
        }
        let element = self.given_column(value, found)?;
        name.map(|name| Column { name, element })
    }

    /// The elements of the column that `value`, an expression of the type `found`, becomes in a
    /// frame: those of an array of rank 1 or of a list, or the value itself, which every row then
    /// holds. `None` after an error, or when `found` is not known.
    pub(super) fn given_column(&mut self, value: NodeId, found: Type<'db>) -> Option<Type<'db>> {
        let listed = match found.kind(self.db) {
            TypeKind::List(item) => Some(*item),
            _ => None,
        };
        let many = listed.is_some_and(|item| {
            let item = match item.kind(self.db) {
                TypeKind::Optional(item) => *item,
                _ => item,
            };
            let dated = ColumnClass::of(self.db, item).is_some_and(ColumnClass::is_plain);
            matches!(
                item.kind(self.db),
                TypeKind::Quantity { .. } | TypeKind::Struct(_)
            ) && !(dated && listed == Some(item))
        });
        if many {
            let message = format!("a column cannot be made from `{}` yet", self.show(found));
            let hint = "make one value that holds them all, such as `Array([1.5, 2.5]) * u.m` or \
                        `Time(Array(days), format=\"mjd\", scale=\"utc\")`";
            self.lowerer
                .error(value, &message, "a list of these", Some(hint));
            return None;
        }
        match listed.or_else(|| column_element(self.db, found)) {
            Some(element) if is_column(self.db, element) => Some(element),
            _ if relations::is_open(self.db, found) => None,
            Some(element) => {
                let message = format!(
                    "a column of a `DataFrame` cannot hold `{}` yet",
                    self.show(element)
                );
                self.lowerer
                    .error(value, &message, "not a column yet", Some(COLUMN_TYPES));
                None
            }
            // One value for every row, as in pandas: the column holds its type.
            None if is_value(self.db, found) => Some(found),
            _ => {
                let message = format!(
                    "a column is an array of rank 1, a list or one value for every row, found `{}`",
                    self.show(found)
                );
                let hint = "one number, `bool`, `str`, quantity or `Time` fills every row";
                self.lowerer
                    .error(value, &message, "not a column", Some(hint));
                None
            }
        }
    }
}
