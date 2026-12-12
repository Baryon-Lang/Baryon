//! Rational powers of base units, such as the `1/2` in `Hz^(1/2)`.

use std::cmp::Ordering;
use std::fmt;

/// A rational power of a base unit: `2` in `m2`, `-1` in `1 / s`, `1/2` in `m(1/2)`. Always
/// in lowest terms with a positive denominator, so equal powers are equal values.
///
/// ```
/// use types::Exponent;
///
/// let half = Exponent::new(2, 4).unwrap();
/// assert_eq!((half.numerator(), half.denominator()), (1, 2));
/// assert_eq!(half.checked_add(half), Some(Exponent::ONE));
/// assert_eq!(Exponent::new(-3, 2).unwrap().to_string(), "-3/2");
/// assert!(Exponent::new(1, 0).is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Exponent {
    /// The numerator, carrying the sign. An `i8` keeps a [`Dimension`](super::Dimension) of
    /// all the base units small enough to copy and compare cheaply; no physical unit has a
    /// power past ±127.
    numerator: i8,
    /// The denominator: positive, and sharing no factor with the numerator.
    denominator: i8,
}

impl Exponent {
    /// The power zero: the base unit does not appear.
    pub const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };

    /// The power one.
    pub const ONE: Self = Self {
        numerator: 1,
        denominator: 1,
    };

    /// The power `numerator / denominator` in lowest terms. `None` for a zero denominator, or
    /// when the lowest terms do not fit in an `i8` (from -127 to 127).
    #[must_use]
    pub fn new(numerator: i32, denominator: i32) -> Option<Self> {
        Self::reduced(i64::from(numerator), i64::from(denominator))
    }

    /// A whole power, such as the `3` in `m3`. `None` past ±127, as for [`new`](Self::new).
    #[must_use]
    pub fn whole(power: i32) -> Option<Self> {
        Self::new(power, 1)
    }

    /// The numerator in lowest terms, carrying the sign.
    #[must_use]
    pub fn numerator(self) -> i32 {
        i32::from(self.numerator)
    }

    /// The denominator in lowest terms: always positive.
    #[must_use]
    pub fn denominator(self) -> i32 {
        i32::from(self.denominator)
    }

    /// Whether the power is above zero.
    #[must_use]
    pub fn is_positive(self) -> bool {
        self.numerator > 0
    }

    /// The power with its sign flipped. Cannot overflow: a reduced numerator is never
    /// the most negative `i8`, which `reduced` refuses.
    #[must_use]
    pub fn negated(self) -> Self {
        Self {
            numerator: -self.numerator,
            denominator: self.denominator,
        }
    }

    /// The sum, or `None` if it does not fit.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let (a, b, c, d) = self.wide(other);
        Self::reduced(a * d + c * b, b * d)
    }

    /// The difference, or `None` if it does not fit.
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.checked_add(other.negated())
    }

    /// The product, or `None` if it does not fit.
    #[must_use]
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let (a, b, c, d) = self.wide(other);
        Self::reduced(a * c, b * d)
    }

    /// How `AstroPy` writes the power after a symbol: nothing for one, `2` or `-1` for a whole
    /// power, `(1/2)` for a fraction.
    #[must_use]
    pub fn as_suffix(self) -> String {
        match (self.numerator, self.denominator) {
            (1, 1) => String::new(),
            (power, 1) => power.to_string(),
            (numerator, denominator) => format!("({numerator}/{denominator})"),
        }
    }

    /// Both powers' parts widened to `i64`, so that sums of products of them cannot overflow.
    fn wide(self, other: Self) -> (i64, i64, i64, i64) {
        (
            i64::from(self.numerator),
            i64::from(self.denominator),
            i64::from(other.numerator),
            i64::from(other.denominator),
        )
    }

    /// `numerator / denominator` in lowest terms with a positive denominator, or `None` for a
    /// zero denominator or parts that do not fit in an `i8` (or are `i8::MIN`, so that
    /// [`negated`](Self::negated) never overflows).
    fn reduced(numerator: i64, denominator: i64) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let divisor = greatest_common_divisor(numerator.unsigned_abs(), denominator.unsigned_abs());
        let sign = if denominator < 0 { -1 } else { 1 };
        let divisor = i64::try_from(divisor).ok()?;
        let numerator = i8::try_from(sign * numerator / divisor).ok()?;
        let denominator = i8::try_from(sign * denominator / divisor).ok()?;
        if numerator == i8::MIN {
            return None;
        }
        Some(Self {
            numerator,
            denominator,
        })
    }
}

/// The greatest common divisor by Euclid's algorithm; `gcd(0, n)` is `n`.
fn greatest_common_divisor(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl PartialOrd for Exponent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Exponent {
    /// Orders powers by value: `-1 < 1/2 < 1 < 2`. Denominators are positive, so comparing the
    /// cross products in `i64` is exact.
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b, c, d) = self.wide(*other);
        (a * d).cmp(&(c * b))
    }
}

impl fmt::Display for Exponent {
    /// `2`, `-1`, `1/2`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.denominator == 1 {
            write!(formatter, "{}", self.numerator)
        } else {
            write!(formatter, "{}/{}", self.numerator, self.denominator)
        }
    }
}
