//! `agg` of one chosen column of a grouping (roadmap 3.13.75): `df.groupby("k")["v"].agg("mean")`,
//! `.agg(["mean", "std"])`, whose result has a column for each reduction under the reduction's
//! name, and `.agg(lambda s: s.max() - s.min())`, a function of the program that gives one value
//! for each group.
//!
//! The names are checked with the rules of the reductions written as methods
//! ([`frame_group_methods`](super::frame_group_methods)) and the function with those of `transform`
//! ([`group_functions`](super::group_functions)). `apply` takes a function alone, as in pandas.

use super::Body;
use super::calls::Arguments;
use super::frame_group_methods::{Chosen, Mode, Text};
use super::relations;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of the call `node` of `function` with `arguments` when it is `agg` of one chosen
    /// column of a grouping, or `apply` with a function: a frame of the keys and the new columns.
    /// `None` for any other call.
    pub(super) fn column_agg(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (frame, grouping, chosen) = self.grouped_method(function, &["agg", "apply"])?;
        let one = match chosen {
            Chosen::Every => false,
            Chosen::Index(index) => self.tree.kind(index) != SyntaxKind::List,
            Chosen::Named(_) => true,
        };
        let method = self.tree.child(function, Role::Attribute)?;
        let name = self.tree.text(method, self.text).to_owned();
        if !one || (name == "apply" && self.transforming(arguments).is_none()) {
            return None;
        }
        let base = self.check_early(frame, None);
        if !matches!(base.kind(self.db), TypeKind::DataFrame { .. }) {
            return None;
        }
        let Some((keys, mut result, complete)) = self.grouping_keys(node, Some(grouping), base)
        else {
            self.untyped(arguments);
            return Some(self.lowerer.unknown());
        };
        let read = match chosen {
            Chosen::Index(index) => self.column_name(index, base).map(|name| (name, index)),
            Chosen::Named(name) => self.grouped_attribute(name, base),
            Chosen::Every => None,
        };
        let Some(read) = read.filter(|_| complete) else {
            self.untyped(arguments);
            return Some(self.lowerer.unknown());
        };
        let added = if let Some(value) = self.transforming(arguments) {
            self.function_added((node, &name), (base, &keys), &read, arguments, &mut result)
                .unwrap_or_else(|| {
                    self.expression(value, None);
                    false
                })
        } else {
            self.reductions_added(node, (base, &keys), &read, arguments, &mut result)
        };
        if !added {
            return Some(self.lowerer.unknown());
        }
        self.walk_recorded(node, "DataFrame.agg", frame);
        Some(self.frame_of_columns(result))
    }

    /// Adds to `result` the column that the function in `arguments` of the call `node` of `method`
    /// gives for the values of the column `read`, named with the node that names it, of the frame
    /// `base` grouped by `keys`. False after a report.
    fn function_added(
        &mut self,
        (node, method): (NodeId, &str),
        (base, keys): (Type<'db>, &[String]),
        (read, at): &(String, NodeId),
        arguments: &Arguments,
        result: &mut Vec<Column<'db>>,
    ) -> Option<bool> {
        if keys.contains(read) {
            let message = format!("a grouping cannot reduce `{read}`, one of its keys, yet");
            let hint = "the result already holds each group's value of it";
            self.untyped(arguments);
            self.lowerer
                .error(*at, &message, "a key, not a value", Some(hint));
            return Some(false);
        }
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let column = columns.iter().find(|column| column.name == *read)?;
        let held = match *column.element.kind(self.db) {
            TypeKind::Optional(element) => element,
            _ => column.element,
        };
        if !self.holds_numbers(held) {
            let message = format!(
                "a function given to `{method}` reads a column of numbers, and `{read}` holds `{}`",
                self.show(held)
            );
            self.untyped(arguments);
            self.lowerer.error(node, &message, "not numbers", None);
            return Some(false);
        }
        let element = self.reduced_by(column, method, arguments)?;
        if relations::is_unknown(self.db, element) {
            return Some(false);
        }
        Some(self.added(result, read, element, *at))
    }

    /// Adds to `result` the columns that `arguments` of the call `node` of `agg` ask for of the
    /// column `read`, named with the node that names it, of the frame `base` grouped by `keys`: one
    /// under its own name for a reduction's name, and one under each reduction's name for a list of
    /// them. False after a report.
    fn reductions_added(
        &mut self,
        node: NodeId,
        (base, keys): (Type<'db>, &[String]),
        (read, at): &(String, NodeId),
        arguments: &Arguments,
        result: &mut Vec<Column<'db>>,
    ) -> bool {
        let form = match (arguments.positional.as_slice(), arguments.keywords.len()) {
            (&[form], 0) => Some((form, self.tree.kind(form))),
            _ => None,
        };
        let named = match form {
            Some((form, SyntaxKind::StringLiteral)) => vec![form],
            Some((form, SyntaxKind::List)) => self.tree.children_with(form, Role::Item).collect(),
            _ => Vec::new(),
        };
        if named.is_empty() {
            if form.is_none_or(|(_, kind)| kind != SyntaxKind::List) {
                self.untyped(arguments);
            }
            let message = "`agg` of one column takes a reduction's name, a list of them, or a \
                           function of a group's values";
            let hint = "for example `.agg(\"mean\")`, `.agg([\"mean\", \"max\"])` or \
                        `.agg(lambda s: s.max() - s.min())`";
            self.lowerer
                .error(node, message, "wrong arguments", Some(hint));
            return false;
        }
        let listed = form.is_some_and(|(_, kind)| kind == SyntaxKind::List);
        let mode = Mode {
            every: false,
            listed: false,
            text: Text::Reduced,
        };
        let mut complete = true;
        for item in named {
            let Some(how) = self.agg_reduction(item) else {
                complete = false;
                continue;
            };
            let mut new = Vec::new();
            if how == "size" {
                new.push(Column {
                    name: read.clone(),
                    element: self.int_type(),
                });
            } else {
                let read = vec![(read.clone(), *at)];
                complete &= self.reduce_columns(base, keys, &mut new, &how, read, mode);
            }
            if let Some(column) = new.pop() {
                let name = if listed { &how } else { read };
                complete &= self.added(result, name, column.element, item);
            }
        }
        complete
    }
}
