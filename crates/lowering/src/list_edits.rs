//! The methods that put elements into a list or take them out anywhere but at its end (language
//! reference, "Lists", roadmap 1.7.54): `xs.insert(index, value)`, `xs.pop(index)`,
//! `xs.extend(values)` and `xs.clear()`.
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
    Rvalue, TerminatorKind,
};
use syntax::NodeId;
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
        let length = self.length(&list, ty, 0, node);
        let one = Operand::Constant(Constant::integer(self.int_type(), 1));
        let end = self.computed(BinaryOperator::Subtract, length, one, node);
        self.carry(&list, element, (position, end), BinaryOperator::Add, node);
        self.builtin_call(Builtin::Pop, vec![Argument::InOut(list)], place, node);
    }

    /// `xs.extend(values)`, its `None` result written into `place`: a copy of each element of the
    /// list `values` appended in order. The length is read first, so `xs.extend(xs)` doubles a
    /// list, as in Python.
    ///
    /// Cost: one pass over `values`, with the appends that grow the list.
    pub(crate) fn list_extend(
        &mut self,
        place: &Place,
        list: NodeId,
        values: NodeId,
        node: NodeId,
    ) {
        let ty = self.ty(list);
        if !self.copyable_elements(ty, "extend", node) {
            return;
        }
        let Some(list) = self.changed_place(list) else {
            return;
        };
        let source = self.borrow(values);
        let count = self.length(&source, ty, 0, node);
        self.loop_nest(&[count], &mut Vec::new(), node, &mut |builder, indices| {
            let element = source.clone().project(Projection::Index(indices.to_vec()));
            builder.append_copy(&list, element, ty, node);
        });
        self.gives_none(place, node);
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

    /// Carries the `element` at `from` of the list at `list` to the index `to`, and moves each
    /// one in between a place the other way. `step` leads from `from` to `to`: `Add` or
    /// `Subtract`.
    ///
    /// The elements move by their bits, so nothing is copied or dropped: once it is done, each is
    /// in the list once, as before. Nothing in between can panic, which would drop one twice.
    fn carry(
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
    fn keep_within(&mut self, index: Local, length: &Operand<'db>, node: NodeId) {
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
    fn computed(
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
    fn gives_none(&mut self, place: &Place, node: NodeId) {
        let nothing = Constant {
            ty: Type::new(self.db, TypeKind::None),
            value: ConstantValue::None,
        };
        self.assign(place.clone(), Rvalue::Use(Operand::Constant(nothing)), node);
    }
}
