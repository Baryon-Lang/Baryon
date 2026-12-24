//! `sum`, `any` and `all` of a generator expression, `sum(x * x for x in xs if x > 0)`, and
//! `any` and `all` of a list or a rank-1 array (roadmap 1.7.69 and 1.7.70).
//!
//! A generator is never a value: its loops run where the built-in stands, as a comprehension's
//! do (the `comprehensions` module), and each value goes straight into the total or the answer,
//! so nothing is stored. `sum` adds as it adds a list's elements (the `reductions` module), so
//! `sum(f(x) for x in xs)` and `sum([f(x) for x in xs])` have the same bits, CPython's. `any`
//! stops at the first `True` and `all` at the first `False`, as in Python, so the values after
//! it are not computed.

use crate::builder::Builder;
use crate::comprehensions::Settled;
use mir::{
    BinaryOperator, BlockId, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `sum(generator)` or `sum(generator, start)` into `place`, the call `node`, of the
    /// generator expression `values.0`, whose values are of type `values.1`.
    ///
    /// Cost: one pass of the generator's loops; each float takes about six operations to add.
    pub(crate) fn generator_sum(
        &mut self,
        place: Place,
        (generator, element): (NodeId, Type<'db>),
        start: Option<NodeId>,
        node: NodeId,
    ) {
        if !matches!(element.kind(self.db), TypeKind::Primitive(_)) {
            return self.unsupported(
                node,
                "`sum` of values that are not numbers from a generator",
            );
        }
        let Some(value) = self.tree.child(generator, Role::Value) else {
            return;
        };
        let result = self.ty(node);
        if self.is_complex(result) {
            let sum = self.complex_sum(result, start, node);
            self.each_value(generator, None, &mut |builder| {
                let read = builder.read_value(value, element);
                let term = builder.as_summand(Place::from(read), element, node);
                builder.add_to_complex_sum(sum, (term, builder.summand(element)), node);
            });
            return self.finish_complex_sum(&place, sum, node);
        }
        let total = self.temporary(result, node);
        let initial = match start {
            Some(start) => self.operand_as(start, result),
            None => Operand::Constant(self.number_constant(result, 0)),
        };
        self.assign(Place::from(total), Rvalue::Use(initial), node);
        let compensation = self.is_float(element).then(|| {
            let compensation = self.temporary(result, node);
            let zero = Operand::Constant(self.number_constant(result, 0));
            self.assign(Place::from(compensation), Rvalue::Use(zero), node);
            compensation
        });
        // CPython adds the first float to an integer start before its compensated loop. To zero,
        // which is no start at all, the compensated step adds it exactly too.
        let plain_first =
            compensation.is_some() && start.is_some_and(|start| self.is_integer(self.ty(start)));
        let begun = plain_first.then(|| self.truth_flag(false, node));
        self.each_value(generator, None, &mut |builder| {
            let read = builder.read_value(value, element);
            let term = builder.as_summand(Place::from(read), element, node);
            let term = builder.convert(term, builder.summand(element), result, node);
            match (compensation, begun) {
                (Some(compensation), Some(begun)) => {
                    builder.step_after_first((total, compensation, begun), term, result, node);
                }
                (Some(compensation), None) => {
                    builder.neumaier_step((total, compensation), term, result, node);
                }
                (None, _) => {
                    let operands = (Operand::Copy(Place::from(total)), term);
                    let add = BinaryOperator::Add;
                    builder.arithmetic(Place::from(total), add, operands, result, node);
                }
            }
        });
        if let Some(compensation) = compensation {
            self.add_compensation((total, compensation), result, node);
        }
        self.assign(place, Rvalue::Use(Operand::Copy(Place::from(total))), node);
    }

    /// `any(values)`, or `all(values)` when `all` is set, the call `node`, into `place`: whether
    /// one of the values is `True`, or whether every one is. With no values that is `False` for
    /// `any` and `True` for `all`.
    ///
    /// Cost: one pass over the values up to the one that settles it, but over a whole array,
    /// whose `True`s are counted, a loop the backend vectorizes.
    pub(crate) fn truth_of_values(
        &mut self,
        place: Place,
        all: bool,
        values: NodeId,
        node: NodeId,
    ) {
        if self.tuple_truth(&place, all, values, node) {
            return;
        }
        let ty = self
            .listed_keys((values, node))
            .unwrap_or_else(|| self.ty(values));
        if self.is_array(ty) {
            let source = self.borrow(values);
            return self.truth_of(place, all, (&source, ty), node);
        }
        let &TypeKind::List(element) = ty.kind(self.db) else {
            return self.unsupported(node, "`any` or `all` of this value");
        };
        let settled = Settled {
            found: self.temporary(self.boolean_type(), node),
            answer: self.truth_flag(all, node),
            stop: !all,
        };
        if self.tree.kind(values) == SyntaxKind::Generator {
            let Some(value) = self.tree.child(values, Role::Value) else {
                return;
            };
            self.each_value(values, Some(settled), &mut |builder| {
                let read = builder.operand_as(value, element);
                builder.assign(Place::from(settled.found), Rvalue::Use(read), value);
            });
        } else {
            let list = self.reduced_sequence(values, node).place;
            let length = self.length(&list, ty, 0, node);
            let limit = self.temporary(self.int_type(), node);
            self.assign(Place::from(limit), Rvalue::Use(length), node);
            let read = &mut |builder: &mut Self, index| {
                let at = list.clone().project(Projection::Index(vec![index]));
                let found = Place::from(settled.found);
                builder.assign(found, Rvalue::Use(Operand::Copy(at)), node);
            };
            self.counted_loop(node, (values, limit), read, &mut |builder, next, end| {
                builder.leave_when_settled(settled.found, settled, (next, end), node);
            });
        }
        let answer = Operand::Copy(Place::from(settled.answer));
        self.assign(place, Rvalue::Use(answer), node);
    }

    /// Ends a pass of a loop over the values of `any` or `all`: goes to `end` with the answer
    /// written when the `bool` in `tested` settles it, and to `next` otherwise.
    ///
    /// The answer is written as a constant on the way out, as `return True` inside a loop is, so
    /// LLVM sees that loop and vectorizes it where it would the written one.
    pub(crate) fn leave_when_settled(
        &mut self,
        tested: Local,
        settled: Settled,
        (next, end): (BlockId, BlockId),
        node: NodeId,
    ) {
        let leave = self.new_block();
        let exits = if settled.stop {
            (leave, next)
        } else {
            (next, leave)
        };
        self.branch(Operand::Copy(Place::from(tested)), exits, node);
        self.start(leave);
        let answer = Rvalue::Use(self.truth(settled.stop));
        self.assign(Place::from(settled.answer), answer, node);
        self.jump(&mut Some(end), node);
    }

    /// The value `node` of a generator, of type `element`, computed into a new temporary.
    fn read_value(&mut self, node: NodeId, element: Type<'db>) -> Local {
        let read = self.temporary(element, node);
        let value = self.operand_as(node, element);
        self.assign(Place::from(read), Rvalue::Use(value), node);
        read
    }

    /// A new `bool` temporary holding `value`.
    pub(crate) fn truth_flag(&mut self, value: bool, node: NodeId) -> Local {
        let flag = self.temporary(self.boolean_type(), node);
        self.assign(Place::from(flag), Rvalue::Use(self.truth(value)), node);
        flag
    }

    /// The constant `value`.
    pub(crate) fn truth(&self, value: bool) -> Operand<'db> {
        Operand::Constant(Constant {
            ty: self.boolean_type(),
            value: ConstantValue::Bool(value),
        })
    }

    /// Adds `term` to `total`: plainly the first time, when `begun` is `False`, and with
    /// Neumaier's compensation after that.
    pub(crate) fn step_after_first(
        &mut self,
        (total, compensation, begun): (Local, Local, Local),
        term: Operand<'db>,
        ty: Type<'db>,
        node: NodeId,
    ) {
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let held = self.temporary(ty, node);
        self.assign(Place::from(held), Rvalue::Use(term), node);
        let (first, later, join) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(copy(begun), (later, first), node);
        self.start(first);
        let sum = Rvalue::Binary(BinaryOperator::Add, copy(total), copy(held));
        self.assign(Place::from(total), sum, node);
        self.assign(Place::from(begun), Rvalue::Use(self.truth(true)), node);
        self.jump(&mut Some(join), node);
        self.start(later);
        self.neumaier_step((total, compensation), copy(held), ty, node);
        self.jump(&mut Some(join), node);
        self.start(join);
    }
}
