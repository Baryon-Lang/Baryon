//! pandas's short forms of what a frame does already (decision 0045, roadmap 3.13.47):
//! `df.nlargest(3, "price")` and `nsmallest`, the first rows of a sort, `df.duplicated()`, the
//! rows `drop_duplicates` takes out, `df["status"].value_counts()`, the counts of one column, and
//! `reset_index`, which programs write after a grouping and which has nothing to do here, as a
//! frame's keys are columns already.

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Column, Integer, Key, Primitive, Type, TypeKind};

/// What to write instead of a `reset_index` that would make a column of row numbers.
const NUMBERED: &str = "rows are numbered from 0 already: write `reset_index(drop=True)`, or for a \
                        column of the numbers `df.assign(index=Array.arange(len(df)))`";

impl<'db> Body<'db> {
    /// The call `node` of `callee` on a frame of type `base`, one of the methods of this module
    /// but `value_counts`. `None`, with nothing checked, for any other method.
    pub(super) fn short_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        match callee {
            "nlargest" | "nsmallest" => Some(self.extreme_rows(node, base, callee, arguments)),
            "reset_index" => Some(self.index_reset(node, base, arguments)),
            _ => None,
        }
    }

    /// `df.nlargest(n, columns)` or `nsmallest`, the call `node` of `callee`: the frame's own type.
    fn extreme_rows(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let mut given = [None; 2];
        let mut wrong = arguments.positional.len() > 2;
        for (slot, &value) in given.iter_mut().zip(&arguments.positional) {
            *slot = Some(value);
        }
        for &(keyword, value) in &arguments.keywords {
            match self.tree.text(keyword, self.text) {
                "n" => wrong |= given[0].replace(value).is_some(),
                "columns" => wrong |= given[1].replace(value).is_some(),
                _ => wrong = true,
            }
        }
        let ([Some(count), Some(by)], false) = (given, wrong) else {
            self.untyped(arguments);
            let message = format!("`{callee}` takes a number of rows, then the column to compare");
            let hint = format!("for example `df.{callee}(3, \"price\")`");
            return self
                .lowerer
                .error(node, &message, "wrong arguments", Some(&hint));
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let found = self.expression(count, Some(int));
        self.expect(count, int, found, "the number of rows is");
        let names = if self.tree.kind(by) == SyntaxKind::List {
            self.column_names(by, base)
        } else {
            self.column_name(by, base).map(|name| vec![name])
        };
        let Some(names) = names.filter(|names| !names.is_empty()) else {
            return self.lowerer.unknown();
        };
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return self.lowerer.unknown();
        };
        for name in names {
            let Some(column) = columns.iter().find(|column| column.name == name) else {
                continue;
            };
            let element = match *column.element.kind(self.db) {
                TypeKind::Optional(element) => element,
                _ => column.element,
            };
            if !matches!(
                element.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))
            ) {
                let message = format!(
                    "`{callee}` compares columns of numbers, and `{name}` holds `{}`",
                    self.show(column.element)
                );
                let hint = "sort and take the first rows: `df.sort_values(\"name\").head(3)`";
                return self.lowerer.error(by, &message, "not numbers", Some(hint));
            }
        }
        base
    }

    /// `df.reset_index(...)`, the call `node` on a frame of type `base`: that type, with its last
    /// column renamed by `name=`, as pandas names the column a grouping worked out.
    fn index_reset(&mut self, node: NodeId, base: Type<'db>, arguments: &Arguments) -> Type<'db> {
        let (mut dropped, mut name, mut wrong) = (false, None, !arguments.positional.is_empty());
        for &(keyword, value) in &arguments.keywords {
            match self.tree.text(keyword, self.text) {
                "drop" => match self.written_flag("drop", value) {
                    Some(flag) => dropped = flag,
                    None => return self.lowerer.unknown(),
                },
                "name" if self.literal_text(value).is_some() => name = Some(value),
                _ => {
                    self.expression(value, None);
                    wrong = true;
                }
            }
        }
        let grouped = self.follows_grouping(node);
        if wrong || (name.is_some() && !grouped) {
            for &value in &arguments.positional {
                self.expression(value, None);
            }
            return self.lowerer.error(
                node,
                "`reset_index` takes `drop=True`, or after a grouping `name=`",
                "wrong arguments",
                Some(
                    "a frame has no index, and a grouping's keys are columns already; a new frame \
                     is given a name with `=` in place of `inplace=True`",
                ),
            );
        }
        if !dropped && !grouped {
            return self.lowerer.error(
                node,
                "a frame has no index to make a column of",
                "no index",
                Some(NUMBERED),
            );
        }
        let Some(name) = name else {
            return base;
        };
        let written = self.literal_text(name).unwrap_or_default().to_owned();
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return self.lowerer.unknown();
        };
        let mut columns: Vec<Column<'db>> = columns.clone();
        if let Some(last) = columns.pop() {
            if columns.iter().any(|column| column.name == written) {
                let message = format!("the frame has a column `{written}` already");
                return self.lowerer.error(name, &message, "two of one name", None);
            }
            columns.push(Column {
                name: written,
                element: last.element,
            });
        }
        self.frame_of_columns(columns)
    }

    /// Whether what stands before the method called by `node` is a chain of calls with a `groupby`
    /// or a `value_counts` in it, as in `df.groupby("key").sum().sort_values("a").reset_index()`:
    /// pandas's result has the keys as its index then, and here they are columns.
    fn follows_grouping(&self, node: NodeId) -> bool {
        let mut at = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value));
        while let Some(value) = at {
            let named = |name: NodeId| {
                matches!(self.tree.text(name, self.text), "groupby" | "value_counts")
            };
            at = match self.tree.kind(value) {
                SyntaxKind::Call => self.tree.child(value, Role::Function),
                SyntaxKind::Attribute
                    if self.tree.child(value, Role::Attribute).is_some_and(named) =>
                {
                    return true;
                }
                SyntaxKind::Attribute | SyntaxKind::Subscript => {
                    self.tree.child(value, Role::Value)
                }
                _ => None,
            };
        }
        false
    }

    /// The type of the call `node` of `function` with `arguments` when it counts the values of one
    /// column of a frame, `df["status"].value_counts()` or `df.status.value_counts()`: the frame
    /// `df.value_counts("status")` gives. `None` for any other call.
    pub(super) fn column_counts(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let method = self.tree.child(function, Role::Attribute)?;
        if self.tree.text(method, self.text) != "value_counts" {
            return None;
        }
        let column = self.tree.child(function, Role::Value)?;
        let name = match self.tree.kind(column) {
            SyntaxKind::Subscript => {
                let index = self.tree.child(column, Role::Index)?;
                self.literal_text(index)?.to_owned()
            }
            SyntaxKind::Attribute => {
                let named = self.tree.child(column, Role::Attribute)?;
                self.tree.text(named, self.text).to_owned()
            }
            _ => return None,
        };
        let frame = self.tree.child(column, Role::Value)?;
        let base = self.check_early(frame, None);
        let found = match base.kind(self.db) {
            TypeKind::DataFrame { columns, .. } => columns.iter().any(|held| held.name == name),
            _ => false,
        };
        let counted = found.then(|| self.counted_column(node, base, name, arguments));
        self.forget_early(&[frame]);
        let counted = counted?;
        let call = Call {
            callee: Callee::Builtin("DataFrame.value_counts".to_owned()),
            type_arguments: Vec::new(),
            arguments: vec![Some(Key(frame))],
        };
        self.typed.calls.insert(Key(node), call);
        Some(counted)
    }
}
