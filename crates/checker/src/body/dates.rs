//! Operations on a whole array of Python's `datetime`s or `timedelta`s, such as a frame's column
//! `when: datetime` (roadmap 3.13.60), each element by element, as pandas has them:
//!
//! - `df.when >= start`, and the other comparisons, with one value or another array, give an
//!   array of `bool`s, which chooses rows.
//! - `df.when - start` gives an array of `timedelta`s, and `df.when + gap` one of `datetime`s.
//! - Spans are added and subtracted, and `gaps / timedelta(hours=1)` gives numbers.
//!
//! Lowering builds each as a call of the library's `<std>/frame_dates.byn`, which it chooses from
//! the types of the two sides, so nothing is recorded here but the type of the result.

use super::calls::Arguments;
use super::{Body, relations};
use crate::frames::ColumnClass;
use syntax::{NodeId, Operator};
use types::{Float, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// What `ty`, one value or an array of rank 1, holds when that is a `datetime` or a
    /// `timedelta`, and whether it is an array.
    pub(super) fn dated(&self, ty: Type<'db>) -> Option<(ColumnClass, bool)> {
        let (element, many) = match *ty.kind(self.db) {
            TypeKind::Array { element, rank: 1 } => (element, true),
            _ => (ty, false),
        };
        let class = ColumnClass::of(self.db, element)?;
        class.is_plain().then_some((class, many))
    }

    /// Both sides of an operation where each holds dates or spans and one or both are an array.
    fn dated_sides(&self, left: Type<'db>, right: Type<'db>) -> Option<(ColumnClass, ColumnClass)> {
        let ((one, many), (other, others)) = (self.dated(left)?, self.dated(right)?);
        (many || others).then_some((one, other))
    }

    /// The type of `left operator right` at `node` where one side is an array of dates or spans,
    /// reporting another side or an operator that does not go with it. `None` for other operands.
    pub(super) fn dated_binary(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        self.dated_result(operator, left, right)
            .or_else(|| self.dated_refused((node, operator, "combine"), left, right))
    }

    /// The type of `left operator right` where one side is an array of dates or spans and the other
    /// an array or one value of them, or `None` for other operands and for an operator the two do
    /// not have.
    fn dated_result(
        &self,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        use ColumnClass::{Moment, Span};
        let sides = self.dated_sides(left, right)?;
        let element_of = |ty: Type<'db>| match *ty.kind(self.db) {
            TypeKind::Array { element, .. } => element,
            _ => ty,
        };
        let element = match (operator, sides) {
            (Operator::Add | Operator::Subtract, (Moment | Span, Span)) => element_of(left),
            (Operator::Subtract, (Moment, Moment)) => self.span_type(element_of(left))?,
            (Operator::Divide, (Span, Span)) => {
                Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
            }
            _ => return None,
        };
        Some(Type::new(self.db, TypeKind::Array { element, rank: 1 }))
    }

    /// The type of what `moment - moment` gives, `timedelta`, which the `datetime` type `moment`
    /// names in its own `__sub__`.
    fn span_type(&self, moment: Type<'db>) -> Option<Type<'db>> {
        self.operator_methods(moment, "__sub__")
            .into_iter()
            .map(|(_, signature)| self.operator_value(&signature))
            .find(|&given| ColumnClass::of(self.db, given) == Some(ColumnClass::Span))
    }

    /// The type after an error at `node` that `operator` does not `verb`, `compare` or `combine`,
    /// `left` and `right`, one of which is an array of dates or spans and the other something
    /// else, such as the text of a date. `None`, with nothing reported, for other operands.
    fn dated_refused(
        &mut self,
        (node, operator, verb): (NodeId, Operator, &str),
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        let array = |ty| self.dated(ty).filter(|&(_, many)| many);
        let (class, _) = array(left).or_else(|| array(right))?;
        if relations::is_open(self.db, left) || relations::is_open(self.db, right) {
            return None;
        }
        let hint = if class == ColumnClass::Moment {
            "a column of dates is compared with a `datetime` or another such column, \
             `df.when >= datetime(2026, 1, 1)`, and a text is made one by \
             `datetime.fromisoformat(text)`; `- start` gives spans, and `+ timedelta(days=1)` dates"
        } else {
            "a column of spans is compared with a `timedelta` or another such column, \
             `df.gap > timedelta(hours=1)`, added to one, and divided by one, which gives numbers"
        };
        let message = format!(
            "`{}` cannot {verb} `{}` and `{}`",
            operator.symbol(),
            self.show(left),
            self.show(right)
        );
        let error = self
            .lowerer
            .error(node, &message, "no such operation", Some(hint));
        Some(error)
    }

    /// The type of the comparison `left operator right` at `node`, an array of `bool`s, where one
    /// side is an array of dates and the other an array or one of them, or the two hold spans.
    /// Any other value beside such an array is reported, and so is `in` one. `None` for other
    /// operands, and for `is`.
    pub(super) fn dated_comparison(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        let compares = matches!(
            operator,
            Operator::Equal
                | Operator::NotEqual
                | Operator::Less
                | Operator::LessEqual
                | Operator::Greater
                | Operator::GreaterEqual
        );
        if matches!(operator, Operator::In | Operator::NotIn)
            && self.dated(right).is_some_and(|(_, many)| many)
        {
            let message = format!("`in` does not look through `{}` yet", self.show(right));
            let hint = "compare each element: `(df.when == day).any()`";
            return Some(
                self.lowerer
                    .error(node, &message, "not built yet", Some(hint)),
            );
        }
        if !compares {
            return None;
        }
        if self
            .dated_sides(left, right)
            .is_none_or(|(one, other)| one != other)
        {
            return self.dated_refused((node, operator, "compare"), left, right);
        }
        let element = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        Some(Type::new(self.db, TypeKind::Array { element, rank: 1 }))
    }

    /// Reports the method `name`, called at `node` on `base`, an array of dates or spans, when it
    /// needs numbers: `sum`, `prod` and `dot`, and `argmax` or `argmin` of more than one line.
    /// `None` for any other method and any other array.
    pub(super) fn dated_method_refused(
        &mut self,
        node: NodeId,
        name: &str,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let class = ColumnClass::of(self.db, element).filter(|class| class.is_plain())?;
        let hint = match name {
            "argmax" | "argmin" if self.dated(base).is_none() => {
                "choose one line first, as in `a[0]` or `a[:, 0]`"
            }
            "sum" if class == ColumnClass::Span => {
                "add the seconds: `timedelta(seconds=gaps.dt.total_seconds().sum())`"
            }
            "sum" | "prod" | "dot" => {
                "take numbers from it first, such as `gaps / timedelta(hours=1)` of spans; `max` \
                 and `min` give its last and its first element in order"
            }
            _ => return None,
        };
        self.untyped(arguments);
        let message = format!("`{}` has no `{name}`", self.show(base));
        let error = self
            .lowerer
            .error(node, &message, "not numbers", Some(hint));
        Some(error)
    }
}
