//! Sine and cosine of an angle in radians.
//!
//! The angle is reduced to `k * pi / 128 + y` (the `reduction` module). The sine and cosine of
//! `k * pi / 128` come from a table and those of the small `y` from short polynomials, and the
//! angle sum formulas put them together: first in few operations (the `rest` module), and for the
//! few angles that leaves undecided in pairs of floats throughout, as LLVM libc does.

use super::arithmetic::{Arithmetic, Portable, power_of_two};
use super::pair::Pair;
use super::reduction::{LARGE, Reduced, reduce, reduce_large, reduce_wide};
use super::rest::Rest;
use super::settled;
use super::sine_tables::{SINES, WIDE_SINES};
use super::wide::{Wide, biased_exponent};

/// The exponent field of 1.0, which the bounds below count from.
const ONE: i32 = 1023;

/// The sine of `x`.
#[inline(always)]
pub(super) fn sin(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let exponent = biased_exponent(x);
    if exponent < ONE - 4 {
        return small_sine(arithmetic, x, exponent);
    }
    if exponent >= LARGE {
        return large_sine(x);
    }
    let Reduced { steps, remainder } = reduce(arithmetic, x);
    let rest = Rest::new(arithmetic, remainder);
    let sine = rest.sine_past(arithmetic, SINES[steps], SINES[(steps + 64) & 255]);
    settled(sine, rest.error).unwrap_or_else(|| close_sine(x))
}

/// The sine of `x`, from `2**-4` to `2**16` in size, for the few angles the first step leaves
/// undecided.
#[cold]
#[inline(never)]
fn close_sine(x: f64) -> f64 {
    reduced_sine(Portable, x, reduce(Portable, x))
}

/// The sine of `x`, at least `2**16` in size, infinite or NaN.
///
/// Its own function, not a branch of [`sin`] that only reduces the angle another way: that made
/// the compiler pass every reduced angle through memory, which doubled the time of [`sin`].
#[inline(never)]
fn large_sine(x: f64) -> f64 {
    if x.is_finite() {
        reduced_sine(Portable, x, reduce_large(x))
    } else {
        f64::NAN
    }
}

/// The sine of `x`, which is `reduced`.
#[inline(always)]
fn reduced_sine(arithmetic: impl Arithmetic, x: f64, reduced: Reduced<Pair>) -> f64 {
    let (sine, cosine, error) = small_angle(arithmetic, reduced.remainder);
    let first = cosine.times(arithmetic, SINES[reduced.steps]);
    let second = sine.times(arithmetic, SINES[(reduced.steps + 64) & 255]);
    settled(first.plus(second), error).unwrap_or_else(|| accurate_sine(x))
}

/// The cosine of `x`.
#[inline(always)]
pub(super) fn cos(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let exponent = biased_exponent(x);
    if exponent < ONE - 4 {
        return small_cosine(arithmetic, x, exponent);
    }
    if exponent >= LARGE {
        return large_cosine(x);
    }
    let Reduced { steps, remainder } = reduce(arithmetic, x);
    let rest = Rest::new(arithmetic, remainder);
    let quarter = SINES[(steps + 64) & 255];
    let cosine = rest.sine_past(arithmetic, quarter, SINES[steps].negated());
    settled(cosine, rest.error).unwrap_or_else(|| close_cosine(x))
}

/// The cosine of `x`, from `2**-4` to `2**16` in size, for the few angles the first step leaves
/// undecided.
#[cold]
#[inline(never)]
fn close_cosine(x: f64) -> f64 {
    reduced_cosine(Portable, x, reduce(Portable, x))
}

/// The cosine of `x`, at least `2**16` in size, infinite or NaN.
///
/// Its own function, not a branch of [`cos`] that only reduces the angle another way: that made
/// the compiler pass every reduced angle through memory, which doubled the time of [`cos`].
#[inline(never)]
fn large_cosine(x: f64) -> f64 {
    if x.is_finite() {
        reduced_cosine(Portable, x, reduce_large(x))
    } else {
        f64::NAN
    }
}

/// The cosine of `x`, which is `reduced`.
#[inline(always)]
fn reduced_cosine(arithmetic: impl Arithmetic, x: f64, reduced: Reduced<Pair>) -> f64 {
    let (sine, cosine, error) = small_angle(arithmetic, reduced.remainder);
    let first = cosine.times(arithmetic, SINES[(reduced.steps + 64) & 255]);
    let second = sine.times(arithmetic, SINES[(reduced.steps + 128) & 255]);
    settled(first.plus(second), error).unwrap_or_else(|| accurate_cosine(x))
}

/// The sine and the cosine of `x`, which share the range reduction, the polynomials and the table's
/// entries.
#[inline(always)]
pub(super) fn sine_and_cosine(arithmetic: impl Arithmetic, x: f64) -> (f64, f64) {
    let exponent = biased_exponent(x);
    if exponent < ONE - 4 {
        return (
            small_sine(arithmetic, x, exponent),
            small_cosine(arithmetic, x, exponent),
        );
    }
    if exponent >= LARGE {
        return (large_sine(x), large_cosine(x));
    }
    let Reduced { steps, remainder } = reduce(arithmetic, x);
    let rest = Rest::new(arithmetic, remainder);
    let (sine, cosine) = (SINES[steps], SINES[(steps + 64) & 255]);
    let total = rest.sine_past(arithmetic, sine, cosine);
    let total_cosine = rest.sine_past(arithmetic, cosine, sine.negated());
    (
        settled(total, rest.error).unwrap_or_else(|| close_sine(x)),
        settled(total_cosine, rest.error).unwrap_or_else(|| close_cosine(x)),
    )
}

/// The sine of `x`, below `2**-4` in size with the exponent field `exponent`, by a polynomial.
#[inline(always)]
fn small_sine(arithmetic: impl Arithmetic, x: f64, exponent: i32) -> f64 {
    // `x**3 / 6` is below half a unit in the last place.
    if exponent < ONE - 26 {
        return x;
    }
    let square = x * x;
    let first = arithmetic.multiply_add(square, 0.008_333_333_333_320_677, -1.0 / 6.0);
    let second = arithmetic.multiply_add(
        square,
        2.754_917_909_772_673_3e-6,
        -0.000_198_412_692_993_138_75,
    );
    let polynomial = arithmetic.multiply_add(square * square, second, first);
    let pair = Pair {
        high: x,
        low: polynomial * (x * square),
    };
    let error = arithmetic.multiply_add(square, power_of_two(-52), power_of_two(-68));
    settled(pair, x * error).unwrap_or_else(|| accurate_sine(x))
}

/// The cosine of `x`, below `2**-4` in size with the exponent field `exponent`, by a polynomial.
#[inline(always)]
fn small_cosine(arithmetic: impl Arithmetic, x: f64, exponent: i32) -> f64 {
    // `x**2 / 2` is below half the distance to the float below 1.0.
    if exponent < ONE - 27 {
        return 1.0;
    }
    let square = x * x;
    let first = arithmetic.multiply_add(square, 0.041_666_666_666_661_425, -0.5);
    let second = arithmetic.multiply_add(
        square,
        2.479_925_520_961_421e-5,
        -0.001_388_888_882_626_556_7,
    );
    let pair = Pair {
        high: 1.0,
        low: arithmetic.multiply_add(square * square, second, first) * square,
    };
    let error = arithmetic.multiply_add(square, power_of_two(-51), power_of_two(-69));
    settled(pair, error).unwrap_or_else(|| accurate_cosine(x))
}

/// The sine and the cosine of `angle`, about pi/256 in size at most, and a bound on the error of
/// a result made from them.
#[inline(always)]
fn small_angle(arithmetic: impl Arithmetic, angle: Pair) -> (Pair, Pair, f64) {
    let Pair { high, low } = angle;
    let square = high * high;
    let cube = square * high;

    // The Taylor series: high - high**3/6 + high**5/120 - high**7/5040 + low * cos(high).
    let tail = arithmetic.multiply_add(square, -1.0 / 5040.0, 1.0 / 120.0);
    let tail = arithmetic.multiply_add(square, tail, -1.0 / 6.0);
    let slope = arithmetic.multiply_add(square, 1.0 / 24.0, -0.5);
    let slope = arithmetic.multiply_add(square, slope, 1.0);
    let sine = Pair::sum(high, arithmetic.multiply_add(cube, tail, low * slope));

    // The Taylor series: 1 - high**2/2 + high**4/24 - … - low * sin(high). The first two terms
    // are added exactly.
    let half = Pair::product(arithmetic, high, -0.5 * high);
    let start = Pair::sum(1.0, half.high);
    let tail = arithmetic.multiply_add(square, 1.0 / 40320.0, -1.0 / 720.0);
    let tail = arithmetic.multiply_add(square, tail, 1.0 / 24.0);
    let slope = arithmetic.multiply_add(square, 1.0 / 6.0, -1.0);
    let rest = arithmetic.multiply_add(high * low, slope, start.low + half.low);
    let cosine = Pair::sum(
        start.high,
        arithmetic.multiply_add(square * square, tail, rest),
    );

    // The range reduction is right to `2**-104`, the polynomials to `|high|**3 * 2**-51`.
    let error = arithmetic.multiply_add(cube.abs(), power_of_two(-51), power_of_two(-102));
    (sine, cosine, error)
}

/// The sine of `x`, for the few angles the steps before it leave undecided.
#[cold]
fn accurate_sine(x: f64) -> f64 {
    wide_sine_and_cosine(x).0.to_float()
}

/// The cosine of `x`, for the few angles the steps before it leave undecided.
#[cold]
fn accurate_cosine(x: f64) -> f64 {
    wide_sine_and_cosine(x).1.to_float()
}

/// The sine and the cosine of the finite angle `x`, right to about 120 bits.
pub(super) fn wide_sine_and_cosine(x: f64) -> (Wide, Wide) {
    let reduced = reduce_wide(x);
    let (sine, cosine) = wide_small_angle(reduced.remainder);
    let at = |steps| wide_sine(reduced.steps + steps);
    (
        cosine.times(at(0)).plus(sine.times(at(64))),
        cosine.times(at(64)).plus(sine.times(at(128))),
    )
}

/// `sin(steps * pi / 128)` to 128 bits, from the first quadrant's table.
fn wide_sine(steps: usize) -> Wide {
    let within = steps & 63;
    let sine = WIDE_SINES[if steps & 64 == 0 { within } else { 64 - within }];
    if steps & 128 == 0 {
        sine
    } else {
        sine.negated()
    }
}

/// The sine and the cosine of `angle`, about pi/256 in size at most, by their Taylor series.
fn wide_small_angle(angle: Wide) -> (Wide, Wide) {
    /// `1/1!`, `-1/3!`, `1/5!` and so on.
    const SINE: [Wide; 7] = [
        Wide::new(false, -127, 0x8000_0000_0000_0000_0000_0000_0000_0000),
        Wide::new(true, -130, 0xaaaa_aaaa_aaaa_aaaa_aaaa_aaaa_aaaa_aaab),
        Wide::new(false, -134, 0x8888_8888_8888_8888_8888_8888_8888_8889),
        Wide::new(true, -140, 0xd00d_00d0_0d00_d00d_00d0_0d00_d00d_00d0),
        Wide::new(false, -146, 0xb8ef_1d2a_b639_9c7d_560e_4472_800b_8ef2),
        Wide::new(true, -153, 0xd732_2b3f_aa27_1c7f_3a3f_25c1_bee3_8f10),
        Wide::new(false, -160, 0xb092_309d_4368_4be5_1c19_8e91_d7b4_269e),
    ];
    /// `1/0!`, `-1/2!`, `1/4!` and so on.
    const COSINE: [Wide; 7] = [
        Wide::new(false, -127, 0x8000_0000_0000_0000_0000_0000_0000_0000),
        Wide::new(true, -128, 0x8000_0000_0000_0000_0000_0000_0000_0000),
        Wide::new(false, -132, 0xaaaa_aaaa_aaaa_aaaa_aaaa_aaaa_aaaa_aaab),
        Wide::new(true, -137, 0xb60b_60b6_0b60_b60b_60b6_0b60_b60b_60b6),
        Wide::new(false, -143, 0xd00d_00d0_0d00_d00d_00d0_0d00_d00d_00d0),
        Wide::new(true, -149, 0x93f2_7dbb_c4fa_e397_780b_69f5_333c_725b),
        Wide::new(false, -156, 0x8f76_c77f_c6c4_bdaa_26d4_c3d6_7f42_5f60),
    ];
    let square = angle.times(angle);
    (
        angle.times(square.polynomial(&SINE)),
        square.polynomial(&COSINE),
    )
}
