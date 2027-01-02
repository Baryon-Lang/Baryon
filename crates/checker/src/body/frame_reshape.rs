//! Changing the shape of a frame (roadmap 3.13.39): `df.melt(id_vars=, value_vars=, var_name=,
//! value_name=)`, `df.groupby(k).head(n)` and `tail(n)`, and what to write for `pivot` and
//! `pivot_table`.
//!
//! `melt` turns the columns of a wide table into rows: the result has the columns of `id_vars`,
//! a column of `str` that says which column each value came from, and a column of the values.
//! One column holds one type, so the columns put together must be of one type, or numbers, which
//! become `f64` when any is a float. A pivot goes the other way and makes a column for each value
//! of a column, which the compiler cannot know: the error shows the grouping that gives the same
//! numbers, one row for each pair of keys.

use super::Body;
use super::calls::Arguments;
use super::frame_groups::REDUCTIONS;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Column, Float, Integer, Key, Primitive, Type, TypeKind};

/// The arguments of `melt`, in the order pandas takes them by position.
const MELT: [&str; 4] = ["id_vars", "value_vars", "var_name", "value_name"];

/// The arguments of `pivot`, which takes them by name only, and of `pivot_table`, in the order it
/// takes them by position.
const PIVOT: [&str; 4] = ["values", "index", "columns", "aggfunc"];

impl<'db> Body<'db> {
    /// The call `node` of `melt`, `pivot` or `pivot_table`, with `callee` the method's name, on a
    /// frame of type `base`: the frame `melt` gives, or the unknown type after an error. `None`,
    /// with nothing checked, for any other method.
    pub(super) fn reshape_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        match callee {
            "melt" => Some(self.melted(node, base, arguments)),
            "pivot" | "pivot_table" => Some(self.pivoted(node, callee, arguments)),
            _ => None,
        }
    }

    /// The type of `df.melt(...)`, the call `node` with `arguments` on a frame of type `base`:
    /// the columns `id_vars` names, then `variable` and `value`, or the names `var_name` and
    /// `value_name` give them. The unknown type after an error.
    fn melted(&mut self, node: NodeId, base: Type<'db>, arguments: &Arguments) -> Type<'db> {
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return self.lowerer.unknown();
        };
        let Ok([kept, chosen, variable, value]) = self.placed(arguments, MELT) else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`melt` takes `id_vars=`, `value_vars=`, `var_name=` and `value_name=`",
                "wrong arguments",
                Some(
                    "for example `df.melt(id_vars=[\"date\"], value_vars=[\"no2\", \"o3\"], \
                     var_name=\"gas\", value_name=\"level\")`",
                ),
            );
        };
        let kept_names = kept.map_or(Some(Vec::new()), |kept| self.one_or_more(kept, base));
        let chosen_names = chosen.map(|chosen| self.one_or_more(chosen, base));
        let variable_name = self.new_name(variable, "variable");
        let value_name = self.new_name(value, "value");
        let (Some(kept_names), Some(variable_name), Some(value_name)) =
            (kept_names, variable_name, value_name)
        else {
            return self.lowerer.unknown();
        };
        let find = |name: &String| columns.iter().find(|column| column.name == *name);
        let read: Vec<&Column<'db>> = match &chosen_names {
            Some(Some(names)) => names.iter().filter_map(find).collect(),
            Some(None) => return self.lowerer.unknown(),
            None => columns
                .iter()
                .filter(|column| !kept_names.contains(&column.name))
                .collect(),
        };
        if read.is_empty() {
            return self.lowerer.error(
                chosen.unwrap_or(node),
                "`melt` needs at least one column to turn into rows",
                "no columns",
                None,
            );
        }
        let mut element = read[0].element;
        for column in &read[1..] {
            let Some(shared) = self.shared_element(element, column.element) else {
                return self.unmixed(chosen.unwrap_or(node), &read);
            };
            element = shared;
        }
        let mut result: Vec<Column<'db>> = kept_names.iter().filter_map(find).cloned().collect();
        let str = Type::new(self.db, TypeKind::Str);
        let named = self.added(&mut result, &variable_name, str, variable.unwrap_or(node))
            && self.added(&mut result, &value_name, element, value.unwrap_or(node));
        if named {
            self.frame_of_columns(result)
        } else {
            self.lowerer.unknown()
        }
    }

    /// The nodes given for `names`, the parameters of a method in order, by position or by name.
    /// `Err` when an argument is none of them, or one is given twice.
    fn placed<const N: usize>(
        &self,
        arguments: &Arguments,
        names: [&str; N],
    ) -> Result<[Option<NodeId>; N], ()> {
        let mut placed = [None; N];
        if arguments.positional.len() > N {
            return Err(());
        }
        for (place, &given) in placed.iter_mut().zip(&arguments.positional) {
            *place = Some(given);
        }
        for &(keyword, value) in &arguments.keywords {
            let keyword = self.tree.text(keyword, self.text);
            let place = names.iter().position(|name| *name == keyword).ok_or(())?;
            if placed[place].replace(value).is_some() {
                return Err(());
            }
        }
        Ok(placed)
    }

    /// The columns of the frame of type `base` that `node` names, a string literal or a list of
    /// them. `None` after an error.
    fn one_or_more(&mut self, node: NodeId, base: Type<'db>) -> Option<Vec<String>> {
        if self.tree.kind(node) == SyntaxKind::List {
            self.column_names(node, base)
        } else {
            self.column_name(node, base).map(|name| vec![name])
        }
    }

    /// The name of a new column that `node` writes as a string literal, or `unnamed` when it was
    /// left out. `None` after an error.
    fn new_name(&mut self, node: Option<NodeId>, unnamed: &str) -> Option<String> {
        match node {
            Some(node) => self.written_name(node),
            None => Some(unnamed.to_owned()),
        }
    }

    /// The type of the elements of a column that holds the values of a column of `left`s and of
    /// one of `right`s, as pandas makes one column of the two: the type itself when they are the
    /// same, `f64` for a float and any other number, `i64` for whole numbers, and one that may
    /// hold `None` when either may. `None` when no type holds both without losing any of a value.
    fn shared_element(&self, left: Type<'db>, right: Type<'db>) -> Option<Type<'db>> {
        if left == right {
            return Some(left);
        }
        let inner = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Optional(inner) => (*inner, true),
            _ => (ty, false),
        };
        let ((left, left_gaps), (right, right_gaps)) = (inner(left), inner(right));
        let number = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Float(_)) => Some(true),
            TypeKind::Primitive(Primitive::Integer(whole)) => {
                (*whole != Integer::U64).then_some(false)
            }
            _ => None,
        };
        let shared = if left == right {
            left
        } else if let (left, right) = (number(left)?, number(right)?)
            && (left || right)
        {
            Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
        } else {
            Type::new(
                self.db,
                TypeKind::Primitive(Primitive::Integer(Integer::I64)),
            )
        };
        Some(if left_gaps || right_gaps {
            Type::new(self.db, TypeKind::Optional(shared))
        } else {
            shared
        })
    }

    /// Reports at `node` that `melt` cannot put the columns `read` in one, since no type holds the
    /// values of all of them.
    fn unmixed(&mut self, node: NodeId, read: &[&Column<'db>]) -> Type<'db> {
        let columns: Vec<String> = read
            .iter()
            .map(|column| format!("`{}` holds `{}`", column.name, self.show(column.element)))
            .collect();
        let hint = format!(
            "{}: name the ones to put together with `value_vars=`, and the ones to keep beside \
             them with `id_vars=`",
            columns.join(", ")
        );
        self.lowerer.error(
            node,
            "`melt` puts columns of one type, or of numbers, in one column",
            "columns of different types",
            Some(&hint),
        )
    }

    /// Reports the call `node` of `callee`, `pivot` or `pivot_table`, whose result would have a
    /// column for each value of a column. The hint writes out the grouping that gives the same
    /// numbers from the call's own arguments.
    fn pivoted(&mut self, node: NodeId, callee: &str, arguments: &Arguments) -> Type<'db> {
        let hint = self.pivot_hint(node, callee, arguments);
        self.untyped(arguments);
        let message = format!("a `DataFrame` has no `{callee}`: its columns are part of its type");
        let label = "the columns would come from the values";
        self.lowerer.error(node, &message, label, Some(&hint))
    }

    /// What to write for the call `node` of `callee`, `pivot` or `pivot_table`: with `index=` and
    /// `columns=` written out, the grouping by both; with `columns=` alone, a loop over its
    /// groups; and otherwise an example.
    fn pivot_hint(&self, node: NodeId, callee: &str, arguments: &Arguments) -> String {
        let frame = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value))
            .filter(|&frame| self.tree.kind(frame) == SyntaxKind::Name)
            .map_or("df", |frame| self.tree.text(frame, self.text));
        // The arguments that change the layout alone, such as `margins=`, are passed over.
        let [values, index, columns, how] = [0, 1, 2, 3].map(|place: usize| {
            let named = |&&(keyword, _): &&(NodeId, NodeId)| {
                self.tree.text(keyword, self.text) == PIVOT[place]
            };
            let keyword = arguments.keywords.iter().find(named);
            let keyword = keyword.map(|&(_, value)| value);
            keyword.or_else(|| arguments.positional.get(place).copied())
        });
        let names = |node: Option<NodeId>| node.and_then(|node| self.literal_names(node));
        let how = how
            .and_then(|how| self.literal_text(how))
            .filter(|how| REDUCTIONS.contains(how))
            .unwrap_or(if callee == "pivot" { "first" } else { "mean" });
        let chosen = match names(values).as_deref() {
            Some([value]) => format!("[\"{value}\"]"),
            Some(values) => format!("[[{}]]", quoted(values)),
            None => String::new(),
        };
        match (names(index), names(columns)) {
            (Some(index), Some(columns)) => {
                let keys = quoted(&[index, columns].concat());
                format!(
                    "group by both, which gives the same numbers, one row for each pair: \
                     `{frame}.groupby([{keys}]){chosen}.{how}()`"
                )
            }
            (None, Some(columns)) if index.is_none() => {
                let keys = match columns.as_slice() {
                    [key] => format!("\"{key}\""),
                    keys => format!("[{}]", quoted(keys)),
                };
                format!(
                    "go through the groups, each a frame of its rows: \
                     `for key, group in {frame}.groupby({keys}):`"
                )
            }
            _ => format!(
                "group by both keys, which gives the same numbers, one row for each pair: \
                 `{frame}.groupby([\"a\", \"b\"])[\"c\"].{how}()`"
            ),
        }
    }

    /// The names a string literal or a list of them writes; `None` for anything else.
    fn literal_names(&self, node: NodeId) -> Option<Vec<String>> {
        let own = |node: NodeId| self.literal_text(node).map(str::to_owned);
        if self.tree.kind(node) == SyntaxKind::List {
            return self.tree.children_with(node, Role::Item).map(own).collect();
        }
        own(node).map(|name| vec![name])
    }

    /// The type of the call `node` of `function` with `arguments` when it is
    /// `df.groupby(...).head(n)` or `tail(n)`: that of `df`, whose rows it chooses. `None` for any
    /// other call.
    pub(super) fn group_rows(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let method = self.tree.child(function, Role::Attribute)?;
        let callee = self.tree.text(method, self.text);
        let name = match callee {
            "head" => "DataFrame.group_head",
            "tail" => "DataFrame.group_tail",
            _ => return None,
        };
        let grouping = self.tree.child(function, Role::Value)?;
        let frame = self.groupby_receiver(grouping)?;
        let base = self.check_early(frame, None);
        if !matches!(base.kind(self.db), TypeKind::DataFrame { .. }) {
            return None;
        }
        let keys = self.grouping_keys(node, Some(grouping), base);
        let rows = self.rows_method(node, base, callee, arguments)?;
        if rows != base || !matches!(keys, Some((_, _, true))) {
            return Some(self.lowerer.unknown());
        }
        let keyword = arguments.keywords.first().map(|&(_, value)| value);
        let count = arguments.positional.first().copied().or(keyword);
        let given = std::iter::once(frame).chain(count);
        let call = Call {
            callee: Callee::Builtin(name.to_owned()),
            type_arguments: Vec::new(),
            arguments: given.map(|node| Some(Key(node))).collect(),
        };
        self.typed.calls.insert(Key(node), call);
        Some(base)
    }
}

/// `names` as string literals with commas between them.
fn quoted(names: &[String]) -> String {
    let names: Vec<String> = names.iter().map(|name| format!("\"{name}\"")).collect();
    names.join(", ")
}
