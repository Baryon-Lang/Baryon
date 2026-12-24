//! Natural, binary and decimal logarithms.
//!
//! `x` is `2**e * m` with `m` from 1 to 2, and a table gives an `r` of 8 bits so close to `1 / m`
//! that `u = r * m - 1` is below 1/128 and exact. Then `log(x)` is
//! `e * log(2) - log(r) + log(1 + u)`: two table entries and a short polynomial. The other two
//! logarithms are the natural one times a constant.

use super::arithmetic::{Arithmetic, power_of_two};
use super::logarithm_tables::{LOGARITHMS, RECIPROCALS};
use super::pair::Pair;
use super::settled;
use super::wide::{Wide, parts};

/// `1 / log(2)`.
pub(super) const BINARY: Pair = Pair {
    high: std::f64::consts::LOG2_E,
    low: 2.035_527_374_093_103_3e-17,
};

/// `1 / log(10)`.
pub(super) const DECIMAL: Pair = Pair {
    high: std::f64::consts::LOG10_E,
    low: 1.098_319_650_216_765e-17,
};

/// `log(2)`: a high part with so few bits that its product with an exponent is exact, and the
/// nearest float to what is left.
pub(super) const STEP: Pair = Pair {
    high: 0.693_147_180_559_890_3,
    low: 5.497_923_018_708_371e-14,
};

/// The natural logarithm of `x`.
#[inline(always)]
pub(super) fn log(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let Some(split) = split(x) else {
        return exceptional(x);
    };
    let (logarithm, error) = natural(arithmetic, split);
    settled(logarithm, error).unwrap_or_else(|| accurate_log(x))
}

/// The binary logarithm of `x`.
#[inline(always)]
pub(super) fn log2(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let Some(split) = split(x) else {
        return exceptional(x);
    };
    let (logarithm, error) = natural(arithmetic, split);
    settled(logarithm.times(arithmetic, BINARY), 2.0 * error).unwrap_or_else(|| accurate_log2(x))
}

/// The decimal logarithm of `x`.
#[inline(always)]
pub(super) fn log10(arithmetic: impl Arithmetic, x: f64) -> f64 {
    let Some(split) = split(x) else {
        return exceptional(x);
    };
    let (logarithm, error) = natural(arithmetic, split);
    settled(logarithm.times(arithmetic, DECIMAL), error).unwrap_or_else(|| accurate_log10(x))
}

/// A positive float as `2**exponent * mantissa`, and where its mantissa lies in the tables.
#[derive(Clone, Copy)]
pub(super) struct Split {
    /// The power of two, one more for the last table entry, whose reciprocal is 1/2 rather than
    /// 1, so that the logarithm of a number just below a power of two loses no digits.
    pub(super) exponent: f64,
    /// The entry of the tables for `mantissa`.
    pub(super) index: usize,
    /// The mantissa, from 1.0 to 2.0.
    pub(super) mantissa: f64,
}

/// Splits `x`, or gives `None` unless it is above zero and finite.
#[inline(always)]
pub(super) fn split(x: f64) -> Option<Split> {
    if (f64::MIN_POSITIVE..f64::INFINITY).contains(&x) {
        Some(split_bits(x.to_bits(), 1023.0))
    } else if x > 0.0 && x < f64::INFINITY {
        Some(split_bits((x * power_of_two(52)).to_bits(), 1023.0 + 52.0))
    } else {
        None
    }
}

/// Splits the normal float with the bits `number`, whose exponent field is `bias` too large.
#[inline(always)]
pub(super) fn split_bits(number: u64, bias: f64) -> Split {
    /// The distance between two table entries.
    const ENTRY: u64 = 1 << 45;
    /// From here to twice as much, one unit in a float's last place is 1.0.
    const UNITS: f64 = power_of_two(52);
    Split {
        // As the last bits of a float of 2**52, a whole number needs no conversion.
        exponent: f64::from_bits(UNITS.to_bits() | ((number + ENTRY) >> 52)) - (UNITS + bias),
        index: ((number >> 45) & 127) as usize,
        mantissa: f64::from_bits((number & ((1 << 52) - 1)) | (1023 << 52)),
    }
}

impl Split {
    /// `RECIPROCALS[index] * mantissa - 1`, exactly: from `-2**-8` to `2**-7`.
    #[inline(always)]
    pub(super) fn rest<A: Arithmetic>(self, arithmetic: A) -> f64 {
        let reciprocal = RECIPROCALS[self.index];
        if A::FUSED {
            return arithmetic.multiply_add(reciprocal, self.mantissa, -1.0);
        }
        // The first 8 bits of the mantissa and the others separately, whose products are exact.
        let first = f64::from_bits(self.mantissa.to_bits() & !((1 << 45) - 1));
        reciprocal * (self.mantissa - first) + (reciprocal * first - 1.0)
    }
}

/// The natural logarithm of the number that was `split`, and a bound on its error.
#[inline(always)]
fn natural(arithmetic: impl Arithmetic, split: Split) -> (Pair, f64) {
    let entry = LOGARITHMS[split.index];
    let high = arithmetic.multiply_add(split.exponent, STEP.high, entry.high);
    let low = arithmetic.multiply_add(split.exponent, STEP.low, entry.low);

    let u = split.rest(arithmetic);
    let sum = Pair::sum(high, u);
    let square = u * u;
    let first = arithmetic.multiply_add(u, 0.333_333_333_333_180_9, -0.499_999_999_999_999_94);
    let second = arithmetic.multiply_add(u, 0.200_000_031_286_451_72, -0.250_000_000_033_728_1);
    let third = arithmetic.multiply_add(u, 0.141_418_787_138_070_74, -0.166_666_111_061_797_13);
    let tail = arithmetic.multiply_add(square, third, second);
    let tail = arithmetic.multiply_add(square, tail, first);
    let logarithm = Pair {
        high: sum.high,
        low: arithmetic.multiply_add(square, tail, low + sum.low),
    };
    let error = arithmetic.multiply_add(
        square,
        power_of_two(-50),
        sum.high.abs() * power_of_two(-85),
    );
    (logarithm, error)
}

/// A logarithm of `x` where there is no finite one: minus infinity at zero, infinity at infinity,
/// and NaN below zero.
#[cold]
fn exceptional(x: f64) -> f64 {
    if x == 0.0 {
        f64::NEG_INFINITY
    } else if x == f64::INFINITY {
        x
    } else {
        f64::NAN
    }
}

/// The natural logarithm of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_log(x: f64) -> f64 {
    wide_log(x).to_float()
}

/// The binary logarithm of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_log2(x: f64) -> f64 {
    wide_log2(x).to_float()
}

/// The decimal logarithm of `x`, for the few numbers the fast step leaves undecided.
#[cold]
fn accurate_log10(x: f64) -> f64 {
    wide_log10(x).to_float()
}

/// The natural logarithm of `x`, above zero and finite, right to about 122 bits.
pub(super) fn wide_log(x: f64) -> Wide {
    /// `log(2)`.
    const STEP: Wide = Wide::new(false, -128, 0xb172_17f7_d1cf_79ab_c9e3_b398_03f2_f6af);
    let (exponent, logarithm) = wide_split(x);
    Wide::from_float(exponent).times(STEP).plus(logarithm)
}

/// The binary logarithm of `x`, above zero and finite, right to about 122 bits, and exact for a
/// power of two.
pub(super) fn wide_log2(x: f64) -> Wide {
    /// `1 / log(2)`.
    const BINARY: Wide = Wide::new(false, -127, 0xb8aa_3b29_5c17_f0bb_be87_fed0_691d_3e89);
    let (exponent, logarithm) = wide_split(x);
    Wide::from_float(exponent).plus(logarithm.times(BINARY))
}

/// The decimal logarithm of `x`, above zero and finite, right to about 122 bits.
pub(super) fn wide_log10(x: f64) -> Wide {
    /// `1 / log(10)`.
    const DECIMAL: Wide = Wide::new(false, -129, 0xde5b_d8a9_3728_7195_355b_aaaf_ad33_dc32);
    wide_log(x).times(DECIMAL)
}

/// `x`, above zero and finite, as `2**exponent * m` with `m` from 0.7 to 1.42: the exponent and
/// the natural logarithm of `m`, which never cancel each other.
fn wide_split(x: f64) -> (f64, Wide) {
    /// The mantissa of the square root of 2.
    const ROOT: u64 = 0xb504_f333_f9de_6484;
    let (exponent, mantissa) = parts(x);
    let shift = mantissa.leading_zeros();
    let (mantissa, exponent) = (mantissa << shift, exponent - shift.cast_signed() + 63);
    let above = i32::from(mantissa > ROOT);
    let m = Wide::new(false, -127 - above, u128::from(mantissa) << 64);

    // log(m) = 2 * atanh(s) = 2 * (s + s**3/3 + s**5/5 + …) with s = (m - 1) / (m + 1), which is
    // below 0.172, so 25 terms leave less than `2**-128`.
    let s = m
        .plus(Wide::ONE.negated())
        .over(m.plus(Wide::ONE))
        .times_power_of_two(1);
    let square = s.times(s).times_power_of_two(-2);
    let series = (0..25).rev().fold(Wide::ZERO, |total, term| {
        total.times(square).plus(Wide::reciprocal(2 * term + 1))
    });
    (f64::from(exponent + above), s.times(series))
}
