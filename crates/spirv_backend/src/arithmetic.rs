//! The operators, with the results the LLVM backend's `rvalue` module gives them: Python's
//! rounding for `//` and `%`, arithmetic that reports overflow, and shifts of any amount.
//!
//! Vulkan leaves more undefined than LLVM does. The remainder of a negative number is one such
//! case, so `%` is computed from the quotient. `//` and `%` of floats are in the `floor` module,
//! and complex numbers in `complex`.

use crate::Unsupported;
use crate::function::Function;
use crate::module::Id;
use crate::opcode::Opcode;
use crate::routine::Name;
use crate::ty::Number;
use mir::{BinaryOperator, Operand, UnaryOperator};
use types::Type;

impl<'db> Function<'_, '_, 'db> {
    /// `-x`, `not x` or `~x`.
    pub(crate) fn unary(
        &mut self,
        operator: UnaryOperator,
        operand: &Operand<'db>,
    ) -> Result<Id, Unsupported> {
        let (value, ty) = self.operand(operand)?;
        if let Some(bits) = self.kernel.complex_bits(ty) {
            return self.complex_unary(operator, ty, bits, value);
        }
        let number = self.kernel.number(ty)?;
        let opcode = match (operator, number) {
            (UnaryOperator::Negate, Number::Float(_)) => Opcode::FNegate,
            (UnaryOperator::Negate, Number::Integer { .. }) => Opcode::SNegate,
            (UnaryOperator::Not, Number::Bool) => Opcode::LogicalNot,
            (UnaryOperator::BitNot, Number::Integer { .. }) => Opcode::Not,
            _ => return Err(self.kernel.no_type(ty)),
        };
        let held = self.kernel.scalar(number);
        Ok(self.emit(opcode, held, &[value]))
    }

    /// A two-operand operation; both operands have the same type.
    pub(crate) fn binary(
        &mut self,
        operator: BinaryOperator,
        left: &Operand<'db>,
        right: &Operand<'db>,
    ) -> Result<Id, Unsupported> {
        let (a, ty) = self.operand(left)?;
        let (b, _) = self.operand(right)?;
        if let Some(bits) = self.kernel.complex_bits(ty) {
            return self.complex_binary(operator, ty, bits, a, b);
        }
        let number = self.kernel.number(ty)?;
        if let Some(opcode) = comparison(operator, number) {
            let condition = self.kernel.module.bool();
            // `False` orders before `True`, so `a < b` is `not a and b`, and so on.
            return Ok(match (number, operator) {
                (Number::Bool, BinaryOperator::Less | BinaryOperator::LessEqual) => {
                    let a = self.emit(Opcode::LogicalNot, condition, &[a]);
                    self.emit(opcode, condition, &[a, b])
                }
                (Number::Bool, BinaryOperator::Greater | BinaryOperator::GreaterEqual) => {
                    let b = self.emit(Opcode::LogicalNot, condition, &[b]);
                    self.emit(opcode, condition, &[a, b])
                }
                _ => self.emit(opcode, condition, &[a, b]),
            });
        }
        let held = self.kernel.scalar(number);
        match (number, operator) {
            (Number::Float(bits), BinaryOperator::Divide) => {
                Ok(self.routine(Name::Divide(bits), &[a, b]))
            }
            (Number::Float(bits), BinaryOperator::FloorDivide) => {
                Ok(self.float_floor_divide(bits, a, b))
            }
            (Number::Float(bits), BinaryOperator::Remainder) => {
                Ok(self.float_remainder(bits, a, b))
            }
            (Number::Float(_), _) => {
                let opcode = match operator {
                    BinaryOperator::Add => Opcode::FAdd,
                    BinaryOperator::Subtract => Opcode::FSub,
                    BinaryOperator::Multiply => Opcode::FMul,
                    _ => return Err(no_operator(operator)),
                };
                Ok(self.exact(opcode, held, &[a, b]))
            }
            (Number::Integer { signed: true, bits }, BinaryOperator::FloorDivide) => {
                Ok(self.signed_division(bits, a, b).0)
            }
            (Number::Integer { signed: true, bits }, BinaryOperator::Remainder) => {
                Ok(self.signed_division(bits, a, b).1)
            }
            (
                Number::Integer { bits, signed },
                BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight,
            ) => Ok(self.shift(operator, bits, signed, a, b)),
            _ => {
                let opcode = plain(operator, number).ok_or_else(|| no_operator(operator))?;
                Ok(self.emit(opcode, held, &[a, b]))
            }
        }
    }

    /// Writes a float operation whose result every device rounds the same way.
    pub(crate) fn exact(&mut self, opcode: Opcode, ty: Id, operands: &[Id]) -> Id {
        self.code
            .emit_exact(&mut self.kernel.module, opcode, ty, operands)
    }

    /// `a // b` and `a % b` on signed integers `bits` wide, rounded toward negative infinity.
    /// Dividing by `-1` is a negation, which wraps, because the most negative value divided by
    /// `-1` is undefined.
    fn signed_division(&mut self, bits: u32, a: Id, b: Id) -> (Id, Id) {
        let ty = self.kernel.module.integer(bits);
        let condition = self.kernel.module.bool();
        let zero = self.kernel.module.constant(bits, 0);
        let one = self.kernel.module.constant(bits, 1);
        let ones = self.kernel.module.constant(bits, u64::MAX);
        let minus_one = self.emit(Opcode::IEqual, condition, &[b, ones]);
        let divisor = self.emit(Opcode::Select, ty, &[minus_one, one, b]);
        let quotient = self.emit(Opcode::SDiv, ty, &[a, divisor]);
        let product = self.emit(Opcode::IMul, ty, &[quotient, divisor]);
        let remainder = self.emit(Opcode::ISub, ty, &[a, product]);
        let nonzero = self.emit(Opcode::INotEqual, condition, &[remainder, zero]);
        let signs = self.emit(Opcode::BitwiseXor, ty, &[remainder, b]);
        let differ = self.emit(Opcode::SLessThan, condition, &[signs, zero]);
        let adjust = self.emit(Opcode::LogicalAnd, condition, &[nonzero, differ]);
        let lowered = self.emit(Opcode::ISub, ty, &[quotient, one]);
        let floored = self.emit(Opcode::Select, ty, &[adjust, lowered, quotient]);
        let negated = self.emit(Opcode::SNegate, ty, &[a]);
        let quotient = self.emit(Opcode::Select, ty, &[minus_one, negated, floored]);
        let moved = self.emit(Opcode::IAdd, ty, &[remainder, b]);
        let remainder = self.emit(Opcode::Select, ty, &[adjust, moved, remainder]);
        (quotient, remainder)
    }

    /// `a << b` or `a >> b`. A shift by the width or more, which SPIR-V leaves undefined, gives
    /// what shifting one bit at a time would. The amount is read as unsigned.
    fn shift(&mut self, operator: BinaryOperator, bits: u32, signed: bool, a: Id, b: Id) -> Id {
        let ty = self.kernel.module.integer(bits);
        let condition = self.kernel.module.bool();
        let width = self.kernel.module.constant(bits, u64::from(bits));
        let large = self.emit(Opcode::UGreaterThanEqual, condition, &[b, width]);
        if operator == BinaryOperator::ShiftRight && signed {
            let most = self.kernel.module.constant(bits, u64::from(bits - 1));
            let amount = self.emit(Opcode::Select, ty, &[large, most, b]);
            return self.emit(Opcode::ShiftRightArithmetic, ty, &[a, amount]);
        }
        let opcode = if operator == BinaryOperator::ShiftLeft {
            Opcode::ShiftLeftLogical
        } else {
            Opcode::ShiftRightLogical
        };
        let zero = self.kernel.module.constant(bits, 0);
        let amount = self.emit(Opcode::Select, ty, &[large, zero, b]);
        let shifted = self.emit(opcode, ty, &[a, amount]);
        self.emit(Opcode::Select, ty, &[large, zero, shifted])
    }

    /// `+`, `-` or `*` on integers that also reports overflow: a value of type `ty`,
    /// `tuple[T, bool]`.
    pub(crate) fn checked_binary(
        &mut self,
        operator: BinaryOperator,
        left: &Operand<'db>,
        right: &Operand<'db>,
        ty: Type<'db>,
    ) -> Result<Id, Unsupported> {
        let (a, operands) = self.operand(left)?;
        let (b, _) = self.operand(right)?;
        let Number::Integer { bits, signed } = self.kernel.number(operands)? else {
            return Err(self.kernel.no_type(operands));
        };
        let (value, overflowed) = self.overflowing(operator, bits, signed, a, b)?;
        let held = self.kernel.held(ty)?;
        Ok(self.emit(Opcode::CompositeConstruct, held, &[value, overflowed]))
    }

    /// `a` and `b` combined by `operator`, `+`, `-` or `*`, with whether the result overflowed.
    pub(crate) fn overflowing(
        &mut self,
        operator: BinaryOperator,
        bits: u32,
        signed: bool,
        a: Id,
        b: Id,
    ) -> Result<(Id, Id), Unsupported> {
        let opcode = match operator {
            BinaryOperator::Add => Opcode::IAdd,
            BinaryOperator::Subtract => Opcode::ISub,
            BinaryOperator::Multiply => Opcode::IMul,
            _ => return Err(no_operator(operator)),
        };
        let ty = self.kernel.module.integer(bits);
        let word = self.kernel.module.integer(64);
        let condition = self.kernel.module.bool();
        if bits < 64 {
            // The result is exact in 64 bits, so it overflowed when narrowing changes it.
            let extend = if signed {
                Opcode::SConvert
            } else {
                Opcode::UConvert
            };
            let a = self.emit(extend, word, &[a]);
            let b = self.emit(extend, word, &[b]);
            let exact = self.emit(opcode, word, &[a, b]);
            let value = self.emit(Opcode::UConvert, ty, &[exact]);
            let back = self.emit(extend, word, &[value]);
            let overflowed = self.emit(Opcode::INotEqual, condition, &[back, exact]);
            return Ok((value, overflowed));
        }
        let zero = self.kernel.module.constant(64, 0);
        if operator == BinaryOperator::Multiply {
            let halves = self.kernel.module.structure(&[word, word]);
            let opcode = if signed {
                Opcode::SMulExtended
            } else {
                Opcode::UMulExtended
            };
            let product = self.emit(opcode, halves, &[a, b]);
            let low = self.code.extract(&mut self.kernel.module, word, product, 0);
            let high = self.code.extract(&mut self.kernel.module, word, product, 1);
            let expected = if signed {
                let most = self.kernel.module.constant(64, 63);
                self.emit(Opcode::ShiftRightArithmetic, word, &[low, most])
            } else {
                zero
            };
            let overflowed = self.emit(Opcode::INotEqual, condition, &[high, expected]);
            return Ok((low, overflowed));
        }
        let value = self.emit(opcode, word, &[a, b]);
        let overflowed = match (operator, signed) {
            (BinaryOperator::Add, false) => self.emit(Opcode::ULessThan, condition, &[value, a]),
            (_, false) => self.emit(Opcode::ULessThan, condition, &[a, b]),
            (_, true) => {
                // A sum overflowed when both operands' signs differ from its own, a difference
                // when the operands' signs differ and its own is not the first's.
                let first = self.emit(Opcode::BitwiseXor, word, &[a, value]);
                let other = if operator == BinaryOperator::Add {
                    value
                } else {
                    a
                };
                let second = self.emit(Opcode::BitwiseXor, word, &[b, other]);
                let both = self.emit(Opcode::BitwiseAnd, word, &[first, second]);
                self.emit(Opcode::SLessThan, condition, &[both, zero])
            }
        };
        Ok((value, overflowed))
    }
}

/// The error that `operator` has no instructions here.
fn no_operator(operator: BinaryOperator) -> Unsupported {
    if operator == BinaryOperator::Power {
        return Unsupported::new("`**` of floats");
    }
    Unsupported::new(format!("`{operator:?}` on these values"))
}

/// The instruction for an operator that is one instruction on a `number`, comparisons and float
/// arithmetic aside.
fn plain(operator: BinaryOperator, number: Number) -> Option<Opcode> {
    if number == Number::Bool {
        return Some(match operator {
            BinaryOperator::BitAnd => Opcode::LogicalAnd,
            BinaryOperator::BitOr => Opcode::LogicalOr,
            BinaryOperator::BitXor => Opcode::LogicalNotEqual,
            _ => return None,
        });
    }
    Some(match operator {
        BinaryOperator::Add => Opcode::IAdd,
        BinaryOperator::Subtract => Opcode::ISub,
        BinaryOperator::Multiply => Opcode::IMul,
        BinaryOperator::FloorDivide => Opcode::UDiv,
        BinaryOperator::Remainder => Opcode::UMod,
        BinaryOperator::BitAnd => Opcode::BitwiseAnd,
        BinaryOperator::BitOr => Opcode::BitwiseOr,
        BinaryOperator::BitXor => Opcode::BitwiseXor,
        _ => return None,
    })
}

/// The instruction that compares two `number`s; `None` for an operator that is no comparison.
/// For an ordering of `bool`s it is the one that joins them after one is negated.
pub(crate) fn comparison(operator: BinaryOperator, number: Number) -> Option<Opcode> {
    Some(match (operator, number) {
        (BinaryOperator::Equal, Number::Bool) => Opcode::LogicalEqual,
        (BinaryOperator::Equal, Number::Integer { .. }) => Opcode::IEqual,
        (BinaryOperator::Equal, Number::Float(_)) => Opcode::FOrdEqual,
        (BinaryOperator::NotEqual, Number::Bool) => Opcode::LogicalNotEqual,
        (BinaryOperator::NotEqual, Number::Integer { .. }) => Opcode::INotEqual,
        (BinaryOperator::NotEqual, Number::Float(_)) => Opcode::FUnordNotEqual,
        (BinaryOperator::Less | BinaryOperator::Greater, Number::Bool) => Opcode::LogicalAnd,
        (BinaryOperator::LessEqual | BinaryOperator::GreaterEqual, Number::Bool) => {
            Opcode::LogicalOr
        }
        (BinaryOperator::Less, Number::Integer { signed: true, .. }) => Opcode::SLessThan,
        (BinaryOperator::Less, Number::Integer { .. }) => Opcode::ULessThan,
        (BinaryOperator::Less, Number::Float(_)) => Opcode::FOrdLessThan,
        (BinaryOperator::LessEqual, Number::Integer { signed: true, .. }) => Opcode::SLessThanEqual,
        (BinaryOperator::LessEqual, Number::Integer { .. }) => Opcode::ULessThanEqual,
        (BinaryOperator::LessEqual, Number::Float(_)) => Opcode::FOrdLessThanEqual,
        (BinaryOperator::Greater, Number::Integer { signed: true, .. }) => Opcode::SGreaterThan,
        (BinaryOperator::Greater, Number::Integer { .. }) => Opcode::UGreaterThan,
        (BinaryOperator::Greater, Number::Float(_)) => Opcode::FOrdGreaterThan,
        (BinaryOperator::GreaterEqual, Number::Integer { signed: true, .. }) => {
            Opcode::SGreaterThanEqual
        }
        (BinaryOperator::GreaterEqual, Number::Integer { .. }) => Opcode::UGreaterThanEqual,
        (BinaryOperator::GreaterEqual, Number::Float(_)) => Opcode::FOrdGreaterThanEqual,
        _ => return None,
    })
}
