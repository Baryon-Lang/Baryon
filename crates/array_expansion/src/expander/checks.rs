//! The run-time checks the expanded loops make on each element, as lowering makes them on two
//! numbers: integer `+`, `-`, `*` and `-x` checked for overflow (decision 0030), and integer `//`
//! and `%` checked for a zero divisor (roadmap 1.9.37).

use super::Expander;
use mir::{
    BinaryOperator, Check, Constant, ConstantValue, Operand, Place, Projection, Rvalue,
    TerminatorKind, UnaryOperator,
};
use types::{Primitive, Type, TypeKind};

impl<'db> Expander<'_, '_, 'db> {
    /// `left op right` for integer `+`, `-` or `*` on elements of type `ty`, checked for
    /// overflow as lowering checks the same operator on two integers (decision 0030): a
    /// [`CheckedBinary`](Rvalue::CheckedBinary) into a `tuple[T, bool]` local and an `Assert`
    /// that its flag is `False`, so a debug build panics at the expression and a release
    /// build's backend drops the check and keeps the wrapped result. Returns the result.
    pub(super) fn checked(
        &mut self,
        operator: BinaryOperator,
        operands: (Operand<'db>, Operand<'db>),
        ty: Type<'db>,
    ) -> Operand<'db> {
        self.checked_as((operator, Check::NoOverflow(operator)), operands, ty)
    }

    /// [`checked`](Self::checked) with the check `check` reported when it overflows, such as
    /// [`NoPowerOverflow`](Check::NoPowerOverflow) for a multiplication inside `**`.
    pub(super) fn checked_as(
        &mut self,
        (operator, check): (BinaryOperator, Check<'db>),
        (left, right): (Operand<'db>, Operand<'db>),
        ty: Type<'db>,
    ) -> Operand<'db> {
        let bool = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let pair = self.local(Type::new(self.db, TypeKind::Tuple(vec![ty, bool])));
        self.assign(
            Place::from(pair),
            Rvalue::CheckedBinary(operator, left, right),
        );
        let fits = self.local(bool);
        let flag = Operand::Copy(Place::from(pair).project(Projection::Field(1)));
        self.assign(Place::from(fits), Rvalue::Unary(UnaryOperator::Not, flag));
        let next = self.new_block();
        self.finish(
            TerminatorKind::Assert {
                condition: Operand::Copy(Place::from(fits)),
                check,
                target: next,
            },
            next,
        );
        Operand::Copy(Place::from(pair).project(Projection::Field(0)))
    }

    /// Checks that `divisor`, an element of integer type `ty`, is not zero before integer `//`
    /// or `%` divides by it, as lowering checks the same operator on two integers: a division
    /// by zero panics with Python's message rather than trapping the processor (roadmap
    /// 1.9.37). A constant other than zero needs no check.
    pub(super) fn nonzero_divisor(&mut self, divisor: &Operand<'db>, ty: Type<'db>) {
        if let Operand::Constant(Constant {
            value: ConstantValue::Integer(value),
            ..
        }) = divisor
            && *value != 0
        {
            return;
        }
        let bool = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let nonzero = self.local(bool);
        let zero = Operand::Constant(Constant::integer(ty, 0));
        self.assign(
            Place::from(nonzero),
            Rvalue::Binary(BinaryOperator::NotEqual, divisor.clone(), zero),
        );
        let next = self.new_block();
        self.finish(
            TerminatorKind::Assert {
                condition: Operand::Copy(Place::from(nonzero)),
                check: Check::NonZeroDivisor,
                target: next,
            },
            next,
        );
    }

    /// Checks, before integer `//` of `left` by `right` of type `ty`, that it is not the signed
    /// minimum divided by `-1`, whose quotient does not fit: a debug build panics with
    /// `integer overflow in '//'`, as lowering checks the same operator on two integers, and a
    /// release build drops the check and wraps (decision 0030). Before, whole-array `//`,
    /// `//=` and `//` of an array with missing values wrapped in a debug build too (roadmap
    /// 1.9.928). Nothing is written for an unsigned type or a constant divisor other than
    /// `-1`, which cannot overflow.
    ///
    /// Cost: two compares and an `or` per element whose divisor is not a constant.
    pub(super) fn floor_division_overflow(
        &mut self,
        (left, right): (&Operand<'db>, &Operand<'db>),
        ty: Type<'db>,
    ) {
        let TypeKind::Primitive(Primitive::Integer(integer)) = ty.kind(self.db) else {
            return;
        };
        let constant = match right {
            Operand::Constant(Constant {
                value: ConstantValue::Integer(value),
                ..
            }) => Some(*value),
            _ => None,
        };
        if !integer.is_signed() || constant.is_some_and(|value| value != -1) {
            return;
        }
        let minimum = -(1_i128 << (integer.bits() - 1));
        let bool = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let compare = |value: &Operand<'db>, constant: i128| {
            Rvalue::Binary(
                BinaryOperator::NotEqual,
                value.clone(),
                Operand::Constant(Constant::integer(ty, constant)),
            )
        };
        let not_minimum = self.local(bool);
        self.assign(Place::from(not_minimum), compare(left, minimum));
        let not_minus_one = self.local(bool);
        self.assign(Place::from(not_minus_one), compare(right, -1));
        let fits = self.local(bool);
        let either = Rvalue::Binary(
            BinaryOperator::BitOr,
            Operand::Copy(Place::from(not_minimum)),
            Operand::Copy(Place::from(not_minus_one)),
        );
        self.assign(Place::from(fits), either);
        let next = self.new_block();
        self.finish(
            TerminatorKind::Assert {
                condition: Operand::Copy(Place::from(fits)),
                check: Check::NoOverflow(BinaryOperator::FloorDivide),
                target: next,
            },
            next,
        );
    }
}
