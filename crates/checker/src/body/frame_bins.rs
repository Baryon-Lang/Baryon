//! `cut(ages, [0, 18, 65], labels=False)` and `qcut(prices, 4, labels=False)`: the number of the
//! interval each value of a column lies in (roadmap 3.13.71), pandas's functions of these names.
//!
//! The result holds `None` for a value that lies in no interval, where pandas has NaN. pandas's
//! default names each interval in a column of ordered categories, which Baryon has no type for, so
//! `labels=False` must be written; `map` with a dict then names the numbers. A program that defines
//! a function or a variable of one of these names uses its own, as for every built-in name.

use super::Body;
use super::calls::Arguments;
use super::column_walks::{Taken, Takes};
use super::relations;
use syntax::{NodeId, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

/// The words of `duplicates=`.
const DUPLICATES: Takes = Takes::Word(&["raise", "drop"]);

/// The parameters of `cut` after its values and its intervals.
const CUT: &[Taken] = &[
    ("right", Takes::Flag, false),
    ("labels", Takes::Flag, true),
    ("include_lowest", Takes::Flag, false),
    ("duplicates", DUPLICATES, false),
];

/// The parameters of `qcut` after its values and its shares.
const QCUT: &[Taken] = &[
    ("labels", Takes::Flag, true),
    ("duplicates", DUPLICATES, false),
];

impl<'db> Body<'db> {
    /// The type of the call `node` of the built-in `name`, `cut` or `qcut`: an array of `i64` that
    /// may hold `None`.
    pub(super) fn frame_bins(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let (second, taken) = if name == "cut" {
            ("bins", CUT)
        } else {
            ("q", QCUT)
        };
        let mut rest = arguments.clone();
        let values = self.taken_out(&mut rest, "x");
        let edges = self.taken_out(&mut rest, second);
        // pandas's next parameter by position is `retbins`, which is not built.
        let too_many = rest.positional.len() > taken.len() - if name == "cut" { 2 } else { 1 };
        let (Some(values), Some(edges), false) = (values, edges, too_many) else {
            self.untyped(arguments);
            let message = format!("`{name}` takes a column of numbers and `{second}`");
            return self.lowerer.error(
                node,
                &message,
                "wrong arguments",
                Some(&format!("for example `{}`", bins_example(name))),
            );
        };
        if !self.numbered_bins(name, &rest) {
            self.untyped(arguments);
            let message = format!("`{name}` without `labels=False` is not built yet");
            let names = if name == "cut" {
                "{0: \"child\", 1: \"adult\"}"
            } else {
                "{0: \"low\", 3: \"high\"}"
            };
            let hint = format!(
                "`labels=False` gives the number of each value's interval, and `map` names them: \
                 `{}.map({names})`",
                bins_example(name)
            );
            return self
                .lowerer
                .error(node, &message, "its intervals have no names", Some(&hint));
        }
        let mut right = self.bins_values(name, values);
        right &= self.bins_edges((name, second), edges);
        right &= self.walk_arguments(node, name, taken, self.wide_float(), &rest);
        if !right {
            return self.lowerer.unknown();
        }
        let whole = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        Type::new(self.db, TypeKind::OptionalArray(whole))
    }

    /// Takes the first argument by position out of `arguments`, or the one named `name`.
    fn taken_out(&self, arguments: &mut Arguments, name: &str) -> Option<NodeId> {
        if !arguments.positional.is_empty() {
            return Some(arguments.positional.remove(0));
        }
        let named = |&(keyword, _): &(NodeId, NodeId)| self.tree.text(keyword, self.text) == name;
        let at = arguments.keywords.iter().position(named)?;
        Some(arguments.keywords.remove(at).1)
    }

    /// Whether the arguments `rest` of `name`, after the first two, say `labels=False`.
    fn numbered_bins(&self, name: &str, rest: &Arguments) -> bool {
        let position = usize::from(name == "cut");
        let keyword = rest
            .keywords
            .iter()
            .find(|(keyword, _)| self.tree.text(*keyword, self.text) == "labels")
            .map(|&(_, value)| value);
        rest.positional
            .get(position)
            .copied()
            .or(keyword)
            .is_some_and(|labels| self.tree.kind(labels) == SyntaxKind::False)
    }

    /// Whether `values`, the first argument of `name`, is a column of numbers; reports it when
    /// it is not.
    fn bins_values(&mut self, name: &str, values: NodeId) -> bool {
        let found = self.expression(values, None);
        if let TypeKind::Array { element, rank: 1 } | TypeKind::OptionalArray(element) =
            *found.kind(self.db)
            && self.holds_numbers(element)
        {
            return true;
        }
        if !relations::is_open(self.db, found) {
            let message = format!(
                "`{name}` takes a column of numbers, found `{}`",
                self.show(found)
            );
            self.lowerer
                .error(values, &message, "no column of numbers", None);
        }
        false
    }

    /// Whether `edges`, given to the parameter `parameter` of `name`, is a whole number, a list or
    /// an array of numbers; reports it when it is not.
    fn bins_edges(&mut self, (name, parameter): (&str, &str), edges: NodeId) -> bool {
        let floats = Type::new(self.db, TypeKind::List(self.wide_float()));
        let expected = (self.tree.kind(edges) == SyntaxKind::List).then_some(floats);
        let found = self.expression(edges, expected);
        let fits = match *found.kind(self.db) {
            TypeKind::List(element) => element == self.wide_float() || element == self.int_type(),
            TypeKind::Array { element, rank: 1 } => self.holds_numbers(element),
            _ => self.is_whole(found),
        };
        if !fits && !relations::is_open(self.db, found) {
            let what = if name == "cut" {
                "a number of intervals, or a list or an array of their edges"
            } else {
                "a number of parts, or a list or an array of shares from 0 to 1"
            };
            let message = format!(
                "`{parameter}` of `{name}` is {what}, found `{}`",
                self.show(found)
            );
            self.lowerer.error(edges, &message, "of another kind", None);
        }
        fits
    }
}

/// A call of `name`, `cut` or `qcut`, that is right, for a hint.
fn bins_example(name: &str) -> &'static str {
    if name == "cut" {
        "cut(df[\"age\"], [0, 18, 120], labels=False)"
    } else {
        "qcut(df[\"price\"], 4, labels=False)"
    }
}
