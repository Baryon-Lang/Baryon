//! Comparisons of tuples and of lists, which Python makes item by item (roadmap 1.7.47): which
//! two may meet, the type a literal takes from the item it is compared with, and what `in` can
//! find in a tuple.
//!
//! Each pair of items follows the rules of a comparison of the two on their own, so `a == b` on
//! two tuples is refused exactly where `a[0] == b[0]` would be: for an `i64` beside a `str`, or a
//! `u8` beside an `i64`. Two tuples of different lengths are compared as far as the shorter one
//! goes, and are unequal, as in Python.

use super::{Body, relations};
use crate::constant::fits;
use std::iter::repeat;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// Checks `left operator right` for two tuples or two lists, either of which may be a
    /// `T | None` beside `==`, and returns whether they were two of one kind. Reports the first
    /// pair of items that cannot be compared, and an order asked of items that have none.
    pub(super) fn compared_sequences(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> bool {
        let pairs: Vec<(Type<'db>, Type<'db>)> = match (
            self.value_type(left).kind(self.db),
            self.value_type(right).kind(self.db),
        ) {
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => {
                a.iter().copied().zip(b.iter().copied()).collect()
            }
            (&TypeKind::List(a), &TypeKind::List(b)) => vec![(a, b)],
            _ => return false,
        };
        let ordering = matches!(
            operator,
            Operator::Less | Operator::LessEqual | Operator::Greater | Operator::GreaterEqual
        );
        let symbol = operator.symbol();
        for (a, b) in pairs {
            let reported = self.lowerer.diagnostics.len();
            let optional = |ty: &Type<'db>| matches!(ty.kind(self.db), TypeKind::Optional(_));
            if ordering && let Some(&unordered) = [a, b].iter().find(|ty| optional(ty)) {
                let message = format!("`{symbol}` cannot order `{}` values", self.show(unordered));
                let hint = "`None` has no order, in Python either";
                self.lowerer.error(node, &message, "no order", Some(hint));
            } else if self.never_equal(a, b)
                && matches!(self.value_type(left).kind(self.db), TypeKind::List(_))
            {
                let verb = if ordering { "order" } else { "compare" };
                let message = format!(
                    "`{symbol}` cannot {verb} `{}` and `{}`",
                    self.show(left),
                    self.show(right)
                );
                self.lowerer.error(node, &message, "different types", None);
            } else if !self.never_compared(node, (symbol, operator), (a, b)) {
                self.comparable(node, operator, a, b);
            }
            if self.lowerer.diagnostics.len() > reported {
                break;
            }
        }
        true
    }

    /// The type of a present value of `ty`: the `T` of a `T | None`, or `ty` itself.
    fn value_type(&self, ty: Type<'db>) -> Type<'db> {
        match ty.kind(self.db) {
            TypeKind::Optional(value) => *value,
            _ => ty,
        }
    }

    /// Whether no value of type `a` equals one of type `b`, whose kinds differ, such as a number
    /// and a text, here or in the items of two tuples of one length or of two lists. `None` may
    /// equal a `T | None`, and a type the checker cannot judge may equal anything.
    fn never_equal(&self, a: Type<'db>, b: Type<'db>) -> bool {
        let optional = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Optional(_));
        if optional(a) && optional(b) {
            return false;
        }
        match (
            self.value_type(a).kind(self.db),
            self.value_type(b).kind(self.db),
        ) {
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => {
                a.len() == b.len() && a.iter().zip(b).any(|(&a, &b)| self.never_equal(a, b))
            }
            (&TypeKind::List(a), &TypeKind::List(b)) => self.never_equal(a, b),
            (TypeKind::None, _) if optional(b) => false,
            (_, TypeKind::None) if optional(a) => false,
            _ => self.kinds_differ(a, b),
        }
    }

    /// Reports `sought in container`, or another way it is looked for that `asked` names, on a
    /// list or a tuple when no item can equal `sought`:
    /// `"1" in [1, 2]`, `(1, 2) in names`, or `"b" in (1, 2)`. `1 in (1, "a")` is right, since one
    /// item can be equal. Nothing compares a function, so one is reported too, except for
    /// `half in [1.0]`: no number equals it, 1.0.0 builds it, and it still is `False`. `items` are
    /// the types of the container's items.
    pub(super) fn never_an_item(
        &mut self,
        node: NodeId,
        asked: &str,
        sought: Type<'db>,
        (container, items): (Type<'db>, &[Type<'db>]),
    ) {
        let in_numbers = asked == "in"
            && matches!(container.kind(self.db), TypeKind::List(item)
                if matches!(item.kind(self.db), TypeKind::Primitive(_)));
        if !in_numbers && self.compares_no_function(node, asked, (sought, sought)) {
            return;
        }
        let array = matches!(
            sought.kind(self.db),
            TypeKind::Array { .. } | TypeKind::Fixed { .. }
        );
        let never =
            |&item: &Type<'db>| self.never_equal(sought, item) || (array && self.outer_kind(item));
        if items.is_empty() || !items.iter().all(never) {
            for &item in items {
                if self.never_compared(node, (asked, Operator::Equal), (sought, item)) {
                    return;
                }
            }
            return;
        }
        let message = format!(
            "`{asked}` cannot find a `{}` in a `{}`",
            self.show(sought),
            self.show(container)
        );
        let hint = matches!(self.value_type(sought).kind(self.db), TypeKind::Enum(_))
            .then_some("an enum member equals only a member of its own enum");
        self.lowerer.error(node, &message, "never equal", hint);
    }

    /// The types of the two sides of a comparison other than `in`. A side written out in
    /// literals takes the types of the other: the number of `x == 0.1`, and each number of
    /// `pixel == (255, 0, 0)`.
    pub(super) fn compared_operands(
        &mut self,
        left: NodeId,
        right: NodeId,
    ) -> (Type<'db>, Type<'db>) {
        if self.is_literal(left) && !self.is_literal(right) {
            let right = self.expression(right, None);
            let context = self.compared_context(left, right);
            (self.expression(left, context), right)
        } else {
            let left = self.expression(left, None);
            let context = self.compared_context(right, left);
            (left, self.expression(right, context))
        }
    }

    /// The type to give `node`, compared with a value of type `other`.
    pub(super) fn compared_context(&mut self, node: NodeId, other: Type<'db>) -> Option<Type<'db>> {
        match self.tree.kind(node) {
            SyntaxKind::Tuple | SyntaxKind::List => self.literal_context(node, other, false),
            _ => (self.set_context(node, other)).or_else(|| self.number_context(other)),
        }
    }

    /// The types of `left in right`. A side written out in literals takes the types of the
    /// other, as beside `==`: `0.1 in ys` looks for an `f32` in a `list[f32]` (roadmap 1.9.434),
    /// `x in [0.1, 0.2]` looks through `f32`s for an `x` of `f32` (1.9.2144), and `pixel in
    /// [(255, 0, 0), (0, 0, 0)]` through tuples of `u8`. A list or a tuple of whole numbers alone
    /// keeps the default type beside an `f32`, which would round `16777217` to a number that is
    /// not in it (1.9.2147, issue #2301). A whole number that the other side's integer type
    /// cannot hold keeps its default type and is simply not found, so `300 in xs` is `False` for
    /// a `list[u8]` (1.9.435).
    pub(super) fn membership_operands(
        &mut self,
        left: NodeId,
        right: NodeId,
    ) -> (Type<'db>, Type<'db>) {
        if !self.is_literal(left) {
            let sought = self.expression(left, None);
            let context = match self.tree.kind(right) {
                SyntaxKind::List => {
                    let items = Type::new(self.db, TypeKind::List(sought));
                    self.literal_context(right, items, true)
                }
                SyntaxKind::Tuple => {
                    let count = self.tree.children_with(right, Role::Item).count();
                    let items = Type::new(self.db, TypeKind::Tuple(vec![sought; count]));
                    self.literal_context(right, items, true)
                }
                _ => self.number_context(sought),
            };
            return (sought, self.expression(right, context));
        }
        let container = self.expression(right, None);
        let item = match container.kind(self.db) {
            &TypeKind::List(element) => element,
            // Items of one type give it to the literal; of several, none is the one meant.
            TypeKind::Tuple(items) if items.windows(2).all(|pair| pair[0] == pair[1]) => {
                items.first().copied().unwrap_or(container)
            }
            _ => container,
        };
        let context = self.held_context(left, item);
        (self.expression(left, context), container)
    }

    /// The type to give `node`, looked for by value among items of type `item`.
    pub(super) fn held_context(&mut self, node: NodeId, item: Type<'db>) -> Option<Type<'db>> {
        self.literal_context(node, item, true)
    }

    /// Whether `node` is written out in literals: a number, a text, `True`, `False`, `None`, or
    /// a tuple or a list of those. Checking one before or after the other side of a comparison
    /// makes no difference, since it reads no variable.
    fn is_literal(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Tuple | SyntaxKind::List => self
                .tree
                .children_with(node, Role::Item)
                .all(|item| self.is_literal(item)),
            SyntaxKind::True | SyntaxKind::False | SyntaxKind::None | SyntaxKind::StringLiteral => {
                true
            }
            _ => self.is_number_literal(node),
        }
    }

    /// The type the literals of `node` give it beside a value of type `other`, or `None` for
    /// their default types. In a tuple each literal takes the type of the item across from it,
    /// and an item that is no literal is unknown, which asks nothing of it. In a list, whose
    /// items share one type, all are literals and take one type, or none does. With `by_value`,
    /// as `in` compares, a whole number that does not fit keeps its default type; beside `==`
    /// it is an error, as in `x == 300` for a `u8`.
    fn literal_context(
        &mut self,
        node: NodeId,
        other: Type<'db>,
        by_value: bool,
    ) -> Option<Type<'db>> {
        let value = self.value_type(other);
        if by_value && self.is_fraction(value) && self.is_whole_sequence(node) {
            return None;
        }
        match (self.tree.kind(node), value.kind(self.db)) {
            (SyntaxKind::Tuple, TypeKind::Tuple(types)) => {
                let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
                let across = types.iter().copied().map(Some).chain(repeat(None));
                let items = items
                    .into_iter()
                    .zip(across)
                    .map(|(item, across)| {
                        across
                            .and_then(|ty| self.literal_context(item, ty, by_value))
                            .unwrap_or_else(|| self.lowerer.unknown())
                    })
                    .collect();
                Some(Type::new(self.db, TypeKind::Tuple(items)))
            }
            (SyntaxKind::List, &TypeKind::List(element)) => {
                let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
                let mut shared = items.is_empty().then_some(element);
                for item in items {
                    let context = self
                        .literal_context(item, element, by_value)
                        .filter(|&ty| !relations::is_unknown(self.db, ty))?;
                    let first = *shared.get_or_insert(context);
                    if first != context {
                        return None;
                    }
                }
                shared.map(|item| Type::new(self.db, TypeKind::List(item)))
            }
            (SyntaxKind::Tuple | SyntaxKind::List, _) => None,
            (SyntaxKind::None, _) => (value != other).then_some(other),
            (SyntaxKind::StringLiteral, _) => Some(Type::new(self.db, TypeKind::Str)),
            (SyntaxKind::True | SyntaxKind::False, _) => {
                Some(Type::new(self.db, TypeKind::Primitive(Primitive::Bool)))
            }
            _ if self.is_number_literal(node) => {
                let number = self.number_context(value)?;
                self.takes(node, number, by_value).then_some(number)
            }
            _ => None,
        }
    }

    /// Whether `node` is a tuple or a list written in whole numbers alone, `[3, -3]` or
    /// `[(3, 4)]`. `3.0` is not a whole number, and an empty one has none.
    fn is_whole_sequence(&self, node: NodeId) -> bool {
        let mut items = self.tree.children_with(node, Role::Item).peekable();
        matches!(self.tree.kind(node), SyntaxKind::Tuple | SyntaxKind::List)
            && items.peek().is_some()
            && items.all(|item| self.is_whole_literal(item) || self.is_whole_sequence(item))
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

    /// Whether `ty` is a `Float` or `Complex` type, one of them or `None`, or a tuple or a list
    /// that holds one: a type that rounds large whole numbers.
    fn is_fraction(&self, ty: Type<'db>) -> bool {
        match self.value_type(ty).kind(self.db) {
            TypeKind::Primitive(Primitive::Float(_) | Primitive::Complex(_)) => true,
            TypeKind::Tuple(items) => items.iter().any(|&item| self.is_fraction(item)),
            TypeKind::List(item) => self.is_fraction(*item),
            _ => false,
        }
    }

    /// Whether the number literal `node` can be written as the type `number`: a fraction not as
    /// a whole number, nor an imaginary one as a real, nor, with `by_value`, a whole number as
    /// an integer type it does not fit.
    fn takes(&mut self, node: NodeId, number: Type<'db>, by_value: bool) -> bool {
        let TypeKind::Primitive(primitive) = *number.kind(self.db) else {
            return true;
        };
        if self.is_imaginary(node) {
            return matches!(primitive, Primitive::Complex(_));
        }
        match (primitive, self.lowerer.evaluate_quietly(node)) {
            (Primitive::Integer(integer), Some(Value::Integer(whole))) => {
                !by_value || fits(integer, whole)
            }
            (Primitive::Integer(_), Some(Value::Float(_))) => false,
            _ => true,
        }
    }
}
