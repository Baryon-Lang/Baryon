//! Comparisons between values of kinds that can never be equal or ordered (roadmap 1.9.423
//! and 1.9.424).
//!
//! Python answers `Color.RED == Level.LOW` or `"1" in [1, 2]` with `False`, since the two are
//! never equal, and `Color.RED < Level.LOW` with `TypeError`. Baryon types both sides, so such a
//! comparison is a mistake it can name, as it does for `f64 == str`:
//!
//! ```text
//! error: `==` cannot compare `Color` and `Level`
//! ```
//!
//! Before, an enum member compared with a member of another enum or with a number compared the
//! members' positions, and a value of another kind looked for in a list was converted to the
//! element type first, so both gave a wrong answer.

use super::Body;
use syntax::{NodeId, Operator};
use types::{Primitive, Type, TypeKind};

/// The kind of a value for comparison: two values of different kinds are never equal.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind<'db> {
    /// A number or `bool`, which compare with each other in their common type.
    Number,
    /// Text.
    Text,
    /// `None`.
    Nothing,
    /// A member of this enum, which equals only a member of the same enum.
    Member(Type<'db>),
    /// A struct, which is ordered by nothing.
    Record,
    /// A tuple.
    Tuple,
    /// A list.
    List,
    /// A dict, which is ordered by nothing.
    Dict,
}

impl<'db> Body<'db> {
    /// Reports `left` and `right` when `operator` compares values of two kinds that can never
    /// be equal, an enum member beside anything but a member of its own enum included, or orders
    /// a kind that has no order, and returns whether it did. An optional compares as its value,
    /// and beside `None`. Types this does not know, such as unions, arrays and type parameters,
    /// are left to the other checks.
    pub(super) fn unrelated(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> bool {
        let optional = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Optional(_));
        let symbol = operator.symbol();
        let ordering = matches!(
            operator,
            Operator::Less | Operator::LessEqual | Operator::Greater | Operator::GreaterEqual
        );
        let one_enum = left == right && matches!(left.kind(self.db), TypeKind::Enum(_));
        if ordering && !one_enum && (self.no_arithmetic(left) || self.no_arithmetic(right)) {
            let unordered = if self.no_arithmetic(left) {
                left
            } else {
                right
            };
            let message = format!("`{symbol}` cannot order `{}` values", self.show(unordered));
            self.lowerer.error(node, &message, "no order", None);
            return true;
        }
        let (Some(left_kind), Some(right_kind)) = (self.kind_of(left), self.kind_of(right)) else {
            return false;
        };
        if ordering && left_kind == right_kind && matches!(left_kind, Kind::List | Kind::Tuple) {
            self.ordered_sequences(node, symbol, left, right);
            return true;
        }
        let none_beside_optional = (left_kind == Kind::Nothing && optional(right))
            || (right_kind == Kind::Nothing && optional(left));
        if left_kind != right_kind && (ordering || !none_beside_optional) {
            let message = format!(
                "`{symbol}` cannot compare `{}` and `{}`",
                self.show(left),
                self.show(right)
            );
            let hint = matches!(left_kind, Kind::Member(_))
                .then_some("an enum member equals only a member of its own enum")
                .or_else(|| {
                    matches!(right_kind, Kind::Member(_))
                        .then_some("an enum member equals only a member of its own enum")
                });
            self.lowerer.error(node, &message, "different types", hint);
            return true;
        }
        false
    }

    /// Reports `left symbol right`, an ordering of two lists or two tuples: lists of elements
    /// of different kinds, which Python cannot order either, or any other, whose order is not
    /// built yet (roadmap 1.9.428).
    fn ordered_sequences(&mut self, node: NodeId, symbol: &str, left: Type<'db>, right: Type<'db>) {
        if let (&TypeKind::List(first), &TypeKind::List(second)) =
            (left.kind(self.db), right.kind(self.db))
            && let (Some(first), Some(second)) = (self.kind_of(first), self.kind_of(second))
            && first != second
        {
            let message = format!(
                "`{symbol}` cannot order `{}` and `{}`",
                self.show(left),
                self.show(right)
            );
            self.lowerer.error(node, &message, "different types", None);
            return;
        }
        let message = format!(
            "`{symbol}` on `{}` values is not built yet",
            self.show(left)
        );
        let hint = "compare the elements one at a time (roadmap 1.9.428)";
        self.lowerer
            .error(node, &message, "not built yet", Some(hint));
    }

    /// Whether no arithmetic operator applies to `ty`: a struct, an enum member, a dict,
    /// `None`, or a union of such (roadmap 1.9.425). Lists, tuples and text take `+` and `*`,
    /// which [`Body::uncombinable`] checks.
    pub(super) fn no_arithmetic(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Union(members) => members.iter().all(|&member| self.no_arithmetic(member)),
            TypeKind::Optional(_) => false,
            _ => matches!(
                self.kind_of(ty),
                Some(Kind::Record | Kind::Member(_) | Kind::Dict | Kind::Nothing)
            ),
        }
    }

    /// Reports `left operator right` when Python has no such operation for these kinds, and
    /// returns whether it did: arithmetic on a struct, an enum member, a dict or a union of
    /// those, and on a list, tuple or text except `+` of two of one kind and `*` by an integer
    /// (roadmap 1.9.425); `%` formatting text is not built yet (1.9.428). Lowering's "not
    /// handled yet" is then left for forms Python runs.
    pub(super) fn uncombinable(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> bool {
        let sequence =
            |kind: Option<Kind<'db>>| matches!(kind, Some(Kind::List | Kind::Tuple | Kind::Text));
        let integer = |ty: Type<'db>| {
            matches!(
                ty.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_) | Primitive::Bool)
            )
        };
        let (left_kind, right_kind) = (self.kind_of(left), self.kind_of(right));
        if operator == Operator::Modulo && left_kind == Some(Kind::Text) {
            let hint = "write an f-string instead: `f\"{x:5d}\"` (roadmap 1.9.428)";
            self.lowerer.error(
                node,
                "`%` formatting of text is not built yet",
                "not built yet",
                Some(hint),
            );
            return true;
        }
        let refused = if self.no_arithmetic(left) || self.no_arithmetic(right) {
            !(operator == Operator::BitOr && left_kind == Some(Kind::Dict) && left == right)
        } else if sequence(left_kind) || sequence(right_kind) {
            let repeats = operator == Operator::Multiply
                && ((sequence(left_kind) && integer(right))
                    || (sequence(right_kind) && integer(left)));
            let joins = operator == Operator::Add && left_kind == right_kind;
            let other = |kind: Option<Kind<'db>>| kind.is_none();
            !(repeats || joins || other(left_kind) || other(right_kind))
        } else {
            false
        };
        if refused {
            let message = format!(
                "`{}` cannot combine `{}` and `{}`",
                operator.symbol(),
                self.show(left),
                self.show(right)
            );
            self.lowerer
                .error(node, &message, "no such operation", None);
        }
        refused
    }

    /// Whether `ty` holds no elements to go over or look for: a struct, an enum member, `None`
    /// or a union of such. A dict holds its keys.
    pub(super) fn no_sequence_of(&self, ty: Type<'db>) -> bool {
        self.no_arithmetic(ty) && !matches!(ty.kind(self.db), TypeKind::Dict { .. })
    }

    /// Whether `ty` is a list, tuple or text, which no unary operator applies to.
    pub(super) fn sequence(&self, ty: Type<'db>) -> bool {
        !matches!(ty.kind(self.db), TypeKind::Optional(_))
            && matches!(
                self.kind_of(ty),
                Some(Kind::List | Kind::Tuple | Kind::Text)
            )
    }

    /// The kind of `ty` for [`Body::unrelated`], an optional's being its value's, or `None` for
    /// a type it leaves to other checks.
    fn kind_of(&self, ty: Type<'db>) -> Option<Kind<'db>> {
        Some(match ty.kind(self.db) {
            TypeKind::Optional(value) => return self.kind_of(*value),
            TypeKind::Primitive(_) => Kind::Number,
            TypeKind::Str => Kind::Text,
            TypeKind::None => Kind::Nothing,
            TypeKind::Enum(_) => Kind::Member(ty),
            TypeKind::Struct(_) => Kind::Record,
            TypeKind::Tuple(_) => Kind::Tuple,
            TypeKind::List(_) => Kind::List,
            TypeKind::Dict { .. } => Kind::Dict,
            _ => return None,
        })
    }

    /// Reports `sought` looked for with `in` in `container` when it can never be found there:
    /// a value of another kind than a list's elements, `"1" in [1, 2]`, or anything but text in
    /// text (roadmap 1.9.423). Dicts and arrays have their own checks.
    pub(super) fn never_found(&mut self, node: NodeId, sought: Type<'db>, container: Type<'db>) {
        match container.kind(self.db) {
            &TypeKind::List(element) => {
                let (found, held) = (self.kind_of(sought), self.kind_of(element));
                let array = matches!(
                    sought.kind(self.db),
                    TypeKind::Array { .. } | TypeKind::Fixed { .. }
                );
                if held.is_some() && ((found.is_some() && found != held) || array) {
                    let message = format!(
                        "`in` cannot find a `{}` in a `{}`",
                        self.show(sought),
                        self.show(container)
                    );
                    let hint = matches!(found, Some(Kind::Member(_)))
                        .then_some("an enum member equals only a member of its own enum");
                    self.lowerer.error(node, &message, "never equal", hint);
                }
            }
            // `None in t` is built: a tuple of values never holds `None`.
            TypeKind::Tuple(_) if !matches!(sought.kind(self.db), TypeKind::None) => {
                let hint = "look in a list instead: `x in [a, b]` (roadmap 1.9.428)";
                self.lowerer.error(
                    node,
                    "`in` on a tuple is not built yet",
                    "not built yet",
                    Some(hint),
                );
            }
            TypeKind::Str => {
                let array = matches!(
                    sought.kind(self.db),
                    TypeKind::Array { .. } | TypeKind::Fixed { .. }
                );
                let kind = self.kind_of(sought);
                if (kind.is_some() && kind != Some(Kind::Text)) || array {
                    let message =
                        format!("`in` on text looks for text, found `{}`", self.show(sought));
                    self.lowerer.error(node, &message, "not text", None);
                }
            }
            _ if matches!(container.kind(self.db), TypeKind::Primitive(_))
                || self.no_sequence_of(container) =>
            {
                let message = format!(
                    "`in` needs a list, dict, tuple, text or array, found `{}`",
                    self.show(container)
                );
                self.lowerer.error(node, &message, "not a container", None);
            }
            _ => {}
        }
    }
}
