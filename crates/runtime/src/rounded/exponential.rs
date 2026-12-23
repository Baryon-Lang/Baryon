//! e to a power.
//!
//! `x` is split into `k * log(2) / 128 + u` with a small `u`, so that `exp(x)` is
//! `2**(k / 128) * exp(u)`: the whole part of `k / 128` goes into the float's exponent, the rest
//! comes from a table, and `exp(u)` from a short polynomial.

use super::arithmetic::{Arithmetic, power_of_two};
use super::exponential_tables::{POWERS, WIDE_POLYNOMIAL, WIDE_POWERS};
use super::pair::Pair;
use super::settled;
use super::wide::{Wide, high_product, parts};

/// Above this the result is infinite: `log(2**1024)`, rounded down.
const LARGEST: f64 = 709.782_712_893_384;

/// Below this the result rounds to 0.0, as it does here: `log(2**-1075)`, rounded down.
const SMALLEST: f64 = -745.133_219_101_941_2;

/// e to the power `x`.
#[inline(always)]
pub(super) fn exp<A: Arithmetic>(arithmetic: A, x: f64) -> f64 {
    // Written so NaN takes this branch too.
    if !(x.abs() > f64::EPSILON / 2.0 && x <= LARGEST && x > SMALLEST) {
        return exceptional(x);
    }
    let (count, whole) = steps(arithmetic, x);
    let power = i64::from(whole >> 7);
    let value = value(arithmetic, x, count, whole);
    // Below `2**-1022` the result has fewer than 53 bits, which only the accurate step rounds.
    match settled(value, ERROR) {
        Some(nearest) if power > -1022 => {
            f64::from_bits(nearest.to_bits().wrapping_add_signed(power << 52))
        }
        _ => accurate(x),
    }
}

/// The whole number nearest `x * 128 / log(2)`, as a float and as an integer. `x` is below
/// `2**10` in size.
#[inline(always)]
fn steps(arithmetic: impl Arithmetic, x: f64) -> (f64, i32) {
    /// `128 / log(2)`, the steps of the table in one unit of `x`.
    const STEPS: f64 = 128.0 * std::f64::consts::LOG2_E;
    /// `1.5 * 2**20`, and the half and the last bit that turn the rounding below into one to the
    /// nearest.
    const SHIFT: f64 = 1_572_864.5 + 1.0 / 4_294_967_296.0;
    /// Every bit of a float but the 32 that hold the fraction after `SHIFT` is added.
    const WHOLE: u64 = 0xffff_ffff_0000_0000;

    // Adding `SHIFT` puts the number into bits 32 to 51 of the float, for the price of one
    // addition; the shifts read it from there with its sign.
    let bits = arithmetic.multiply_add(x, STEPS, SHIFT).to_bits();
    let count = f64::from_bits(bits & WHOLE) - 1_572_864.0;
    (count, ((bits << 13).cast_signed() >> 45) as i32)
}

/// `exp(x)` divided by `2**(whole >> 7)`, from 0.99 to 2, where `count` and `whole` are the
/// [`steps`] of `x`.
#[inline(always)]
fn value<A: Arithmetic>(arithmetic: A, x: f64, count: f64, whole: i32) -> Pair {
    let power = POWERS[usize::from(whole.to_le_bytes()[0] & 127)];
    if A::FUSED {
        fused_value(arithmetic, x, count, power)
    } else {
        separate_value(arithmetic, x, count, power)
    }
}

/// `exp(x)` and `exp(-x)`, both divided by `2**power`, and `power`, for `x` from 0.0 to 711.0.
/// The second is not smaller than `2**-101`, which is right to well below the last place of the
/// first. Both are off by at most [`ERROR`].
#[inline(always)]
pub(super) fn opposite_powers(arithmetic: impl Arithmetic, x: f64) -> (Pair, Pair, i32) {
    let (count, whole) = steps(arithmetic, x);
    let rising = value(arithmetic, x, count, whole);
    let falling = value(arithmetic, -x, -count, -whole);
    let power = whole >> 7;
    let scale = power_of_two(((-whole >> 7) - power).max(-101));
    let falling = Pair {
        high: falling.high * scale,
        low: falling.low * scale,
    };
    (rising, falling, power)
}

/// A bound on the error of [`value`]: the polynomial's, below `2**-65` and doubled by a power up
/// to 2, and those of the roundings.
pub(super) const ERROR: f64 = 1.25 * power_of_two(-64);

/// `power * exp(x - count * log(2) / 128)` as a pair, with fused multiply-add.
#[inline(always)]
fn fused_value(arithmetic: impl Arithmetic, x: f64, count: f64, power: Pair) -> Pair {
    /// `-log(2) / 128`.
    const STEP: Pair = Pair {
        high: -std::f64::consts::LN_2 / 128.0,
        low: -2.319_046_813_846_299_6e-17 / 128.0,
    };
    // `high` is exact: the bits of the product that `x` does not cancel fit a float.
    let high = arithmetic.multiply_add(count, STEP.high, x);
    let low = count * STEP.low;

    // power * (1 + high + low + u**2 * polynomial(u)) for u = high + low, the leading terms exact.
    let u = high + low;
    let tail = arithmetic.multiply_add(u * u, polynomial(arithmetic, u), low);
    let product = arithmetic.multiply_add(power.high, high, power.high);
    let error = arithmetic.multiply_add(power.high, high, power.high - product);
    let small = arithmetic.multiply_add(power.low, high, power.low);
    Pair {
        high: product,
        low: error + arithmetic.multiply_add(power.high, tail, small),
    }
}

/// `power * exp(x - count * log(2) / 128)` as a pair, without fused multiply-add: the leading
/// factors are cut to so few bits that their products are exact.
#[inline(always)]
fn separate_value(arithmetic: impl Arithmetic, x: f64, count: f64, power: Pair) -> Pair {
    /// The first 35 bits of `-log(2) / 128`; a count has at most 18.
    const FIRST: f64 = -0.005_415_212_348_225_395_5;
    /// What is left of `-log(2) / 128`.
    const SECOND: f64 = 1.008_228_146_099_776_9e-13;
    /// `1.5 * 2**22`: adding it and taking it away leaves a multiple of `2**-30`.
    const CUT: f64 = 6_291_456.0;
    /// The upper bits of a float from 1 to 2, down to `2**-22`.
    const UPPER: u64 = 0xffff_ffff_c000_0000;

    let rest = x + count * FIRST;
    let high = (rest + CUT) - CUT;
    let low = (rest - high) + count * SECOND;

    let power_high = f64::from_bits(power.high.to_bits() & UPPER);
    let power_low = (power.high - power_high) + power.low;
    let whole = high + low;
    let tail = low + whole * whole * polynomial(arithmetic, whole);
    Pair {
        high: power_high + power_high * high,
        low: power.high * tail + power_low * (1.0 + high),
    }
}

/// `(exp(u) - 1 - u) / u**2` for `u` up to `log(2) / 256` in size.
#[inline(always)]
fn polynomial(arithmetic: impl Arithmetic, u: f64) -> f64 {
    let first = arithmetic.multiply_add(u, 0.166_666_666_666_658_89, 0.499_999_999_999_967_86);
    let second = arithmetic.multiply_add(u, 0.008_333_335_849_116_903, 0.041_666_680_840_917_056);
    arithmetic.multiply_add(u * u, second, first)
}

/// e to the power `x` where the main steps do not apply: a tiny, huge, infinite or NaN `x`.
#[cold]
fn exceptional(x: f64) -> f64 {
    if x.is_nan() {
        f64::NAN
    } else if x > LARGEST {
        f64::INFINITY
    } else if x <= SMALLEST {
        0.0
    } else if x == f64::EPSILON / 2.0 {
        // The sum lies halfway between two floats, and the power just above it (issue #2233).
        1.0 + f64::EPSILON
    } else {
        1.0 + x
    }
}

/// e to the power `x`, for the few numbers the fast step leaves undecided and for the subnormal
/// results.
#[cold]
fn accurate(x: f64) -> f64 {
    wide_exp(x).to_float()
}

/// e to the power `x`, right to about 125 bits. `x` is more than `2**-53` and less than `2**10`
/// in size.
pub(super) fn wide_exp(x: f64) -> Wide {
    /// `log2(e)` in units of `2**-191`, the upper 128 bits and the lower 64.
    const BINARY: (u128, u64) = (
        0xb8aa_3b29_5c17_f0bb_be87_fed0_691d_3e88,
        0xeb57_7aa8_dd69_5a59,
    );
    let (exponent, mantissa) = parts(x);
    let shift = mantissa.leading_zeros();
    let (exponent, mantissa) = (exponent - shift.cast_signed(), mantissa << shift);

    // The top 192 bits of |x| * log2(e): `upper` in units of `2**(exponent - 63)`, then `next`.
    let mantissa = u128::from(mantissa);
    let low = mantissa * u128::from(BINARY.1);
    let middle = mantissa * (BINARY.0 & u128::from(u64::MAX)) + (low >> 64);
    let upper = mantissa * (BINARY.0 >> 64) + (middle >> 64);
    let next = middle & u128::from(u64::MAX);
    wide_power_of_two(x < 0.0, exponent - 63, upper, next)
}

/// 2 to the power `x`, off by at most about `2**-126` and the error of `x`, which is less than
/// `2**11` in size.
pub(super) fn wide_exp2(x: Wide) -> Wide {
    let (exponent, mantissa) = x.size();
    wide_power_of_two(x.is_negative(), exponent, mantissa, 0)
}

/// 2 to the power `z`, where the size of `z` is `upper + next / 2**64` in units of
/// `2**exponent`, from `2**-54` to `2**11`, and `z` is below zero when `negative`.
fn wide_power_of_two(negative: bool, exponent: i32, upper: u128, next: u128) -> Wide {
    // `z` as a whole number and a fraction in units of `2**-128`.
    let shift = exponent + 128;
    let distance = shift.unsigned_abs();
    let (whole, fraction) = if shift > 0 {
        (
            i32::try_from(upper >> (128 - distance)).unwrap_or(i32::MAX),
            (upper << distance) | (next >> (64 - distance)),
        )
    } else {
        (0, upper.checked_shr(distance).unwrap_or(0))
    };
    let (whole, fraction) = match (negative, fraction) {
        (false, _) => (whole, fraction),
        (true, 0) => (-whole, 0),
        // Off by one unit, like the truncations below.
        (true, _) => (!whole, !fraction),
    };

    // 2**fraction = 2**(index / 16) * (1 + u * polynomial(u)).
    let index = (fraction >> 124) as usize;
    let u = fraction & ((1 << 124) - 1);
    let polynomial = WIDE_POLYNOMIAL.iter().rev().fold(0, |total, &coefficient| {
        high_product(total, u) + coefficient
    });
    let power = WIDE_POWERS[index];
    let mut mantissa = power + high_product(power, high_product(u, polynomial));
    if negative && shift <= -4 {
        // The truncations leave the mantissa up to 5 units too small. For a tiny `z` the exact
        // result can lie above a number halfway between two floats by far less than a unit, so
        // the mantissa must not fall below it.
        mantissa += 5;
    }
    Wide::new(false, whole - 127, mantissa)
}
