//! Pairs of floats: a number held as the sum of two, which together carry about 106 bits.

use super::arithmetic::Arithmetic;

/// The number `high + low`, where `low` is at most about half a unit in the last place of `high`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pair {
    /// The float nearest the number, or next to the nearest.
    pub(super) high: f64,
    /// What is left of the number.
    pub(super) low: f64,
}

impl Pair {
    /// The pair whose floats have the bits `high` and `low`, for the tables: Rust has no
    /// hexadecimal float literals, and the decimal ones would need 17 digits each.
    pub(super) const fn from_bits(high: u64, low: u64) -> Self {
        Self {
            high: f64::from_bits(high),
            low: f64::from_bits(low),
        }
    }

    /// `a + b` exactly. `a` is 0 or at least as large as `b` in size (Dekker's fast sum).
    #[inline(always)]
    pub(super) fn sum(a: f64, b: f64) -> Self {
        let high = a + b;
        Self {
            high,
            low: b - (high - a),
        }
    }

    /// `a * b` exactly, unless the low part is below the smallest float.
    #[inline(always)]
    pub(super) fn product(arithmetic: impl Arithmetic, a: f64, b: f64) -> Self {
        let high = a * b;
        Self {
            high,
            low: arithmetic.product_error(a, b, high),
        }
    }

    /// `self * other`, right to about `2**-102` of its size.
    #[inline(always)]
    pub(super) fn times(self, arithmetic: impl Arithmetic, other: Self) -> Self {
        let product = Self::product(arithmetic, self.high, other.high);
        let low = arithmetic.multiply_add(self.high, other.low, product.low);
        Self {
            high: product.high,
            low: arithmetic.multiply_add(self.low, other.high, low),
        }
    }

    /// `self + other`, right to about `2**-104` of its size. `self` is 0 or at least as large as
    /// `other` in size.
    #[inline(always)]
    pub(super) fn plus(self, other: Self) -> Self {
        let total = Self::sum(self.high, other.high);
        Self {
            high: total.high,
            low: total.low + (self.low + other.low),
        }
    }

    /// `self / other`, right to about `2**-102` of its size.
    #[inline(always)]
    pub(super) fn over(self, arithmetic: impl Arithmetic, other: Self) -> Self {
        let inverse = 1.0 / other.high;
        let high = self.high * inverse;
        // What is left of `self` after taking `high * other` away.
        let product = other.high * high;
        let rest = (self.high - product) - arithmetic.product_error(other.high, high, product);
        let low = arithmetic.multiply_add(-other.low, high, self.low);
        Self {
            high,
            low: inverse * (rest + low),
        }
    }

    /// The number with its sign changed.
    #[inline(always)]
    pub(super) const fn negated(self) -> Self {
        Self {
            high: -self.high,
            low: -self.low,
        }
    }
}
