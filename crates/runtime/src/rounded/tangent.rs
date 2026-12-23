//! Tangent of an angle in radians.
//!
//! The angle is reduced to `k * pi / 128 + y` (the `reduction` module). With `s` and `c` the sine
//! and cosine of `k * pi / 128`, from a table, the tangent is
//! `(s + c * tan(y)) / (c - s * tan(y))`, and `tan(y)` comes from a short polynomial.

use super::arithmetic::{Arithmetic, Portable, power_of_two};
use super::pair::Pair;
use super::reduction::{LARGE, Reduced, reduce, reduce_large};
use super::settled;
use super::sine_tables::SINES;
use super::trigonometry::wide_sine_and_cosine;
use super::wide::{Wide, biased_exponent};

/// The tangent of `x`.
#[inline(always)]
pub(super) fn tan(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let exponent = biased_exponent(x);
    if exponent < 1023 - 27 {
        // `x**3 / 3` is below half a unit in the last place.
        return x;
    }
    if exponent >= LARGE {
        return large_tangent(x);
    }
    reduced_tangent(arithmetic, x, reduce(arithmetic, x))
}

/// The tangent of `x`, at least `2**16` in size, infinite or NaN. Its own function for the reason
/// the sine's is.
#[inline(never)]
fn large_tangent(x: f64) -> f64 {
    if x.is_finite() {
        reduced_tangent(Portable, x, reduce_large(x))
    } else {
        f64::NAN
    }
}

/// The tangent of `x`, which is `reduced`.
#[inline(always)]
fn reduced_tangent(arithmetic: impl Arithmetic, x: f64, reduced: Reduced<Pair>) -> f64 {
    let (small, error) = small_tangent(arithmetic, reduced.remainder);
    let sine = SINES[reduced.steps];
    let cosine = SINES[(reduced.steps + 64) & 255];
    // The table's entry is 0 or larger than the product added to it.
    let numerator = sine.plus(small.times(arithmetic, cosine));
    let denominator = cosine.plus(small.times(arithmetic, sine.negated()));
    let tangent = numerator.over(arithmetic, denominator);

    // Both are off by at most `error`, so the quotient is by `(1 + |tangent|) / |denominator|`
    // times as much.
    let factor = (1.0 + tangent.high.abs()) * (1.0 / denominator.high).abs();
    settled(tangent, error * factor).unwrap_or_else(|| accurate_tangent(x))
}

/// The tangent of `angle`, about pi/256 in size at most, and a bound on its error.
#[inline(always)]
fn small_tangent(arithmetic: impl Arithmetic, angle: Pair) -> (Pair, f64) {
    let Pair { high, low } = angle;
    let square = high * high;
    let cube = square * high;

    // The Taylor series: high + high**3/3 + 2*high**5/15 + 17*high**7/315 + 62*high**9/2835, and
    // low times the slope there.
    let first = arithmetic.multiply_add(square, 2.0 / 15.0, 1.0 / 3.0);
    let second = arithmetic.multiply_add(square, 62.0 / 2835.0, 17.0 / 315.0);
    let tail = arithmetic.multiply_add(square * square, second, first);
    let slope = arithmetic.multiply_add(square, 2.0 / 3.0, 1.0);
    let slope = arithmetic.multiply_add(square, slope, 1.0);
    let tangent = Pair::sum(high, arithmetic.multiply_add(cube, tail, low * slope));

    let error = arithmetic.multiply_add(cube.abs(), power_of_two(-51), power_of_two(-102));
    (tangent, error)
}

/// The tangent of `x`, for the few angles the fast step leaves undecided.
#[cold]
fn accurate_tangent(x: f64) -> f64 {
    wide_tangent(x).to_float()
}

/// The tangent of the finite angle `x`, right to about 118 bits.
pub(super) fn wide_tangent(x: f64) -> Wide {
    let (sine, cosine) = wide_sine_and_cosine(x);
    sine.over(cosine)
}
