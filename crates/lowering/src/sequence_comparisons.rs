//! Comparisons of tuples and of lists, item by item as Python compares them (language reference,
//! "Tuples and lists"; roadmap 1.7.47): `a.shape == b.shape`, `(year, month) < (2026, 6)`,
//! `xs != ys`, and `x in t` on a tuple or on a list of tuples or lists.
//!
//! Two sequences are equal when they have the same length and every pair of items is equal, and
//! the walk stops at the first pair that is not. The order of two is the order of their first
//! unequal pair, or of their lengths when one is the start of the other. An item may itself be a
//! tuple, a list or a `T | None`, so both walks are recursive over the types; the loops they
//! write are as deep as the lists are nested.
//!
//! Both sides are only read, never copied or moved. An item is compared with `==` alone, so a
//! tuple that holds a NaN is not equal to itself, where Python first asks whether the two items
//! are one object.

use crate::builder::Builder;
use crate::item_comparisons::Compared;
use crate::operators::comparison;
use crate::unit_items::Meeting;
use mir::{
    BinaryOperator, BlockId, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind,
};
use syntax::{NodeId, Operator};
use types::{Type, TypeKind};

/// How two walked lists end: the block to go to with the answer, and the answer's place.
pub(crate) struct Walk<'a> {
    /// Where the answer goes.
    pub(crate) found: &'a Place,
    /// The block that reads it.
    pub(crate) done: BlockId,
}

impl<'db> Builder<'db> {
    /// Whether `ty` is a tuple or a list, whose comparisons are this module's.
    pub(crate) fn is_sequence(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Tuple(_) | TypeKind::List(_))
    }

    /// `left operator right` for two tuples or two lists, into `place`. `previous` is the left
    /// side already computed by the link before it in a chain such as `a == b == c`. Returns the
    /// right side, for the next link, or `None` after a report.
    ///
    /// Cost: a comparison for each pair of items up to the first that decides.
    pub(crate) fn sequence_comparison(
        &mut self,
        place: Place,
        operator: Operator,
        (left, right): (NodeId, NodeId),
        previous: Option<Operand<'db>>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let side = self.previous_place(previous, left, node);
        let left = self.compared_side(side, left);
        let side = self.borrow(right);
        let right = self.compared_side(side, right);
        let symbol = operator.symbol();
        if !self.items_compare(&left, &right, symbol, node) {
            return None;
        }
        // The answer is worked out apart from `place`, which may be an item that is read.
        let found = Place::from(self.temporary(self.boolean_type(), node));
        if matches!(operator, Operator::Equal | Operator::NotEqual) {
            self.items_equal(&found, &left, &right, node);
        } else {
            self.items_ordered(&found, comparison(operator)?, &left, &right, node);
        }
        self.answer(place, found, operator == Operator::NotEqual, node);
        Some(Operand::Copy(right.place))
    }

    /// The place of the left side of a comparison: `previous`, when the link before computed it,
    /// or else `left`, borrowed.
    pub(crate) fn previous_place(
        &mut self,
        previous: Option<Operand<'db>>,
        left: NodeId,
        node: NodeId,
    ) -> Place {
        match previous {
            Some(Operand::Copy(place) | Operand::Move(place)) => place,
            Some(operand) => {
                let temporary = self.temporary(self.ty(left), node);
                self.assign(Place::from(temporary), Rvalue::Use(operand), node);
                Place::from(temporary)
            }
            None => self.borrow(left),
        }
    }

    /// `value in container` or `value not in container` into `place`, for a tuple, or for a list
    /// whose elements are tuples, lists, structs or a `T | None`: whether any item equals `value`,
    /// stopping at the first that does. The item is the left side of each `==`, as in Python. An
    /// item of another kind than `value`, as in `1 in (1, "a")`, equals nothing.
    ///
    /// Cost: up to one comparison an item.
    pub(crate) fn sequence_contains(
        &mut self,
        place: Place,
        operator: Operator,
        (value, container): (NodeId, NodeId),
        node: NodeId,
    ) {
        let side = self.borrow(value);
        let sought = self.compared_side(side, value);
        let side = self.borrow(container);
        let held = self.compared_side(side, container);
        let found = Place::from(self.temporary(self.boolean_type(), node));
        self.decide(&found, false, node);
        let done = self.new_block();
        let walk = Walk {
            found: &found,
            done,
        };
        match held.ty.kind(self.db) {
            TypeKind::Tuple(items) => {
                for (position, &item) in (0..).zip(items) {
                    let item = held.part(self.db, Projection::Field(position), item);
                    if !self.items_compare(&sought, &item, operator.symbol(), node) {
                        return;
                    }
                    self.items_equal(&found, &item, &sought, node);
                    let next = self.new_block();
                    self.branch(Operand::Copy(found.clone()), (done, next), node);
                    self.start(next);
                }
                self.terminate(TerminatorKind::Goto(done), node);
            }
            &TypeKind::List(element) => {
                let typical = held.part(self.db, Projection::Index(Vec::new()), element);
                if !self.items_compare(&sought, &typical, operator.symbol(), node) {
                    return;
                }
                let length = self.length(&held.place, held.ty, 0, node);
                let end = self.pairs(length, node, &mut |builder, index| {
                    let item = held.part(builder.db, Projection::Index(vec![index]), element);
                    builder.items_equal(walk.found, &item, &sought, node);
                    let next = builder.new_block();
                    let found = Operand::Copy(walk.found.clone());
                    builder.branch(found, (walk.done, next), node);
                    builder.start(next);
                });
                self.start(end);
                self.terminate(TerminatorKind::Goto(done), node);
            }
            _ => return self.unsupported(node, "`in` on this value"),
        }
        self.start(done);
        self.answer(place, found, operator == Operator::NotIn, node);
    }

    /// Whether a value of `left`'s type and one of `right`'s are compared by this module, all the
    /// way in; reports the first type that is not, for the operator `symbol`.
    pub(crate) fn items_compare(
        &mut self,
        left: &Compared<'db>,
        right: &Compared<'db>,
        symbol: &str,
        node: NodeId,
    ) -> bool {
        let Some(unbuilt) = self.unbuilt_item(left.ty, right.ty) else {
            return true;
        };
        let shown = unbuilt.display(self.db);
        self.unsupported(node, &format!("`{symbol}` on values of type `{shown}`"));
        false
    }

    /// The first type inside `left` and `right` whose values `==` does not compare yet: a struct
    /// other than a path or one with an [`__eq__`](Self::equality), a dict, an array, a union, or
    /// two quantities of different units or values of different type parameters. `None` when there
    /// is none, and beside a `None`, which is compared with whether a value is there.
    pub(crate) fn unbuilt_item(&self, left: Type<'db>, right: Type<'db>) -> Option<Type<'db>> {
        let present = |ty: Type<'db>| self.optional_value(ty).unwrap_or(ty);
        let (left, right) = (present(left), present(right));
        match (left.kind(self.db), right.kind(self.db)) {
            (TypeKind::None, _) | (_, TypeKind::None) => None,
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => a
                .iter()
                .zip(b)
                .find_map(|(&left, &right)| self.unbuilt_item(left, right)),
            (&TypeKind::List(a), &TypeKind::List(b)) => self.unbuilt_item(a, b),
            _ => [left, right]
                .into_iter()
                .find(|&ty| !self.is_compared(ty, left == right)),
        }
    }

    /// Whether the values of `ty`, which holds no `None`, are compared with the other side's.
    /// `same` says that both sides have this type, which a quantity or a type parameter needs.
    fn is_compared(&self, ty: Type<'db>, same: bool) -> bool {
        match ty.kind(self.db) {
            TypeKind::Tuple(_)
            | TypeKind::List(_)
            | TypeKind::Str
            | TypeKind::Primitive(_)
            | TypeKind::Enum(_) => true,
            TypeKind::Struct(_) => self.is_path(ty) || same && self.equality(ty).is_some(),
            TypeKind::Fixed { .. } | TypeKind::Callable { .. } | TypeKind::Function { .. } => false,
            _ => same && self.is_copy(ty),
        }
    }

    /// Whether the values `left` and `right` are equal, into the `bool` `found`: of types
    /// [`Self::unbuilt_item`] found nothing in. Two values of different kinds, or two tuples of
    /// different lengths, are not equal.
    pub(crate) fn items_equal(
        &mut self,
        found: &Place,
        left: &Compared<'db>,
        right: &Compared<'db>,
        node: NodeId,
    ) {
        if self.may_be_none(left.ty) || self.may_be_none(right.ty) {
            return self.present_and_equal(found, left, right, node);
        }
        match self.units_meet(left.written, right.written) {
            Meeting::Same => {}
            Meeting::Left(conversion) => {
                let left = self.in_other_unit(left, conversion, node);
                return self.numbers_equal(found, &left, right, node);
            }
            Meeting::Right(conversion) => {
                let right = self.in_other_unit(right, conversion, node);
                return self.numbers_equal(found, left, &right, node);
            }
            Meeting::Units(same) => return self.decide(found, same, node),
            Meeting::Unlike => return self.decide(found, false, node),
        }
        let is_text = |builder: &Self, ty: Type<'db>| matches!(ty.kind(builder.db), TypeKind::Str);
        match (left.ty.kind(self.db), right.ty.kind(self.db)) {
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => {
                if a.len() != b.len() || a.is_empty() {
                    return self.decide(found, a.len() == b.len(), node);
                }
                let done = self.new_block();
                for (position, (&a, &b)) in (0..).zip(a.iter().zip(b)) {
                    if position > 0 {
                        let next = self.new_block();
                        self.branch(Operand::Copy(found.clone()), (next, done), node);
                        self.start(next);
                    }
                    let left = left.part(self.db, Projection::Field(position), a);
                    let right = right.part(self.db, Projection::Field(position), b);
                    self.items_equal(found, &left, &right, node);
                }
                self.terminate(TerminatorKind::Goto(done), node);
                self.start(done);
            }
            (&TypeKind::List(a), &TypeKind::List(b)) => {
                self.lists_equal(found, (left, a), (right, b), node);
            }
            (TypeKind::Primitive(_), TypeKind::Primitive(_)) => {
                self.numbers_equal(found, left, right, node);
            }
            _ if is_text(self, left.ty) && is_text(self, right.ty)
                || self.is_path(left.ty) && self.is_path(right.ty) =>
            {
                self.texts_ordered(found, BinaryOperator::Equal, left, right, node);
            }
            _ if left.ty == right.ty && self.equality(left.ty).is_some() => {
                self.structs_equal(found, left, right, node);
            }
            _ if left.ty == right.ty => {
                let same = (BinaryOperator::Equal, left.ty);
                self.numbers_compared(found, same, left, right, node);
            }
            _ => self.decide(found, false, node),
        }
    }

    /// Whether two lists, each with the type of its elements, are equal, into `found`: first
    /// their lengths, then a loop over the pairs.
    fn lists_equal(
        &mut self,
        found: &Place,
        (left, a): (&Compared<'db>, Type<'db>),
        (right, b): (&Compared<'db>, Type<'db>),
        node: NodeId,
    ) {
        let length = self.length(&left.place, left.ty, 0, node);
        let other = self.length(&right.place, right.ty, 0, node);
        let same = Rvalue::Binary(BinaryOperator::Equal, length.clone(), other);
        self.assign(found.clone(), same, node);
        let (walk, done) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(found.clone()), (walk, done), node);
        self.start(walk);
        // At the end of the loop `found` is still true: every pair before was equal.
        let end = self.pairs(length, node, &mut |builder, index| {
            let left = left.part(builder.db, Projection::Index(vec![index]), a);
            let right = right.part(builder.db, Projection::Index(vec![index]), b);
            builder.items_equal(found, &left, &right, node);
            let next = builder.new_block();
            builder.branch(Operand::Copy(found.clone()), (next, done), node);
            builder.start(next);
        });
        self.start(end);
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(done);
    }

    /// Whether `left operator right` holds, for `<`, `<=`, `>` or `>=`, into the `bool` `found`.
    /// The checker has allowed only items that have an order: numbers, text, and tuples and
    /// lists of those.
    pub(crate) fn items_ordered(
        &mut self,
        found: &Place,
        operator: BinaryOperator,
        left: &Compared<'db>,
        right: &Compared<'db>,
        node: NodeId,
    ) {
        let done = self.new_block();
        match (left.ty.kind(self.db), right.ty.kind(self.db)) {
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => {
                for (position, (&a, &b)) in (0..).zip(a.iter().zip(b)) {
                    let left = left.part(self.db, Projection::Field(position), a);
                    let right = right.part(self.db, Projection::Field(position), b);
                    self.first_unequal(&Walk { found, done }, operator, (&left, &right), node);
                }
                self.lengths_ordered(
                    found,
                    operator,
                    (self.items(a.len()), self.items(b.len())),
                    node,
                );
            }
            (&TypeKind::List(a), &TypeKind::List(b)) => {
                let length = self.length(&left.place, left.ty, 0, node);
                let other = self.length(&right.place, right.ty, 0, node);
                let shorter = self.shorter(length.clone(), other.clone(), node);
                let end = self.pairs(shorter, node, &mut |builder, index| {
                    let left = left.part(builder.db, Projection::Index(vec![index]), a);
                    let right = right.part(builder.db, Projection::Index(vec![index]), b);
                    let walk = Walk { found, done };
                    builder.first_unequal(&walk, operator, (&left, &right), node);
                });
                self.start(end);
                self.lengths_ordered(found, operator, (length, other), node);
            }
            (TypeKind::Str, TypeKind::Str) => {
                self.texts_ordered(found, operator, left, right, node);
            }
            _ => self.numbers_ordered(found, operator, (left, right), node),
        }
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(done);
    }

    /// One pair of an ordering's walk: when `left` and `right` are not equal, their order is the
    /// answer and the walk is done; otherwise it goes on in a new block, started here.
    pub(crate) fn first_unequal(
        &mut self,
        walk: &Walk<'_>,
        operator: BinaryOperator,
        (left, right): (&Compared<'db>, &Compared<'db>),
        node: NodeId,
    ) {
        // Two texts are read once: what tells that they differ tells their order.
        let is_text = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Str);
        let order =
            (is_text(left.ty) && is_text(right.ty)).then(|| self.text_order(left, right, node));
        match &order {
            Some(order) => {
                self.order_is(walk.found, BinaryOperator::Equal, order.clone(), node);
            }
            None => self.items_equal(walk.found, left, right, node),
        }
        let (next, unequal) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(walk.found.clone()), (next, unequal), node);
        self.start(unequal);
        match order {
            Some(order) => self.order_is(walk.found, operator, order, node),
            None => self.items_ordered(walk.found, operator, left, right, node),
        }
        self.terminate(TerminatorKind::Goto(walk.done), node);
        self.start(next);
    }

    /// A loop over the positions below `length` that runs `pair` for each. Returns the block
    /// the loop ends in, not yet started; `pair` may leave the loop for a block of its own.
    fn pairs(
        &mut self,
        length: Operand<'db>,
        node: NodeId,
        pair: &mut dyn FnMut(&mut Self, Local),
    ) -> BlockId {
        let int = self.int_type();
        let index = self.temporary(int, node);
        let start = Rvalue::Use(self.items(0));
        self.assign(Place::from(index), start, node);
        let (test, body, end) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(TerminatorKind::Goto(test), node);
        self.start(test);
        let more = Place::from(self.temporary(self.boolean_type(), node));
        let counter = Operand::Copy(Place::from(index));
        let below = Rvalue::Binary(BinaryOperator::Less, counter.clone(), length);
        self.assign(more.clone(), below, node);
        self.branch(Operand::Copy(more), (body, end), node);
        self.start(body);
        pair(self, index);
        let next = Rvalue::Binary(BinaryOperator::Add, counter, self.items(1));
        self.assign(Place::from(index), next, node);
        self.terminate(TerminatorKind::Goto(test), node);
        end
    }

    /// The smaller of two lengths, in a new temporary.
    fn shorter(&mut self, a: Operand<'db>, b: Operand<'db>, node: NodeId) -> Operand<'db> {
        let least = Place::from(self.temporary(self.int_type(), node));
        self.assign(least.clone(), Rvalue::Use(a.clone()), node);
        let less = Place::from(self.temporary(self.boolean_type(), node));
        let test = Rvalue::Binary(BinaryOperator::Less, b.clone(), a);
        self.assign(less.clone(), test, node);
        let (replace, join) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(less), (replace, join), node);
        self.start(replace);
        self.assign(least.clone(), Rvalue::Use(b), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
        Operand::Copy(least)
    }

    /// The order of two sequences whose shared items are all equal: that of their lengths.
    fn lengths_ordered(
        &mut self,
        found: &Place,
        operator: BinaryOperator,
        (left, right): (Operand<'db>, Operand<'db>),
        node: NodeId,
    ) {
        self.assign(found.clone(), Rvalue::Binary(operator, left, right), node);
    }

    /// The number of items `count` as an `i64` operand.
    fn items(&self, count: usize) -> Operand<'db> {
        // A tuple is written out in a program, so its length always fits.
        let count = i128::try_from(count).unwrap_or(i128::MAX);
        Operand::Constant(Constant::integer(self.int_type(), count))
    }
}
