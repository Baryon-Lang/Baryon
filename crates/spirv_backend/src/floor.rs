//! `//` and `%` of floats, step for step as the LLVM backend's `rvalue` module computes them, so
//! that a loop gives the same bits on a GPU: Python's rounding, from the exact remainder.

use crate::function::Function;
use crate::module::Id;
use crate::opcode::{Extended, Opcode};
use crate::routine::Name;

impl Function<'_, '_, '_> {
    /// `a % b` on floats `bits` wide: `fmod`, moved by `b` when its sign differs from `b`'s, and
    /// a zero result carrying `b`'s sign.
    pub(crate) fn float_remainder(&mut self, bits: u32, a: Id, b: Id) -> Id {
        let ty = self.kernel.module.float(bits);
        let (remainder, nonzero, adjust) = self.float_division(bits, a, b);
        let added = self.exact(Opcode::FAdd, ty, &[remainder, b]);
        let moved = self.emit(Opcode::Select, ty, &[adjust, added, remainder]);
        let zero = self.kernel.module.float_constant(bits, 0.0);
        let zero = self.copy_sign(bits, zero, b);
        self.emit(Opcode::Select, ty, &[nonzero, moved, zero])
    }

    /// `a // b` on floats `bits` wide: `(a - fmod(a, b)) / b`, less one when the remainder's
    /// sign differs from `b`'s, rounded to the nearest whole number; a zero result carries the
    /// sign of `a / b`, and a zero `b` gives `a / b`.
    pub(crate) fn float_floor_divide(&mut self, bits: u32, a: Id, b: Id) -> Id {
        let ty = self.kernel.module.float(bits);
        let condition = self.kernel.module.bool();
        let [zero, half, one] =
            [0.0, 0.5, 1.0].map(|value| self.kernel.module.float_constant(bits, value));
        let (remainder, _, adjust) = self.float_division(bits, a, b);
        let whole = self.exact(Opcode::FSub, ty, &[a, remainder]);
        let divided = self.routine(Name::Divide(bits), &[whole, b]);
        let lowered = self.exact(Opcode::FSub, ty, &[divided, one]);
        let quotient = self.emit(Opcode::Select, ty, &[adjust, lowered, divided]);
        let floor = self
            .code
            .extended(&mut self.kernel.module, Extended::Floor, ty, &[quotient]);
        let fraction = self.exact(Opcode::FSub, ty, &[quotient, floor]);
        let up = self.emit(Opcode::FOrdGreaterThan, condition, &[fraction, half]);
        let raised = self.exact(Opcode::FAdd, ty, &[floor, one]);
        let rounded = self.emit(Opcode::Select, ty, &[up, raised, floor]);
        let nonzero = self.emit(Opcode::FUnordNotEqual, condition, &[quotient, zero]);
        let plain = self.routine(Name::Divide(bits), &[a, b]);
        let signed = self.copy_sign(bits, zero, plain);
        let floored = self.emit(Opcode::Select, ty, &[nonzero, rounded, signed]);
        let by_zero = self.emit(Opcode::FOrdEqual, condition, &[b, zero]);
        self.emit(Opcode::Select, ty, &[by_zero, plain, floored])
    }

    /// The size of `x` with the sign of `y`, floats `bits` wide.
    pub(crate) fn copy_sign(&mut self, bits: u32, x: Id, y: Id) -> Id {
        let float = self.kernel.module.float(bits);
        let word = self.kernel.module.integer(bits);
        let sign = self.kernel.module.constant(bits, 1 << (bits - 1));
        let size = self.kernel.module.constant(bits, (1 << (bits - 1)) - 1);
        let x = self.emit(Opcode::Bitcast, word, &[x]);
        let y = self.emit(Opcode::Bitcast, word, &[y]);
        let x = self.emit(Opcode::BitwiseAnd, word, &[x, size]);
        let y = self.emit(Opcode::BitwiseAnd, word, &[y, sign]);
        let joined = self.emit(Opcode::BitwiseOr, word, &[x, y]);
        self.emit(Opcode::Bitcast, float, &[joined])
    }

    /// The shared part of `//` and `%`: `fmod(a, b)`, whether it is not zero, and whether it is
    /// not zero with a sign that differs from `b`'s.
    fn float_division(&mut self, bits: u32, a: Id, b: Id) -> (Id, Id, Id) {
        let condition = self.kernel.module.bool();
        let zero = self.kernel.module.float_constant(bits, 0.0);
        let remainder = self.routine(Name::Remainder(bits), &[a, b]);
        let nonzero = self.emit(Opcode::FUnordNotEqual, condition, &[remainder, zero]);
        let below = self.emit(Opcode::FOrdLessThan, condition, &[remainder, zero]);
        let negative = self.emit(Opcode::FOrdLessThan, condition, &[b, zero]);
        let differ = self.emit(Opcode::LogicalNotEqual, condition, &[below, negative]);
        let adjust = self.emit(Opcode::LogicalAnd, condition, &[nonzero, differ]);
        (remainder, nonzero, adjust)
    }
}
