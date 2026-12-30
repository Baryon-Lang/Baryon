//! A number to the power of another.
//!
//! `x**y` is `2**(y * log2(x))`. The logarithm is computed as a pair to about 74 bits, because
//! the product with `y`, up to 1,075 in size, turns its relative error into one 1,075 times as
//! large in the result.
//!
//! Unlike the functions of one number, a power can lie exactly on a float or halfway between two,
//! as `3.0**2` and `x**0.5` for some `x` do. Such a result has at most 54 bits, and one that does
//! not lies further from every number of 54 bits than the accurate step's error (Lauter and
//! Lefèvre, "Rounding boundary cases for values of the exponential and power functions"), so the
//! accurate step can tell the two apart. A result that differs from 1.0 by less than about
//! `2**-30` can come closer still, but never lies halfway, and has a step of its own.

use super::arithmetic::{Arithmetic, power_of_two};
use super::exponential::wide_exp2;
use super::exponential_tables::POWERS;
use super::logarithm::{Split, split, wide_log, wide_log2};
use super::logarithm2_tables::LOGARITHMS2;
use super::pair::Pair;
use super::reduction::nearest;
use super::settled;
use super::whole_power::whole_power;
use super::wide::Wide;

/// `x` to the power `y`, as C's `pow` has it.
#[inline(always)]
pub(super) fn pow(arithmetic: impl Arithmetic, x: f64, y: f64) -> f64 {
    if let Some(power) = whole_power(arithmetic, x, y) {
        return power;
    }
    let size = y.abs();
    if size > power_of_two(-65)
        && size < power_of_two(65)
        && let Some(split) = split(x)
    {
        return positive_power(arithmetic, x, y, split);
    }
    exceptional_power(x, y)
}

/// `x` to the power `y`, where `x` is above zero and finite and was `split`, and `y` is from
/// `2**-65` to `2**65` in size.
#[inline(always)]
fn positive_power<A: Arithmetic>(arithmetic: A, x: f64, y: f64, split: Split) -> f64 {
    /// `log(2) / 64`.
    const STEP: Pair = Pair {
        high: std::f64::consts::LN_2 / 64.0,
        low: 2.319_046_813_846_299_6e-17 / 64.0,
    };
    let logarithm = binary_logarithm(arithmetic, split);
    // The exponent of the result in steps of 1/64.
    let y_steps = 64.0 * y;
    let product = Pair::product(arithmetic, y_steps, logarithm.high);
    let product_low = arithmetic.multiply_add(y_steps, logarithm.low, product.low);
    if product.high.abs() >= 64.0 * 1021.0 {
        if product.high > 64.0 * 1025.0 {
            return f64::INFINITY;
        }
        if product.high < -64.0 * 1076.0 {
            return 0.0;
        }
        return accurate_power(x, y);
    }

    let (count, whole) = nearest(product.high);
    let rest = Pair::sum(product.high - count, product_low);
    let power = POWERS[2 * usize::from(whole.to_le_bytes()[0] & 63)];

    // 2**(rest / 64) is 1 + rest * log(2) / 64 + rest**2 * polynomial(rest).
    let scaled = rest.times(arithmetic, STEP);
    let sum = Pair::sum(1.0, scaled.high);
    let u = rest.high;
    let square = u * u;
    let first = arithmetic.multiply_add(u, 2.117_313_715_546_477_6e-7, 5.864_904_955_056_17e-5);
    let second = arithmetic.multiply_add(u, 1.241_784_369_960_563_6e-12, 5.732_851_688_268_262e-10);
    let third = arithmetic.multiply_add(u, 3.468_771_581_628_778e-18, 2.241_629_002_427_246_4e-15);
    let low = arithmetic.multiply_add(square, first, sum.low + scaled.low);
    let tail = arithmetic.multiply_add(square, third, second);
    let value = power.times(
        arithmetic,
        Pair {
            high: sum.high,
            low: arithmetic.multiply_add(square * square, tail, low),
        },
    );

    // The error of the logarithm, `y` times over, and that of the last steps.
    let error = if A::FUSED {
        arithmetic.multiply_add(y.abs(), 1.5 * power_of_two(-73), power_of_two(-64))
    } else {
        arithmetic.multiply_add(y.abs(), 1.75 * power_of_two(-72), power_of_two(-63))
    };
    settled(value, error).map_or_else(
        || accurate_power(x, y),
        |nearest| {
            let exponent = i64::from(whole >> 6) << 52;
            f64::from_bits(nearest.to_bits().wrapping_add_signed(exponent))
        },
    )
}

/// The binary logarithm of the number that was `split`, right to about 74 bits of its size.
#[inline(always)]
fn binary_logarithm(arithmetic: impl Arithmetic, split: Split) -> Pair {
    /// `1 / log(2)`.
    const FIRST: Pair = Pair {
        high: std::f64::consts::LOG2_E,
        low: 2.035_527_374_093_103_3e-17,
    };
    /// `-1 / (2 * log(2))`.
    const SECOND: Pair = Pair {
        high: FIRST.high / -2.0,
        low: FIRST.low / -2.0,
    };
    /// `1 / (3 * log(2))`, the high part to 40 bits.
    const THIRD: Pair = Pair {
        high: 0.480_898_346_962_986_3,
        low: 1.524_089_891_568_024_2e-15,
    };
    let u = split.rest(arithmetic);

    // log2(1 + u) is u * (FIRST + u * SECOND + u**2 * THIRD + u**3 * polynomial(u)). The first
    // two terms are added exactly.
    let product = Pair::product(arithmetic, u, SECOND.high);
    let leading = Pair::sum(FIRST.high, product.high);
    let low = arithmetic.multiply_add(u, THIRD.low, SECOND.low);
    let low = arithmetic.multiply_add(u, low, FIRST.low + (leading.low + product.low));
    let square = u * u;
    let first = arithmetic.multiply_add(u, 0.288_539_008_177_616_63, -0.360_673_760_222_240_8);
    let second = arithmetic.multiply_add(u, 0.206_099_327_637_438_05, -0.240_449_173_519_777_5);
    let third = arithmetic.multiply_add(u, 0.158_642_212_853_557_48, -0.180_336_265_513_382_44);
    let tail = arithmetic.multiply_add(square, second, first);
    let tail = arithmetic.multiply_add(square * square, third, tail);
    let tail = arithmetic.multiply_add(u, tail, THIRD.high);
    let low = arithmetic.multiply_add(square, tail, low);
    let rest = Pair::product(arithmetic, u, leading.high);
    let rest_low = arithmetic.multiply_add(u, low, rest.low);

    let entry = LOGARITHMS2[split.index];
    let start = Pair::sum(split.exponent + entry.high, rest.high);
    let total = Pair::sum(start.high, rest_low + entry.low);
    Pair {
        high: total.high,
        low: total.low + start.low,
    }
}

/// `x` to the power `y` where the main steps do not apply: a `y` that is zero, tiny, huge,
/// infinite or NaN, or an `x` that is zero, below zero, infinite or NaN.
#[cold]
#[inline(never)]
fn exceptional_power(x: f64, y: f64) -> f64 {
    if y == 0.0 || x == 1.0 {
        return 1.0;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    // A float of `2**53` or more is even, and an infinity is neither.
    let is_whole = y.trunc() == y;
    let is_odd = is_whole && y.abs() < power_of_two(53) && (0.5 * y).trunc() != 0.5 * y;
    let sign = if x.is_sign_negative() && is_odd {
        -1.0
    } else {
        1.0
    };
    let size = x.abs();
    if size == 0.0 || size.is_infinite() {
        let grows = (size == 0.0) == (y < 0.0);
        return if grows {
            sign * f64::INFINITY
        } else {
            sign * 0.0
        };
    }
    if x < 0.0 && !is_whole {
        return f64::NAN;
    }
    if size == 1.0 {
        return sign;
    }
    if y.abs() >= power_of_two(65) {
        // Even the float next to 1.0 leaves the floats' range.
        return if (size > 1.0) == (y > 0.0) {
            f64::INFINITY
        } else {
            0.0
        };
    }
    if y.abs() <= power_of_two(-65) {
        // Even the largest float comes closer to 1.0 than its neighbours.
        return 1.0;
    }
    split(size).map_or(f64::NAN, |split| {
        sign * positive_power(super::arithmetic::Portable, size, y, split)
    })
}

/// `x` to the power `y`, for the few results the fast step leaves undecided and those near the
/// largest and smallest floats.
#[cold]
fn accurate_power(x: f64, y: f64) -> f64 {
    if x == 1.0 {
        // The error of a logarithm of 0.0 is `y` times over too, so a large `y` comes here.
        return 1.0;
    }
    let logarithm = wide_log(x).times(Wide::from_float(y));
    if logarithm.is_below(-30) {
        return exponential_beside_one(logarithm);
    }
    wide_power(x, y).to_float()
}

/// The float nearest `e` to the power `x`, for an `x` other than zero and less than `2**-30` in
/// size.
///
/// The power can lie closer to halfway between two floats than a number of 128 bits can tell
/// from halfway, so 1 is added to the rest of the series last, and where that sum lies halfway,
/// what the rest lost when it became a float says which way to go (issues #2225 and #2253).
fn exponential_beside_one(x: Wide) -> f64 {
    let series = [1, 2, 6, 24].map(Wide::reciprocal);
    let rest = x.times(x.polynomial(&series));
    let high = rest.to_float();
    let low = rest.plus(Wide::from_float(-high)).to_float();
    let sum = 1.0 + high;
    let error = high - (sum - 1.0);
    let other = sum + 2.0 * error;
    let halfway = other - sum == 2.0 * error;
    if halfway && low * error > 0.0 {
        other
    } else {
        sum
    }
}

/// `x`, above zero, finite and not 1.0, to the power `y`, right to about 113 bits, and exact when
/// it is a number of at most 54 bits. The result is from `2**-1100` to `2**1100`.
pub(super) fn wide_power(x: f64, y: f64) -> Wide {
    wide_exp2(wide_log2(x).times(Wide::from_float(y))).snapped()
}
