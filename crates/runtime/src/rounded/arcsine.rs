//! Arcsine and arccosine, in radians.
//!
//! `asin(v) / v` is a smooth function of `v * v`, which up to `v = 0.5` a table of nine short
//! polynomials gives. For a larger `x` the half-angle formula leads back there:
//! `acos(x) = 2 * asin(sqrt((1 - x) / 2))`, whose square root is at most 0.5.

use super::arctangent::wide_angle;
use super::arithmetic::{Arithmetic, power_of_two};
use super::inverse_tables::ARCSINES;
use super::pair::Pair;
use super::reduction::nearest;
use super::settled;
use super::wide::{Wide, biased_exponent};

/// Pi.
const PI: Pair = Pair {
    high: std::f64::consts::PI,
    low: 1.224_646_799_147_353_2e-16,
};

/// Half of pi.
const HALF_PI: Pair = Pair {
    high: PI.high / 2.0,
    low: PI.low / 2.0,
};

/// A bound on what adding [`PI`] or [`HALF_PI`] adds to the error of an angle.
const CONSTANT_ERROR: f64 = power_of_two(-101);

/// The arcsine of `x`.
#[inline(always)]
pub(super) fn asin(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let exponent = biased_exponent(x);
    if exponent < 1023 - 1 {
        if exponent < 1023 - 26 {
            // `x**3 / 6` is below half a unit in the last place.
            return x;
        }
        let (angle, error) = small_arcsine(arithmetic, x);
        return settled(angle, error).unwrap_or_else(|| accurate_arcsine(x));
    }
    if exponent >= 1023 {
        return if x.abs() == 1.0 {
            HALF_PI.high.copysign(x)
        } else {
            f64::NAN
        };
    }
    let (angle, error) = half_angle_arccosine(arithmetic, x.abs());
    settled(HALF_PI.plus(angle.negated()), error + CONSTANT_ERROR)
        .map_or_else(|| accurate_arcsine(x), |nearest| nearest.copysign(x))
}

/// The arccosine of `x`.
#[inline(always)]
pub(super) fn acos(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let exponent = biased_exponent(x);
    let (angle, error) = if exponent < 1023 - 1 {
        if exponent < 1023 - 55 {
            return HALF_PI.high;
        }
        let (angle, error) = small_arcsine(arithmetic, x);
        (HALF_PI.plus(angle.negated()), error + CONSTANT_ERROR)
    } else if exponent >= 1023 {
        return if x == 1.0 {
            0.0
        } else if x == -1.0 {
            PI.high
        } else {
            f64::NAN
        };
    } else {
        let (angle, error) = half_angle_arccosine(arithmetic, x.abs());
        if x < 0.0 {
            (PI.plus(angle.negated()), error + CONSTANT_ERROR)
        } else {
            (angle, error)
        }
    };
    settled(angle, error).unwrap_or_else(|| accurate_arccosine(x))
}

/// The arcsine of `x`, below 0.5 in size, and a bound on its error.
#[inline(always)]
fn small_arcsine(arithmetic: impl Arithmetic, x: f64) -> (Pair, f64) {
    let (ratio, error) = arcsine_ratio(arithmetic, Pair::product(arithmetic, x, x));
    let angle = Pair { high: x, low: 0.0 }.times(arithmetic, ratio);
    (angle, x.abs() * error)
}

/// The arccosine of `x`, from 0.5 to 1.0, and a bound on its error.
#[inline(always)]
fn half_angle_arccosine(arithmetic: impl Arithmetic, x: f64) -> (Pair, f64) {
    // `1.0 - x` is exact, and so is what the square of the root leaves of `square`. One step of
    // Newton's method turns that into the root's low part.
    let square = 0.5 * (1.0 - x);
    let root = square.sqrt();
    let product = root * root;
    let rest = (square - product) - arithmetic.product_error(root, root, product);
    let doubled = Pair {
        high: 2.0 * root,
        low: rest / root,
    };
    let (ratio, error) = arcsine_ratio(
        arithmetic,
        Pair {
            high: square,
            low: 0.0,
        },
    );
    (doubled.times(arithmetic, ratio), doubled.high * error)
}

/// `asin(v) / v` for a `v` whose `square` is at most 0.25, and a bound on its error.
#[inline(always)]
fn arcsine_ratio(arithmetic: impl Arithmetic, square: Pair) -> (Pair, f64) {
    let (row, index) = nearest(square.high * 32.0);
    let row_values = &ARCSINES[usize::from(index.to_le_bytes()[0] & 15).min(8)];
    let y = Pair::sum(square.high - row * (1.0 / 32.0), square.low);
    let y_square = y.high * y.high;

    let at = |index: usize| row_values[index];
    let term =
        |index: usize| arithmetic.multiply_add(y.high, row_values[index + 1], row_values[index]);
    let first = arithmetic.multiply_add(y_square, term(6), term(4));
    let second = arithmetic.multiply_add(y_square, term(10), term(8));
    let tail = arithmetic.multiply_add(y_square * y_square, second, first);

    let linear = y.times(
        arithmetic,
        Pair {
            high: at(2),
            low: at(3),
        },
    );
    let sum = Pair::sum(at(0), linear.high);
    let low = arithmetic.multiply_add(y_square, tail, at(1) + linear.low + sum.low);
    let error = arithmetic.multiply_add(y_square, power_of_two(-51), power_of_two(-101));
    (
        Pair {
            high: sum.high,
            low,
        },
        error,
    )
}

/// The arcsine of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_arcsine(x: f64) -> f64 {
    wide_arcsine(x).to_float()
}

/// The arccosine of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_arccosine(x: f64) -> f64 {
    wide_arccosine(x).to_float()
}

/// The arcsine of `x`, at most 1.0 in size, right to about 115 bits: the angle of the point
/// `(sqrt(1 - x**2), x)`.
pub(super) fn wide_arcsine(x: f64) -> Wide {
    wide_angle(Wide::from_float(x), other_side(x))
}

/// The arccosine of `x`, at most 1.0 in size, right to about 115 bits: the angle of the point
/// `(x, sqrt(1 - x**2))`.
pub(super) fn wide_arccosine(x: f64) -> Wide {
    wide_angle(other_side(x), Wide::from_float(x))
}

/// `sqrt(1 - x**2)`, the other side of the right triangle.
fn other_side(x: f64) -> Wide {
    let x = Wide::from_float(x);
    let square = Wide::ONE.plus(x).times(Wide::ONE.plus(x.negated()));
    square.square_root()
}
