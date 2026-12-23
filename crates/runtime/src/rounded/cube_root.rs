//! Cube root.
//!
//! `x` is `8**e * a` with `a` from 1 to 8, so the root is `2**e` times the root of `a`. That is
//! `a * a**(-2/3)`, whose second factor a polynomial and one step of Newton's method give without
//! a division (Sibidanov and Zimmermann, "Correctly rounded cubic root evaluation in double
//! precision").

use super::arithmetic::{Arithmetic, power_of_two};
use super::pair::Pair;
use super::settled;
use super::wide::{Wide, biased_exponent};

/// The cube root of `x`.
#[inline(always)]
pub(super) fn cbrt(arithmetic: impl Arithmetic, x: f64) -> f64 {
    /// `2**(-2 * i / 3)`.
    const POWERS: [f64; 3] = [1.0, 0.629_960_524_947_436_6, 0.396_850_262_992_049_9];
    let (bits, correction) = match biased_exponent(x) {
        0 if x == 0.0 => return x,
        // A subnormal number, scaled by the cube of `2**18`.
        0 => ((x * power_of_two(54)).to_bits(), 682 - 18),
        2047 => return if x.is_nan() { f64::NAN } else { x },
        _ => (x.to_bits(), 682),
    };
    // The exponent field is `3 * third + within`, and 682 is two thirds of its bias.
    let field = ((bits >> 52) & 0x7ff) as u32;
    let (third, within) = (field / 3, field % 3);
    let mantissa = f64::from_bits((bits & ((1 << 52) - 1)) | (1023 << 52));
    let a = mantissa * f64::from(1_u8 << within);

    let estimate = POWERS[(within & 3) as usize] * inverse_root_square(arithmetic, mantissa);
    // `rest` is estimate**3 * a**2 - 1, and (1 + rest)**(-1/3) corrects the estimate.
    let square = Pair::product(arithmetic, estimate, estimate);
    let cube = Pair {
        high: estimate,
        low: 0.0,
    }
    .times(arithmetic, square);
    let one = cube.times(arithmetic, Pair::product(arithmetic, a, a));
    let rest = (one.high - 1.0) + one.low;
    let series = arithmetic.multiply_add(rest, -14.0 / 81.0, 2.0 / 9.0);
    let series = arithmetic.multiply_add(rest, series, -1.0 / 3.0);
    let inverse = Pair {
        high: estimate,
        low: estimate * rest * series,
    };
    let root = Pair { high: a, low: 0.0 }.times(arithmetic, inverse);
    let error = arithmetic.multiply_add(
        (a * estimate * rest).abs(),
        power_of_two(-51),
        power_of_two(-100),
    );

    let nearest = settled(root, error).unwrap_or_else(|| accurate_root(a, root.high + root.low));
    let scale = f64::from_bits(u64::from(third + correction) << 52);
    (nearest * scale).copysign(x)
}

/// `x**(-2/3)` for `x` from 1 to 2, right to about 20 bits, by a polynomial.
#[inline(always)]
pub(super) fn inverse_root_square(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let square = x * x;
    let first = arithmetic.multiply_add(x, -6.830_810_247_982_458, 3.471_273_287_514_779);
    let second = arithmetic.multiply_add(x, -7.471_540_905_640_615, 8.923_516_193_849_15);
    let third = arithmetic.multiply_add(x, -1.349_422_838_283_183_7, 4.020_800_119_343_161_5);
    let fourth = arithmetic.multiply_add(x, -0.021_382_296_276_922_758, 0.257_566_135_853_797_4);
    let low = arithmetic.multiply_add(square, second, first);
    let high = arithmetic.multiply_add(square, fourth, third);
    arithmetic.multiply_add(square * square, high, low)
}

/// The cube root of `a`, from 1 to 8 and with the root near `estimate`, for the few numbers the
/// fast step leaves undecided.
#[cold]
fn accurate_root(a: f64, estimate: f64) -> f64 {
    wide_root(a, estimate).to_float()
}

/// The cube root of `x`, right to about 122 bits, by two steps of Newton's method from the float
/// `estimate`, each of which doubles the number of right digits.
pub(super) fn wide_root(x: f64, estimate: f64) -> Wide {
    let x = Wide::from_float(x);
    let estimate = Wide::from_float(estimate);
    (0..2).fold(estimate, |root, _| {
        let square = root.times(root);
        let rest = x.plus(square.times(root).negated());
        root.plus(rest.over(square).times(Wide::reciprocal(3)))
    })
}
