//! Hyperbolic sine, cosine and tangent.
//!
//! All three are sums and quotients of `exp(x)` and `exp(-x)`, which the `exponential` module
//! gives as pairs. For a small `x` the two nearly cancel in the sine and the tangent, which are
//! computed by polynomials there.

use super::arithmetic::{Arithmetic, power_of_two};
use super::exponential::{ERROR, opposite_powers, wide_exp};
use super::pair::Pair;
use super::settled;
use super::wide::{Wide, biased_exponent};

/// Above this the sine and the cosine are infinite: `log(2**1025)`, rounded down.
const LARGEST: f64 = 710.475_860_073_943_9;

/// The hyperbolic sine of `x`.
#[inline(always)]
pub(super) fn sinh(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let exponent = biased_exponent(x);
    if exponent < 1023 - 2 {
        if exponent < 1023 - 26 {
            // `x**3 / 6` is below half a unit in the last place.
            return x;
        }
        // The Taylor series to `x**15 / 15!`.
        let square = x * x;
        let fourth = square * square;
        let first = arithmetic.multiply_add(square, 1.0 / 120.0, 1.0 / 6.0);
        let second = arithmetic.multiply_add(square, 1.0 / 362_880.0, 1.0 / 5_040.0);
        let third = arithmetic.multiply_add(square, 1.0 / 6_227_020_800.0, 1.0 / 39_916_800.0);
        let fourth_term = arithmetic.multiply_add(fourth, 1.0 / 1_307_674_368_000.0, third);
        let tail = arithmetic.multiply_add(fourth, fourth_term, second);
        let tail = arithmetic.multiply_add(fourth, tail, first);
        let low = x * square * tail;
        let error =
            (x * arithmetic.multiply_add(square, power_of_two(-53), power_of_two(-68))).abs();
        return settled(Pair { high: x, low }, error).unwrap_or_else(|| accurate_sine(x));
    }
    let size = x.abs();
    if size > LARGEST || size.is_nan() {
        return x * f64::INFINITY;
    }
    let (rising, falling, power) = opposite_powers(arithmetic, size);
    settled(rising.plus(falling.negated()), 2.0 * ERROR).map_or_else(
        || accurate_sine(x),
        |nearest| halved(nearest, power).copysign(x),
    )
}

/// The hyperbolic cosine of `x`.
#[inline(always)]
pub(super) fn cosh(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let size = x.abs();
    if size > LARGEST || size.is_nan() {
        return size * f64::INFINITY;
    }
    if size < power_of_two(-27) {
        // `x**2 / 2` is below half the distance to the float above 1.0.
        return 1.0;
    }
    let (rising, falling, power) = opposite_powers(arithmetic, size);
    settled(rising.plus(falling), 2.0 * ERROR)
        .map_or_else(|| accurate_cosine(x), |nearest| halved(nearest, power))
}

/// `value * 2**(power - 1)`, where `value` is from 0.25 to 4 and `power` from 0 to 1025.
///
/// It adds to the exponent field, because `2**1024` is not a float.
#[inline(always)]
fn halved(value: f64, power: i32) -> f64 {
    f64::from_bits(
        value
            .to_bits()
            .wrapping_add_signed(i64::from(power - 1) << 52),
    )
}

/// The hyperbolic tangent of `x`.
#[inline(always)]
pub(super) fn tanh(arithmetic: impl Arithmetic, x: f64) -> f64 {
    /// From here on the result rounds to 1.0: `atanh(1 - 2**-54)`, rounded down.
    const LARGEST: f64 = 19.061_547_465_398_494;
    let exponent = biased_exponent(x);
    if exponent < 1023 - 3 {
        if exponent < 1023 - 27 {
            // `x**3 / 3` is below half a unit in the last place.
            return x;
        }
        return small_tangent(arithmetic, x);
    }
    let size = x.abs();
    if size > LARGEST {
        return 1.0_f64.copysign(x);
    }
    if x.is_nan() {
        return f64::NAN;
    }
    let (rising, falling, _) = opposite_powers(arithmetic, size);
    let top = rising.plus(falling.negated());
    let bottom = rising.plus(falling);
    let bottom = Pair::sum(bottom.high, bottom.low);
    let tangent = Pair::sum(top.high, top.low).over(arithmetic, bottom);
    // Both are off by twice the bound, the quotient is below 1, and `bottom` is above 1.
    settled(tangent, 4.0 * ERROR / bottom.high)
        .map_or_else(|| accurate_tangent(x), |nearest| nearest.copysign(x))
}

/// The hyperbolic tangent of `x`, from `2**-27` to `2**-3` in size, by a polynomial.
#[inline(always)]
fn small_tangent(arithmetic: impl Arithmetic, x: f64) -> f64 {
    // The leading coefficient, -1/3, is split so that the products with its 11-bit high part and
    // with powers of the 14-bit high part of `x` are exact.
    let high = f64::from_bits(x.to_bits() & 0xffff_ff80_0000_0000);
    let low = x - high;
    let square = x * x;
    let square_high = high * high;
    let cube_high = square_high * high;
    let cube_low = low * (arithmetic.multiply_add(x, high, square) + square_high);

    let fourth = square * square;
    let first =
        arithmetic.multiply_add(square, 0.133_333_333_333_300_55, -8.138_020_833_333_333e-5);
    let second = arithmetic.multiply_add(
        square,
        0.021_869_479_757_589_478,
        -0.053_968_253_938_492_604,
    );
    let third = arithmetic.multiply_add(
        square,
        0.003_525_861_736_177_622_3,
        -0.008_862_104_603_498_042,
    );
    let tail = arithmetic.multiply_add(fourth, third, second);
    let tail = arithmetic.multiply_add(fourth, tail, first);

    let leading = cube_high * SPLIT_THIRD;
    let rest = arithmetic.multiply_add(cube_high, tail, cube_low * (SPLIT_THIRD + tail));
    let sum = Pair::sum(x, leading);
    let error = arithmetic.multiply_add(
        leading.abs(),
        1.5 * power_of_two(-54),
        x.abs() * power_of_two(-103),
    );
    let pair = Pair {
        high: sum.high,
        low: sum.low + rest,
    };
    settled(pair, error).unwrap_or_else(|| accurate_tangent(x))
}

/// The first 11 bits of -1/3.
const SPLIT_THIRD: f64 = -0.333_251_953_125;

/// The hyperbolic sine of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_sine(x: f64) -> f64 {
    wide_sinh(x).to_float()
}

/// The hyperbolic cosine of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_cosine(x: f64) -> f64 {
    wide_cosh(x).to_float()
}

/// The hyperbolic tangent of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_tangent(x: f64) -> f64 {
    wide_tanh(x).to_float()
}

/// The hyperbolic sine of `x`, right to about 120 bits. `x` is less than `2**10` in size.
pub(super) fn wide_sinh(x: f64) -> Wide {
    if x.abs() < 0.25 {
        // The Taylor series to `x**27 / 27!`, each term a multiple of the one before.
        let x = Wide::from_float(x);
        let square = x.times(x);
        let series = (1..14).rev().fold(Wide::ONE, |total, term| {
            let step = Wide::reciprocal(2 * term * (2 * term + 1));
            Wide::ONE.plus(total.times(square).times(step))
        });
        return x.times(series);
    }
    let rising = wide_exp(x);
    rising
        .plus(Wide::ONE.over(rising).negated())
        .times_power_of_two(-1)
}

/// The hyperbolic cosine of `x`, right to about 120 bits. `x` is more than `2**-53` and less
/// than `2**10` in size.
pub(super) fn wide_cosh(x: f64) -> Wide {
    let rising = wide_exp(x);
    rising.plus(Wide::ONE.over(rising)).times_power_of_two(-1)
}

/// The hyperbolic tangent of `x`, right to about 118 bits. `x` is more than `2**-53` and less
/// than `2**10` in size.
pub(super) fn wide_tanh(x: f64) -> Wide {
    wide_sinh(x).over(wide_cosh(x))
}
