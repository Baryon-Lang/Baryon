//! A unit as a program writes it: a scale times named units raised to rational powers.

use super::{BaseUnit, Decomposed, Dimension, Exponent, IncompatibleUnits, write_product};
use std::fmt;

/// A unit as a program writes it, `u.km / u.s` or `1000.0 * u.m`: a scale times named units
/// raised to rational powers, with what it reduces to in base units (decision 0078, point 2).
///
/// The names are kept, as `AstroPy` keeps them: `km / m` stays `km / m` and is not replaced
/// by the plain number 1000, so a value keeps the unit it was given and prints with it. The
/// same named unit cancels: `km / km` is the plain number 1. The [`Decomposed`] form says
/// which units convert into each other and by what factor.
///
/// Two units are equal when their scale, names, powers and decomposed form are all equal, so a
/// `Unit` can be part of a type: `Quantity[u.km]` and `Quantity[u.m]` are different types that
/// convert into each other.
///
/// ```
/// use types::{BaseUnit, Decomposed, Dimension, Exponent, Unit};
///
/// let length = Dimension::base(BaseUnit::Metre);
/// let time = Dimension::base(BaseUnit::Second);
/// let km = Unit::named("km", Decomposed::new(1000.0, length).unwrap());
/// let m = Unit::named("m", Decomposed::new(1.0, length).unwrap());
/// let s = Unit::named("s", Decomposed::new(1.0, time).unwrap());
///
/// let speed = km.divide(&s).unwrap();
/// assert_eq!(speed.to_string(), "km / s");
/// assert_eq!(speed.conversion_factor(&m.divide(&s).unwrap()), Ok(1000.0));
///
/// // Different names of one kind stay; the same name cancels.
/// assert_eq!(km.divide(&m).unwrap().to_string(), "km / m");
/// assert!(km.divide(&km).unwrap().is_unscaled_number());
///
/// let area = km.power(Exponent::whole(2).unwrap()).unwrap();
/// assert_eq!(area.to_string(), "km2");
/// assert_eq!(m.scaled(1000.0).unwrap().to_string(), "1000 m");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Unit {
    /// The bits of the scale the named units are multiplied by: `1000.0` in `1000.0 * u.m`,
    /// and `1.0` for a product of names alone. Bits, so that a unit can be compared and
    /// hashed as part of a type; the scale is never NaN.
    scale: u64,
    /// The named units and their powers, sorted by name, none with a zero power.
    factors: Vec<(String, Exponent)>,
    /// The bits of the scale of the whole unit in base units.
    base_scale: u64,
    /// The base units and their powers.
    dimension: Dimension,
}

impl Unit {
    /// The unit called `symbol`, which is `definition` in base units, to the first power.
    #[must_use]
    pub fn named(symbol: &str, definition: Decomposed) -> Self {
        Self {
            scale: 1.0_f64.to_bits(),
            factors: vec![(symbol.to_owned(), Exponent::ONE)],
            base_scale: definition.scale().to_bits(),
            dimension: definition.dimension(),
        }
    }

    /// The base unit `base` under its own symbol, such as `m`.
    #[must_use]
    pub fn base(base: BaseUnit) -> Self {
        Self {
            scale: 1.0_f64.to_bits(),
            factors: vec![(base.symbol().to_owned(), Exponent::ONE)],
            base_scale: 1.0_f64.to_bits(),
            dimension: Dimension::base(base),
        }
    }

    /// The unit of a plain number: no names and a scale of one.
    #[must_use]
    pub fn number() -> Self {
        Self {
            scale: 1.0_f64.to_bits(),
            factors: Vec::new(),
            base_scale: 1.0_f64.to_bits(),
            dimension: Dimension::DIMENSIONLESS,
        }
    }

    /// The scale the named units are multiplied by.
    #[must_use]
    pub fn scale(&self) -> f64 {
        f64::from_bits(self.scale)
    }

    /// The named units and their powers, sorted by name.
    #[must_use]
    pub fn factors(&self) -> &[(String, Exponent)] {
        &self.factors
    }

    /// The unit reduced to base units: its kind and its scale.
    #[must_use]
    pub fn decomposed(&self) -> Decomposed {
        Decomposed {
            scale: f64::from_bits(self.base_scale),
            dimension: self.dimension,
        }
    }

    /// Whether the unit reduces to a plain number, as `km / m` and `rad / rad` do. Such a
    /// quantity mixes with plain numbers in `+` and `-` (decision 0078, point 3).
    #[must_use]
    pub fn is_dimensionless(&self) -> bool {
        self.dimension.is_dimensionless()
    }

    /// Whether the unit is the plain number one: no names left and no scale, as `km / km`.
    #[must_use]
    pub fn is_unscaled_number(&self) -> bool {
        self.factors.is_empty() && self.scale == 1.0_f64.to_bits()
    }

    /// The unit times `factor`, as `1000.0 * u.m`. `None` when the scale is no longer finite
    /// and positive.
    #[must_use]
    pub fn scaled(&self, factor: f64) -> Option<Self> {
        Self::rebuilt(
            self.scale() * factor,
            self.factors.clone(),
            Decomposed::new(self.decomposed().scale() * factor, self.dimension)?,
        )
    }

    /// The unit of a product. The same named unit's powers add, and a name whose power comes
    /// to zero drops out. `None` when a power overflows or a scale leaves the range of an
    /// `f64`.
    #[must_use]
    pub fn multiply(&self, other: &Self) -> Option<Self> {
        let mut factors = self.factors.clone();
        for (symbol, power) in &other.factors {
            add_power(&mut factors, symbol, *power)?;
        }
        Self::rebuilt(
            self.scale() * other.scale(),
            factors,
            self.decomposed().multiply(&other.decomposed())?,
        )
    }

    /// The unit of a quotient. `None` as for [`multiply`](Self::multiply).
    #[must_use]
    pub fn divide(&self, other: &Self) -> Option<Self> {
        let mut factors = self.factors.clone();
        for (symbol, power) in &other.factors {
            add_power(&mut factors, symbol, power.negated())?;
        }
        Self::rebuilt(
            self.scale() / other.scale(),
            factors,
            self.decomposed().divide(&other.decomposed())?,
        )
    }

    /// The unit raised to a rational power. `None` as for [`multiply`](Self::multiply).
    #[must_use]
    pub fn power(&self, power: Exponent) -> Option<Self> {
        let mut factors = Vec::with_capacity(self.factors.len());
        for (symbol, own) in &self.factors {
            let raised = own.checked_mul(power)?;
            if raised != Exponent::ZERO {
                factors.push((symbol.clone(), raised));
            }
        }
        let scale = if power.denominator() == 1 {
            self.scale().powi(power.numerator())
        } else {
            self.scale()
                .powf(f64::from(power.numerator()) / f64::from(power.denominator()))
        };
        Self::rebuilt(scale, factors, self.decomposed().power(power)?)
    }

    /// The factor that converts a value in this unit to one in `target`: multiply by it.
    ///
    /// # Errors
    ///
    /// [`IncompatibleUnits`] when the two units are of different kinds.
    pub fn conversion_factor(&self, target: &Self) -> Result<f64, IncompatibleUnits> {
        self.decomposed().conversion_factor(&target.decomposed())
    }

    /// A unit of the given parts, or `None` when `scale` is not finite and positive.
    fn rebuilt(
        scale: f64,
        factors: Vec<(String, Exponent)>,
        decomposed: Decomposed,
    ) -> Option<Self> {
        // `Decomposed::new` checks a scale and takes one within rounding of one as one.
        let scale = Decomposed::new(scale, Dimension::DIMENSIONLESS)?.scale();
        Some(Self {
            scale: scale.to_bits(),
            factors,
            base_scale: decomposed.scale().to_bits(),
            dimension: decomposed.dimension(),
        })
    }
}

/// Adds `power` to the power of `symbol` in `factors`, keeping them sorted by name and
/// dropping a name whose power comes to zero. `None` when the power overflows.
fn add_power(factors: &mut Vec<(String, Exponent)>, symbol: &str, power: Exponent) -> Option<()> {
    match factors.binary_search_by(|(name, _)| name.as_str().cmp(symbol)) {
        Ok(position) => {
            let sum = factors[position].1.checked_add(power)?;
            if sum == Exponent::ZERO {
                factors.remove(position);
            } else {
                factors[position].1 = sum;
            }
        }
        Err(position) => factors.insert(position, (symbol.to_owned(), power)),
    }
    Some(())
}

impl fmt::Display for Unit {
    /// Writes the unit as `AstroPy`'s generic format does: `km / s`, `1000 m`, `km2`, an
    /// empty string for the plain number one, and the scale alone for a scaled plain number.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<(&str, Exponent)> = self
            .factors
            .iter()
            .map(|(symbol, power)| (symbol.as_str(), *power))
            .collect();
        match (self.scale == 1.0_f64.to_bits(), parts.is_empty()) {
            (true, _) => write_product(formatter, parts),
            (false, true) => write!(formatter, "{}", self.scale()),
            (false, false) => {
                write!(formatter, "{} ", self.scale())?;
                write_product(formatter, parts)
            }
        }
    }
}
