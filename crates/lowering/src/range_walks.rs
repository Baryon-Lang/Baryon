//! The walk of `range(…)` inside `enumerate`, `zip` and `reversed`, as in
//! `for i, x in zip(range(n), xs)`: the [`Walk`] the `iterators` module reads a number from
//! on each pass. It is here to keep that module to one responsibility and one screenful.

use crate::builder::Builder;
use crate::iterators::Walk;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Rvalue};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

/// The step between the numbers of a range that is walked by position.
#[derive(Clone, Copy)]
pub(crate) enum Stride {
    /// A step the program gives as a constant, which is not zero.
    Constant(i128),
    /// A step computed at run time and checked not to be zero ([`Builder::runtime_step`]).
    Runtime {
        /// The local holding the step, of the range's own type.
        step: Local,
        /// The `bool` local that holds whether the step is above zero.
        positive: Local,
    },
}

impl<'db> Builder<'db> {
    /// The walk of `range(…)` at `node`: its first number, and how many numbers it has, which
    /// is `ceil((stop - start) / step)` when that is above zero and zero otherwise, as Python's
    /// `len(range(…))` is. A step known only at run time is computed after the start and the
    /// stop, once, and panics when it is zero, as in a plain loop. `None` after an error.
    pub(crate) fn range_walk(&mut self, node: NodeId, reversed: bool) -> Option<Walk<'db>> {
        let (positional, _) = self.call_arguments(node);
        let (first, bound, step) = match *positional.as_slice() {
            [bound] => (None, bound, None),
            [first, bound] => (Some(first), bound, None),
            [first, bound, step] => (Some(first), bound, Some(step)),
            _ => None?,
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
        let step = match step.map(|step| (step, self.constant_integer(step))) {
            None => Stride::Constant(1),
            Some((_, Some(constant))) if constant != 0 => Stride::Constant(constant),
            Some((step, _)) => {
                let (step, positive) = self.runtime_step(ty, step);
                Stride::Runtime { step, positive }
            }
        };
        let length = self.range_length((start, end), step, ty, node);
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
    /// The numbers are first widened to `i64` or `u64`, and the count is taken in `u64`, which
    /// holds the distance between any two of them: computed in the range's own type it wrapped,
    /// so an `i8` range from 100 to -100 ran 56 times (roadmap 1.9.885), and in `i64` a step of
    /// the smallest `i64` ran none (roadmap 1.9.1268, Neon's issue #1794). Only a count past the
    /// largest `int`, of a range such as `range(-2**63, 0)`, does not fit, as no length does:
    /// converting it panics in every build, where `--release` ran none (roadmap 1.9.1269,
    /// Neon's issue #1795).
    pub(crate) fn range_length(
        &mut self,
        (start, end): (Local, Local),
        step: Stride,
        ty: Type<'db>,
        node: NodeId,
    ) -> Local {
        let signed = matches!(
            ty.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(integer)) if integer.is_signed()
        );
        let wide = if signed {
            self.int_type()
        } else {
            self.unsigned_type()
        };
        let widened = |builder: &mut Self, local: Local| {
            let operand = builder.convert(Operand::Copy(Place::from(local)), ty, wide, node);
            let wider = builder.temporary(wide, node);
            builder.assign(Place::from(wider), Rvalue::Use(operand), node);
            wider
        };
        let (start, end) = (widened(self, start), widened(self, end));
        let (from, to, size) = match step {
            Stride::Constant(step) => {
                // The size is at most 2**63, that of the smallest `i64`, so it fits.
                let size = i128::try_from(step.unsigned_abs()).unwrap_or(i128::MAX);
                let size = Operand::Constant(Constant::integer(self.unsigned_type(), size));
                let (from, to) = if step > 0 { (start, end) } else { (end, start) };
                (from, to, (step.unsigned_abs() != 1).then_some(size))
            }
            Stride::Runtime { step, positive } => {
                let step = widened(self, step);
                let (from, to, size) = self.upward((start, end), (step, positive), wide, node);
                (from, to, Some(Operand::Copy(Place::from(size))))
            }
        };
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
        let steps = self.steps_between((from, to), size, wide, node);
        let as_int = self.convert(
            Operand::Copy(Place::from(steps)),
            self.unsigned_type(),
            self.int_type(),
            node,
        );
        self.assign(Place::from(length), Rvalue::Use(as_int), node);
        self.jump(&mut Some(join), node);
        self.start(join);
        length
    }

    /// The range from `start` to `end` by the run-time step `step`, not zero, seen from its lower
    /// end: that end, the upper one, and the size of the step without its sign, a `u64`.
    /// `positive` holds whether the step is above zero. All three numbers are of the type
    /// `wide`, `i64` or `u64`.
    fn upward(
        &mut self,
        (start, end): (Local, Local),
        (step, positive): (Local, Local),
        wide: Type<'db>,
        node: NodeId,
    ) -> (Local, Local, Local) {
        let unsigned = self.unsigned_type();
        let copy = |local: Local| Rvalue::Use(Operand::Copy(Place::from(local)));
        let (from, to) = (self.temporary(wide, node), self.temporary(wide, node));
        let size = self.temporary(unsigned, node);
        let bits = if wide == unsigned {
            step
        } else {
            self.unsigned_bits(step, node)
        };
        let (up, down, join) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(positive)), (up, down), node);
        self.start(up);
        self.assign(Place::from(from), copy(start), node);
        self.assign(Place::from(to), copy(end), node);
        self.assign(Place::from(size), copy(bits), node);
        self.jump(&mut Some(join), node);
        self.start(down);
        self.assign(Place::from(from), copy(end), node);
        self.assign(Place::from(to), copy(start), node);
        // The bits of a step below zero are 2**64 less its size, and `u64` wraps at 2**64.
        let zero = Operand::Constant(Constant::integer(unsigned, 0));
        let bits = Operand::Copy(Place::from(bits));
        let negated = Rvalue::Binary(BinaryOperator::Subtract, zero, bits);
        self.assign(Place::from(size), negated, node);
        self.jump(&mut Some(join), node);
        self.start(join);
        (from, to, size)
    }

    /// How many steps of `step`, at least one, lie in `from <= x < to`, both of the type `wide`,
    /// `i64` or `u64`, into a new `u64` local: `(to - from - 1) / step + 1`, or `to - from`
    /// where `step` is `None`, a step of one. The caller has
    /// already checked that `from < to`, so the distance is right in `u64` even where it passes
    /// the largest `i64`, and nothing here overflows.
    fn steps_between(
        &mut self,
        (from, to): (Local, Local),
        step: Option<Operand<'db>>,
        wide: Type<'db>,
        node: NodeId,
    ) -> Local {
        let unsigned = self.unsigned_type();
        let (from, to) = if wide == unsigned {
            (from, to)
        } else {
            (self.unsigned_bits(from, node), self.unsigned_bits(to, node))
        };
        let steps = self.binary_locals(BinaryOperator::Subtract, (to, from), unsigned, node);
        let Some(step) = step else {
            return steps;
        };
        let one = || Operand::Constant(Constant::integer(unsigned, 1));
        for (operator, value) in [
            (BinaryOperator::Subtract, one()),
            (BinaryOperator::FloorDivide, step),
            (BinaryOperator::Add, one()),
        ] {
            let rvalue = Rvalue::Binary(operator, Operand::Copy(Place::from(steps)), value);
            self.assign(Place::from(steps), rvalue, node);
        }
        steps
    }

    /// The bits of the `i64` `local` as a `u64`, into a new local: a number below zero gives
    /// itself plus 2**64. A conversion would refuse one, so the sign is moved apart from the
    /// other 63 bits; optimized, it is no instruction at all.
    fn unsigned_bits(&mut self, local: Local, node: NodeId) -> Local {
        let (int, unsigned) = (self.int_type(), self.unsigned_type());
        let copy = |local: Local| Operand::Copy(Place::from(local));
        let low = self.temporary(int, node);
        let largest = Operand::Constant(Constant::integer(int, i128::from(i64::MAX)));
        let rvalue = Rvalue::Binary(BinaryOperator::BitAnd, copy(local), largest);
        self.assign(Place::from(low), rvalue, node);
        let zero = Operand::Constant(Constant::integer(int, 0));
        let negative = self.compare_locals(BinaryOperator::Less, local, Some(zero), node);
        let (bits, sign) = (
            self.temporary(unsigned, node),
            self.temporary(unsigned, node),
        );
        self.assign(
            Place::from(bits),
            Rvalue::Convert(copy(low), unsigned),
            node,
        );
        self.assign(
            Place::from(sign),
            Rvalue::Convert(copy(negative), unsigned),
            node,
        );
        let place = Operand::Constant(Constant::integer(unsigned, 63));
        let shifted = Rvalue::Binary(BinaryOperator::ShiftLeft, copy(sign), place);
        self.assign(Place::from(sign), shifted, node);
        self.binary_locals(BinaryOperator::BitOr, (bits, sign), unsigned, node)
    }

    /// `u64`, the type a range's numbers are counted in.
    fn unsigned_type(&self) -> Type<'db> {
        let kind = TypeKind::Primitive(Primitive::Integer(Integer::U64));
        Type::new(self.db, kind)
    }

    /// The number at position `at` of a range that starts at `first`, of type `ty`, and goes by
    /// `step`.
    pub(crate) fn range_element(
        &mut self,
        at: Local,
        first: Local,
        step: Stride,
        ty: Type<'db>,
        target: NodeId,
    ) -> Place {
        // A signed range is walked in `int`, whose position always fits, and only the
        // element is converted back: a range of `i8` holds up to 255 numbers, so its
        // position passed `i8`'s largest value and the conversion panicked (roadmap
        // 1.9.490, issue #1774). An unsigned range's position fits its own type.
        let wide = match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Integer(integer)) if integer.is_signed() => {
                self.int_type()
            }
            _ => ty,
        };
        let offset = self.convert(
            Operand::Copy(Place::from(at)),
            self.int_type(),
            wide,
            target,
        );
        let start = self.convert(Operand::Copy(Place::from(first)), ty, wide, target);
        let step = match step {
            Stride::Constant(step) => Operand::Constant(Constant::integer(wide, step)),
            Stride::Runtime { step, .. } => {
                self.convert(Operand::Copy(Place::from(step)), ty, wide, target)
            }
        };
        let value = self.temporary(wide, target);
        self.assign(
            Place::from(value),
            Rvalue::Binary(BinaryOperator::Multiply, offset, step),
            target,
        );
        self.assign(
            Place::from(value),
            Rvalue::Binary(
                BinaryOperator::Add,
                start,
                Operand::Copy(Place::from(value)),
            ),
            target,
        );
        if wide == ty {
            return Place::from(value);
        }
        let element = self.temporary(ty, target);
        let narrowed = self.convert(Operand::Copy(Place::from(value)), wide, ty, target);
        self.assign(Place::from(element), Rvalue::Use(narrowed), target);
        Place::from(element)
    }
}
