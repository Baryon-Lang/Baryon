//! A unit as a program writes it: a scale times named units raised to rational powers.

use super::open::{add_open_power, merged};
use super::{
    BaseUnit, Decomposed, Dimension, Exponent, IncompatibleUnits, OpenUnit, write_product,
};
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
    /// The bits of the scale in base units of each named unit in `factors`, in the same
    /// order: `1000.0` for `km`. The whole unit's scale in base units is computed from these,
    /// in `AstroPy`'s order, so that it rounds as `AstroPy`'s does.
    named_scales: Vec<u64>,
    /// The bits of the scale of the whole unit in base units.
    base_scale: u64,
    /// The base units and their powers.
    dimension: Dimension,
    /// The unit parameters of a generic definition in the unit and their powers, sorted, none
    /// with a zero power: `U` in `Quantity[f64, U]` (decision 0124). Empty in every other unit.
    open: Vec<(OpenUnit, Exponent)>,
    /// What the values are the logarithm of, against which `mag(AB)` is counted (decision 0119):
    /// `AB` there, beside the one named unit `mag`. `None` in every other unit and for the plain
    /// `mag`.
    reference: Option<Box<Unit>>,
}

impl Unit {
    /// The unit called `symbol`, which is `definition` in base units, to the first power.
    #[must_use]
    pub fn named(symbol: &str, definition: Decomposed) -> Self {
        Self {
            scale: 1.0_f64.to_bits(),
            factors: vec![(symbol.to_owned(), Exponent::ONE)],
            named_scales: vec![definition.scale().to_bits()],
            base_scale: definition.scale().to_bits(),
            dimension: definition.dimension(),
            open: Vec::new(),
            reference: None,
        }
    }

    /// The base unit `base` under its own symbol, such as `m`.
    #[must_use]
    pub fn base(base: BaseUnit) -> Self {
        Self {
            scale: 1.0_f64.to_bits(),
            factors: vec![(base.symbol().to_owned(), Exponent::ONE)],
            named_scales: vec![1.0_f64.to_bits()],
            base_scale: 1.0_f64.to_bits(),
            dimension: Dimension::base(base),
            open: Vec::new(),
            reference: None,
        }
    }

    /// The unit of a plain number: no names and a scale of one.
    #[must_use]
    pub fn number() -> Self {
        Self {
            scale: 1.0_f64.to_bits(),
            factors: Vec::new(),
            named_scales: Vec::new(),
            base_scale: 1.0_f64.to_bits(),
            dimension: Dimension::DIMENSIONLESS,
            open: Vec::new(),
            reference: None,
        }
    }

    /// The unit the parameter `parameter` stands for inside its generic definition.
    #[must_use]
    pub fn open(parameter: OpenUnit) -> Self {
        Self {
            open: vec![(parameter, Exponent::ONE)],
            ..Self::number()
        }
    }

    /// The unit without the unit parameters in it: its scale and its named units.
    pub(super) fn without_open(&self) -> Self {
        Self {
            open: Vec::new(),
            ..self.clone()
        }
    }

    /// The unit with the reference `reference` in place of its own (the `logarithm` module).
    pub(super) fn with_reference(&self, reference: Option<Self>) -> Self {
        Self {
            reference: reference.map(Box::new),
            ..self.clone()
        }
    }

    /// What a logarithmic unit is counted from, `AB` in `mag(AB)`. `None` for a plain magnitude,
    /// whose reference is one, and for every other unit.
    #[must_use]
    pub fn reference(&self) -> Option<&Self> {
        self.reference.as_deref()
    }

    /// The unit parameters in the unit and their powers. Empty for a unit that is known.
    #[must_use]
    pub fn open_factors(&self) -> &[(OpenUnit, Exponent)] {
        &self.open
    }

    /// Whether a unit parameter is in the unit, so that it is known only where the generic
    /// definition is used.
    #[must_use]
    pub fn is_open(&self) -> bool {
        !self.open.is_empty()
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

    /// The unit reduced to base units: its kind and its scale. A unit parameter in it, whose
    /// kind is not known, is left out, so ask [`is_open`](Self::is_open) first.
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
        self.dimension.is_dimensionless() && !self.is_open()
    }

    /// Whether the unit is the plain number one: no names left and no scale, as `km / km`.
    #[must_use]
    pub fn is_unscaled_number(&self) -> bool {
        self.factors.is_empty() && !self.is_open() && self.scale == 1.0_f64.to_bits()
    }

    /// The unit times `factor`, as `1000.0 * u.m`. `None` when the scale is no longer finite
    /// and positive, and for a magnitude with a reference.
    #[must_use]
    pub fn scaled(&self, factor: f64) -> Option<Self> {
        if self.reference.is_some() {
            return None;
        }
        Self::rebuilt(
            self.scale() * factor,
            self.named_factors(),
            Decomposed::new(self.decomposed().scale() * factor, self.dimension)?,
            self.open.clone(),
        )
    }

    /// The unit of a product. The same named unit's powers add, and a name whose power comes
    /// to zero drops out. `None` when a power overflows or a scale leaves the range of an
    /// `f64`, and for a magnitude with a reference, which `AstroPy` multiplies by no unit.
    #[must_use]
    pub fn multiply(&self, other: &Self) -> Option<Self> {
        if self.reference.is_some() || other.reference.is_some() {
            return self.with_plain_one(other);
        }
        let mut factors = self.named_factors();
        for (named, power) in other.named_factors() {
            add_power(&mut factors, named, power)?;
        }
        Self::rebuilt(
            self.scale() * other.scale(),
            factors,
            self.decomposed().multiply(&other.decomposed())?,
            merged(&self.open, &other.open, |power| power)?,
        )
    }

    /// The unit of a quotient. `None` as for [`multiply`](Self::multiply).
    #[must_use]
    pub fn divide(&self, other: &Self) -> Option<Self> {
        if self.reference.is_some() || other.reference.is_some() {
            return other.is_unscaled_number().then(|| self.clone());
        }
        let mut factors = self.named_factors();
        for (named, power) in other.named_factors() {
            add_power(&mut factors, named, power.negated())?;
        }
        Self::rebuilt(
            self.scale() / other.scale(),
            factors,
            self.decomposed().divide(&other.decomposed())?,
            merged(&self.open, &other.open, Exponent::negated)?,
        )
    }

    /// The unit raised to a rational power. `None` as for [`multiply`](Self::multiply).
    #[must_use]
    pub fn power(&self, power: Exponent) -> Option<Self> {
        if self.reference.is_some() {
            return (power == Exponent::ONE).then(|| self.clone());
        }
        let mut factors = Vec::with_capacity(self.factors.len());
        for (named, own) in self.named_factors() {
            let raised = own.checked_mul(power)?;
            if raised != Exponent::ZERO {
                factors.push((named, raised));
            }
        }
        let scale = if power.denominator() == 1 {
            self.scale().powi(power.numerator())
        } else {
            self.scale()
                .powf(f64::from(power.numerator()) / f64::from(power.denominator()))
        };
        let mut open = Vec::with_capacity(self.open.len());
        for (parameter, own) in &self.open {
            add_open_power(&mut open, parameter, own.checked_mul(power)?)?;
        }
        Self::rebuilt(scale, factors, self.decomposed().power(power)?, open)
    }

    /// The factor that converts a value in this unit to one in `target`: multiply by it.
    ///
    /// # Errors
    ///
    /// [`IncompatibleUnits`] when the two units are of different kinds. Two unit parameters may
    /// stand for different kinds, so a unit with one converts only to a unit with the same
    /// parameters to the same powers. So does a magnitude to another reference, which takes an
    /// addition: [`conversion`](Self::conversion) gives that.
    pub fn conversion_factor(&self, target: &Self) -> Result<f64, IncompatibleUnits> {
        if self.reference != target.reference {
            let kind = |unit: &Self| match unit.reference() {
                Some(reference) => reference.dimension,
                None if unit.is_logarithmic() => Dimension::DIMENSIONLESS,
                None => unit.dimension,
            };
            return Err(IncompatibleUnits {
                from: kind(self),
                to: kind(target),
            });
        }
        if self.open != target.open {
            return Err(IncompatibleUnits {
                from: self.dimension,
                to: target.dimension,
            });
        }
        self.decomposed().conversion_factor(&target.decomposed())
    }

    /// The product of two units of which one is a magnitude with a reference: that one, where the
    /// other is the plain number one, else `None`.
    fn with_plain_one(&self, other: &Self) -> Option<Self> {
        if other.is_unscaled_number() {
            return Some(self.clone());
        }
        self.is_unscaled_number().then(|| other.clone())
    }

    /// The named units with their scales in base units, and their powers, sorted by name.
    fn named_factors(&self) -> Vec<(Named, Exponent)> {
        self.factors
            .iter()
            .zip(&self.named_scales)
            .map(|((symbol, power), &scale)| ((symbol.clone(), scale), *power))
            .collect()
    }

    /// A unit of the given parts, or `None` when `scale` is not finite and positive, or when
    /// the named units' scales raised to their powers have no real product.
    ///
    /// The scale in base units is `scale` times each named unit's scale raised to its power,
    /// multiplied in `AstroPy`'s order: the highest power first, then by name, as its
    /// `CompositeUnit` sorts its bases before it decomposes them. Dividing by a named unit's
    /// scale instead can differ by one unit in the last place, as `AU / km` does (roadmap
    /// 1.9.454). `decomposed` gives the kind.
    fn rebuilt(
        scale: f64,
        named: Vec<(Named, Exponent)>,
        decomposed: Decomposed,
        open: Vec<(OpenUnit, Exponent)>,
    ) -> Option<Self> {
        // `Decomposed::new` checks a scale and takes one within rounding of one as one.
        let scale = Decomposed::new(scale, Dimension::DIMENSIONLESS)?.scale();
        let mut ordered: Vec<&(Named, Exponent)> = named.iter().collect();
        ordered.sort_by(|left, right| {
            right
                .1
                .partial_cmp(&left.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.0.0.cmp(&right.0.0))
        });
        // A negative scale, such as `mag`'s, is raised by its size, and the signs are
        // counted together: `(mag / mmag) ** 0.5` has a real scale though neither unit's
        // square root does (roadmap 1.9.1113). The powers of the negative scales must add up
        // to a whole number, or the scale is not real.
        let mut negative = Exponent::ZERO;
        let mut base_scale = scale;
        for ((_, bits), power) in ordered {
            let named_scale = f64::from_bits(*bits);
            if named_scale < 0.0 {
                negative = negative.checked_add(*power)?;
            }
            let exponent = f64::from(power.numerator()) / f64::from(power.denominator());
            base_scale *= named_scale.abs().powf(exponent);
        }
        if negative.denominator() != 1 {
            return None;
        }
        if negative.numerator() % 2 != 0 {
            base_scale = -base_scale;
        }
        let base_scale = Decomposed::new(base_scale, decomposed.dimension())?;
        let (factors, named_scales) = named
            .into_iter()
            .map(|((symbol, bits), power)| ((symbol, power), bits))
            .unzip();
        Some(Self {
            scale: scale.to_bits(),
            factors,
            named_scales,
            base_scale: base_scale.scale().to_bits(),
            dimension: decomposed.dimension(),
            open,
            reference: None,
        })
    }
}

/// A named unit: its symbol and the bits of its scale in base units.
type Named = (String, u64);

/// Adds `power` to the power of the named unit `named` in `factors`, keeping them sorted by
/// name and dropping a name whose power comes to zero. `None` when the power overflows.
fn add_power(factors: &mut Vec<(Named, Exponent)>, named: Named, power: Exponent) -> Option<()> {
    match factors.binary_search_by(|((name, _), _)| name.as_str().cmp(named.0.as_str())) {
        Ok(position) => {
            let sum = factors[position].1.checked_add(power)?;
            if sum == Exponent::ZERO {
                factors.remove(position);
            } else {
                factors[position].1 = sum;
            }
        }
        Err(position) => factors.insert(position, (named, power)),
    }
    Some(())
}

impl fmt::Display for Unit {
    /// Writes the unit as `AstroPy`'s generic format does: `km / s`, `1000 m`, `km2`, an
    /// empty string for the plain number one, the scale alone for a scaled plain number, and
    /// `mag(AB)` for a magnitude with a reference.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<(&str, Exponent)> = self
            .factors
            .iter()
            .map(|(symbol, power)| (symbol.as_str(), *power))
            .chain(
                self.open
                    .iter()
                    .map(|(parameter, power)| (parameter.text(), *power)),
            )
            .collect();
        match (self.scale == 1.0_f64.to_bits(), parts.is_empty()) {
            (true, _) => write_product(formatter, parts),
            (false, true) => write!(formatter, "{}", self.scale()),
            (false, false) => {
                write!(formatter, "{} ", self.scale())?;
                write_product(formatter, parts)
            }
        }?;
        match self.reference() {
            Some(reference) => write!(formatter, "({reference})"),
            None => Ok(()),
        }
    }
}
