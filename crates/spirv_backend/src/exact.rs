//! Division and square root of floats, correctly rounded, as every processor computes them.
//!
//! Vulkan lets a device be a few units off in the last place for both, so a loop that divided
//! with `OpFDiv` could give different bits on different devices. Addition and multiplication
//! are correctly rounded, and integer arithmetic is exact, so the routines here use only those:
//!
//! 1. Take each number apart into a whole *mantissa* and an exponent. A subnormal number
//!    becomes a mantissa of the usual size by converting it from an integer, which is exact.
//! 2. Find the whole digits of the result. For an `f32` one integer division does. For an
//!    `f64`, an `f32` estimate that may be off by several units is refined by Newton's method
//!    to within a few units, and the integer *remainder*, which is exact, corrects it.
//! 3. Put the digits and exponent back together, rounding half to even, as [`pack`] does.
//!
//! Cost: about 60 instructions for an `f64` division, a third of it floating point.

use crate::module::{Id, Module};
use crate::opcode::{Extended, Opcode};
use crate::routine::Routine;

/// The layout of a float `bits` wide.
#[derive(Clone, Copy)]
pub(crate) struct Format {
    /// Its width.
    bits: u32,
    /// The digits after the point.
    pub(crate) fraction: u32,
    /// What the exponent field of 1.0 holds.
    pub(crate) bias: u64,
    /// What the exponent field of infinity holds.
    top: u64,
}

impl Format {
    /// The format of a float 32 or 64 bits wide.
    pub(crate) fn new(bits: u32) -> Self {
        if bits == 32 {
            Self {
                bits,
                fraction: 23,
                bias: 127,
                top: 255,
            }
        } else {
            Self {
                bits,
                fraction: 52,
                bias: 1023,
                top: 2047,
            }
        }
    }
}

/// A float taken apart.
#[derive(Clone, Copy)]
pub(crate) struct Parts {
    /// The sign bit, where the float has it.
    pub(crate) sign: Id,
    /// Every other bit.
    pub(crate) magnitude: Id,
    /// The exponent field, as if exponents went below 1 instead of numbers being subnormal.
    pub(crate) exponent: Id,
    /// The digits, the one before the point included. Meaningless for zero.
    pub(crate) mantissa: Id,
    /// Whether it is zero.
    pub(crate) zero: Id,
    /// Whether it is an infinity.
    pub(crate) infinite: Id,
    /// Whether it is not a number.
    pub(crate) nan: Id,
}

/// Writes the division of floats `bits` wide and returns what to call it by.
pub(crate) fn divide(module: &mut Module, bits: u32) -> Id {
    let format = Format::new(bits);
    let mut routine = Routine::new(module);
    let ty = routine.module.float(bits);
    let [a, b] = [routine.parameter(ty), routine.parameter(ty)];
    let a = take_apart(&mut routine, format, a);
    let b = take_apart(&mut routine, format, b);
    let r = &mut routine;
    // The quotient's first digit is before the point once the dividend is no smaller.
    let smaller = r.test(Opcode::ULessThan, a.mantissa, b.mantissa);
    let borrowed = r.one_if(smaller);
    let dividend = r.integer(Opcode::ShiftLeftLogical, a.mantissa, borrowed);
    let digits = if bits == 32 {
        let extra = r.word(u64::from(format.fraction) + 2);
        let numerator = r.integer(Opcode::ShiftLeftLogical, dividend, extra);
        let quotient = r.integer(Opcode::UDiv, numerator, b.mantissa);
        let product = r.integer(Opcode::IMul, quotient, b.mantissa);
        let left = r.test(Opcode::INotEqual, product, numerator);
        let left = r.one_if(left);
        r.integer(Opcode::BitwiseOr, quotient, left)
    } else {
        quotient_digits(r, dividend, b.mantissa)
    };
    let middle = r.word(format.bias);
    let exponent = r.integer(Opcode::ISub, a.exponent, b.exponent);
    let exponent = r.integer(Opcode::IAdd, exponent, middle);
    let exponent = r.integer(Opcode::ISub, exponent, borrowed);
    let sign = r.integer(Opcode::BitwiseXor, a.sign, b.sign);
    let value = pack(r, format, exponent, digits);
    // The numbers with no digits: `0 / x`, `x / inf`, `x / 0`, `inf / x`, and the undefined.
    let nothing = r.test(Opcode::LogicalOr, a.zero, b.infinite);
    let zero = r.word(0);
    let value = r.choose(nothing, zero, value);
    let endless = r.test(Opcode::LogicalOr, a.infinite, b.zero);
    let infinity = r.word(format.top << format.fraction);
    let value = r.choose(endless, infinity, value);
    let value = r.integer(Opcode::BitwiseOr, value, sign);
    let undefined = r.test(Opcode::LogicalAnd, nothing, endless);
    let either = r.test(Opcode::LogicalOr, a.nan, b.nan);
    let undefined = r.test(Opcode::LogicalOr, undefined, either);
    let value = or_nan(r, format, undefined, value);
    routine.finish(value, ty)
}

/// Writes the square root of a float `bits` wide and returns what to call it by.
pub(crate) fn square_root(module: &mut Module, bits: u32) -> Id {
    let format = Format::new(bits);
    let mut routine = Routine::new(module);
    let ty = routine.module.float(bits);
    let x = routine.parameter(ty);
    let x = take_apart(&mut routine, format, x);
    let r = &mut routine;
    // An even power of two halves exactly, so an odd one gives a factor of two to the digits.
    // The bias is odd, so the power is even when the exponent field is odd.
    let one = r.word(1);
    let flipped = r.integer(Opcode::BitwiseXor, x.exponent, one);
    let odd = r.integer(Opcode::BitwiseAnd, flipped, one);
    let radicand = r.integer(Opcode::ShiftLeftLogical, x.mantissa, odd);
    let digits = root_digits(r, format, radicand);
    let middle = r.word(format.bias);
    let power = r.integer(Opcode::ISub, x.exponent, middle);
    let power = r.integer(Opcode::ShiftRightArithmetic, power, one);
    let exponent = r.integer(Opcode::IAdd, power, middle);
    let value = pack(r, format, exponent, digits);
    let infinity = r.word(format.top << format.fraction);
    let value = r.choose(x.infinite, infinity, value);
    let zero = r.word(0);
    let value = r.choose(x.zero, x.sign, value);
    // Below zero, but not `-0.0`, whose root is `-0.0`.
    let negative = r.test(Opcode::INotEqual, x.sign, zero);
    let below = r.test(Opcode::LogicalNotEqual, negative, x.zero);
    let below = r.test(Opcode::LogicalAnd, negative, below);
    let undefined = r.test(Opcode::LogicalOr, below, x.nan);
    let value = or_nan(r, format, undefined, value);
    routine.finish(value, ty)
}

/// The bits of the float `value`, in 64.
fn bits_of(r: &mut Routine<'_>, format: Format, value: Id) -> Id {
    let ty = r.module.integer(format.bits);
    let bits = r.emit(Opcode::Bitcast, ty, &[value]);
    if format.bits == 64 {
        return bits;
    }
    let word = r.module.integer(64);
    r.emit(Opcode::UConvert, word, &[bits])
}

/// The float whose bits are `value`, or a NaN where `undefined` holds.
pub(crate) fn or_nan(r: &mut Routine<'_>, format: Format, undefined: Id, value: Id) -> Id {
    let quiet = (format.top << format.fraction) | (1 << (format.fraction - 1));
    let quiet = r.word(quiet);
    let value = r.choose(undefined, quiet, value);
    let float = r.module.float(format.bits);
    if format.bits == 64 {
        return r.emit(Opcode::Bitcast, float, &[value]);
    }
    let narrow = r.module.integer(format.bits);
    let value = r.emit(Opcode::UConvert, narrow, &[value]);
    r.emit(Opcode::Bitcast, float, &[value])
}

/// Takes the float `value` apart.
pub(crate) fn take_apart(r: &mut Routine<'_>, format: Format, value: Id) -> Parts {
    let bits = bits_of(r, format, value);
    let sign = r.word(1 << (format.bits - 1));
    let sign = r.integer(Opcode::BitwiseAnd, bits, sign);
    let magnitude = r.integer(Opcode::BitwiseXor, bits, sign);
    let infinity = r.word(format.top << format.fraction);
    let zero = r.word(0);
    // A subnormal number is a whole number of the smallest one, and that whole number is an
    // ordinary float.
    let float = r.module.float(format.bits);
    let whole = r.emit(Opcode::ConvertUToF, float, &[magnitude]);
    let whole = bits_of(r, format, whole);
    let least = r.word(1 << format.fraction);
    let subnormal = r.test(Opcode::ULessThan, magnitude, least);
    let normal = r.choose(subnormal, whole, magnitude);
    let width = r.word(u64::from(format.fraction));
    let exponent = r.integer(Opcode::ShiftRightLogical, normal, width);
    let distance = r.word(format.bias + u64::from(format.fraction) - 1);
    let lowered = r.integer(Opcode::ISub, exponent, distance);
    let exponent = r.choose(subnormal, lowered, exponent);
    let mask = r.word((1 << format.fraction) - 1);
    let fraction = r.integer(Opcode::BitwiseAnd, normal, mask);
    Parts {
        sign,
        magnitude,
        exponent,
        mantissa: r.integer(Opcode::BitwiseOr, fraction, least),
        zero: r.test(Opcode::IEqual, magnitude, zero),
        infinite: r.test(Opcode::IEqual, magnitude, infinity),
        nan: r.test(Opcode::UGreaterThan, magnitude, infinity),
    }
}

/// The bits of the positive number with exponent field `exponent`, which may be out of range,
/// and digits `digits`: two more than the format holds, the last set when any after it would
/// be. Rounds half to even, to a subnormal number or to infinity where it has to.
pub(crate) fn pack(r: &mut Routine<'_>, format: Format, exponent: Id, digits: Id) -> Id {
    let [zero, one] = [r.word(0), r.word(1)];
    // Digits to drop: the two extra, and one more for each step below the smallest exponent.
    // Past 60 there is nothing left but the last digit, which still says "more than zero".
    let three = r.word(3);
    let below = r.test(Opcode::SLessThan, exponent, one);
    let deep = r.integer(Opcode::ISub, three, exponent);
    let most = r.word(60);
    let past = r.test(Opcode::SGreaterThan, deep, most);
    let deep = r.choose(past, most, deep);
    let two = r.word(2);
    let dropped = r.choose(below, deep, two);
    let kept = r.integer(Opcode::ShiftRightLogical, digits, dropped);
    let unit = r.integer(Opcode::ShiftLeftLogical, one, dropped);
    let mask = r.integer(Opcode::ISub, unit, one);
    let rest = r.integer(Opcode::BitwiseAnd, digits, mask);
    let half = r.integer(Opcode::ShiftRightLogical, unit, one);
    // `rest` above half, or at half with the last kept digit odd.
    let odd = r.integer(Opcode::BitwiseAnd, kept, one);
    let weighed = r.integer(Opcode::IAdd, rest, odd);
    let up = r.test(Opcode::UGreaterThan, weighed, half);
    let up = r.one_if(up);
    let rounded = r.integer(Opcode::IAdd, kept, up);
    // The digit before the point adds one to the exponent field, and so does a carry.
    let field = r.integer(Opcode::ISub, exponent, one);
    let field = r.choose(below, zero, field);
    let width = r.word(u64::from(format.fraction));
    let field = r.integer(Opcode::ShiftLeftLogical, field, width);
    let value = r.integer(Opcode::IAdd, field, rounded);
    let top = r.word(format.top);
    let above = r.test(Opcode::SGreaterThanEqual, exponent, top);
    let infinity = r.word(format.top << format.fraction);
    r.choose(above, infinity, value)
}

/// The 53 digits of `dividend / divisor`, `f64` mantissas with a quotient from 1 to 2, and two
/// more as [`pack`] takes them.
fn quotient_digits(r: &mut Routine<'_>, dividend: Id, divisor: Id) -> Id {
    let scale = 2_f64.powi(-52);
    let above = fraction_of(r, dividend, scale);
    let below = fraction_of(r, divisor, scale);
    // An `f32` reciprocal, off by at most 2.5 units in its last place and what rounding
    // `below` to an `f32` adds: 21 good digits. Each step doubles them, so two leave only
    // what rounding adds, less than 2 units in the last of 53.
    let single = r.module.float(32);
    let double = r.module.float(64);
    let narrow = r.emit(Opcode::FConvert, single, &[below]);
    let one = r.module.float_constant(32, 1.0);
    let guess = r.emit(Opcode::FDiv, single, &[one, narrow]);
    let mut inverse = r.emit(Opcode::FConvert, double, &[guess]);
    let one = r.module.float_constant(64, 1.0);
    for _ in 0..2 {
        let product = r.float(64, Opcode::FMul, below, inverse);
        let error = r.float(64, Opcode::FSub, one, product);
        let change = r.float(64, Opcode::FMul, inverse, error);
        inverse = r.float(64, Opcode::FAdd, inverse, change);
    }
    let quotient = r.float(64, Opcode::FMul, above, inverse);
    let digits = whole_of(r, quotient, 2_f64.powi(52));
    // The remainder is a few divisors at most, so its low 64 bits are all of it.
    let places = r.word(52);
    let numerator = r.integer(Opcode::ShiftLeftLogical, dividend, places);
    let product = r.integer(Opcode::IMul, digits, divisor);
    let remainder = r.integer(Opcode::ISub, numerator, product);
    let change = whole_ratio(r, remainder, divisor);
    let digits = r.integer(Opcode::IAdd, digits, change);
    let product = r.integer(Opcode::IMul, digits, divisor);
    let remainder = r.integer(Opcode::ISub, numerator, product);
    let zero = r.word(0);
    let short = r.test(Opcode::SLessThan, remainder, zero);
    let over = r.test(Opcode::SGreaterThanEqual, remainder, divisor);
    let digits = step(r, digits, short, over);
    let product = r.integer(Opcode::IMul, digits, divisor);
    let remainder = r.integer(Opcode::ISub, numerator, product);
    let twice = r.integer(Opcode::IAdd, remainder, remainder);
    let half = r.test(Opcode::UGreaterThanEqual, twice, divisor);
    let uneven = r.test(Opcode::INotEqual, twice, divisor);
    let more = r.test(Opcode::INotEqual, remainder, zero);
    let more = r.test(Opcode::LogicalAnd, more, uneven);
    with_extra(r, digits, half, more)
}

/// The digits of the square root of `radicand`, a mantissa of `format` or twice one, and two
/// more as [`pack`] takes them.
fn root_digits(r: &mut Routine<'_>, format: Format, radicand: Id) -> Id {
    let places = r.word(u64::from(format.fraction));
    let numerator = r.integer(Opcode::ShiftLeftLogical, radicand, places);
    let root = if format.bits == 32 {
        // Off by a few units in the last of 24 digits.
        let single = r.module.float(32);
        let whole = r.emit(Opcode::ConvertUToF, single, &[numerator]);
        let root = r.extended(Extended::Sqrt, single, &[whole]);
        let word = r.module.integer(64);
        r.emit(Opcode::ConvertFToU, word, &[root])
    } else {
        root_estimate(r, radicand)
    };
    // The remainder is a few roots at most, so its low 64 bits are all of it.
    let square = r.integer(Opcode::IMul, root, root);
    let remainder = r.integer(Opcode::ISub, numerator, square);
    let twice = r.integer(Opcode::IAdd, root, root);
    let change = whole_ratio(r, remainder, twice);
    let root = r.integer(Opcode::IAdd, root, change);
    let square = r.integer(Opcode::IMul, root, root);
    let remainder = r.integer(Opcode::ISub, numerator, square);
    let twice = r.integer(Opcode::IAdd, root, root);
    let zero = r.word(0);
    let short = r.test(Opcode::SLessThan, remainder, zero);
    let over = r.test(Opcode::SGreaterThan, remainder, twice);
    let root = step(r, root, short, over);
    let square = r.integer(Opcode::IMul, root, root);
    let remainder = r.integer(Opcode::ISub, numerator, square);
    // `(root + 1/2)` squared is `root * root + root + 1/4`, so a root is never halfway.
    let half = r.test(Opcode::UGreaterThan, remainder, root);
    let more = r.test(Opcode::INotEqual, remainder, zero);
    with_extra(r, root, half, more)
}

/// The square root of the `f64` mantissa `radicand`, to within a few units in the last of 53
/// digits: an `f32` reciprocal root and two steps of Newton's method.
fn root_estimate(r: &mut Routine<'_>, radicand: Id) -> Id {
    let single = r.module.float(32);
    let double = r.module.float(64);
    let value = fraction_of(r, radicand, 2_f64.powi(-52));
    let narrow = r.emit(Opcode::FConvert, single, &[value]);
    let guess = r.extended(Extended::InverseSqrt, single, &[narrow]);
    let mut inverse = r.emit(Opcode::FConvert, double, &[guess]);
    let [one, half] = [1.0, 0.5].map(|value| r.module.float_constant(64, value));
    for _ in 0..2 {
        // `y + y * (1 - x * y * y) / 2`.
        let square = r.float(64, Opcode::FMul, inverse, inverse);
        let product = r.float(64, Opcode::FMul, value, square);
        let error = r.float(64, Opcode::FSub, one, product);
        let halved = r.float(64, Opcode::FMul, error, half);
        let change = r.float(64, Opcode::FMul, inverse, halved);
        inverse = r.float(64, Opcode::FAdd, inverse, change);
    }
    let root = r.float(64, Opcode::FMul, value, inverse);
    whole_of(r, root, 2_f64.powi(52))
}

/// The whole number `value`, which an `f64` holds exactly, times `scale`, a power of two.
fn fraction_of(r: &mut Routine<'_>, value: Id, scale: f64) -> Id {
    let double = r.module.float(64);
    let value = r.emit(Opcode::ConvertUToF, double, &[value]);
    let scale = r.module.float_constant(64, scale);
    r.float(64, Opcode::FMul, value, scale)
}

/// The whole part of the positive `f64` `value` times `scale`, a power of two.
fn whole_of(r: &mut Routine<'_>, value: Id, scale: f64) -> Id {
    let scale = r.module.float_constant(64, scale);
    let value = r.float(64, Opcode::FMul, value, scale);
    let word = r.module.integer(64);
    r.emit(Opcode::ConvertFToU, word, &[value])
}

/// `remainder / divisor` as a whole number, off by one at most: how far an estimate is out.
/// It is a few units, so an `f32` division of numbers rounded to `f32` finds it.
fn whole_ratio(r: &mut Routine<'_>, remainder: Id, divisor: Id) -> Id {
    let single = r.module.float(32);
    let remainder = r.emit(Opcode::ConvertSToF, single, &[remainder]);
    let divisor = r.emit(Opcode::ConvertUToF, single, &[divisor]);
    let ratio = r.emit(Opcode::FDiv, single, &[remainder, divisor]);
    let word = r.module.integer(64);
    r.emit(Opcode::ConvertFToS, word, &[ratio])
}

/// `digits` less one where `short` holds, plus one where `over` does.
fn step(r: &mut Routine<'_>, digits: Id, short: Id, over: Id) -> Id {
    let [short, over] = [r.one_if(short), r.one_if(over)];
    let digits = r.integer(Opcode::ISub, digits, short);
    r.integer(Opcode::IAdd, digits, over)
}

/// `digits` and two more: whether at least a half was left, and whether anything else was.
fn with_extra(r: &mut Routine<'_>, digits: Id, half: Id, more: Id) -> Id {
    let [half, more] = [r.one_if(half), r.one_if(more)];
    let digits = r.integer(Opcode::IAdd, digits, digits);
    let digits = r.integer(Opcode::BitwiseOr, digits, half);
    let digits = r.integer(Opcode::IAdd, digits, digits);
    r.integer(Opcode::BitwiseOr, digits, more)
}
