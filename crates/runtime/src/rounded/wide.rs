//! Floating-point numbers of 128 bits in integer arithmetic, for the accurate steps.
//!
//! The arithmetic truncates rather than rounds and is off by a few units in the 128th bit, which
//! leaves far more than the 53 bits of the result and the bits that decide its rounding. It runs
//! for about one input in a thousand, so it is written to be plain rather than fast.

/// The number `mantissa * 2**exponent`, negated when `negative`.
///
/// The top bit of `mantissa` is set unless the number is zero.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wide {
    /// Whether the number is below zero.
    negative: bool,
    /// The power of two the last bit of the mantissa stands for.
    exponent: i32,
    /// The digits, the top bit set unless the number is zero.
    mantissa: u128,
}

impl Wide {
    /// Zero.
    pub(super) const ZERO: Self = Self::new(false, 0, 0);

    /// 1.
    pub(super) const ONE: Self = Self::new(false, -127, 1 << 127);

    /// Pi.
    pub(super) const PI: Self = Self::new(false, -126, 0xc90f_daa2_2168_c234_c4c6_628b_80dc_1cd1);

    /// The number `mantissa * 2**exponent`, negated when `negative`. The top bit of `mantissa`
    /// is set, or it is 0: a table's entry, or [`normalized`](Self::normalized)'s result.
    pub(super) const fn new(negative: bool, exponent: i32, mantissa: u128) -> Self {
        Self {
            negative,
            exponent,
            mantissa,
        }
    }

    /// The same number as [`new`](Self::new) gives, for a mantissa whose top bit may be clear.
    pub(super) fn normalized(negative: bool, exponent: i32, mantissa: u128) -> Self {
        if mantissa == 0 {
            return Self::ZERO;
        }
        let shift = mantissa.leading_zeros();
        Self::new(negative, exponent - shift.cast_signed(), mantissa << shift)
    }

    /// The finite float `value`, exactly.
    pub(super) fn from_float(value: f64) -> Self {
        let (exponent, mantissa) = parts(value);
        Self::normalized(value.is_sign_negative(), exponent, u128::from(mantissa))
    }

    /// The number with its sign changed.
    pub(super) fn negated(self) -> Self {
        Self::new(!self.negative, self.exponent, self.mantissa)
    }

    /// The number without its sign.
    pub(super) fn magnitude(self) -> Self {
        Self::new(false, self.exponent, self.mantissa)
    }

    /// `self + other`, off by at most two units in the last place of the larger.
    pub(super) fn plus(self, other: Self) -> Self {
        if self.mantissa == 0 {
            return other;
        }
        if other.mantissa == 0 {
            return self;
        }
        let (large, small) = if (self.exponent, self.mantissa) >= (other.exponent, other.mantissa) {
            (self, other)
        } else {
            (other, self)
        };
        let shift = (large.exponent - small.exponent).unsigned_abs();
        let aligned = small.mantissa.checked_shr(shift).unwrap_or(0);
        if large.negative != small.negative {
            return Self::normalized(large.negative, large.exponent, large.mantissa - aligned);
        }
        let (mantissa, carried) = large.mantissa.overflowing_add(aligned);
        if carried {
            Self::new(
                large.negative,
                large.exponent + 1,
                (mantissa >> 1) | (1 << 127),
            )
        } else {
            Self::new(large.negative, large.exponent, mantissa)
        }
    }

    /// `self * other`, off by at most two units in the last place.
    pub(super) fn times(self, other: Self) -> Self {
        Self::normalized(
            self.negative != other.negative,
            self.exponent + other.exponent + 128,
            high_product(self.mantissa, other.mantissa),
        )
    }

    /// `self / other`, off by at most about ten units in the last place. `other` is not zero.
    pub(super) fn over(self, other: Self) -> Self {
        // `1 / divisor` for a divisor from 1 to 2. Each step of Newton's method doubles the
        // number of right digits, of which the first estimate has 52.
        let divisor = Self::new(true, -127, other.mantissa);
        let estimate = Self::from_float(-1.0 / divisor.to_float());
        let inverse = (0..2).fold(estimate, |inverse, _| {
            let rest = Self::ONE.plus(divisor.times(inverse));
            inverse.plus(inverse.times(rest))
        });
        let inverse = Self::new(
            other.negative,
            inverse.exponent - (other.exponent + 127),
            inverse.mantissa,
        );
        self.times(inverse)
    }

    /// `1 / divisor`, for the coefficients of a power series.
    pub(super) fn reciprocal(divisor: u32) -> Self {
        Self::normalized(false, -128, u128::MAX / u128::from(divisor))
    }

    /// The square root of a number that is not below zero, neither too large nor too small for a
    /// float.
    pub(super) fn square_root(self) -> Self {
        if self.mantissa == 0 {
            return self;
        }
        let estimate = Self::from_float(self.to_float().sqrt());
        (0..2).fold(estimate, |root, _| {
            root.plus(self.over(root)).times_power_of_two(-1)
        })
    }

    /// `self * 2**power`, exactly.
    pub(super) fn times_power_of_two(self, power: i32) -> Self {
        Self::new(self.negative, self.exponent + power, self.mantissa)
    }

    /// Whether the number is less than `2**power` in size.
    pub(super) fn is_below(self, power: i32) -> bool {
        self.mantissa == 0 || self.exponent + 128 <= power
    }

    /// The number's size: its exponent and mantissa, as [`new`](Self::new) takes them.
    pub(super) fn size(self) -> (i32, u128) {
        (self.exponent, self.mantissa)
    }

    /// Whether the number is below zero.
    pub(super) fn is_negative(self) -> bool {
        self.negative
    }

    /// The nearest number of 54 bits if that lies within `2**-112` of the number's size, and else
    /// the number itself.
    pub(super) fn snapped(self) -> Self {
        /// The bits beyond the first 54.
        const BEYOND: u128 = (1 << 74) - 1;
        /// `2**-112` in units of the last place.
        const DISTANCE: u128 = 1 << 15;
        let (raised, carried) = self.mantissa.overflowing_add(DISTANCE);
        if carried {
            return Self::new(self.negative, self.exponent + 1, 1 << 127);
        }
        if raised & BEYOND <= 2 * DISTANCE {
            Self::new(self.negative, self.exponent, raised & !BEYOND)
        } else {
            self
        }
    }

    /// The polynomial `coefficients[0] + coefficients[1] * self + …`, by Horner's rule.
    pub(super) fn polynomial(self, coefficients: &[Self]) -> Self {
        coefficients
            .iter()
            .rev()
            .fold(Self::ZERO, |total, &coefficient| {
                total.times(self).plus(coefficient)
            })
    }

    /// The float nearest the number, ties to the even one: an infinity when it is too large, and
    /// right for the subnormal floats too.
    pub(super) fn to_float(self) -> f64 {
        /// The bits of a mantissa beyond a float's 53.
        const EXTRA: i32 = 128 - 53;
        /// The exponent of the last bit of the subnormal floats.
        const SMALLEST: i32 = -1074;
        if self.mantissa == 0 {
            return 0.0;
        }
        let dropped = EXTRA.max(SMALLEST - self.exponent);
        let shift = dropped.unsigned_abs();
        let kept = self.mantissa.checked_shr(shift).unwrap_or(0);
        let below = self.mantissa.checked_shl(128 - shift.min(128)).unwrap_or(0);
        let half = 1 << 127;
        let up = shift <= 128 && (below > half || (below == half && kept & 1 == 1));
        // `kept` has at most 53 bits. Its top bit adds 1 to the exponent field, which is
        // therefore one less than the float's; a carry out of the 53 bits adds 1 more.
        let field = self.exponent + dropped - SMALLEST;
        let magnitude = if field > 2045 {
            f64::INFINITY
        } else {
            let field = u64::from(field.unsigned_abs()) << 52;
            let kept = u64::try_from(kept).unwrap_or(u64::MAX);
            f64::from_bits(field + kept + u64::from(up))
        };
        if self.negative { -magnitude } else { magnitude }
    }
}

/// The finite float `value` without its sign, as an exponent and an integer mantissa: the size
/// of `value` is `mantissa * 2**exponent`.
pub(super) fn parts(value: f64) -> (i32, u64) {
    let field = biased_exponent(value);
    let fraction = value.to_bits() & ((1 << 52) - 1);
    if field == 0 {
        (-1074, fraction)
    } else {
        (field - 1075, fraction | (1 << 52))
    }
}

/// The exponent field of `value`: the power of two it lies above, plus 1023; 0 for a zero or
/// subnormal float and 2047 for an infinity or NaN.
#[inline(always)]
pub(super) fn biased_exponent(value: f64) -> i32 {
    ((value.to_bits() >> 52) & 0x7ff) as i32
}

/// The upper 128 bits of the 256-bit product `a * b`.
pub(super) fn high_product(a: u128, b: u128) -> u128 {
    /// The lower 64 bits of a number.
    const LOW: u128 = (1 << 64) - 1;
    let (a_high, a_low) = (a >> 64, a & LOW);
    let (b_high, b_low) = (b >> 64, b & LOW);
    let (first, second) = (a_high * b_low, a_low * b_high);
    let middle = ((a_low * b_low) >> 64) + (first & LOW) + (second & LOW);
    a_high * b_high + (first >> 64) + (second >> 64) + (middle >> 64)
}
