//! The correctly rounded functions for an `f32`.
//!
//! A [short step](estimates) in one `f64` settles all but about one argument in sixty
//! thousand. The others, and the special ones, go to the function of the same name in the parent
//! module: it gives the `f64` nearest the exact value, and rounding that to an `f32` gives the
//! nearest `f32` too, unless the `f64` lies exactly halfway between two of them. The exact value
//! then lies a little to one side, which that `f64` no longer shows, so the accurate step's 128
//! bits decide. That happens for about one argument in five hundred million.
//!
//! Each function of one number was compared with that second way, without its short step, for all
//! 4,294,967,296 `f32`s.

#![allow(
    clippy::cast_possible_truncation,
    reason = "rounding an `f64` to an `f32` is what this module is for"
)]

mod estimates;

use super::arctangent::wide_angle;
use super::arithmetic::Arithmetic;
use super::power::wide_power;
use super::trigonometry::wide_sine_and_cosine;
use super::wide::Wide;
use super::{
    arcsine, arctangent, cube_root, exponential, hyperbolic, hypotenuse, logarithm, tangent,
};
use std::f64::consts::{LN_2, LOG2_E, LOG10_2};

/// The `f32` nearest the exact value that `estimate` is within [`estimates::ERROR`] of, or else
/// what `unsettled` gives: when there is no estimate, or when the two ends of its error lie on
/// different sides of the middle between two `f32`s.
#[inline(always)]
fn settled(estimate: Option<f64>, unsettled: impl FnOnce() -> f32) -> f32 {
    if let Some(value) = estimate {
        let error = value * estimates::ERROR;
        let nearest = (value + error) as f32;
        if nearest == (value - error) as f32 {
            return nearest;
        }
    }
    rarely(unsettled)
}

/// Calls `function`, out of the way of the code that seldom needs it.
#[cold]
#[inline(never)]
fn rarely(function: impl FnOnce() -> f32) -> f32 {
    function()
}

/// The `f32` nearest the exact value that `rounded` is the nearest `f64` to and `exact` computes
/// to 128 bits.
#[inline(always)]
fn narrowed(rounded: f64, exact: impl FnOnce() -> Wide) -> f32 {
    /// The bits of an `f64`'s fraction that an `f32` lacks, less the one that is set halfway.
    const BELOW_HALF: u32 = 52 - 23 - 1;
    let nearest = rounded as f32;
    if rounded.to_bits().trailing_zeros() < BELOW_HALF
        || f64::from(nearest) == rounded
        || rounded.is_nan()
    {
        return nearest;
    }
    to_one_side(rounded, exact())
}

/// `rounded`, which lies halfway between two `f32`s, rounded towards the side `exact` lies on, or
/// to the even one when `exact` lies halfway too.
#[cold]
fn to_one_side(rounded: f64, exact: Wide) -> f32 {
    let rest = exact.plus(Wide::from_float(rounded).negated()).to_float();
    let moved = if rest > 0.0 {
        rounded.next_up()
    } else if rest < 0.0 {
        rounded.next_down()
    } else {
        rounded
    };
    moved as f32
}

/// The `f32` nearest the sine of `x` radians.
#[inline(always)]
pub(super) fn sin(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(
        estimates::sine_and_cosine(arithmetic, x).map(|both| both.0),
        || narrowed(super::sin(x), || wide_sine_and_cosine(x).0),
    )
}

/// The `f32` nearest the cosine of `x` radians.
#[inline(always)]
pub(super) fn cos(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(
        estimates::sine_and_cosine(arithmetic, x).map(|both| both.1),
        || narrowed(super::cos(x), || wide_sine_and_cosine(x).1),
    )
}

/// The `f32` nearest the tangent of `x` radians.
#[inline(always)]
pub(super) fn tan(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(
        estimates::sine_and_cosine(arithmetic, x).map(|both| both.0 / both.1),
        || narrowed(super::tan(x), || tangent::wide_tangent(x)),
    )
}

/// The `f32` nearest the arcsine of `x` in radians.
#[inline(always)]
pub(super) fn asin(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(
        estimates::angle(arithmetic, x, estimates::other_leg(x)),
        || narrowed(super::asin(x), || arcsine::wide_arcsine(x)),
    )
}

/// The `f32` nearest the arccosine of `x` in radians.
#[inline(always)]
pub(super) fn acos(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(
        estimates::angle(arithmetic, estimates::other_leg(x), x),
        || narrowed(super::acos(x), || arcsine::wide_arccosine(x)),
    )
}

/// The `f32` nearest the arctangent of `x` in radians.
#[inline(always)]
pub(super) fn atan(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(estimates::angle(arithmetic, x, 1.0), || {
        narrowed(super::atan(x), || arctangent::wide_arctangent(x))
    })
}

/// The `f32` nearest the angle of the point `(x, y)` in radians.
#[inline(always)]
pub(super) fn atan2(arithmetic: impl Arithmetic, y: f32, x: f32) -> f32 {
    let (y, x) = (f64::from(y), f64::from(x));
    settled(estimates::angle(arithmetic, y, x), || {
        narrowed(super::atan2(y, x), || {
            wide_angle(Wide::from_float(y), Wide::from_float(x))
        })
    })
}

/// The `f32` nearest the e to the power `x`.
#[inline(always)]
pub(super) fn exp(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(estimates::power(arithmetic, x * LOG2_E), || {
        narrowed(super::exp(x), || exponential::wide_exp(x))
    })
}

/// The `f32` nearest the natural logarithm of `x`.
#[inline(always)]
pub(super) fn log(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(
        estimates::binary_logarithm(arithmetic, x).map(|binary| binary * LN_2),
        || narrowed(super::log(x), || logarithm::wide_log(x)),
    )
}

/// The `f32` nearest the binary logarithm of `x`.
#[inline(always)]
pub(super) fn log2(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(estimates::binary_logarithm(arithmetic, x), || {
        narrowed(super::log2(x), || logarithm::wide_log2(x))
    })
}

/// The `f32` nearest the decimal logarithm of `x`.
#[inline(always)]
pub(super) fn log10(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(
        estimates::binary_logarithm(arithmetic, x).map(|binary| binary * LOG10_2),
        || narrowed(super::log10(x), || logarithm::wide_log10(x)),
    )
}

/// The `f32` nearest the hyperbolic sine of `x`.
#[inline(always)]
pub(super) fn sinh(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(estimates::hyperbolic_sine(arithmetic, x), || {
        narrowed(super::sinh(x), || hyperbolic::wide_sinh(x))
    })
}

/// The `f32` nearest the hyperbolic cosine of `x`.
#[inline(always)]
pub(super) fn cosh(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(estimates::hyperbolic_cosine(arithmetic, x), || {
        narrowed(super::cosh(x), || hyperbolic::wide_cosh(x))
    })
}

/// The `f32` nearest the hyperbolic tangent of `x`.
#[inline(always)]
pub(super) fn tanh(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(estimates::hyperbolic_tangent(arithmetic, x), || {
        narrowed(super::tanh(x), || hyperbolic::wide_tanh(x))
    })
}

/// The `f32` nearest the cube root of `x`.
#[inline(always)]
pub(super) fn cbrt(arithmetic: impl Arithmetic, x: f32) -> f32 {
    let x = f64::from(x);
    settled(estimates::cube_root(arithmetic, x), || {
        narrowed(super::cbrt(x), || cube_root::wide_root(x, x.cbrt()))
    })
}

/// The `f32` nearest `x` to the power `y`.
#[inline(always)]
pub(super) fn pow(arithmetic: impl Arithmetic, x: f32, y: f32) -> f32 {
    let (x, y) = (f64::from(x), f64::from(y));
    // Halfway between two `f32`s lies no power of 0 or of an infinity, so `x` has a logarithm.
    // Below zero only a whole `y` gives a power, which has the size of that of `-x`.
    let logarithm = estimates::binary_logarithm(arithmetic, x);
    settled(
        logarithm.and_then(|binary| estimates::power(arithmetic, y * binary)),
        || {
            let rounded = super::pow(x, y);
            let size = narrowed(rounded.abs(), || wide_power(x.abs(), y));
            size.copysign(rounded as f32)
        },
    )
}

/// The `f32` nearest the square root of `x * x + y * y`, which no two `f32`s overflow in an `f64`.
#[inline(always)]
pub(super) fn hypot(arithmetic: impl Arithmetic, x: f32, y: f32) -> f32 {
    let (x, y) = (f64::from(x), f64::from(y));
    let square = arithmetic.multiply_add(x, x, y * y);
    settled(Some(square.sqrt()), || {
        narrowed(super::hypot(x, y), || hypotenuse::wide_hypotenuse(x, y))
    })
}
