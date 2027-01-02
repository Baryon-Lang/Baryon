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

use super::{Body, numbers, relations};
use crate::traits::Trait;
use std::slice;
use syntax::{NodeId, Operator, SyntaxKind};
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
    /// A set, which is ordered by what it holds.
    Set,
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
            self.refused(node, (&message, "no order"), None, &[left, right]);
            return true;
        }
        let (Some(left_kind), Some(right_kind)) = (self.kind_of(left), self.kind_of(right)) else {
            return false;
        };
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
            self.refused(node, (&message, "different types"), hint, &[left, right]);
            return true;
        }
        false
    }

    /// Whether no arithmetic operator applies to `ty`: a struct, an enum member, a dict, a set (two
    /// of one type combine, which the `sets` module checks first), a function that is not called,
    /// `None`, or a union of such (roadmap 1.9.425). Lists, tuples and text take `+` and `*`, which
    /// [`Body::uncombinable`] checks.
    pub(super) fn no_arithmetic(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Union(members) => members.iter().all(|&member| self.no_arithmetic(member)),
            TypeKind::Optional(_) => false,
            TypeKind::Function { .. } | TypeKind::Callable { .. } => true,
            _ => matches!(
                self.kind_of(ty),
                Some(Kind::Record | Kind::Member(_) | Kind::Dict | Kind::Set | Kind::Nothing)
            ),
        }
    }

    /// Reports `left operator right` when Python has no such operation for these kinds, and
    /// returns whether it did: arithmetic on a struct, an enum member, a dict or a union of
    /// those, and on a list, tuple or text except `+` of two of one kind and `*` by an integer
    /// (roadmap 1.9.425); `%` formatting text is not built yet (I.103). Lowering's "not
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
        let (left_kind, right_kind) = (self.kind_of(left), self.kind_of(right));
        if operator == Operator::Modulo && left_kind == Some(Kind::Text) {
            let hint = "write an f-string instead: `f\"{x:5d}\"` (roadmap I.103)";
            self.lowerer.error(
                node,
                "`%` formatting of text is not built yet",
                "not built yet",
                Some(hint),
            );
            return true;
        }
        if operator == Operator::BitOr && left_kind == Some(Kind::Dict) && left == right {
            let hint = if self.tree.kind(node) == SyntaxKind::AugmentedAssign {
                "`a.update(b)` copies them into `a`"
            } else {
                "copy one and add the other to it: `both = a.copy()`, then `both.update(b)`"
            };
            self.lowerer.error(
                node,
                "`|` of two dicts would copy values that own memory",
                "not copied unasked",
                Some(hint),
            );
            return true;
        }
        let refused = if self.no_arithmetic(left) || self.no_arithmetic(right) {
            true
        } else if sequence(left_kind) || sequence(right_kind) {
            let repeats = operator == Operator::Multiply
                && ((sequence(left_kind) && self.is_count(right))
                    || (sequence(right_kind) && self.is_count(left)));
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
            let hint = self.combining_note(operator, left, right);
            self.refused(node, (&message, "no such operation"), hint, &[left, right]);
        }
        refused
    }

    /// Reports `message` at `node`, with its label: an operation that no value of one of `types`
    /// has.
    ///
    /// Only a build found one on a function, a unit or one quantity until the check did, so those
    /// are reported where the program uses them, as [`unbuilt`](crate::lower::Lowerer::unbuilt)
    /// says.
    pub(super) fn refused(
        &mut self,
        node: NodeId,
        (message, label): (&str, &str),
        hint: Option<&str>,
        types: &[Type<'db>],
    ) -> Type<'db> {
        if types.iter().any(|&ty| self.left_to_builds(ty)) {
            self.lowerer.unbuilt(node, message, label, hint)
        } else {
            self.lowerer.error(node, message, label, hint)
        }
    }

    /// Reports as [`refused`](Self::refused) does where `ty` holds a type parameter, and as an
    /// error where it holds none: the check has always found `sum` and `sorted` of a function.
    pub(super) fn refused_if_open(
        &mut self,
        node: NodeId,
        report: (&str, &str),
        ty: Type<'db>,
    ) -> Type<'db> {
        if relations::is_open(self.db, ty) {
            self.refused(node, report, None, &[ty])
        } else {
            self.lowerer.error(node, report.0, report.1, None)
        }
    }

    /// Whether `ty` is a function, a unit or one quantity, or a union or an optional of one.
    fn left_to_builds(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Union(members) => members.iter().any(|&member| self.left_to_builds(member)),
            TypeKind::Optional(value) => self.left_to_builds(*value),
            TypeKind::Function { .. } | TypeKind::Callable { .. } | TypeKind::Unit(_) => true,
            _ => self.quantity_parts(ty).is_some(),
        }
    }

    /// Whether `ty` holds no elements to go over or look for: a struct, an enum member, `None`, a
    /// union of such, a unit, one quantity or a number type parameter's value. A dict holds its
    /// keys.
    pub(super) fn no_sequence_of(&self, ty: Type<'db>) -> bool {
        (self.no_arithmetic(ty) && !matches!(ty.kind(self.db), TypeKind::Dict { .. }))
            || self.scalar_parameter(ty)
            || (self.quantity_parts(ty)).is_some_and(|(value, _)| self.is_scalar(value))
            || matches!(ty.kind(self.db), TypeKind::Unit(_))
    }

    /// Whether `ty` holds a type parameter inside a list, tuple, dict, struct or function, whose
    /// outer kind decides what an operator does with it whatever the parameter stands for (roadmap
    /// 1.9.430).
    pub(super) fn outer_kind(&self, ty: Type<'db>) -> bool {
        !matches!(ty.kind(self.db), TypeKind::Parameter { .. })
            && !relations::is_unknown(self.db, ty)
            && (self.kind_of(ty).is_some() || self.no_arithmetic(ty))
    }

    /// Whether `ty` is a class with `__iter__` or `__next__`, which a `for` loop walks; Python
    /// also runs `list(it)` and `x in it` on one, which are not built yet (roadmap 1.9.442).
    pub(super) fn iterator_class(&self, ty: Type<'db>) -> bool {
        self.dunder_method(ty, "__next__").is_some() || self.dunder_method(ty, "__iter__").is_some()
    }

    /// Whether `ty` is a type parameter bound by `Number` or `Float`, whose values are numbers
    /// whatever the instance, so never a sequence (roadmap 1.9.430).
    pub(super) fn scalar_parameter(&self, ty: Type<'db>) -> bool {
        matches!(self.trait_of(ty), Some(Trait::Number | Trait::Float))
    }

    /// Whether `ty` is a list, tuple or text, which no unary operator applies to.
    pub(super) fn sequence(&self, ty: Type<'db>) -> bool {
        !matches!(ty.kind(self.db), TypeKind::Optional(_))
            && matches!(
                self.kind_of(ty),
                Some(Kind::List | Kind::Tuple | Kind::Text)
            )
    }

    /// Whether `a` and `b` are of two kinds, whose values are never equal, an optional being of
    /// its value's kind. A type of no kind known here may equal anything.
    pub(super) fn kinds_differ(&self, a: Type<'db>, b: Type<'db>) -> bool {
        matches!((self.kind_of(a), self.kind_of(b)), (Some(a), Some(b)) if a != b)
    }

    /// The kind of `ty` for [`Body::unrelated`], an optional's being its value's, or `None` for
    /// a type it leaves to other checks.
    fn kind_of(&self, ty: Type<'db>) -> Option<Kind<'db>> {
        Some(match ty.kind(self.db) {
            // One quantity is a number with a unit; an array of them is left to other checks.
            TypeKind::Optional(value) | TypeKind::Quantity { value, .. } => {
                return self.kind_of(*value);
            }
            TypeKind::Primitive(_) => Kind::Number,
            TypeKind::Str => Kind::Text,
            TypeKind::None => Kind::Nothing,
            TypeKind::Enum(_) => Kind::Member(ty),
            TypeKind::Struct(_) => Kind::Record,
            TypeKind::Tuple(_) => Kind::Tuple,
            TypeKind::List(_) => Kind::List,
            TypeKind::Dict { .. } if ty.set_item(self.db).is_some() => Kind::Set,
            TypeKind::Dict { .. } => Kind::Dict,
            _ => return None,
        })
    }

    /// Reports `sought` looked for with `in` in `container` when it can never be found there: a
    /// value of another kind than a list's elements, `"1" in [1, 2]`, or than every item of a
    /// tuple, anything but text in text (roadmap 1.9.423), or a function. Dicts and arrays have
    /// their own checks.
    pub(super) fn never_found(&mut self, node: NodeId, sought: Type<'db>, container: Type<'db>) {
        let text = matches!(container.kind(self.db), TypeKind::Str);
        if text && self.looks_for_no_function(node, "in", sought) {
            return;
        }
        match container.kind(self.db) {
            TypeKind::List(element) => {
                let items = slice::from_ref(element);
                self.never_an_item(node, "in", sought, (container, items));
            }
            TypeKind::Tuple(items) => {
                self.never_an_item(node, "in", sought, (container, items));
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
                    self.refused(node, (&message, "not text"), None, &[sought]);
                }
            }
            _ if self.iterator_class(container) => {
                let hint = "loop over it and compare each value (roadmap 1.9.442)";
                self.lowerer.error(
                    node,
                    "`in` on an iterator class is not built yet",
                    "not built yet",
                    Some(hint),
                );
            }
            _ if matches!(container.kind(self.db), TypeKind::Primitive(_))
                || self.no_sequence_of(container) =>
            {
                let message = format!(
                    "`in` needs a list, dict, tuple, text or array, found `{}`",
                    self.show(container)
                );
                let hint = self.class_hint(container, "__contains__");
                self.refused(node, (&message, "not a container"), hint, &[container]);
            }
            _ => {}
        }
    }

    /// Reports `sought in container` on a list or an array when one side is a type parameter's
    /// value and the other is not of that type, and returns whether it did (roadmap 1.9.432).
    /// Numbers of different types are not reported: `in` compares them by value, so a value
    /// no element's type can hold is simply not found (1.9.435), unlike `==`, which refuses
    /// such a pair.
    pub(super) fn mixed_membership(
        &mut self,
        node: NodeId,
        sought: Type<'db>,
        container: Type<'db>,
    ) -> bool {
        let (&TypeKind::List(element)
        | &TypeKind::Array { element, .. }
        | &TypeKind::Fixed { element, .. }) = container.kind(self.db)
        else {
            return false;
        };
        match (sought.kind(self.db), element.kind(self.db)) {
            (TypeKind::Parameter { .. }, _) | (_, TypeKind::Parameter { .. })
                if sought != element
                    && !relations::is_unknown(self.db, sought)
                    && !relations::is_unknown(self.db, element) =>
            {
                let message = format!(
                    "`in` cannot look for a `{}` in a `{}`",
                    self.show(sought),
                    self.show(container)
                );
                let hint = "a type parameter's value compares only with values of its own type";
                self.lowerer
                    .error(node, &message, "different types", Some(hint));
                true
            }
            _ => false,
        }
    }

    /// The hint for a value of type `ty` that is no index: a type parameter's value may stand
    /// for a float or a `u64` past the `i64` range, and no conversion of one is built, so the
    /// index needs the type `i64` (roadmap 1.9.432); any other whole index but an enum member
    /// may be an array's choice.
    pub(super) fn index_hint(&self, ty: Type<'db>, whole: bool) -> Option<&'static str> {
        match ty.kind(self.db) {
            TypeKind::Parameter { .. } => {
                Some("a type parameter may stand for a float; give the index the type `i64`")
            }
            TypeKind::Enum(_) => None,
            // `m[m.nonzero()]` (roadmap 1.7.99).
            TypeKind::Tuple(items)
                if items
                    .iter()
                    .any(|item| matches!(item.kind(self.db), TypeKind::Array { .. })) =>
            {
                Some("choose the elements with the mask itself: `m[m < 5]`")
            }
            _ => whole.then_some(
                "only an `Array` takes a choice of elements, `a[mask]` or `a[positions]`",
            ),
        }
    }

    /// The hint for a type parameter's value where a value of the type `wanted` is needed, such
    /// as an integer count or a `str` separator: a type parameter may stand for any type its
    /// bound allows, and no conversion of one is built, so the value needs that type (roadmap
    /// 1.9.432).
    pub(super) fn parameter_hint(&self, ty: Type<'db>, wanted: &str) -> Option<String> {
        matches!(ty.kind(self.db), TypeKind::Parameter { .. }).then(|| {
            format!(
                "a type parameter may stand for another type; give this value the type `{wanted}`"
            )
        })
    }

    /// Reports two numbers an operator or a built-in function, `symbol`, cannot mix, suggesting
    /// a conversion.
    pub(super) fn mixing_error(
        &mut self,
        node: NodeId,
        symbol: &str,
        a: Primitive,
        b: Primitive,
    ) -> Type<'db> {
        let message = format!("`{symbol}` cannot mix `{a}` and `{b}`");
        let hint = numbers::suggestion(a, b).map(|target| {
            format!("convert one side so both are the same type, such as `{target}(x)`")
        });
        let label = if a == Primitive::Bool || b == Primitive::Bool {
            "`bool` is not a number"
        } else {
            "different number types"
        };
        self.lowerer.error(node, &message, label, hint.as_deref())
    }
}
