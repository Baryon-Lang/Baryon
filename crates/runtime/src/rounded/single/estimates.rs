//! Short steps for the functions of an `f32`: each gives the result as one `f64`, off by less
//! than [`ERROR`] of its size.
//!
//! An `f32` keeps 24 bits, so an `f64` that is right to 41 almost always settles which one is
//! nearest, and one `f64` reaches that in a table entry and a few terms of a power
//! series. The steps share the tables of the functions for an `f64`. Each returns `None` for the
//! arguments it does not serve, such as zeros, infinities and NaN, which are left to the function
//! for an `f64`.
//!
//! The coefficients are those of the Taylor series: over intervals this short, better ones would
//! save no term. Each is written as a constant to multiply by, since the compiler keeps a division,
//! whose bits can differ, and a division takes three times as long.

use crate::rounded::arithmetic::{Arithmetic, power_of_two};
use crate::rounded::cube_root::inverse_root_square;
use crate::rounded::exponential_tables::POWERS;
use crate::rounded::inverse_tables::ARCTANGENTS;
use crate::rounded::logarithm::split_bits;
use crate::rounded::logarithm_tables::RECIPROCALS;
use crate::rounded::logarithm2_tables::LOGARITHMS2;
use crate::rounded::reduction::nearest;
use crate::rounded::sine_tables::SINES;
use std::f64::consts::{FRAC_PI_2, LN_2, LOG2_E, PI};

/// A bound on the error of every step here, as a share of the result's size.
pub(super) const ERROR: f64 = power_of_two(-41);

/// Below this size the hyperbolic functions use their power series, since the two powers of e
/// they are the difference of nearly cancel.
const SMALL: f64 = 1.0 / 16.0;

/// The sine and the cosine of `x`, for `x` below `2**16` in size. A larger `f32` can lie so close to
/// a multiple of pi that too few bits of the difference are right.
#[inline(always)]
pub(super) fn sine_and_cosine(arithmetic: impl Arithmetic, x: f64) -> Option<(f64, f64)> {
    /// `128 / pi` to 28 bits, so that its product with an `f32` is exact.
    const STEPS: f64 = 40.743_665_456_771_85;
    /// What [`STEPS`] leaves of `128 / pi`.
    const STEPS_LOW: f64 = -2.524_664_462_910_325_8e-8;
    // The sum below loses the sign of a zero.
    if x == 0.0 || x.abs() >= power_of_two(16) {
        return None;
    }
    // x is count * pi / 128 + u, with u within pi / 256.
    let product = x * STEPS;
    let (count, whole) = nearest(product);
    let u = arithmetic.multiply_add(x, STEPS_LOW, product - count) * (PI / 128.0);
    let square = u * u;
    let tail = arithmetic.multiply_add(square, 1.0 / 120.0, -1.0 / 6.0);
    let small_sine = arithmetic.multiply_add(u * square, tail, u);
    let small_cosine = square * arithmetic.multiply_add(square, 1.0 / 24.0, -0.5);
    let index = usize::from(whole.to_le_bytes()[0]);
    let (sine, cosine) = (SINES[index].high, SINES[(index + 64) & 255].high);
    Some((
        sine + arithmetic.multiply_add(sine, small_cosine, cosine * small_sine),
        cosine + arithmetic.multiply_add(cosine, small_cosine, -(sine * small_sine)),
    ))
}

/// The angle of the point `(x, y)`, for coordinates that are neither zero, infinite nor NaN.
#[inline(always)]
pub(super) fn angle(arithmetic: impl Arithmetic, y: f64, x: f64) -> Option<f64> {
    let (height, width) = (y.abs(), x.abs());
    let (short, long) = if height > width {
        (width, height)
    } else {
        (height, width)
    };
    if !(short > 0.0 && long < f64::INFINITY) {
        return None;
    }
    // atan(short / long) is atan(start) + atan(u) for a start of whole 64ths, u within 1/128.
    let (count, whole) = nearest(64.0 * (short / long));
    let start = count / 64.0;
    let u =
        arithmetic.multiply_add(long, -start, short) / arithmetic.multiply_add(short, start, long);
    let square = u * u;
    let tail = arithmetic.multiply_add(square, 1.0 / 5.0, -1.0 / 3.0);
    let rest = arithmetic.multiply_add(u * square, tail, u);
    let within = ARCTANGENTS[usize::from(whole.to_le_bytes()[0] & 127)].high + rest;
    let from_axis = if height > width {
        FRAC_PI_2 - within
    } else {
        within
    };
    let size = if x < 0.0 { PI - from_axis } else { from_axis };
    Some(size.copysign(y))
}

/// The other leg of a right triangle with one leg `x` and hypotenuse 1.0: the cosine of an angle
/// from its sine, for an `f32` within 1.0, whose square is exact.
#[inline(always)]
pub(super) fn other_leg(x: f64) -> f64 {
    (1.0 - x * x).sqrt()
}

/// The binary logarithm of `x`, for `x` above zero and finite, off by less than `2**-50` of its
/// size, since a power multiplies the error by its exponent.
#[inline(always)]
pub(super) fn binary_logarithm(arithmetic: impl Arithmetic, x: f64) -> Option<f64> {
    if !(f64::MIN_POSITIVE..f64::INFINITY).contains(&x) {
        return None;
    }
    let split = split_bits(x.to_bits(), 1023.0);
    // Exact: the mantissa has 24 bits and the reciprocal 8.
    let u = arithmetic.multiply_add(RECIPROCALS[split.index], split.mantissa, -1.0);
    let square = u * u;
    let first = arithmetic.multiply_add(u, -0.25, 1.0 / 3.0);
    let second = arithmetic.multiply_add(u, -1.0 / 6.0, 1.0 / 5.0);
    let second = arithmetic.multiply_add(square, 1.0 / 7.0, second);
    let tail = arithmetic.multiply_add(square, second, first);
    let tail = arithmetic.multiply_add(u, tail, -0.5);
    let natural = arithmetic.multiply_add(square, tail, u);
    let entry = LOGARITHMS2[split.index];
    Some((split.exponent + entry.high) + arithmetic.multiply_add(natural, LOG2_E, entry.low))
}

/// 2 to the power `z`, for `z` below 256 in size.
#[inline(always)]
pub(super) fn power(arithmetic: impl Arithmetic, z: f64) -> Option<f64> {
    if !(-256.0..256.0).contains(&z) {
        return None;
    }
    // z is count / 128 + the rest, and u is the rest times log(2), within log(2) / 256.
    let steps = 128.0 * z;
    let (count, whole) = nearest(steps);
    let u = (steps - count) * (LN_2 / 128.0);
    let square = u * u;
    let tail = arithmetic.multiply_add(u, 1.0 / 6.0, 0.5);
    let tail = arithmetic.multiply_add(square, 1.0 / 24.0, tail);
    let grown = arithmetic.multiply_add(square, tail, u);
    let entry = POWERS[usize::from(whole.to_le_bytes()[0] & 127)].high;
    let exponent = i64::from(whole >> 7) << 52;
    let value = arithmetic.multiply_add(entry, grown, entry);
    Some(f64::from_bits(
        value.to_bits().wrapping_add_signed(exponent),
    ))
}

/// The hyperbolic sine of `x`.
#[inline(always)]
pub(super) fn hyperbolic_sine(arithmetic: impl Arithmetic, x: f64) -> Option<f64> {
    if x.abs() < SMALL {
        let square = x * x;
        let tail = arithmetic.multiply_add(square, 1.0 / 5040.0, 1.0 / 120.0);
        let tail = arithmetic.multiply_add(square, tail, 1.0 / 6.0);
        return Some(arithmetic.multiply_add(x * square, tail, x));
    }
    let rising = power(arithmetic, x * LOG2_E)?;
    Some(0.5 * (rising - 1.0 / rising))
}

/// The hyperbolic cosine of `x`.
#[inline(always)]
pub(super) fn hyperbolic_cosine(arithmetic: impl Arithmetic, x: f64) -> Option<f64> {
    let rising = power(arithmetic, x * LOG2_E)?;
    Some(0.5 * (rising + 1.0 / rising))
}

/// The hyperbolic tangent of `x`.
#[inline(always)]
pub(super) fn hyperbolic_tangent(arithmetic: impl Arithmetic, x: f64) -> Option<f64> {
    if x.abs() < SMALL {
        let square = x * x;
        let tail = arithmetic.multiply_add(square, 62.0 / 2835.0, -17.0 / 315.0);
        let tail = arithmetic.multiply_add(square, tail, 2.0 / 15.0);
        let tail = arithmetic.multiply_add(square, tail, -1.0 / 3.0);
        return Some(x * arithmetic.multiply_add(square, tail, 1.0));
    }
    // From 20.0 on the result is 1.0 to an `f32`.
    let rising = power(arithmetic, x.clamp(-20.0, 20.0) * (2.0 * LOG2_E))?;
    Some(1.0 - 2.0 / (rising + 1.0))
}

/// The cube root of `x`, for a normal `f64`.
#[inline(always)]
pub(super) fn cube_root(arithmetic: impl Arithmetic, x: f64) -> Option<f64> {
    /// `2**(i / 3)`.
    const ROOTS: [f64; 3] = [1.0, 1.259_921_049_894_873_2, 1.587_401_051_968_199_4];
    if !x.is_normal() {
        return None;
    }
    let bits = x.abs().to_bits();
    // The exponent field is `3 * third + within`, and 682 is two thirds of its bias.
    let field = (bits >> 52) as u32;
    let (third, within) = (field / 3, field % 3);
    let mantissa = f64::from_bits((bits & ((1 << 52) - 1)) | (1023 << 52));
    let estimate = inverse_root_square(arithmetic, mantissa);
    // One step of Newton's method, with the next term: `rest` is about `2**-18`.
    let cube = estimate * estimate * estimate;
    let rest = arithmetic.multiply_add(cube, mantissa * mantissa, -1.0);
    let tail = arithmetic.multiply_add(rest, 2.0 / 9.0, -1.0 / 3.0);
    let root = mantissa * arithmetic.multiply_add(estimate * rest, tail, estimate);
    let scale = f64::from_bits(u64::from(third + 682) << 52);
    Some((root * ROOTS[(within & 3) as usize] * scale).copysign(x))
}
