//! Conversions between number types, checked as the language reference's "Conversions" requires
//! and as the LLVM backend's `convert` module checks them: an integer or float converted to an
//! integer type that cannot hold it is a failed check.

use crate::Unsupported;
use crate::failure::Failure;
use crate::function::Function;
use crate::module::Id;
use crate::opcode::Opcode;
use crate::ty::Number;
use mir::Operand;
use types::Type;

impl<'db> Function<'_, '_, 'db> {
    /// The number `operand` converted to the number type `to`.
    pub(crate) fn convert(
        &mut self,
        operand: &Operand<'db>,
        to: Type<'db>,
    ) -> Result<Id, Unsupported> {
        let (value, from) = self.operand(operand)?;
        match self.kernel.complex_part(to) {
            Some(part) => self.complex_convert(value, from, to, part),
            None => self.convert_value(value, from, to),
        }
    }

    /// The real number `value` of type `from` converted to the real type `to`.
    pub(crate) fn convert_value(
        &mut self,
        value: Id,
        from: Type<'db>,
        to: Type<'db>,
    ) -> Result<Id, Unsupported> {
        let source = self.kernel.number(from)?;
        let target = self.kernel.number(to)?;
        if source == target {
            return Ok(value);
        }
        let held = self.kernel.scalar(target);
        let opcode = match (source, target) {
            (Number::Bool, Number::Integer { bits, .. }) => {
                let one = self.kernel.module.constant(bits, 1);
                let zero = self.kernel.module.constant(bits, 0);
                return Ok(self.emit(Opcode::Select, held, &[value, one, zero]));
            }
            (Number::Bool, Number::Float(bits)) => {
                let one = self.kernel.module.float_constant(bits, 1.0);
                let zero = self.kernel.module.float_constant(bits, 0.0);
                return Ok(self.emit(Opcode::Select, held, &[value, one, zero]));
            }
            (Number::Integer { signed: true, .. }, Number::Float(_)) => Opcode::ConvertSToF,
            (Number::Integer { .. }, Number::Float(_)) => Opcode::ConvertUToF,
            (Number::Float(_), Number::Float(_)) => Opcode::FConvert,
            (Number::Integer { .. }, Number::Integer { .. }) => {
                return self.convert_integer(value, source, target, to);
            }
            (Number::Float(from_bits), Number::Integer { bits, signed }) => {
                let fits = self.float_fits(value, from_bits, bits, signed);
                self.require(fits, Failure::Conversion(to), &[]);
                if signed {
                    Opcode::ConvertFToS
                } else {
                    Opcode::ConvertFToU
                }
            }
            (_, Number::Bool) => return Err(self.kernel.no_type(to)),
        };
        Ok(self.emit(opcode, held, &[value]))
    }

    /// The bits of the integer or float `operand` as the type `to`, of the same width.
    pub(crate) fn reinterpret(
        &mut self,
        operand: &Operand<'db>,
        to: Type<'db>,
    ) -> Result<Id, Unsupported> {
        let (value, from) = self.operand(operand)?;
        let source = self.kernel.held(from)?;
        let target = self.kernel.held(to)?;
        if source == target {
            return Ok(value);
        }
        Ok(self.emit(Opcode::Bitcast, target, &[value]))
    }

    /// The integer `value` converted from the integer kind `source` to `target`, the kind of
    /// `to`.
    fn convert_integer(
        &mut self,
        value: Id,
        source: Number,
        target: Number,
        to: Type<'db>,
    ) -> Result<Id, Unsupported> {
        let (
            Number::Integer {
                bits: from_bits,
                signed: from_signed,
            },
            Number::Integer {
                bits: to_bits,
                signed: to_signed,
            },
        ) = (source, target)
        else {
            return Err(self.kernel.no_type(to));
        };
        let extend = |signed| {
            if signed {
                Opcode::SConvert
            } else {
                Opcode::UConvert
            }
        };
        let held = self.kernel.scalar(target);
        let converted = if from_bits == to_bits {
            value
        } else {
            self.emit(extend(from_signed), held, &[value])
        };
        let condition = self.kernel.module.bool();
        let mut conditions = Vec::new();
        if to_bits < from_bits {
            let wide = self.kernel.scalar(source);
            let back = self.emit(extend(to_signed), wide, &[converted]);
            conditions.push(self.emit(Opcode::IEqual, condition, &[back, value]));
        }
        // A top bit that one of the types reads as a sign and the other does not.
        if from_signed != to_signed && (from_signed || to_bits <= from_bits) {
            let zero = self.kernel.module.constant(from_bits, 0);
            conditions.push(self.emit(Opcode::SGreaterThanEqual, condition, &[value, zero]));
        }
        let fits = conditions
            .into_iter()
            .reduce(|first, second| self.emit(Opcode::LogicalAnd, condition, &[first, second]));
        if let Some(fits) = fits {
            self.require(fits, Failure::Conversion(to), &[]);
        }
        Ok(converted)
    }

    /// Whether the float `value`, `from_bits` wide, rounded toward zero fits an integer type
    /// `bits` wide, signed or not. NaN does not.
    fn float_fits(&mut self, value: Id, from_bits: u32, bits: u32, signed: bool) -> Id {
        let condition = self.kernel.module.bool();
        // The digits a float of this width holds exactly.
        let digits = if from_bits == 32 { 24 } else { 53 };
        let magnitude = if signed { bits - 1 } else { bits };
        let limit = 2_f64.powi(magnitude.cast_signed());
        let minimum = if signed { -limit } else { 0.0 };
        // Anything above `minimum - 1` rounds to `minimum` or more. A type that cannot hold
        // `minimum - 1` holds nothing between it and `minimum` either.
        let (opcode, bound) = if signed && magnitude >= digits {
            (Opcode::FOrdGreaterThanEqual, minimum)
        } else {
            (Opcode::FOrdGreaterThan, minimum - 1.0)
        };
        let bound = self.kernel.module.float_constant(from_bits, bound);
        let limit = self.kernel.module.float_constant(from_bits, limit);
        let above = self.emit(opcode, condition, &[value, bound]);
        let below = self.emit(Opcode::FOrdLessThan, condition, &[value, limit]);
        self.emit(Opcode::LogicalAnd, condition, &[above, below])
    }
}
