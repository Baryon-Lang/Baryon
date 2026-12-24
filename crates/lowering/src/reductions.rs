//! `sum(values)` and `sum(values, start)` of a list or a rank-1 array (roadmap 1.13.13), and
//! `min` and `max`: of one sequence through the `methods` module's scan, shared with `a.min()`;
//! of two or more numbers by comparing each in turn.
//!
//! A list sums as CPython 3.12 sums it, so a program ported from Python gets the same bits
//! (chief designer, 2026-11-10):
//!
//! - Integers, with an integer start, add exactly from the first, each `+` checked for overflow
//!   as the operator is (decision 0030).
//! - Integers with a float start add as floats, one at a time, with no compensation, as
//!   CPython's float loop adds an `int`.
//! - Floats add with Neumaier's compensation: a second float, `c`, collects the rounding error
//!   of each `+`, and is added once at the end when it is not zero and is finite, so it cannot
//!   turn an infinite sum into a NaN. With an integer start, or none, the first element is
//!   added to the start without compensation, as CPython adds it before its float loop starts.
//! - Complex numbers, and any numbers with a complex start, add as CPython 3.14 adds them, each
//!   part compensated (the `complex_sums` module).
//!
//! An array sums as `a.sum()` does, in `NumPy`'s pairwise order, so array code matches `NumPy`,
//! and a start is added to that sum.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether the call `node`, `name(values, rest…)`, is a reduction: `sum` of a sequence
    /// with at most a start, or `min` or `max` of one sequence or of two or more numbers.
    pub(crate) fn reduces(
        &self,
        name: &str,
        (values, rest): (NodeId, &[NodeId]),
        node: NodeId,
    ) -> bool {
        // A `Float` type parameter is a number too: `max(x, y)` on `T` compares as on `f32`
        // and `f64`.
        let number = |ty: Type<'db>| {
            matches!(ty.kind(self.db), TypeKind::Primitive(_)) || self.is_float_parameter(ty)
        };
        match name {
            "sum" => rest.len() <= 1,
            "min" | "max" if self.chooses_by_order(values, node) => true,
            "min" | "max" if rest.is_empty() => !number(self.ty(values)),
            "min" | "max" => number(self.ty(node)),
            _ => false,
        }
    }

    /// `name(values, rest…)` into `place`, a call [`Self::reduces`] accepts: `sum` here, `min`
    /// and `max` of one sequence through the scan `a.min()` uses, and of numbers by comparing
    /// each in turn.
    pub(crate) fn reduce(
        &mut self,
        place: Place,
        name: &str,
        (values, rest): (NodeId, &[NodeId]),
        node: NodeId,
    ) {
        if name != "sum" && self.chooses_by_order(values, node) {
            return self.chosen_extreme(&place, name == "min", values, node);
        }
        match name {
            "sum" => self.sum(place, (values, rest.first().copied()), node),
            _ if rest.is_empty() && self.is_sequence(self.ty(values)) => {
                self.sequence_extreme(place, name == "min", values, node);
            }
            _ if rest.is_empty() => self.array_extreme(place, name == "min", values, node),
            _ => self.min_max(place, name == "min", values, rest, node),
        }
    }

    /// `sum(sequence)` or `sum(sequence, start)` into `place` (the module documentation).
    ///
    /// Cost: one pass over the list; a float list does about six float operations per element.
    pub(crate) fn sum(
        &mut self,
        place: Place,
        (sequence, start): (NodeId, Option<NodeId>),
        node: NodeId,
    ) {
        if self.tuple_sum(&place, (sequence, start), node) {
            return;
        }
        let ty = self
            .listed_keys((sequence, node))
            .unwrap_or_else(|| self.ty(sequence));
        let element = match ty.kind(self.db) {
            TypeKind::List(element) if self.tree.kind(sequence) == SyntaxKind::Generator => {
                return self.generator_sum(place, (sequence, *element), start, node);
            }
            TypeKind::List(element) => *element,
            _ if self.is_array(ty) => {
                return match start {
                    Some(start) => self.array_sum_from(place, (sequence, start), node),
                    None => self.array_sum(place, sequence, node),
                };
            }
            _ => return self.unsupported(node, "`sum` of this value"),
        };
        let float = self.is_float(element) || self.is_float_parameter(element);
        if !float && !matches!(element.kind(self.db), TypeKind::Primitive(_)) {
            return self.unsupported(node, "`sum` of a list whose elements are not numbers");
        }
        let result = self.ty(node);
        let list = self.reduced_sequence(sequence, node).place;
        let length = self.length(&list, ty, 0, node);
        if self.is_complex(result) {
            let sum = self.complex_sum(result, start, node);
            self.index_loop((0, length), node, &mut |builder, index| {
                let at = list.clone().project(Projection::Index(vec![index]));
                let term = builder.as_summand(at, element, node);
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
        let read = |builder: &mut Self, index: Local| {
            let at = list.clone().project(Projection::Index(vec![index]));
            let value = builder.as_summand(at, element, node);
            builder.convert(value, builder.summand(element), result, node)
        };
        if !float {
            self.index_loop((0, length), node, &mut |builder, index| {
                let value = read(builder, index);
                let operands = (Operand::Copy(Place::from(total)), value);
                builder.arithmetic(
                    Place::from(total),
                    BinaryOperator::Add,
                    operands,
                    result,
                    node,
                );
            });
            return self.assign(place, Rvalue::Use(Operand::Copy(Place::from(total))), node);
        }
        // CPython adds the first float to an integer start before its compensated loop.
        let plain_first = start.is_none_or(|start| self.is_integer(self.ty(start)));
        let first = if plain_first {
            self.add_first(
                total,
                &length,
                &mut |builder| {
                    let index = builder.zero_index(node);
                    read(builder, index)
                },
                node,
            );
            1
        } else {
            0
        };
        let compensation = self.temporary(result, node);
        let zero = Operand::Constant(self.number_constant(result, 0));
        self.assign(Place::from(compensation), Rvalue::Use(zero), node);
        self.index_loop((first, length), node, &mut |builder, index| {
            let value = read(builder, index);
            builder.neumaier_step((total, compensation), value, result, node);
        });
        self.add_compensation((total, compensation), result, node);
        self.assign(place, Rvalue::Use(Operand::Copy(Place::from(total))), node);
    }

    /// `min(first, rest…)` when `smallest`, else `max(…)`, of numbers, its result written into
    /// `place`. As in Python, an argument replaces the best so far only when it is strictly
    /// smaller (or larger), so the first of equal values wins and a `nan` after the first
    /// argument is skipped.
    fn min_max(
        &mut self,
        place: Place,
        smallest: bool,
        first: NodeId,
        rest: &[NodeId],
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let arguments = [&[first], rest].concat();
        self.extreme_of(
            place,
            smallest,
            (arguments.len(), ty),
            node,
            &mut |builder, at| builder.operand_as(arguments[at], ty),
        );
    }

    /// `min(sequence)` when `smallest`, else `max(sequence)`, of a list or of a tuple of
    /// numbers, into `place`. A tuple's items are compared as the arguments of `min(a, b)` are,
    /// one comparison an item; a list is scanned as `a.min()` scans an array.
    fn sequence_extreme(&mut self, place: Place, smallest: bool, sequence: NodeId, node: NodeId) {
        let TypeKind::Tuple(items) = self.ty(sequence).kind(self.db) else {
            return self.array_extreme(place, smallest, sequence, node);
        };
        let ty = self.ty(node);
        let tuple = self.borrow(sequence);
        let fields: Vec<(u32, Type<'db>)> = (0..).zip(items.iter().copied()).collect();
        self.extreme_of(
            place,
            smallest,
            (fields.len(), ty),
            node,
            &mut |builder, at| {
                let (position, item) = fields[at];
                let item_place = tuple.clone().project(Projection::Field(position));
                builder.convert(Operand::Copy(item_place), item, ty, node)
            },
        );
    }

    /// The smallest, when `smallest`, or else the largest of `count` values of the type `ty`,
    /// at least one, into `place`. `value` gives the one at a position, and is called once for
    /// each, in order.
    fn extreme_of(
        &mut self,
        place: Place,
        smallest: bool,
        (count, ty): (usize, Type<'db>),
        node: NodeId,
        value: &mut dyn FnMut(&mut Self, usize) -> Operand<'db>,
    ) {
        let best = self.temporary(ty, node);
        let operand = value(self, 0);
        self.assign(Place::from(best), Rvalue::Use(operand), node);
        let test = if smallest {
            BinaryOperator::Less
        } else {
            BinaryOperator::Greater
        };
        for at in 1..count {
            let candidate = self.temporary(ty, node);
            let operand = value(self, at);
            self.assign(Place::from(candidate), Rvalue::Use(operand), node);
            let better = self.temporary(self.boolean_type(), node);
            let compared = Rvalue::Binary(
                test,
                Operand::Copy(Place::from(candidate)),
                Operand::Copy(Place::from(best)),
            );
            self.assign(Place::from(better), compared, node);
            let (replace, join) = (self.new_block(), self.new_block());
            self.branch(Operand::Copy(Place::from(better)), (replace, join), node);
            self.start(replace);
            let candidate = Rvalue::Use(Operand::Copy(Place::from(candidate)));
            self.assign(Place::from(best), candidate, node);
            self.terminate(TerminatorKind::Goto(join), node);
            self.start(join);
        }
        self.assign(place, Rvalue::Use(Operand::Copy(Place::from(best))), node);
    }

    /// A loop that runs `body` with an `i64` index from `first` up to `length`, exclusive.
    pub(crate) fn index_loop(
        &mut self,
        (first, length): (i128, Operand<'db>),
        node: NodeId,
        body: &mut dyn FnMut(&mut Self, Local),
    ) {
        let int = self.int_type();
        let (index, limit) = (self.temporary(int, node), self.temporary(int, node));
        let start = Operand::Constant(Constant::integer(int, first));
        self.assign(Place::from(index), Rvalue::Use(start), node);
        self.assign(Place::from(limit), Rvalue::Use(length), node);
        let header = self.new_block();
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(header);
        let (pass, end) = (self.new_block(), self.new_block());
        self.loop_test((BinaryOperator::Less, index, limit, pass, end), node);
        self.start(pass);
        body(self, index);
        self.assign(
            Place::from(index),
            Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(Place::from(index)),
                Operand::Constant(Constant::integer(int, 1)),
            ),
            node,
        );
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(end);
    }
}
