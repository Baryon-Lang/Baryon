//! pandas's work on the parts of a column of Python's dates (roadmap 3.13.68): `df.when.dt.month`,
//! `df.when.dt.day_name()` and the rest, and `df.gap.dt.total_seconds()` of a column of
//! `timedelta`s.
//!
//! `df.when.dt` is no value: it stands only before one of these names, each of which gives a new
//! array. The name is recorded as a call of the function of the library's
//! `<std>/frame_date_parts.byn` with that name, on the array before `.dt`, so lowering builds it
//! as any call.

use super::Body;
use super::calls::Arguments;
use crate::frames::ColumnClass;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, Type, TypeKind};

/// The library's file with a function for each part.
const MODULE: &str = "frame_date_parts";

/// The parts of a date that are read as attributes, by pandas's names, with the function of each.
const PARTS: &[(&str, &str)] = &[
    ("year", "year"),
    ("month", "month"),
    ("day", "day"),
    ("hour", "hour"),
    ("minute", "minute"),
    ("second", "second"),
    ("microsecond", "microsecond"),
    ("weekday", "weekday"),
    ("dayofweek", "weekday"),
    ("day_of_week", "weekday"),
    ("dayofyear", "dayofyear"),
    ("day_of_year", "dayofyear"),
    ("quarter", "quarter"),
    ("days_in_month", "days_in_month"),
    ("daysinmonth", "days_in_month"),
    ("is_leap_year", "is_leap_year"),
    ("is_month_start", "is_month_start"),
    ("is_month_end", "is_month_end"),
    ("is_quarter_start", "is_quarter_start"),
    ("is_quarter_end", "is_quarter_end"),
    ("is_year_start", "is_year_start"),
    ("is_year_end", "is_year_end"),
];

/// The names of a date's `.dt` that are called, with the function of each.
const METHODS: &[(&str, &str)] = &[
    ("day_name", "day_name"),
    ("month_name", "month_name"),
    ("normalize", "normalize"),
    ("strftime", "strftime"),
];

/// The parts of a span of time that are read as attributes.
const SPAN_PARTS: &[(&str, &str)] = &[
    ("days", "span_days"),
    ("seconds", "span_seconds"),
    ("microseconds", "span_microseconds"),
];

/// The names of a span's `.dt` that are called.
const SPAN_METHODS: &[(&str, &str)] = &[("total_seconds", "span_total_seconds")];

impl<'db> Body<'db> {
    /// The type of `value.dt`, the attribute `node` named `name`, on an array of dates or spans of
    /// type `base`: the array's own when a name follows it, which reads the part, and otherwise an
    /// error, as a part named with no `.dt` before it is. `None` for any other attribute.
    pub(super) fn date_accessor(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        let class = self.dated_array(base)?;
        let (parts, methods) = names_of(class);
        if parts.iter().chain(methods).any(|(part, _)| *part == name) && !self.follows_dt(node) {
            let message = format!("`{}` has no attribute `{name}`", self.show(base));
            let hint = format!("a part of each element is read after `.dt`: `df.when.dt.{name}`");
            return Some(
                self.lowerer
                    .error(node, &message, "not defined", Some(&hint)),
            );
        }
        if name != "dt" {
            return None;
        }
        if self.accessors.remove(&node) {
            return Some(base);
        }
        Some(self.lowerer.error(
            node,
            "`dt` is no value of its own",
            "names no part",
            Some("name the part after it, such as `df.when.dt.month`"),
        ))
    }

    /// Which class the array `ty` of dates or spans holds; `None` for any other type.
    fn dated_array(&self, ty: Type<'db>) -> Option<ColumnClass> {
        let TypeKind::Array { element, rank: 1 } = *ty.kind(self.db) else {
            return None;
        };
        ColumnClass::of(self.db, element).filter(|class| class.is_plain())
    }

    /// Whether the attribute `node` is the name after `x.dt` of an array of dates or spans, which
    /// gives a new array on every read.
    pub(super) fn follows_dt(&self, node: NodeId) -> bool {
        let value = self.tree.child(node, Role::Value);
        value.is_some_and(|value| self.accessed(value).is_some())
    }

    /// Notes that a name follows `value` when that is written `x.dt`, before its type is found.
    pub(super) fn note_accessor(&mut self, value: NodeId) {
        let named = self.tree.child(value, Role::Attribute);
        if self.tree.kind(value) == SyntaxKind::Attribute
            && named.is_some_and(|name| self.tree.text(name, self.text) == "dt")
        {
            self.accessors.insert(value);
        }
    }

    /// The array before `.dt` and the class it holds, when `value`, already checked, is `x.dt` of
    /// an array of dates or spans.
    fn accessed(&self, value: NodeId) -> Option<(NodeId, Type<'db>, ColumnClass)> {
        let named = self.tree.child(value, Role::Attribute)?;
        let array = self.tree.child(value, Role::Value)?;
        if self.tree.kind(value) != SyntaxKind::Attribute
            || self.tree.text(named, self.text) != "dt"
        {
            return None;
        }
        let ty = self.typed.expressions.get(&Key(array)).copied()?;
        Some((array, ty, self.dated_array(ty)?))
    }

    /// The type of `x.dt.name`, the attribute `node` of `value`, `x.dt`, after recording the call
    /// that reads the part. A name that is a method or no part at all is reported. `None` when
    /// `value` is not `.dt` of an array of dates or spans.
    pub(super) fn date_part(
        &mut self,
        node: NodeId,
        value: NodeId,
        name: &str,
    ) -> Option<Type<'db>> {
        let (array, ty, class) = self.accessed(value)?;
        let (parts, methods) = names_of(class);
        if let Some((_, function)) = parts.iter().find(|(part, _)| *part == name) {
            let no_arguments = Arguments {
                positional: Vec::new(),
                keywords: Vec::new(),
            };
            return Some(self.library_method(
                node,
                (MODULE, name, function),
                (array, ty),
                &no_arguments,
            ));
        }
        let hint = if methods.iter().any(|(method, _)| *method == name) {
            format!("it is a method: `.dt.{name}(...)`")
        } else {
            unbuilt_part(class, name)
        };
        Some(self.no_date_part(node, name, &hint))
    }

    /// The type of the call `node`, `x.dt.name(...)` of `value`, `x.dt`, as
    /// [`date_part`](Self::date_part) finds that of an attribute.
    pub(super) fn date_part_call(
        &mut self,
        node: NodeId,
        value: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (array, ty, class) = self.accessed(value)?;
        let (parts, methods) = names_of(class);
        if let Some((_, function)) = methods.iter().find(|(method, _)| *method == name) {
            return Some(self.library_method(
                node,
                (MODULE, name, function),
                (array, ty),
                arguments,
            ));
        }
        self.untyped(arguments);
        let hint = if parts.iter().any(|(part, _)| *part == name) {
            format!("it is read without a call: `.dt.{name}`")
        } else {
            unbuilt_part(class, name)
        };
        Some(self.no_date_part(node, name, &hint))
    }

    /// Reports `name`, which `.dt` does not have in the form `node` writes, with `hint`.
    fn no_date_part(&mut self, node: NodeId, name: &str, hint: &str) -> Type<'db> {
        let message = format!("`dt` has no `{name}` in this form");
        self.lowerer.error(node, &message, "not a part", Some(hint))
    }
}

/// The names that are read and those that are called after `.dt` of an array of `class`.
fn names_of(class: ColumnClass) -> (Names, Names) {
    if class == ColumnClass::Span {
        (SPAN_PARTS, SPAN_METHODS)
    } else {
        (PARTS, METHODS)
    }
}

/// Names after `.dt`, each with the library's function for it.
type Names = &'static [(&'static str, &'static str)];

/// What to write in place of `name`, which `.dt` of an array of `class` does not have.
fn unbuilt_part(class: ColumnClass, name: &str) -> String {
    match (class, name) {
        (ColumnClass::Span, _) => {
            "a span has `days`, `seconds`, `microseconds` and `total_seconds()`; any other unit is \
             a division, `df.gap / timedelta(hours=1)`"
                .to_owned()
        }
        (_, "date") => {
            "`.dt.normalize()` gives each day at midnight, which prints as a date".to_owned()
        }
        (_, "isocalendar" | "week" | "weekofyear") => {
            "take the ISO week of each: `Array([t.isocalendar()[1] for t in df.when])`".to_owned()
        }
        (_, "to_period" | "floor") => {
            "for months, use the text of each, `.dt.strftime(\"%Y-%m\")`; for days, \
             `.dt.normalize()`"
                .to_owned()
        }
        _ => "`.dt` has `year`, `month`, `day`, `hour`, `minute`, `second`, `weekday`, \
              `dayofyear`, `quarter`, `day_name()`, `strftime(...)` and more; for anything else go through the \
              dates, `[t.timestamp() for t in df.when]`"
            .to_owned(),
    }
}
