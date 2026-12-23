//! The remainder of a division of floats, C's `fmod`, exactly.
//!
//! `fmod(a, b)` is what is left of `a` once `b` has been taken from it as often as it fits, and
//! it always is a float. SPIR-V's `OpFRem` finds it from a rounded quotient, so it is wrong when
//! `a` is many times `b`, and by how much is left to the device. The routine here is long
//! division on whole numbers instead, which is the same everywhere.
//!
//! Cost: one integer division for each 11 powers of two between `a` and `b` in `f64`, or each
//! 40 in `f32`, and about 60 instructions more. Two numbers of like size need one or two.

use crate::exact::{Format, or_nan, pack, take_apart};
use crate::module::{Id, Module};
use crate::opcode::Opcode;
use crate::routine::Routine;

/// Writes `fmod(a, b)` of floats `bits` wide, with the sign of `a`, and returns what to call it
/// by.
pub(crate) fn remainder(module: &mut Module, bits: u32) -> Id {
    let format = Format::new(bits);
    let mut routine = Routine::new(module);
    let ty = routine.module.float(bits);
    let [a, b] = [routine.parameter(ty), routine.parameter(ty)];
    let a = take_apart(&mut routine, format, a);
    let b = take_apart(&mut routine, format, b);
    let r = &mut routine;
    // The digits of `a` that are left, and how many powers of two they are above those of `b`.
    // A mantissa is never zero, so nothing here divides by zero.
    let apart = r.integer(Opcode::ISub, a.exponent, b.exponent);
    let left = r.integer(Opcode::UMod, a.mantissa, b.mantissa);
    let room = r.word(u64::from(63 - format.fraction));
    let zero = r.word(0);
    let [left, _] = r.repeat(
        [left, apart],
        |r, [_, apart]| r.test(Opcode::SGreaterThan, apart, zero),
        |r, [left, apart]| {
            let many = r.test(Opcode::SGreaterThan, apart, room);
            let places = r.choose(many, room, apart);
            let left = r.integer(Opcode::ShiftLeftLogical, left, places);
            [
                r.integer(Opcode::UMod, left, b.mantissa),
                r.integer(Opcode::ISub, apart, places),
            ]
        },
    );
    // What is left is a whole number of the last digit of `b`. It has few enough digits for a
    // float to hold, which moves them to the front.
    let whole = r.emit(Opcode::ConvertUToF, ty, &[left]);
    let whole = take_apart(r, format, whole);
    let distance = r.word(format.bias + u64::from(format.fraction));
    let exponent = r.integer(Opcode::IAdd, whole.exponent, b.exponent);
    let exponent = r.integer(Opcode::ISub, exponent, distance);
    let two = r.word(2);
    let digits = r.integer(Opcode::ShiftLeftLogical, whole.mantissa, two);
    let value = pack(r, format, exponent, digits);
    let value = r.choose(whole.zero, zero, value);
    // An `a` closer to zero than `b`, which may be infinite, is its own remainder.
    let nearer = r.test(Opcode::SLessThan, apart, zero);
    let kept = r.test(Opcode::LogicalOr, nearer, b.infinite);
    let kept = r.test(Opcode::LogicalOr, kept, a.zero);
    let value = r.choose(kept, a.magnitude, value);
    let value = r.integer(Opcode::BitwiseOr, value, a.sign);
    let undefined = r.test(Opcode::LogicalOr, a.infinite, b.zero);
    let either = r.test(Opcode::LogicalOr, a.nan, b.nan);
    let undefined = r.test(Opcode::LogicalOr, undefined, either);
    let value = or_nan(r, format, undefined, value);
    routine.finish(value, ty)
}
