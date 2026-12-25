//! Complex numbers: their operators and conversions to them, step for step as the LLVM backend's
//! `complex` module computes them, so that a loop gives the same bits on a GPU.
//!
//! A kernel holds a complex number as a record of two floats, the real part then the imaginary
//! part, which is how `types::layout` lays it out. Reading a part, `z.conjugate()` and
//! `complex(re, im)` reach here as reads and writes of the record's fields.

use crate::Unsupported;
use crate::arithmetic::comparison;
use crate::function::{Function, Writer};
use crate::module::Id;
use crate::opcode::{Extended, Opcode};
use crate::routine::Name;
use crate::ty::Number;
use mir::{BinaryOperator, UnaryOperator};
use types::{Primitive, Type, TypeKind};

/// A complex number's real and imaginary parts.
type Parts = [Id; 2];

impl<'db> Writer<'_, 'db> {
    /// The float type of the parts of `ty`, when `ty` is a complex number.
    pub(crate) fn complex_part(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Complex(complex)) => {
                let part = TypeKind::Primitive(Primitive::Float(complex.part()));
                Some(Type::new(self.db, part))
            }
            _ => None,
        }
    }

    /// The width in bits of the parts of `ty`, when `ty` is a complex number.
    pub(crate) fn complex_bits(&self, ty: Type<'db>) -> Option<u32> {
        match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Complex(complex)) => Some(complex.part().bits()),
            _ => None,
        }
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// The complex number of type `ty` whose parts are `parts`.
    pub(crate) fn complex_value(&mut self, ty: Type<'db>, parts: Parts) -> Result<Id, Unsupported> {
        let held = self.kernel.held(ty)?;
        Ok(self.emit(Opcode::CompositeConstruct, held, &parts))
    }

    /// The parts, `bits` wide, of the complex number `value`.
    pub(crate) fn complex_parts(&mut self, bits: u32, value: Id) -> Parts {
        let part = self.kernel.module.float(bits);
        [0, 1].map(|index| {
            self.code
                .extract(&mut self.kernel.module, part, value, index)
        })
    }

    /// `-z` on the complex number `value` of type `ty`, whose parts are `bits` wide.
    pub(crate) fn complex_unary(
        &mut self,
        operator: UnaryOperator,
        ty: Type<'db>,
        bits: u32,
        value: Id,
    ) -> Result<Id, Unsupported> {
        if operator != UnaryOperator::Negate {
            return Err(self.kernel.no_type(ty));
        }
        let part = self.kernel.module.float(bits);
        let negated = self
            .complex_parts(bits, value)
            .map(|value| self.emit(Opcode::FNegate, part, &[value]));
        self.complex_value(ty, negated)
    }

    /// `a operator b` on complex numbers of type `ty`, whose parts are `bits` wide.
    pub(crate) fn complex_binary(
        &mut self,
        operator: BinaryOperator,
        ty: Type<'db>,
        bits: u32,
        a: Id,
        b: Id,
    ) -> Result<Id, Unsupported> {
        let part = self.kernel.module.float(bits);
        let a = self.complex_parts(bits, a);
        let b = self.complex_parts(bits, b);
        let result = match operator {
            BinaryOperator::Add => [0, 1].map(|i| self.exact(Opcode::FAdd, part, &[a[i], b[i]])),
            BinaryOperator::Subtract => {
                [0, 1].map(|i| self.exact(Opcode::FSub, part, &[a[i], b[i]]))
            }
            BinaryOperator::Multiply => self.complex_multiply(part, a, b),
            BinaryOperator::Divide => self.complex_divide(bits, a, b),
            BinaryOperator::Equal | BinaryOperator::NotEqual => {
                let compare = comparison(operator, Number::Float(bits))
                    .ok_or_else(|| self.kernel.no_type(ty))?;
                let join = if operator == BinaryOperator::Equal {
                    Opcode::LogicalAnd
                } else {
                    Opcode::LogicalOr
                };
                let condition = self.kernel.module.bool();
                let parts = [0, 1].map(|i| self.emit(compare, condition, &[a[i], b[i]]));
                return Ok(self.emit(join, condition, &parts));
            }
            _ => {
                return Err(Unsupported::new(format!(
                    "`{operator:?}` on complex numbers"
                )));
            }
        };
        self.complex_value(ty, result)
    }

    /// `a * b` on parts of the float type `part`, as CPython's `_Py_c_prod` computes it.
    fn complex_multiply(&mut self, part: Id, a: Parts, b: Parts) -> Parts {
        let [
            real_real,
            imaginary_imaginary,
            real_imaginary,
            imaginary_real,
        ] = [[a[0], b[0]], [a[1], b[1]], [a[0], b[1]], [a[1], b[0]]]
            .map(|factors| self.exact(Opcode::FMul, part, &factors));
        [
            self.exact(Opcode::FSub, part, &[real_real, imaginary_imaginary]),
            self.exact(Opcode::FAdd, part, &[real_imaginary, imaginary_real]),
        ]
    }

    /// `a / b` by Smith's method on parts `bits` wide, as CPython's `_Py_c_quot` computes it,
    /// and each part of `a` divided by `+0.0` when `b` is zero.
    ///
    /// The host computes both ways the method can go and picks one. Exact division costs far
    /// more on a device, so here the operands are picked first and divided once. When a part of
    /// `b` is NaN, the ratio is too, and so are both results, as on the host.
    fn complex_divide(&mut self, bits: u32, a: Parts, b: Parts) -> Parts {
        let part = self.kernel.module.float(bits);
        let condition = self.kernel.module.bool();
        let zero = self.kernel.module.float_constant(bits, 0.0);
        let sizes = b.map(|value| {
            self.code
                .extended(&mut self.kernel.module, Extended::FAbs, part, &[value])
        });
        let first = self.emit(Opcode::FOrdGreaterThanEqual, condition, &sizes);
        let mut pick = |yes: Id, no: Id| self.emit(Opcode::Select, part, &[first, yes, no]);
        // The part of `b` to divide through by, and the other; then the part of `a` that the
        // real result adds as it is, and the one it multiplies by the ratio.
        let [large, small] = [pick(b[0], b[1]), pick(b[1], b[0])];
        let [whole, scaled] = [pick(a[0], a[1]), pick(a[1], a[0])];
        let ratio = self.routine(Name::Divide(bits), &[small, large]);
        let [below, times, crossed] =
            [small, scaled, whole].map(|value| self.exact(Opcode::FMul, part, &[value, ratio]));
        let denominator = self.exact(Opcode::FAdd, part, &[large, below]);
        let real = self.exact(Opcode::FAdd, part, &[whole, times]);
        // `a.imag - a.real * ratio` when `b.real` is the larger, else `a.imag * ratio - a.real`.
        let left = self.emit(Opcode::Select, part, &[first, scaled, crossed]);
        let right = self.emit(Opcode::Select, part, &[first, crossed, scaled]);
        let imaginary = self.exact(Opcode::FSub, part, &[left, right]);
        let nothing = [0, 1].map(|i| self.emit(Opcode::FOrdEqual, condition, &[b[i], zero]));
        let by_zero = self.emit(Opcode::LogicalAnd, condition, &nothing);
        let denominator = self.emit(Opcode::Select, part, &[by_zero, zero, denominator]);
        [(real, a[0]), (imaginary, a[1])].map(|(value, plain)| {
            let value = self.emit(Opcode::Select, part, &[by_zero, plain, value]);
            self.routine(Name::Divide(bits), &[value, denominator])
        })
    }

    /// The number `value` of type `from` as the complex type `to`, whose parts have type `part`:
    /// a complex number's parts converted one by one, or a real number with no imaginary part.
    pub(crate) fn complex_convert(
        &mut self,
        value: Id,
        from: Type<'db>,
        to: Type<'db>,
        part: Type<'db>,
    ) -> Result<Id, Unsupported> {
        if from == to {
            return Ok(value);
        }
        let source = self
            .kernel
            .complex_part(from)
            .zip(self.kernel.complex_bits(from));
        let parts = if let Some((from, bits)) = source {
            let [real, imaginary] = self.complex_parts(bits, value);
            [
                self.convert_value(real, from, part)?,
                self.convert_value(imaginary, from, part)?,
            ]
        } else {
            let real = self.convert_value(value, from, part)?;
            let held = self.kernel.held(part)?;
            [real, self.kernel.module.null(held)]
        };
        self.complex_value(to, parts)
    }
}
