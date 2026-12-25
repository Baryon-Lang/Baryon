//! Rows of cells: what `writerow` and `writerows` of the library's `csv` writers take (language
//! reference, "csv files", roadmap 1.7.110).
//!
//! A row of a file mixes text and numbers, `writer.writerow([name, 1.5])`, where a list has one
//! type of item. So a list, tuple or dict written in such a call is a row: each item is a cell of
//! its own type, only read, and the row is a `list[str]` or `dict[str, str]` of the text of each.
//! [`TypedBody::cell_rows`](types::TypedBody::cell_rows) lists those rows for lowering. A value
//! that is not written there, such as a variable that holds a `list[f64]` or a list of tuples,
//! keeps its type, and lowering makes the row of text from it.

use super::Body;
use super::relations::is_unknown;
use database::library_module;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Key, Parameter, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `target` is a method of a `csv` writer that takes rows of cells.
    pub(super) fn takes_rows(&self, target: &Callee<'db>) -> bool {
        let Callee::Method(item) = target else {
            return false;
        };
        let source = item.file(self.db).source(self.db);
        library_module(source.name()) == Some("csv")
            && matches!(
                self.db
                    .parse(item.file(self.db))
                    .tree()
                    .text(item.name(self.db), source.text()),
                "writerow" | "writerows"
            )
    }

    /// Checks the argument `argument` of a method that [takes rows](Self::takes_rows) against
    /// `parameter`, a row of text or a list of them, and returns its type.
    pub(super) fn row_argument(
        &mut self,
        argument: NodeId,
        parameter: &Parameter<'db>,
    ) -> Type<'db> {
        self.mark_rows(argument, parameter.ty);
        let empty = self.tree.children(argument).next().is_none();
        let found = self
            .walked_call(argument)
            .unwrap_or_else(|| self.expression(argument, empty.then_some(parameter.ty)));
        if is_unknown(self.db, found) || self.makes_rows(found, parameter.ty) {
            return found;
        }
        let message = format!(
            "`{}` has type `{}`, found `{}`",
            parameter.name,
            self.show(parameter.ty),
            self.show(found)
        );
        let label = format!("type `{}`", self.show(found));
        let hint = if self.show(parameter.ty).contains("dict") {
            "a row is a `dict` from the names to text; make one with \
             `{name: str(value) for name, value in row.items()}`"
        } else {
            "a row is a list or a tuple of text, numbers, `bool` and `None`; write another value \
             with `str(value)`"
        };
        self.lowerer.error(argument, &message, &label, Some(hint))
    }

    /// Records as rows the lists, tuples and dicts written in `node` where a row of type `ty`
    /// goes, or where a list of such rows goes.
    fn mark_rows(&mut self, node: NodeId, ty: Type<'db>) {
        let kind = self.tree.kind(node);
        match ty.kind(self.db) {
            TypeKind::Dict { .. } if kind == SyntaxKind::Dictionary => {
                self.typed.cell_rows.insert(Key(node));
            }
            TypeKind::List(item) if matches!(item.kind(self.db), TypeKind::Str) => {
                if matches!(kind, SyntaxKind::List | SyntaxKind::Tuple) {
                    self.typed.cell_rows.insert(Key(node));
                }
            }
            &TypeKind::List(row) => {
                let rows: Vec<NodeId> = match kind {
                    SyntaxKind::List | SyntaxKind::Tuple => {
                        self.tree.children_with(node, Role::Item).collect()
                    }
                    SyntaxKind::ListComprehension => {
                        self.tree.child(node, Role::Value).into_iter().collect()
                    }
                    _ => return,
                };
                for written in rows {
                    self.mark_rows(written, row);
                }
            }
            _ => {}
        }
    }

    /// The type of `node`, a list, tuple or dict display that is a row, after checking that each
    /// item is a cell. The items are only read, so a variable in a row stays usable.
    pub(super) fn cell_row(&mut self, node: NodeId) -> Type<'db> {
        let text = Type::new(self.db, TypeKind::Str);
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        if self.tree.kind(node) != SyntaxKind::Dictionary {
            for item in items {
                self.cell(item);
            }
            return Type::new(self.db, TypeKind::List(text));
        }
        for entry in items {
            let key = self.tree.child(entry, Role::Key);
            let (Some(key), Some(value)) = (key, self.tree.child(entry, Role::Value)) else {
                self.lowerer.error(
                    entry,
                    "`**` in a dict display is not supported",
                    "unpacks another dict",
                    Some("copy the other dict and set the extra keys: `merged = other.copy()`"),
                );
                continue;
            };
            let found = self.expression(key, Some(text));
            self.expect(key, text, found, "a name is");
            self.cell(value);
        }
        Type::new(
            self.db,
            TypeKind::Dict {
                key: text,
                value: text,
            },
        )
    }

    /// Checks one item of a row.
    fn cell(&mut self, item: NodeId) {
        let found = self.expression(item, None);
        if !is_unknown(self.db, found) && !self.is_cell(found) {
            let message = format!(
                "a cell is text, a number, a `bool` or `None`, found `{}`",
                self.show(found)
            );
            self.lowerer.error(
                item,
                &message,
                "not one cell",
                Some("write its text, for example with `str(value)`"),
            );
        }
    }

    /// Whether a value of type `ty` is one cell.
    fn is_cell(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Str | TypeKind::Primitive(_) | TypeKind::None => true,
            TypeKind::Optional(value) => self.is_cell(*value),
            _ => false,
        }
    }

    /// Whether lowering makes a row, or a list of rows, of type `to` from a value of type `ty`:
    /// a list, a tuple or an array of one dimension whose items are cells, or rows.
    fn makes_rows(&self, ty: Type<'db>, to: Type<'db>) -> bool {
        if ty == to {
            return true;
        }
        let &TypeKind::List(item) = to.kind(self.db) else {
            return matches!(to.kind(self.db), TypeKind::Str) && self.is_cell(ty);
        };
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => items.iter().all(|&found| self.makes_rows(found, item)),
            &TypeKind::List(found) => self.makes_rows(found, item),
            &TypeKind::Array { element, rank: 1 } => self.makes_rows(element, item),
            TypeKind::Fixed { element, shape } if shape.rank() == 1 => {
                self.makes_rows(*element, item)
            }
            _ => false,
        }
    }
}
