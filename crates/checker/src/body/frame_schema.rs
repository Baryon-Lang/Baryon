//! Choosing and changing the columns of a frame (decision 0045, roadmap 3.13.4):
//! `df[["a", "b"]]`, `df.assign(name=values)`, `df.drop(columns=[...])` and
//! `df.rename(columns={...})`. `drop` and `rename` also take pandas's other form, the
//! names first with `axis=1` (roadmap 3.13.18).
//!
//! Each gives a frame with other columns than the one it starts from, so the compiler works
//! out the result's type here: its columns are listed, and no struct names its rows. Every
//! column name is a string literal, checked against the frame's columns when compiling.
//!
//! `df[["a", "b"]]` reads the frame and copies the columns it names. `assign`, `drop` and
//! `rename` take the frame: its columns move into the result, at no cost, and the frame's
//! old name is gone, as with any moved value.

use super::calls::Arguments;
use super::exclusive::Passed;
use super::{Body, relations};
use crate::frames::{COLUMN_TYPES, is_column};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Mode, Type, TypeKind};

impl<'db> Body<'db> {
    /// `df[["a", "b"]]`, with `index` the list: a new frame of copies of the columns named,
    /// in the order written. `None` when `index` is not a list.
    pub(super) fn frame_select(&mut self, index: NodeId, base: Type<'db>) -> Option<Type<'db>> {
        if self.tree.kind(index) != SyntaxKind::List {
            return None;
        }
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let Some(names) = self.column_names(index, base) else {
            return Some(self.lowerer.unknown());
        };
        if names.is_empty() {
            return Some(self.lowerer.error(
                index,
                "a `DataFrame` needs at least one column",
                "no columns",
                None,
            ));
        }
        let picked = names
            .iter()
            .filter_map(|name| columns.iter().find(|column| column.name == *name))
            .cloned()
            .collect();
        Some(self.frame_of_columns(picked))
    }

    /// The call `node` of `assign`, `drop` or `rename` on a frame of type `base`, with
    /// `callee` the method's name: the frame the call gives, after moving the frame it is
    /// called on. `None`, with nothing checked, for any other method.
    pub(super) fn schema_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let result = match callee {
            "assign" => self.frame_assign(node, columns, arguments),
            "drop" => self.frame_drop(node, base, arguments),
            "rename" => self.frame_rename(node, base, arguments),
            _ => return None,
        };
        // The arguments are checked first, since `df.assign(x=df.a + df.b)` reads the frame
        // that the call then takes. A call with a mistake takes nothing, so the mistake is
        // not followed by reports that the frame was moved.
        let receiver = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value));
        let Some(columns) = result else {
            return Some(self.lowerer.unknown());
        };
        if let Some(receiver) = receiver {
            self.consume(receiver, base);
        }
        Some(self.frame_of_columns(columns))
    }

    /// The columns `df.assign(name=values, ...)` gives: those of the frame, `columns`, with a
    /// column of an existing name replaced where it stands and each new one added at the
    /// end, in the order written, as in pandas. Each value is an array of rank 1, which
    /// moves in, or one number, `bool` or `str`, which every row of the column then holds
    /// (roadmap 3.13.18). `None` after an error.
    fn frame_assign(
        &mut self,
        node: NodeId,
        columns: &[Column<'db>],
        arguments: &Arguments,
    ) -> Option<Vec<Column<'db>>> {
        if !arguments.positional.is_empty() || arguments.keywords.is_empty() {
            self.untyped(arguments);
            self.lowerer.error(
                node,
                "`assign` takes each new column by name",
                "wrong arguments",
                Some("for example `df.assign(notional=df.price * df.volume)`"),
            );
            return None;
        }
        let mut result = columns.to_vec();
        let mut complete = true;
        let mut assigned: Vec<String> = Vec::new();
        let mut values = Vec::with_capacity(arguments.keywords.len());
        for &(node, value) in &arguments.keywords {
            let name = self.tree.text(node, self.text).to_owned();
            // A keyword given twice is an error in Python; here the two values would be built
            // as two columns of one name and type (roadmap 1.9.1086).
            if assigned.contains(&name) {
                self.expression(value, None);
                let message = format!("the column `{name}` is given twice");
                self.lowerer.error(
                    node,
                    &message,
                    "already given",
                    Some("give each column once"),
                );
                complete = false;
                continue;
            }
            assigned.push(name.clone());
            // A column that may hold `None` gives a list written with `None` its type, as
            // the schema does when the frame is built.
            let optional = columns
                .iter()
                .find(|column| column.name == name)
                .filter(|column| matches!(column.element.kind(self.db), TypeKind::Optional(_)))
                .map(|column| self.column_type(column));
            let found = self.expression(value, optional);
            values.push(Passed {
                node: value,
                mode: Mode::Owned,
                ty: found,
            });
            let element = match *found.kind(self.db) {
                TypeKind::Array { element, rank: 1 } if is_column(self.db, element) => element,
                TypeKind::OptionalArray(element) => Type::new(self.db, TypeKind::Optional(element)),
                _ if relations::is_open(self.db, found) => {
                    complete = false;
                    continue;
                }
                TypeKind::TextArray => Type::new(self.db, TypeKind::Str),
                // One value for every row, as in pandas: the column holds its type.
                TypeKind::Primitive(_) | TypeKind::Str => found,
                TypeKind::Array { element, rank: 1 } => {
                    let message = format!(
                        "a column of a `DataFrame` cannot hold `{}` yet",
                        self.show(element)
                    );
                    self.lowerer
                        .error(value, &message, "not a column yet", Some(COLUMN_TYPES));
                    complete = false;
                    continue;
                }
                _ => {
                    let message = format!(
                        "a column is an array of rank 1 or one value for every row, found `{}`",
                        self.show(found)
                    );
                    self.lowerer.error(
                        value,
                        &message,
                        "not a column",
                        Some("one value is a number, a `bool` or a `str`: `df.assign(fee=0.5)`"),
                    );
                    complete = false;
                    continue;
                }
            };
            match result.iter_mut().find(|column| column.name == name) {
                Some(column) => column.element = element,
                None => result.push(Column { name, element }),
            }
        }
        // The values move in as one call's arguments, so none may move a narrowed variable
        // another reads, `df.assign(b=n.x, c=n.name if flag() else "x")`: lowering computes a
        // value that calls first (roadmap 1.9.1191, Neon's issue #1643).
        self.pass(&values);
        complete.then_some(result)
    }

    /// The columns `df.drop(columns=[...])` gives: those of the frame of type `base` that
    /// the list, or the one name, does not name. `None` after an error.
    fn frame_drop(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Option<Vec<Column<'db>>> {
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let usage = (
            "labels",
            "`drop` takes the columns to leave out as `columns=`, or first with `axis=1`",
            "for example `df.drop(columns=[\"volume\"])` or `df.drop(\"volume\", axis=1)`",
        );
        let given = self.columns_argument(node, arguments, usage)?;
        let names = if self.tree.kind(given) == SyntaxKind::List {
            self.column_names(given, base)?
        } else {
            let name = self.column_name(given, base)?;
            vec![name]
        };
        let kept: Vec<Column<'db>> = columns
            .iter()
            .filter(|column| !names.contains(&column.name))
            .cloned()
            .collect();
        if kept.is_empty() {
            self.lowerer.error(
                given,
                "`drop` would leave the `DataFrame` with no columns",
                "every column",
                None,
            );
            return None;
        }
        Some(kept)
    }

    /// The columns `df.rename(columns={"old": "new"})` gives: those of the frame of type
    /// `base`, each under its new name where the dict gives one. `None` after an error.
    fn frame_rename(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Option<Vec<Column<'db>>> {
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let usage = (
            "mapper",
            "`rename` takes the new names as `columns=`, a dict from old name to new, or \
             first with `axis=1`",
            "for example `df.rename(columns={\"price\": \"cost\"})` or \
             `df.rename({\"price\": \"cost\"}, axis=1)`",
        );
        let table = self.columns_argument(node, arguments, usage)?;
        if self.tree.kind(table) != SyntaxKind::Dictionary {
            self.expression(table, None);
            self.lowerer
                .error(node, usage.1, "wrong arguments", Some(usage.2));
            return None;
        }
        let mut result = columns.clone();
        let mut complete = true;
        let entries: Vec<NodeId> = self.tree.children_with(table, Role::Item).collect();
        for entry in entries {
            let key = self.tree.child(entry, Role::Key);
            let value = self.tree.child(entry, Role::Value);
            let (Some(key), Some(value)) = (key, value) else {
                self.lowerer.error(
                    entry,
                    "`**` cannot give the new names of columns",
                    "unpacks a dict",
                    None,
                );
                complete = false;
                continue;
            };
            let old = self.column_name(key, base);
            let new = self.written_name(value);
            let (Some(old), Some(new)) = (old, new) else {
                complete = false;
                continue;
            };
            if let Some(position) = columns.iter().position(|column| column.name == old) {
                result[position].name = new;
            }
        }
        for (position, column) in result.iter().enumerate() {
            if result[..position]
                .iter()
                .any(|earlier| earlier.name == column.name)
            {
                let message = format!("`rename` would give two columns the name `{}`", column.name);
                self.lowerer
                    .error(table, &message, "one name for two columns", None);
                complete = false;
            }
        }
        complete.then_some(result)
    }

    /// The value that names columns in the call `node` of `df.drop` or `df.rename`, in one
    /// of pandas's two forms: `columns=value`, or the value first, or under the keyword
    /// `usage.0`, with `axis=1` or `axis="columns"` (roadmap 3.13.18). `None`, after typing
    /// whatever was passed and reporting it with the message `usage.1` and the hint
    /// `usage.2`, for any other arguments. An `axis` that names the rows has its own
    /// report, since a frame has no row index for it to name.
    fn columns_argument(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        usage: (&str, &str, &str),
    ) -> Option<NodeId> {
        let named = |body: &Self, wanted: &str| {
            let found = arguments
                .keywords
                .iter()
                .filter(|&&(name, _)| body.tree.text(name, body.text) == wanted);
            found.map(|&(_, value)| value).next()
        };
        let given = arguments.positional.len() + arguments.keywords.len();
        let axis = named(self, "axis");
        let first = match arguments.positional.as_slice() {
            [] => named(self, usage.0),
            &[first] => Some(first),
            _ => None,
        };
        match (named(self, "columns"), first, axis) {
            (Some(columns), None, None) if given == 1 => return Some(columns),
            (None, Some(first), Some(axis)) if given == 2 => {
                let across = self.tree.kind(axis) == SyntaxKind::Integer
                    && self.tree.text(axis, self.text) == "1"
                    || self.literal_text(axis) == Some("columns");
                if across {
                    return Some(first);
                }
                self.untyped(arguments);
                self.lowerer.error(
                    axis,
                    "`axis` is `1` or `\"columns\"`, written out",
                    "not the columns",
                    Some(
                        "a `DataFrame` has no row index, so there are no row labels to name; \
                         choose rows with a mask, `df[df.price > 0.0]`",
                    ),
                );
            }
            _ => {
                self.untyped(arguments);
                self.lowerer
                    .error(node, usage.1, "wrong arguments", Some(usage.2));
            }
        }
        None
    }

    /// The column names the list `list` writes, each a string literal that names a column of
    /// the frame of type `base`, none of them twice. `None` after an error.
    pub(super) fn column_names(&mut self, list: NodeId, base: Type<'db>) -> Option<Vec<String>> {
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        let mut names: Vec<String> = Vec::with_capacity(items.len());
        let mut complete = true;
        for item in items {
            match self.column_name(item, base) {
                Some(name) if names.contains(&name) => {
                    let message = format!("the column `{name}` is named twice");
                    self.lowerer.error(item, &message, "a second time", None);
                    complete = false;
                }
                Some(name) => names.push(name),
                None => complete = false,
            }
        }
        complete.then_some(names)
    }

    /// The name the string literal `node` writes, which must be a column of the frame of
    /// type `base`. `None` after an error.
    pub(super) fn column_name(&mut self, node: NodeId, base: Type<'db>) -> Option<String> {
        let name = self.written_name(node)?;
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        if columns.iter().any(|column| column.name == name) {
            return Some(name);
        }
        self.no_column(node, base, &name);
        None
    }

    /// The text of the string literal `node`, a column's name. `None`, after an error, when
    /// `node` is anything else, since a frame's type lists its columns.
    pub(super) fn written_name(&mut self, node: NodeId) -> Option<String> {
        if let Some(name) = self.literal_text(node) {
            return Some(name.to_owned());
        }
        self.expression(node, None);
        self.lowerer.error(
            node,
            "a column's name is written as a string literal",
            "not a string literal",
            Some(
                "a `DataFrame`'s type lists its columns, so each name must be known when \
                 compiling",
            ),
        );
        None
    }

    /// The type of a frame with the columns `columns`, which no struct names.
    pub(super) fn frame_of_columns(&self, columns: Vec<Column<'db>>) -> Type<'db> {
        Type::new(self.db, TypeKind::DataFrame { columns, row: None })
    }
}
