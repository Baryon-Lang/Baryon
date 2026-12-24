//! Which two values one comparison can compare: numbers that mix, values of one type, and a
//! type parameter whose bound orders it. Split from the `operators` module, which checks the
//! comparison's chain and calls this for each link.

use super::{Body, numbers, relations};
use syntax::{NodeId, Operator};
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports two values one comparison cannot compare.
    pub(super) fn comparable(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) {
        let symbol = operator.symbol();
        if self.compares_no_function(node, symbol, (left, right)) {
            return;
        }
        if self.compared_sequences(node, operator, left, right)
            || self.compared_sets(node, operator, left, right)
        {
            return;
        }
        let ordering = matches!(
            operator,
            Operator::Less | Operator::LessEqual | Operator::Greater | Operator::GreaterEqual
        );
        let parameter = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Parameter { .. });
        let unknown = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Unknown);
        if (parameter(left) || parameter(right)) && !unknown(left) && !unknown(right) {
            if left != right {
                let message = format!(
                    "`{symbol}` cannot compare `{}` and `{}`",
                    self.show(left),
                    self.show(right)
                );
                self.lowerer.error(node, &message, "different types", None);
            } else if ordering && !self.is_ordered_parameter(left) {
                let message = format!("`{symbol}` cannot order `{}` values", self.show(left));
                let hint = format!(
                    "bound the type parameter by `Number` or `Float`: `[{}: Number]`",
                    self.show(left)
                );
                self.lowerer.error(node, &message, "no order", Some(&hint));
            }
            return;
        }
        if relations::is_open(self.db, left) || relations::is_open(self.db, right) {
            if (self.outer_kind(left) || self.outer_kind(right))
                && !matches!(operator, Operator::In | Operator::NotIn)
            {
                self.unrelated(node, operator, left, right);
            }
            return;
        }
        let containment = matches!(operator, Operator::In | Operator::NotIn);
        if !containment && self.unrelated(node, operator, left, right) {
            return;
        }
        let dict = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Dict { .. });
        if !containment && dict(left) && dict(right) {
            self.never_compared(node, (symbol, operator), (left, right));
            return;
        }
        let optional = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Optional(_));
        if !containment
            && !ordering
            && (optional(left) || optional(right))
            && self.never_compared(node, (symbol, operator), (left, right))
        {
            return;
        }
        match (left.kind(self.db), right.kind(self.db)) {
            (TypeKind::Primitive(a), TypeKind::Primitive(b)) => {
                let complex =
                    matches!(a, Primitive::Complex(_)) || matches!(b, Primitive::Complex(_));
                let mixes = if a == b {
                    true
                } else {
                    numbers::common(*a, *b).is_some()
                };
                if !mixes {
                    self.mixing_error(node, symbol, *a, *b);
                } else if ordering && (complex || *a == Primitive::Bool) {
                    let message = format!("`{symbol}` cannot order `{}` values", self.show(left));
                    self.lowerer.error(node, &message, "no order", None);
                }
            }
            (TypeKind::Enum(_), TypeKind::Enum(_)) if ordering && left == right => {
                let message = format!("`{symbol}` cannot order `{}` values", self.show(left));
                self.lowerer.error(
                    node,
                    &message,
                    "no order",
                    Some("enum members are compared with `==` and `!=`"),
                );
            }
            _ if left == right || relations::compatible(self.db, left, right) => {}
            _ if self.is_scalar(left) && self.is_scalar(right) => {
                let message = format!(
                    "`{symbol}` cannot compare `{}` and `{}`",
                    self.show(left),
                    self.show(right)
                );
                self.lowerer.error(node, &message, "different types", None);
            }
            _ => {}
        }
    }
}
