//! Overflow checks integer operators need beyond `+`, `-` and `*`: `x // -1` of a signed type's
//! minimum, whose true quotient is one past the type's maximum (roadmap 1.9.429), and `x << n`
//! that shifts bits out of a signed type (1.9.440). Like the other overflow checks each is a
//! [`NoOverflow`](Check::NoOverflow) assert, so a debug build panics there and a release build
//! leaves it out and keeps the wrapped result (decision 0030). A shift's count must not be
//! negative either, which Python reports as `ValueError: negative shift count`; that check is a
//! [`NonNegativeShift`](Check::NonNegativeShift) assert, which panics in every build.

use crate::builder::Builder;
use mir::{BinaryOperator, Check, Constant, ConstantValue, Operand, Place, Rvalue, TerminatorKind};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Asserts, before `left // right` on integers of type `ty`, that it is not the signed
    /// minimum divided by `-1`. Nothing is written for an unsigned type or a constant divisor
    /// other than `-1`, which cannot overflow.
    ///
    /// Cost: two compares and an `or` per division whose divisor is not a constant.
    pub(crate) fn floor_division_overflow(
        &mut self,
        (left, right): (&Operand<'db>, &Operand<'db>),
        ty: Type<'db>,
        node: NodeId,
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
        let boolean = self.boolean_type();
        let not_minimum = self.temporary(boolean, node);
        let compare = |value: &Operand<'db>, constant: i128| {
            Rvalue::Binary(
                BinaryOperator::NotEqual,
                value.clone(),
                Operand::Constant(Constant::integer(ty, constant)),
            )
        };
        self.assign(Place::from(not_minimum), compare(left, minimum), node);
        let not_minus_one = self.temporary(boolean, node);
        self.assign(Place::from(not_minus_one), compare(right, -1), node);
        let fits = self.temporary(boolean, node);
        let either = Rvalue::Binary(
            BinaryOperator::BitOr,
            Operand::Copy(Place::from(not_minimum)),
            Operand::Copy(Place::from(not_minus_one)),
        );
        self.assign(Place::from(fits), either, node);
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(fits)),
            check: Check::NoOverflow(BinaryOperator::FloorDivide),
            target,
        });
    }

    /// Asserts, before `left << right` or `left >> right` on integers of type `ty`, that the count
    /// `right` is not negative, which Python refuses with `ValueError: negative shift count`;
    /// before, the backend gave 0 (roadmap 1.9.440). Nothing is written for an unsigned type or
    /// a constant count of zero or more. It is not an overflow check, so a release build keeps
    /// it, as it keeps the check of a zero divisor.
    ///
    /// Cost: a compare per shift by a signed count that is not a constant.
    pub(crate) fn shift_count(&mut self, right: &Operand<'db>, ty: Type<'db>, node: NodeId) {
        let TypeKind::Primitive(Primitive::Integer(integer)) = ty.kind(self.db) else {
            return;
        };
        let constant = matches!(
            right,
            Operand::Constant(Constant { value: ConstantValue::Integer(count), .. }) if *count >= 0
        );
        if !integer.is_signed() || constant {
            return;
        }
        let counted = self.temporary(self.boolean_type(), node);
        let zero = Operand::Constant(Constant::integer(ty, 0));
        let rvalue = Rvalue::Binary(BinaryOperator::GreaterEqual, right.clone(), zero);
        self.assign(Place::from(counted), rvalue, node);
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(counted)),
            check: Check::NonNegativeShift,
            target,
        });
    }

    /// Asserts, before `left << right` on integers of a signed type `ty`, that no bit is shifted
    /// out: shifting the result back gives `left` again. A count of the type's width or more
    /// gives zero, so it holds only for a zero `left`, as `x * 2 ** n` would. Nothing is written
    /// for an unsigned type, whose `<<` drops the bits shifted out, as in C, Rust, `NumPy` and
    /// Fortran's `ishft`: hashes and generators such as xorshift rely on it.
    ///
    /// Cost: a shift back and a compare per `<<`, which a release build drops.
    pub(crate) fn shift_overflow(
        &mut self,
        (left, right): (&Operand<'db>, &Operand<'db>),
        ty: Type<'db>,
        node: NodeId,
    ) {
        if !matches!(
            ty.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(integer)) if integer.is_signed()
        ) {
            return;
        }
        let shifted = self.temporary(ty, node);
        let rvalue = Rvalue::Binary(BinaryOperator::ShiftLeft, left.clone(), right.clone());
        self.assign(Place::from(shifted), rvalue, node);
        let back = self.temporary(ty, node);
        let rvalue = Rvalue::Binary(
            BinaryOperator::ShiftRight,
            Operand::Copy(Place::from(shifted)),
            right.clone(),
        );
        self.assign(Place::from(back), rvalue, node);
        let fits = self.temporary(self.boolean_type(), node);
        let rvalue = Rvalue::Binary(
            BinaryOperator::Equal,
            Operand::Copy(Place::from(back)),
            left.clone(),
        );
        self.assign(Place::from(fits), rvalue, node);
        self.then(node, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(fits)),
            check: Check::NoOverflow(BinaryOperator::ShiftLeft),
            target,
        });
    }
}
