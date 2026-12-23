//! Hypotenuse.
//!
//! `sqrt(x**2 + y**2)` needs no table: the sum of the squares is exact as a pair of floats, up to
//! `2**-104` of its size, and one step of Newton's method corrects the processor's own square
//! root of it. The few results that this leaves undecided are compared with the middle between
//! two floats in whole numbers, which is exact, so a result exactly in the middle is seen too.
//! Written for Baryon rather than ported.

use super::arithmetic::{Arithmetic, power_of_two};
use super::pair::Pair;
use super::settled;
use super::wide::Wide;

/// The square root of `x**2 + y**2`: infinity when either is infinite, whatever the other is.
#[inline(always)]
pub(super) fn hypot(arithmetic: impl Arithmetic, x: f64, y: f64) -> f64 {
    let (x, y) = (x.abs(), y.abs());
    if !(x < f64::INFINITY && y < f64::INFINITY) {
        let infinite = x == f64::INFINITY || y == f64::INFINITY;
        return if infinite { f64::INFINITY } else { f64::NAN };
    }
    let (large, small) = if x < y { (y, x) } else { (x, y) };
    // The small side adds less than `small**2 / (2 * large)`, under half a unit in the last place.
    if small <= large * power_of_two(-28) {
        return large;
    }
    if large < f64::MIN_POSITIVE {
        return subnormal_hypotenuse(large, small);
    }
    // Scaled so that no square overflows and no product's error vanishes. A large side that is
    // not subnormal has a result that is not either, so scaling it back is exact or overflows.
    let (scale, back) = if large > power_of_two(500) {
        (power_of_two(-600), power_of_two(600))
    } else if small < power_of_two(-400) {
        (power_of_two(600), power_of_two(-600))
    } else {
        (1.0, 1.0)
    };
    let (large, small) = (large * scale, small * scale);

    let square = Pair::product(arithmetic, large, large);
    let sum = square.plus(Pair::product(arithmetic, small, small));
    let estimate = sum.high.sqrt();
    let rest = sum.low - arithmetic.product_error(estimate, estimate, sum.high);
    let root = Pair {
        high: estimate,
        low: rest / (2.0 * estimate),
    };
    let error = estimate * power_of_two(-100);
    settled(root, error).unwrap_or_else(|| {
        let below = root.high + (root.low - error);
        nearer(large, small, below, below.next_up())
    }) * back
}

/// The hypotenuse of two sides below the smallest normal float. They are whole numbers of the
/// smallest float, `2**-1074`, and so is every float near the result.
#[cold]
fn subnormal_hypotenuse(large: f64, small: f64) -> f64 {
    let (large, small) = (u128::from(large.to_bits()), u128::from(small.to_bits()));
    let sum = large * large + small * small;
    let root = sum.isqrt();
    // `(root + 1/2)**2` is `root**2 + root + 1/4`, which no whole number equals.
    let nearest = root + u128::from(sum > root * root + root);
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the sides are below 2**52, so the root is below 2**53"
    )]
    f64::from_bits(nearest as u64)
}

/// The nearer of `below` and `above`, two neighbouring floats, to the hypotenuse of `large` and
/// `small`, which lies between them; the even one when it is in the middle. No argument is
/// subnormal, and `small` is over `2**-29` of `large`.
#[cold]
fn nearer(large: f64, small: f64, below: f64, above: f64) -> f64 {
    let unit = small.to_bits() >> 52;
    // `value`, which is at least `small`, in units of the last place of `small`.
    let whole = |value: f64| {
        let bits = value.to_bits();
        u128::from((bits & ((1 << 52) - 1)) | (1 << 52)) << ((bits >> 52) - unit)
    };
    // In half units the middle is whole too. Both sides of `middle**2 - large**2 = small**2` are
    // about `2**108`, where the squares of `middle` and `large` themselves would overflow.
    let middle = whole(below) + whole(above);
    let (large, small) = (2 * whole(large), 2 * whole(small));
    let order = ((middle - large) * (middle + large)).cmp(&(small * small));
    if order.is_gt() || (order.is_eq() && below.to_bits().is_multiple_of(2)) {
        below
    } else {
        above
    }
}

/// The hypotenuse of `x` and `y`, which are the values of `f32`s and not both zero. It is right to
/// about 120 bits, and exact when it has at most 54 bits.
pub(super) fn wide_hypotenuse(x: f64, y: f64) -> Wide {
    let (x, y) = (Wide::from_float(x), Wide::from_float(y));
    x.times(x).plus(y.times(y)).square_root().snapped()
}
