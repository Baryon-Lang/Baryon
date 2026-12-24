//! The methods that put elements into a list or take them out anywhere but at its end (language
//! reference, "Lists", roadmap 1.7.54): `xs.insert(index, value)`, `xs.pop(index)`,
//! `xs.clear()`, and the statement `del xs[i]` (roadmap 1.7.121.2).
//!
//! Each is written with [`Builtin::Append`] and [`Builtin::Pop`], which already know how to grow
//! a list and shorten it, and plain loops, so the mid-level IR needs nothing new. An insertion
//! appends the value and carries it down to its position; `pop` with an index carries the element
//! up to the end and pops it there. LLVM turns the loop that shifts the others into one `memmove`,
//! which is what makes it as fast as Python's; moving them through a second list took 25 times as
//! long.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Constant, ConstantValue, Local, Operand, Place, Projection,
    Rvalue, SliceIndex, StatementKind, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `xs.insert(index, value)`, its `None` result written into `place`: `value` before the
    /// element at `index`, which counts from the end when it is negative. Past either end it
    /// goes there, as in Python.
    ///
    /// Cost: one pass over the elements after the position.
    pub(crate) fn list_insert(
        &mut self,
        place: &Place,
        list: NodeId,
        (index, value): (NodeId, NodeId),
        node: NodeId,
    ) {
        let ty = self.ty(list);
        let Some(element) = self.list_element(ty, node) else {
            return;
        };
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let int = self.int_type();
        let position = self.temporary(int, node);
        let index = self.operand_as(index, int);
        self.assign(Place::from(position), Rvalue::Use(index), node);
        let value = self.operand_as(value, element);
        let length = self.length(&list, ty, 0, node);
        self.keep_within(position, &length, node);
        let end = self.temporary(int, node);
        self.assign(Place::from(end), Rvalue::Use(length), node);
        let done = Place::from(self.temporary(Type::new(self.db, TypeKind::None), node));
        let arguments = vec![Argument::InOut(list.clone()), Argument::Owned(value)];
        self.builtin_call(Builtin::Append, arguments, done, node);
        self.carry(
            &list,
            element,
            (end, position),
            BinaryOperator::Subtract,
            node,
        );
        self.gives_none(place, node);
    }

    /// `xs.pop(index)` into `place`: the element at `index`, moved out. The index is checked as
    /// `xs[index]` checks it.
    ///
    /// Cost: one pass over the elements after the position.
    pub(crate) fn list_pop_at(&mut self, place: Place, list: NodeId, index: NodeId, node: NodeId) {
        let ty = self.ty(list);
        let Some(element) = self.list_element(ty, node) else {
            return;
        };
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let position = self.index(&list, ty, 0, index, false);
        self.take_out(place, list, (ty, element), position, node);
    }

    /// `xs.clear()`, its `None` result written into `place`: every element dropped and the
    /// list's memory freed.
    pub(crate) fn list_clear(&mut self, place: &Place, list: NodeId, node: NodeId) {
        let ty = self.ty(list);
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let empty = Place::from(self.temporary(ty, node));
        self.assign(empty.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.replace(list, Operand::Move(empty), node);
        self.gives_none(place, node);
    }

    /// Whether `target`, a subscript, is of a list.
    pub(crate) fn is_list_item(&self, target: NodeId) -> bool {
        (self.tree.child(target, Role::Value))
            .is_some_and(|list| matches!(self.ty(list).kind(self.db), TypeKind::List(_)))
    }

    /// `del xs[i]` or `del xs[i:j]`, whose `target` is the subscript: the elements there leave
    /// the list and are dropped. A position is checked as `xs[i]` checks it, and a range as a
    /// slice that is read.
    ///
    /// Each element after the range trades places with the one that far before it, so those
    /// removed gather at the end, where they are popped. Nothing is copied, and nothing in the
    /// exchange can panic, so any type of element can be removed.
    ///
    /// Cost: one pass over the elements after the first one removed.
    pub(crate) fn list_delete(&mut self, target: NodeId) {
        let (Some(list), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let ty = self.ty(list);
        let Some(element) = self.list_element(ty, target) else {
            return;
        };
        if self.tree.kind(index) != SyntaxKind::Slice {
            let removed = Place::from(self.temporary(element, target));
            self.list_pop_at(removed.clone(), list, index, target);
            return self.drop_removed(removed, element, target);
        }
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let SliceIndex::Range { start, length, .. } = self.slice_range(&list, ty, 0, index) else {
            return;
        };
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let after = self.computed(BinaryOperator::Add, copy(start), copy(length), target);
        let total = self.length(&list, ty, 0, target);
        let rest = self.computed(BinaryOperator::Subtract, total, copy(after), target);
        let at = |index: Local| list.clone().project(Projection::Index(vec![index]));
        self.loop_nest(
            &[copy(rest)],
            &mut Vec::new(),
            target,
            &mut |builder, done| {
                let to = builder.computed(BinaryOperator::Add, copy(start), copy(done[0]), target);
                let from =
                    builder.computed(BinaryOperator::Add, copy(after), copy(done[0]), target);
                let kept = builder.held(element, Operand::Copy(at(from)), target);
                builder.assign(at(from), Rvalue::Use(Operand::Copy(at(to))), target);
                builder.assign(at(to), Rvalue::Use(copy(kept)), target);
            },
        );
        self.loop_nest(
            &[copy(length)],
            &mut Vec::new(),
            target,
            &mut |builder, _| {
                let removed = Place::from(builder.temporary(element, target));
                let arguments = vec![Argument::InOut(list.clone())];
                builder.builtin_call(Builtin::Pop, arguments, removed.clone(), target);
                builder.drop_removed(removed, element, target);
            },
        );
    }

    /// Drops the `element` in `removed`, a temporary it was popped into.
    fn drop_removed(&mut self, removed: Place, element: Type<'db>, node: NodeId) {
        if self.needs_drop(element) {
            self.push(StatementKind::Drop(removed), node);
        }
    }

    /// Carries the `element` at `from` of the list at `list` to the index `to`, and moves each
    /// one in between a place the other way. `step` leads from `from` to `to`: `Add` or
    /// `Subtract`.
    ///
    /// The elements move by their bits, so nothing is copied or dropped: once it is done, each is
    /// in the list once, as before. Nothing in between can panic, which would drop one twice.
    pub(crate) fn carry(
        &mut self,
        list: &Place,
        element: Type<'db>,
        (from, to): (Local, Local),
        step: BinaryOperator,
        node: NodeId,
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let at = |index: Local| list.clone().project(Projection::Index(vec![index]));
        let one = Operand::Constant(Constant::integer(self.int_type(), 1));
        let (high, low) = if step == BinaryOperator::Add {
            (to, from)
        } else {
            (from, to)
        };
        let count = self.computed(BinaryOperator::Subtract, copy(high), copy(low), node);
        let carried = self.held(element, Operand::Copy(at(from)), node);
        self.loop_nest(
            &[copy(count)],
            &mut Vec::new(),
            node,
            &mut |builder, done| {
                let empty = builder.computed(step, copy(from), copy(done[0]), node);
                let next = builder.computed(step, copy(empty), one.clone(), node);
                builder.assign(at(empty), Rvalue::Use(Operand::Copy(at(next))), node);
            },
        );
        self.assign(at(to), Rvalue::Use(copy(carried)), node);
    }

    /// Turns the `i64` at `index` into a position of a list of `length` elements: a negative one
    /// counts from the end, and one past either end becomes that end.
    pub(crate) fn keep_within(&mut self, index: Local, length: &Operand<'db>, node: NodeId) {
        let zero = Operand::Constant(Constant::integer(self.int_type(), 0));
        let asked = Operand::Copy(Place::from(index));
        // Adding the length to a negative index cannot overflow, since no length is negative.
        let counted = Rvalue::Binary(BinaryOperator::Add, asked.clone(), length.clone());
        for (operator, bound, replaced) in [
            (BinaryOperator::Less, zero.clone(), counted),
            (BinaryOperator::Less, zero.clone(), Rvalue::Use(zero)),
            (
                BinaryOperator::Greater,
                length.clone(),
                Rvalue::Use(length.clone()),
            ),
        ] {
            let outside = Place::from(self.temporary(self.boolean_type(), node));
            let compared = Rvalue::Binary(operator, asked.clone(), bound);
            self.assign(outside.clone(), compared, node);
            let (replace, next) = (self.new_block(), self.new_block());
            self.branch(Operand::Copy(outside), (replace, next), node);
            self.start(replace);
            self.assign(Place::from(index), replaced, node);
            self.terminate(TerminatorKind::Goto(next), node);
            self.start(next);
        }
    }

    /// A new temporary holding `left operator right`, on two `i64`s.
    pub(crate) fn computed(
        &mut self,
        operator: BinaryOperator,
        left: Operand<'db>,
        right: Operand<'db>,
        node: NodeId,
    ) -> Local {
        let result = self.temporary(self.int_type(), node);
        let value = Rvalue::Binary(operator, left, right);
        self.assign(Place::from(result), value, node);
        result
    }

    /// Writes `None` into `place`, the result of a method that only changes its list.
    pub(crate) fn gives_none(&mut self, place: &Place, node: NodeId) {
        let nothing = Constant {
            ty: Type::new(self.db, TypeKind::None),
            value: ConstantValue::None,
        };
        self.assign(place.clone(), Rvalue::Use(Operand::Constant(nothing)), node);
    }
}
