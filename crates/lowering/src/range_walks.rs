//! The walk of `range(…)` inside `enumerate`, `zip` and `reversed`, as in
//! `for i, x in zip(range(n), xs)`: the [`Walk`] the `iterators` module reads a number from
//! on each pass. It is here to keep that module to one responsibility and one screenful.

use crate::builder::Builder;
use crate::iterators::Walk;
use mir::{BinaryOperator, Check, Constant, Local, Operand, Place, Rvalue};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The walk of `range(…)` at `node`: its first number, and how many numbers it has, which
    /// is `ceil((stop - start) / step)` when that is above zero and zero otherwise, as Python's
    /// `len(range(…))` is. `None` after an error, or for a step known only at run time.
    pub(crate) fn range_walk(&mut self, node: NodeId, reversed: bool) -> Option<Walk<'db>> {
        let (positional, _) = self.call_arguments(node);
        let (first, bound, step) = match *positional.as_slice() {
            [bound] => (None, bound, Some(1)),
            [first, bound] => (Some(first), bound, Some(1)),
            [first, bound, stride] => (Some(first), bound, self.constant_integer(stride)),
            _ => None?,
        };
        let Some(step) = step.filter(|&step| step != 0) else {
            self.unsupported(
                node,
                "a `range` step that is not a constant inside `enumerate`, `zip` or `reversed`",
            );
            return None;
        };
        let ty = self.ty(first.unwrap_or(bound));
        let start = self.temporary(ty, node);
        match first {
            Some(first) => self.write(Place::from(start), ty, first),
            None => self.assign(
                Place::from(start),
                Rvalue::Use(Operand::Constant(Constant::integer(ty, 0))),
                node,
            ),
        }
        let end = self.temporary(ty, bound);
        self.write(Place::from(end), ty, bound);
        let length = self.range_length((start, end), step, ty, node)?;
        Some(Walk::Range {
            first: start,
            step,
            length,
            reversed,
            ty,
        })
    }

    /// How many numbers `range(start, end, step)` of the integer type `ty` has, into a new
    /// `int` local: `ceil((end - start) / step)` when the range is not empty, zero when it is.
    /// The numbers are first widened to `i64` or `u64`, and the count is taken from their
    /// quotients and remainders by the step, `(q_end - q_start) + (r_end > r_start)`, so it
    /// never computes `end - start` itself: that wrapped for an `i8` range from 100 to -100,
    /// which ran 56 times, a `u8` range to 255, and an `i64` range to its largest value, which
    /// ran none (roadmap 1.9.885). Only a count past the largest `int`, of an `i64` range by
    /// 1 longer than that, overflows, as every length does.
    pub(crate) fn range_length(
        &mut self,
        (start, end): (Local, Local),
        step: i128,
        ty: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let signed = matches!(
            ty.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(integer)) if integer.is_signed()
        );
        let wide = if signed {
            self.int_type()
        } else {
            Type::new(
                self.db,
                TypeKind::Primitive(Primitive::Integer(Integer::U64)),
            )
        };
        let widened = |builder: &mut Self, local: Local| {
            let operand = builder.convert(Operand::Copy(Place::from(local)), ty, wide, node);
            let wider = builder.temporary(wide, node);
            builder.assign(Place::from(wider), Rvalue::Use(operand), node);
            wider
        };
        let (start, end) = (widened(self, start), widened(self, end));
        let (from, to) = if step > 0 { (start, end) } else { (end, start) };
        let length = self.temporary(self.int_type(), node);
        let zero = Rvalue::Use(Operand::Constant(Constant::integer(self.int_type(), 0)));
        self.assign(Place::from(length), zero, node);
        let positive = self.compare_locals(
            BinaryOperator::Less,
            from,
            Some(Operand::Copy(Place::from(to))),
            node,
        );
        let (count, join) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(positive)), (count, join), node);
        self.start(count);
        let steps = self.steps_between((from, to), step.unsigned_abs(), wide, node)?;
        let as_int = self.convert(
            Operand::Copy(Place::from(steps)),
            wide,
            self.int_type(),
            node,
        );
        self.assign(Place::from(length), Rvalue::Use(as_int), node);
        self.jump(&mut Some(join), node);
        self.start(join);
        Some(length)
    }

    /// How many steps of `step`, at least one, lie in `from <= x < to`, both of the wide
    /// integer type `wide`, into a new `wide` local: `(q_to - q_from) + (r_to > r_from)` with
    /// the quotients and remainders by the step, or `to - from` itself when the step is one.
    /// The caller has already checked that `from < to`.
    fn steps_between(
        &mut self,
        (from, to): (Local, Local),
        step: u128,
        wide: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let subtract = BinaryOperator::Subtract;
        if step == 1 {
            // A step of one needs no quotients: the count is the difference itself.
            let steps = self.temporary(wide, node);
            self.checked_as(
                Place::from(steps),
                (subtract, Check::NoOverflow(subtract)),
                (
                    Operand::Copy(Place::from(to)),
                    Operand::Copy(Place::from(from)),
                ),
                wide,
                node,
            );
            return Some(steps);
        }
        let size = Operand::Constant(Constant::integer(wide, i128::try_from(step).ok()?));
        let part = |builder: &mut Self, operator: BinaryOperator, local: Local| {
            let result = builder.temporary(wide, node);
            let rvalue = Rvalue::Binary(operator, Operand::Copy(Place::from(local)), size.clone());
            builder.assign(Place::from(result), rvalue, node);
            result
        };
        let (high, low) = (
            part(self, BinaryOperator::FloorDivide, to),
            part(self, BinaryOperator::Remainder, to),
        );
        let (high_from, low_from) = (
            part(self, BinaryOperator::FloorDivide, from),
            part(self, BinaryOperator::Remainder, from),
        );
        let whole = self.temporary(wide, node);
        self.checked_as(
            Place::from(whole),
            (subtract, Check::NoOverflow(subtract)),
            (
                Operand::Copy(Place::from(high)),
                Operand::Copy(Place::from(high_from)),
            ),
            wide,
            node,
        );
        let partial = self.compare_locals(
            BinaryOperator::Greater,
            low,
            Some(Operand::Copy(Place::from(low_from))),
            node,
        );
        let extra = self.temporary(wide, node);
        let converted = Rvalue::Convert(Operand::Copy(Place::from(partial)), wide);
        self.assign(Place::from(extra), converted, node);
        let steps = self.temporary(wide, node);
        let add = BinaryOperator::Add;
        self.checked_as(
            Place::from(steps),
            (add, Check::NoOverflow(add)),
            (
                Operand::Copy(Place::from(whole)),
                Operand::Copy(Place::from(extra)),
            ),
            wide,
            node,
        );
        Some(steps)
    }
}
