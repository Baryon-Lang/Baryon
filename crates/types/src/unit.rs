//! Physical units reduced to base units: the kind of a quantity and its scale.
//!
//! A unit such as `km / s` stands for a number, its scale, times a product of base units raised
//! to rational powers, its [`Dimension`]: `km / s` is `1000.0` times `m s⁻¹`. Two units can be
//! converted into each other when their dimensions are equal, and the factor is the ratio of
//! their scales. This is the arithmetic every way of writing units needs, whichever spelling
//! decision 0078 settles (roadmap D.36): the type checker uses it to tell a length from a speed
//! and to fold a conversion into one multiply by a constant (roadmap 3.35 and 4.2.3.1).
//!
//! The base units are `AstroPy` 8's irreducible units, so a kind here is a kind there
//! (decision 0039): the seven SI base units, the radian (`AstroPy` treats an angle as its own
//! kind, not as a plain number) and the counting units astronomy data uses, such as the pixel
//! and the photon. The arithmetic follows `AstroPy`'s: a scale within a few rounding steps of
//! one is one, and a rational power of a scale is taken in floating point.
//!
//! A magnitude is the logarithm of a flux against a reference, `mag(AB)`, and the unit says which
//! (decision 0119): the `logarithm` module.
//!
//! This module holds no table of named units such as `km` or `pc`: those are library data,
//! written in whichever form decision 0078 settles. The tests check this arithmetic against
//! scales and dimensions recorded from `AstroPy` (`tests/fixtures/units/`).

use std::fmt;

mod base;
mod conversion;
mod exponent;
mod logarithm;
mod open;
mod written;

pub use base::BaseUnit;
pub use conversion::{Conversion, Curve};
pub use exponent::Exponent;
pub use open::OpenUnit;
pub use written::Unit;

/// A product of [base units](BaseUnit) raised to rational powers: the kind of a quantity, such
/// as length (`m`), speed (`m s⁻¹`) or spectral flux density (`kg s⁻²`). Two quantities may be
/// added, compared or converted into each other only when their dimensions are equal.
///
/// ```
/// use types::{BaseUnit, Dimension, Exponent};
///
/// let length = Dimension::base(BaseUnit::Metre);
/// let time = Dimension::base(BaseUnit::Second);
/// let speed = length.divide(&time).unwrap();
/// assert_eq!(speed.to_string(), "m / s");
/// assert_eq!(speed.multiply(&time).unwrap(), length);
///
/// let root = length.power(Exponent::new(1, 2).unwrap()).unwrap();
/// assert_eq!(root.to_string(), "m(1/2)");
/// assert!(Dimension::DIMENSIONLESS.is_dimensionless());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dimension {
    /// The power of each base unit, indexed by [`BaseUnit::index`]. Zero where the base unit
    /// does not appear.
    exponents: [Exponent; BaseUnit::COUNT],
}

impl Dimension {
    /// The dimension of a plain number, every power zero: `km / m` reduces to it.
    pub const DIMENSIONLESS: Self = Self {
        exponents: [Exponent::ZERO; BaseUnit::COUNT],
    };

    /// One base unit to the first power, such as length for [`BaseUnit::Metre`].
    #[must_use]
    pub fn base(unit: BaseUnit) -> Self {
        let mut exponents = [Exponent::ZERO; BaseUnit::COUNT];
        exponents[unit.index()] = Exponent::ONE;
        Self { exponents }
    }

    /// The power of one base unit in this dimension: `2` for `Metre` in an area.
    #[must_use]
    pub fn exponent(&self, unit: BaseUnit) -> Exponent {
        self.exponents[unit.index()]
    }

    /// Whether every power is zero, as for a ratio of two lengths.
    #[must_use]
    pub fn is_dimensionless(&self) -> bool {
        *self == Self::DIMENSIONLESS
    }

    /// The dimension of a product: the powers add. `None` if a power's numerator or
    /// denominator would pass ±127, which no physical unit comes near.
    #[must_use]
    pub fn multiply(&self, other: &Self) -> Option<Self> {
        self.combine(other, Exponent::checked_add)
    }

    /// The dimension of a quotient: the powers subtract. `None` on overflow, as for
    /// [`multiply`](Self::multiply).
    #[must_use]
    pub fn divide(&self, other: &Self) -> Option<Self> {
        self.combine(other, Exponent::checked_sub)
    }

    /// The dimension raised to a rational power: every power is multiplied by it. `None` on
    /// overflow, as for [`multiply`](Self::multiply).
    #[must_use]
    pub fn power(&self, power: Exponent) -> Option<Self> {
        let mut exponents = self.exponents;
        for exponent in exponents
            .iter_mut()
            .filter(|exponent| **exponent != Exponent::ZERO)
        {
            *exponent = exponent.checked_mul(power)?;
        }
        Some(Self { exponents })
    }

    /// Applies `operation` to each pair of powers whose right side is not zero, stopping at
    /// the first overflow. Only addition and subtraction come through here, for which a zero
    /// right side changes nothing.
    fn combine(
        &self,
        other: &Self,
        operation: fn(Exponent, Exponent) -> Option<Exponent>,
    ) -> Option<Self> {
        let mut exponents = self.exponents;
        for (exponent, &right) in exponents.iter_mut().zip(&other.exponents) {
            // Most units use two or three of the base units: skip the rest, which add and
            // subtract zero.
            if right != Exponent::ZERO {
                *exponent = operation(*exponent, right)?;
            }
        }
        Some(Self { exponents })
    }
}

impl fmt::Display for Dimension {
    /// Writes the dimension as `AstroPy`'s generic format writes a decomposed unit: positive
    /// powers, then ` / ` and the negative ones, each group from the highest power down and
    /// then by symbol, a power of one left out and a fraction in parentheses. `m2 kg / s2`,
    /// `1 / (A s)`, `m(1/2)`, and an empty string for a plain number.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts = BaseUnit::ALL
            .iter()
            .map(|&unit| (unit.symbol(), self.exponent(unit)))
            .filter(|(_, exponent)| *exponent != Exponent::ZERO)
            .collect();
        write_product(formatter, parts)
    }
}

/// Writes a product of symbols with powers as `AstroPy`'s generic format does: positive
/// powers, then ` / ` and the negative ones, each group from the highest power down and then
/// by symbol, a power of one left out and a fraction in parentheses. Nothing for no parts.
fn write_product(
    formatter: &mut fmt::Formatter<'_>,
    mut parts: Vec<(&str, Exponent)>,
) -> fmt::Result {
    parts.sort_by(|(left_symbol, left), (right_symbol, right)| {
        right.cmp(left).then_with(|| left_symbol.cmp(right_symbol))
    });
    let (positive, negative): (Vec<_>, Vec<_>) = parts
        .into_iter()
        .partition(|(_, exponent)| exponent.is_positive());
    let write_group = |group: &[(&str, Exponent)], negate: bool| -> String {
        let terms: Vec<String> = group
            .iter()
            .map(|&(symbol, exponent)| {
                let shown = if negate { exponent.negated() } else { exponent };
                format!("{symbol}{}", shown.as_suffix())
            })
            .collect();
        terms.join(" ")
    };
    if negative.is_empty() {
        return formatter.write_str(&write_group(&positive, false));
    }
    let numerator = if positive.is_empty() {
        "1".to_owned()
    } else {
        write_group(&positive, false)
    };
    let denominator = write_group(&negative, true);
    if negative.len() == 1 {
        write!(formatter, "{numerator} / {denominator}")
    } else {
        write!(formatter, "{numerator} / ({denominator})")
    }
}

/// A unit reduced to base units: a scale times a [`Dimension`]. `km` is `1000.0 m`, `pc`
/// is `3.085677581491367e16 m` and `km / m` is the plain number `1000.0`. `AstroPy` calls this
/// form a unit's decomposition, `u.km.decompose()`.
///
/// ```
/// use types::{BaseUnit, Decomposed, Dimension};
///
/// let metre = Decomposed::new(1.0, Dimension::base(BaseUnit::Metre)).unwrap();
/// let second = Decomposed::new(1.0, Dimension::base(BaseUnit::Second)).unwrap();
/// let kilometre = Decomposed::new(1000.0, metre.dimension()).unwrap();
///
/// // 1 km is 1000 m: the factor that converts a value in km to one in m.
/// assert_eq!(kilometre.conversion_factor(&metre), Ok(1000.0));
///
/// // A length is not a time.
/// let error = kilometre.conversion_factor(&second).unwrap_err();
/// assert_eq!(error.to_string(), "cannot convert m to s: they are different kinds of unit");
///
/// let speed = kilometre.divide(&second).unwrap();
/// assert_eq!(speed.to_string(), "1000 m / s");
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decomposed {
    /// The number the base units are multiplied by. Finite and not zero; exactly `1.0` when it
    /// is within a few rounding steps of one, as `AstroPy` keeps it. A negative scale is
    /// `AstroPy`'s magnitude, `mag`, which is `-0.4 dex` (card 179).
    scale: f64,
    /// The base units and their powers.
    dimension: Dimension,
}

/// Just below one: a scale from here to [`JUST_ABOVE_ONE`] is taken as exactly one, as
/// `AstroPy`'s `is_effectively_unity` takes it. Four rounding steps below one.
const JUST_BELOW_ONE: f64 = 0.999_999_999_999_999_6;

/// Just above one: four rounding steps above it, as in `AstroPy`.
const JUST_ABOVE_ONE: f64 = 1.000_000_000_000_000_9;

impl Decomposed {
    /// A unit of the given scale and dimension. `None` when the scale is zero or not finite:
    /// zero, an infinity and NaN make no unit. A negative scale makes one, as `AstroPy`'s
    /// `mag = -0.4 dex` is (card 179). A scale within four rounding steps of one becomes exactly
    /// one.
    #[must_use]
    pub fn new(scale: f64, dimension: Dimension) -> Option<Self> {
        if !(scale.is_finite() && scale != 0.0) {
            return None;
        }
        let scale = if (JUST_BELOW_ONE..=JUST_ABOVE_ONE).contains(&scale) {
            1.0
        } else {
            scale
        };
        Some(Self { scale, dimension })
    }

    /// The scale: how many base-unit products one of this unit is.
    #[must_use]
    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// The base units and their powers: the kind of quantity this unit measures.
    #[must_use]
    pub fn dimension(&self) -> Dimension {
        self.dimension
    }

    /// The unit of a product, such as `N m` from `N` and `m`. `None` when a power overflows or
    /// the scale leaves the range of an `f64`.
    #[must_use]
    pub fn multiply(&self, other: &Self) -> Option<Self> {
        Self::new(
            self.scale * other.scale,
            self.dimension.multiply(&other.dimension)?,
        )
    }

    /// The unit of a quotient, such as `km / s`. `None` as for [`multiply`](Self::multiply).
    #[must_use]
    pub fn divide(&self, other: &Self) -> Option<Self> {
        Self::new(
            self.scale / other.scale,
            self.dimension.divide(&other.dimension)?,
        )
    }

    /// The unit raised to a rational power, such as `km²` or `Hz^(1/2)`. A whole power
    /// multiplies the scale by itself; a fraction takes it with `powf`, as `AstroPy` does. `None`
    /// as for [`multiply`](Self::multiply), and for a fractional power of a negative scale,
    /// which has no real value.
    #[must_use]
    pub fn power(&self, power: Exponent) -> Option<Self> {
        let scale = if power.denominator() == 1 {
            self.scale.powi(power.numerator())
        } else {
            self.scale
                .powf(f64::from(power.numerator()) / f64::from(power.denominator()))
        };
        Self::new(scale, self.dimension.power(power)?)
    }

    /// The factor that converts a value in this unit to one in `target`: multiply by it.
    /// `km` to `m` is `1000.0`. It is the ratio of the two scales, as `AstroPy`'s `.to()`
    /// computes it, so it is rounded once.
    ///
    /// # Errors
    ///
    /// [`IncompatibleUnits`] when the two dimensions differ, such as a length and a time.
    pub fn conversion_factor(&self, target: &Self) -> Result<f64, IncompatibleUnits> {
        if self.dimension != target.dimension {
            return Err(IncompatibleUnits {
                from: self.dimension,
                to: target.dimension,
            });
        }
        Ok(self.scale / target.scale)
    }
}

impl fmt::Display for Decomposed {
    /// Writes the scale and the dimension as `AstroPy` writes a decomposed unit: `1000 m / s`,
    /// `m` for a scale of one, and the scale alone for a plain number.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (
            self.scale.to_bits() == 1.0_f64.to_bits(),
            self.dimension.is_dimensionless(),
        ) {
            (true, true) => formatter.write_str("1"),
            (true, false) => write!(formatter, "{}", self.dimension),
            (false, true) => write!(formatter, "{}", self.scale),
            (false, false) => write!(formatter, "{} {}", self.scale, self.dimension),
        }
    }
}

/// Two units of different kinds, such as a length and a time, which cannot be converted into
/// each other. The type checker turns it into a compile error that names both kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IncompatibleUnits {
    /// The dimension of the unit being converted.
    pub from: Dimension,
    /// The dimension it was asked to convert to.
    pub to: Dimension,
}

impl fmt::Display for IncompatibleUnits {
    /// `cannot convert m to s: they are different kinds of unit`; a plain number shows as
    /// `a plain number`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let show = |dimension: &Dimension| {
            if dimension.is_dimensionless() {
                "a plain number".to_owned()
            } else {
                dimension.to_string()
            }
        };
        write!(
            formatter,
            "cannot convert {} to {}: they are different kinds of unit",
            show(&self.from),
            show(&self.to)
        )
    }
}

impl std::error::Error for IncompatibleUnits {}

#[cfg(test)]
mod tests;
