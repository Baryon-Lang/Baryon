//! Arctangent of a number, and the angle of a point, in radians.
//!
//! Both are the arctangent of a ratio `n / d` from 0 to 1, taken from or added to a multiple of
//! pi/2. With `k / 64` the nearest table entry, `atan(n / d)` is `atan(k / 64) + atan(q)`, where
//! `q = (n - d * k / 64) / (d + n * k / 64)` is below 1/128 and needs only a short polynomial.
//!
//! LLVM libc rounds the fast step's pair as it is, which for a few inputs in a million gives the
//! neighbour of the nearest float. Here Ziv's test and an accurate step follow.

use super::arithmetic::{Arithmetic, Portable, power_of_two};
use super::inverse_tables::ARCTANGENTS;
use super::pair::Pair;
use super::reduction::nearest;
use super::settled;
use super::trigonometry::wide_sine_and_cosine;
use super::wide::{Wide, biased_exponent};

/// Zero.
const ZERO: Pair = Pair {
    high: 0.0,
    low: 0.0,
};

/// Half of pi.
const HALF_PI: Pair = Pair {
    high: std::f64::consts::FRAC_PI_2,
    low: 6.123_233_995_736_766e-17,
};

/// Pi.
const PI: Pair = Pair {
    high: std::f64::consts::PI,
    low: 1.224_646_799_147_353_2e-16,
};

/// The arctangent of `x`.
#[inline(always)]
pub(super) fn atan(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let exponent = biased_exponent(x);
    if exponent < 1023 - 27 {
        // `x**3 / 3` is below half a unit in the last place.
        return x;
    }
    let size = x.abs();
    let (angle, error) = if exponent < 1023 {
        ratio_angle(arithmetic, size, 1.0, size, ZERO)
    } else if exponent < 1023 + 54 {
        ratio_angle(arithmetic, 1.0, size, 1.0 / size, HALF_PI.negated())
    } else if x.is_nan() {
        return f64::NAN;
    } else {
        return HALF_PI.high.copysign(x);
    };
    settled(angle, error).map_or_else(|| accurate_arctangent(x), |nearest| nearest.copysign(x))
}

/// The angle of the point `(x, y)`, from -pi to pi, as `math.atan2(y, x)` has it.
#[inline(always)]
pub(super) fn atan2(arithmetic: impl Arithmetic, y: f64, x: f64) -> f64 {
    let (x_size, y_size) = (x.abs(), y.abs());
    let steep = x_size < y_size;
    let (small, large) = if steep {
        (x_size, y_size)
    } else {
        (y_size, x_size)
    };
    // Written so NaN takes this branch too. Within it no step below overflows or loses bits below
    // the smallest float, and the ratio is not so small that it is the whole result.
    if !(small > power_of_two(-800) && large < power_of_two(900))
        || biased_exponent(large) - biased_exponent(small) > 54
    {
        return exceptional_angle(y, x);
    }
    let base = match (x < 0.0, steep) {
        (false, false) => ZERO,
        (false, true) => HALF_PI.negated(),
        (true, false) => PI.negated(),
        (true, true) => HALF_PI,
    };
    let (angle, error) = ratio_angle(arithmetic, small, large, small / large, base);
    settled(angle, error).map_or_else(|| accurate_angle(y, x), |nearest| nearest.copysign(y))
}

/// `base + atan(numerator / denominator)` and a bound on its error, where `ratio` is the float
/// near `numerator / denominator`, from 0 to 1.
///
/// Its caller gives the result the sign it needs, so an angle taken from `base` is computed as
/// what is to be added to `-base`, which costs nothing.
#[inline(always)]
fn ratio_angle(
    arithmetic: impl Arithmetic,
    numerator: f64,
    denominator: f64,
    ratio: f64,
    base: Pair,
) -> (Pair, f64) {
    let (count, index) = nearest(64.0 * ratio);
    let entry = ARCTANGENTS[usize::from(index.to_le_bytes()[0] & 127).min(64)];
    let step = count * (1.0 / 64.0);

    // The first subtraction is exact, as its terms are within a factor of two or `step` is 0.
    let taken = Pair::product(arithmetic, denominator, step);
    let top = Pair::sum(numerator - taken.high, -taken.low);
    let added = Pair::product(arithmetic, numerator, step);
    let bottom = Pair {
        high: denominator,
        low: 0.0,
    };
    let q = top.over(arithmetic, bottom.plus(added));

    // The Taylor series: high - high**3/3 + high**5/5 - high**7/7 + high**9/9, and low times the
    // slope there.
    let square = q.high * q.high;
    let fourth = square * square;
    let cube = square * q.high;
    let first = arithmetic.multiply_add(square, 1.0 / 5.0, -1.0 / 3.0);
    let second = arithmetic.multiply_add(square, 1.0 / 9.0, -1.0 / 7.0);
    let tail = arithmetic.multiply_add(fourth, second, first);
    let low = arithmetic.multiply_add(fourth - square, q.low, q.low);
    let low = arithmetic.multiply_add(cube, tail, low);

    let start = Pair::sum(base.high, entry.high);
    let total = Pair::sum(start.high, q.high);
    let low = total.low + (start.low + low) + (entry.low + base.low);
    let error = arithmetic.multiply_add(
        cube.abs(),
        power_of_two(-51),
        total.high.abs() * power_of_two(-101),
    );
    (
        Pair {
            high: total.high,
            low,
        },
        error,
    )
}

/// The angle of the point `(x, y)` where the main steps do not apply: a coordinate that is zero,
/// infinite, NaN, huge or tiny, or one far smaller than the other.
#[cold]
fn exceptional_angle(y: f64, x: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    let size = if y == 0.0 {
        if x.is_sign_negative() { PI.high } else { 0.0 }
    } else if x == 0.0 {
        HALF_PI.high
    } else if x.is_infinite() || y.is_infinite() {
        match (y.is_infinite(), x.is_infinite(), x < 0.0) {
            (true, false, _) => HALF_PI.high,
            (true, true, false) => std::f64::consts::FRAC_PI_4,
            (true, true, true) => 3.0 * std::f64::consts::FRAC_PI_4,
            (false, _, false) => 0.0,
            (false, _, true) => PI.high,
        }
    } else {
        return accurate_angle(y, x);
    };
    size.copysign(y)
}

/// The arctangent of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_arctangent(x: f64) -> f64 {
    wide_arctangent(x).to_float()
}

/// The angle of the point `(x, y)`, for the few points the fast step leaves undecided.
#[cold]
fn accurate_angle(y: f64, x: f64) -> f64 {
    wide_angle(Wide::from_float(y), Wide::from_float(x)).to_float()
}

/// The arctangent of the finite `x`, right to about 115 bits.
pub(super) fn wide_arctangent(x: f64) -> Wide {
    wide_angle(Wide::from_float(x), Wide::ONE)
}

/// The angle of the point `(x, y)`, right to about 115 bits. One coordinate may be zero.
pub(super) fn wide_angle(y: Wide, x: Wide) -> Wide {
    let quarter_turn = Wide::PI.times_power_of_two(-1);
    let angle = if x.size() < y.size() {
        let angle = wide_ratio_angle(x.over(y));
        quarter_turn.plus(if x.is_negative() {
            angle
        } else {
            angle.negated()
        })
    } else {
        let angle = wide_ratio_angle(y.over(x));
        if x.is_negative() {
            Wide::PI.plus(angle.negated())
        } else {
            angle
        }
    };
    if y.is_negative() {
        angle.negated()
    } else {
        angle
    }
}

/// The arctangent of the size of `ratio`, at most 1.
fn wide_ratio_angle(ratio: Wide) -> Wide {
    let ratio = ratio.magnitude();
    if ratio.is_below(-27) {
        // The Taylor series: ratio - ratio**3/3 + ratio**5/5. It stays below `ratio` even where
        // the second term is too small to change the 128 bits: a ratio halfway between two
        // subnormal floats rounds down.
        const JUST_BELOW_ONE: Wide = Wide::new(false, -128, u128::MAX - 255);
        let square = ratio.times(ratio);
        let series = square.polynomial(&[
            JUST_BELOW_ONE,
            Wide::reciprocal(3).negated(),
            Wide::reciprocal(5),
        ]);
        return ratio.times(series);
    }
    // One step of Newton's method from the fast step's result `angle`: the angle left over has
    // the tangent (ratio * cos - sin) / (cos + ratio * sin). It is below `2**-50`, so its cube is
    // too small to matter and it is its own tangent.
    let value = ratio.to_float();
    let (estimate, _) = ratio_angle(Portable, value, 1.0, value, ZERO);
    let estimate = estimate.high + estimate.low;
    let (sine, cosine) = wide_sine_and_cosine(estimate);
    let top = ratio.times(cosine).plus(sine.negated());
    let bottom = cosine.plus(ratio.times(sine));
    Wide::from_float(estimate).plus(top.over(bottom))
}
