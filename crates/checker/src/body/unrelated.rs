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
use crate::constant::fits;
use crate::traits::Trait;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind, Value};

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

    /// Whether `ty` holds no elements to go over or look for: a struct, an enum member, `None`,
    /// a union of such or a number type parameter's value. A dict holds its keys.
    pub(super) fn no_sequence_of(&self, ty: Type<'db>) -> bool {
        (self.no_arithmetic(ty) && !matches!(ty.kind(self.db), TypeKind::Dict { .. }))
            || self.scalar_parameter(ty)
    }

    /// Whether `ty` holds a type parameter inside a list, tuple, dict or struct, whose outer
    /// kind decides what an operator does with it whatever the parameter stands for (roadmap
    /// 1.9.430).
    pub(super) fn outer_kind(&self, ty: Type<'db>) -> bool {
        !matches!(ty.kind(self.db), TypeKind::Parameter { .. })
            && !relations::is_unknown(self.db, ty)
            && self.kind_of(ty).is_some()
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
                self.lowerer.error(node, &message, "not a container", hint);
            }
            _ => {}
        }
    }

    /// The types of `left in right`: a number literal on the left takes the type of a list's
    /// elements, as it takes an array's, a dict's keys or the other side of `==`, so
    /// `0.1 in ys` looks for an `f32` in a `list[f32]` (roadmap 1.9.434). A whole number the
    /// elements' integer type cannot hold keeps its default type and is simply not found, so
    /// `300 in xs` is `False` for a `list[u8]` (1.9.435).
    pub(super) fn membership_operands(
        &mut self,
        left: NodeId,
        right: NodeId,
    ) -> (Type<'db>, Type<'db>) {
        if !self.is_number_literal(left) {
            let sought = self.expression(left, None);
            let context = self.listed_literals(sought, right);
            return (sought, self.expression(right, context));
        }
        let container = self.expression(right, None);
        let context = match container.kind(self.db) {
            &TypeKind::List(element) => self.number_context(element),
            _ => self.number_context(container),
        };
        let context = context.filter(|&ty| {
            let TypeKind::Primitive(Primitive::Integer(integer)) = *ty.kind(self.db) else {
                return true;
            };
            !matches!(
                self.lowerer.evaluate_quietly(left),
                Some(Value::Integer(number)) if !fits(integer, number)
            )
        });
        (self.expression(left, context), container)
    }

    /// The type a list of number literals written after `in` takes when a value of type `sought`
    /// is looked for in it: the literals of `x in [0.1, 0.2]` are `f32`s beside an `x` of `f32`,
    /// as the one in `x == 0.1` is. As `f64`s, which are other numbers, none of them was ever
    /// found (roadmap 1.9.2144, issue #2261). A list of whole numbers alone is compared by value
    /// and keeps the default type, since an `f32` would round `16777217` to a number that is not
    /// in the list (roadmap 1.9.2147, issue #2301). Any other `container` takes the context
    /// [`Body::operands`] gives.
    fn listed_literals(&self, sought: Type<'db>, container: NodeId) -> Option<Type<'db>> {
        if self.tree.kind(container) != SyntaxKind::List {
            return self.number_context(sought);
        }
        let number = match sought.kind(self.db) {
            TypeKind::Optional(value) => *value,
            _ => sought,
        };
        let fraction = matches!(
            number.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_) | Primitive::Complex(_))
        );
        let items = || self.tree.children_with(container, Role::Item);
        let literals = items().all(|item| self.is_number_literal(item));
        let whole = items().next().is_some() && items().all(|item| self.is_whole_literal(item));
        (fraction && literals && !whole).then(|| Type::new(self.db, TypeKind::List(number)))
    }

    /// Whether the number literal `node` is written as a whole number, possibly signed: `3` or
    /// `-3`, but not `3.0`.
    fn is_whole_literal(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Integer => true,
            SyntaxKind::UnaryOperation => self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.is_whole_literal(value)),
            _ => false,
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
