//! Magnitudes with their reference, `mag(AB)` and `dex(cm / s2)` (decision 0119): a
//! [`Unit`] that is the logarithm of another.
//!
//! A value `x` in `mag(R)` stands for `R * 10 ** (-0.4 * x)`. The unit keeps `mag`, `dex` or `dB`
//! as its one named unit and `R` beside it, so that a unit without a reference is what it was
//! before. A color, `mag(AB) - mag(AB)`, has the reference one, which is no reference: the plain
//! `mag`.

use super::{BaseUnit, Conversion, Curve, Dimension, Exponent, IncompatibleUnits, Unit};

/// The logarithmic units that take a reference. A prefixed one, `mmag`, takes none, as in
/// `AstroPy`.
const LOGARITHMS: [&str; 3] = ["mag", "dex", "dB"];

impl Unit {
    /// The unit `self(reference)`, such as `mag(AB)` of `mag` and `AB`. `None` when `self` is not
    /// the plain `mag`, `dex` or `dB`, and for a reference that is a logarithm itself.
    ///
    /// ```
    /// use types::{BaseUnit, Decomposed, Dimension, Unit};
    ///
    /// let mag = Unit::named("mag", Decomposed::new(-0.4, Dimension::base(BaseUnit::Dex)).unwrap());
    /// let count = Unit::base(BaseUnit::Count);
    /// let instrumental = mag.logarithm_of(&count).unwrap();
    /// assert_eq!(instrumental.to_string(), "mag(ct)");
    /// assert_eq!(instrumental.reference(), Some(&count));
    /// // 100 counts are -5 magnitudes, and back.
    /// let conversion = count.conversion(&instrumental).unwrap();
    /// assert_eq!(conversion.apply(100.0), -5.0);
    /// assert_eq!(instrumental.conversion(&count).unwrap().apply(-5.0), 100.0);
    /// ```
    #[must_use]
    pub fn logarithm_of(&self, reference: &Self) -> Option<Self> {
        if !self.takes_reference() || reference.has_logarithm() {
            return None;
        }
        Some(self.referred_to(reference))
    }

    /// Whether the unit is the plain `mag`, `dex` or `dB`, which may be given a reference.
    #[must_use]
    pub fn takes_reference(&self) -> bool {
        self.reference().is_none()
            && self.scale().to_bits() == 1.0_f64.to_bits()
            && matches!(self.factors(), [(symbol, Exponent::ONE)]
                if LOGARITHMS.contains(&symbol.as_str()))
    }

    /// Whether values of the unit are logarithms: `mag`, `mmag` and `mag(AB)`, but not `mag / d`.
    #[must_use]
    pub fn is_logarithmic(&self) -> bool {
        self.reference().is_some()
            || self.decomposed().dimension() == Dimension::base(BaseUnit::Dex)
    }

    /// The unit of a sum of values in `self` and `other`, two logarithmic units, the second first
    /// converted to the logarithm of the first: the references multiply. `mag(AB) + mag` is
    /// `mag(AB)`. The sum has the logarithm of `self`, or that of `other` when `self` is prefixed
    /// and takes no reference. `None` when neither takes one, or when it is out of range.
    #[must_use]
    pub fn logarithms_added(&self, other: &Self) -> Option<Self> {
        self.joined(other, Self::multiply)
    }

    /// The unit of a difference, as [`logarithms_added`](Self::logarithms_added): the references
    /// divide, so two magnitudes of one reference leave the plain `mag`, a color.
    #[must_use]
    pub fn logarithms_subtracted(&self, other: &Self) -> Option<Self> {
        self.joined(other, Self::divide)
    }

    /// The unit of a value in `self`, a logarithmic unit, times the number `power`: the reference
    /// to that power, `mag(AB2)` for twice a magnitude in `mag(AB)`.
    #[must_use]
    pub fn logarithm_times(&self, power: Exponent) -> Option<Self> {
        match self.reference() {
            None => Some(self.clone()),
            Some(reference) => Some(self.referred_to(&reference.power(power)?)),
        }
    }

    /// The unit without its reference: `mag` for `mag(AB)`, and any other unit itself.
    #[must_use]
    pub fn without_reference(&self) -> Self {
        self.with_reference(None)
    }

    /// What `.to(target)` does to a value in this unit: a multiplication between units of one
    /// kind, an addition too between magnitudes whose references are of one kind, and a logarithm
    /// or a power of ten between a magnitude and a flux.
    ///
    /// # Errors
    ///
    /// [`IncompatibleUnits`] when the two are of different kinds, or their references are.
    pub fn conversion(&self, target: &Self) -> Result<Conversion, IncompatibleUnits> {
        if self.reference() == target.reference()
            && let Ok(factor) = self.conversion_factor(target)
        {
            return Ok(Conversion::scale(factor));
        }
        let (own, wanted) = (self.is_logarithmic(), target.is_logarithmic());
        if !own && !wanted {
            return self.conversion_factor(target).map(Conversion::scale);
        }
        let one = Self::number();
        let ratio = {
            let from = if own { self.reference() } else { Some(self) };
            let to = if wanted {
                target.reference()
            } else {
                Some(target)
            };
            from.unwrap_or(&one).conversion_factor(to.unwrap_or(&one))?
        };
        let (own_scale, wanted_scale) = (self.decomposed().scale(), target.decomposed().scale());
        Ok(match (own, wanted) {
            (true, true) => {
                Conversion::straight(own_scale / wanted_scale, ratio.log10() / wanted_scale)
            }
            (true, false) => Conversion::bent(own_scale, Curve::Power, ratio),
            _ => Conversion::bent(ratio, Curve::Logarithm, 1.0 / wanted_scale),
        })
    }

    /// Whether a logarithmic unit is in this one: itself, or as a factor, `mag / d`.
    fn has_logarithm(&self) -> bool {
        self.reference().is_some()
            || self.decomposed().dimension().exponent(BaseUnit::Dex) != Exponent::ZERO
    }

    /// The logarithmic unit of this one's name counted from `reference`; the plain unit for the
    /// reference one.
    fn referred_to(&self, reference: &Self) -> Self {
        self.with_reference((!reference.is_unscaled_number()).then(|| reference.clone()))
    }

    /// The unit `self` with the references of `self` and `other` joined by `operation`; `other`
    /// when it alone has a reference, as in `AstroPy`: `1 * u.dex + 20 * u.ABmag` is in `mag(AB)`.
    fn joined(&self, other: &Self, operation: fn(&Self, &Self) -> Option<Self>) -> Option<Self> {
        let one = Self::number();
        let reference = operation(
            self.reference().unwrap_or(&one),
            other.reference().unwrap_or(&one),
        )?;
        let (first, second) = match (self.reference(), other.reference()) {
            (None, Some(_)) => (other, self),
            _ => (self, other),
        };
        let own = [first, second]
            .map(Self::without_reference)
            .into_iter()
            .find(Self::takes_reference);
        if reference.is_unscaled_number() {
            return Some(first.without_reference());
        }
        own.map(|plain| plain.referred_to(&reference))
    }
}

#[cfg(test)]
mod tests {
    use super::super::Decomposed;
    use super::*;

    /// A named unit of `scale` times the base units `of` to their powers.
    fn named(symbol: &str, scale: f64, of: &[(BaseUnit, i32)]) -> Unit {
        let dimension = of
            .iter()
            .fold(Dimension::DIMENSIONLESS, |all, &(base, power)| {
                let power = Exponent::whole(power).unwrap();
                all.multiply(&Dimension::base(base).power(power).unwrap())
                    .unwrap()
            });
        Unit::named(symbol, Decomposed::new(scale, dimension).unwrap())
    }

    /// `mag`, `dex`, `dB` and `mmag`.
    fn logarithms() -> [Unit; 4] {
        [("mag", -0.4), ("dex", 1.0), ("dB", 0.1), ("mmag", -0.0004)]
            .map(|(symbol, scale)| named(symbol, scale, &[(BaseUnit::Dex, 1)]))
    }

    /// `Jy` and `AB`, fluxes per frequency, and `ST`, one per wavelength, with `AstroPy`'s scales.
    fn fluxes() -> [Unit; 3] {
        let per_frequency = [(BaseUnit::Kilogram, 1), (BaseUnit::Second, -2)];
        let per_wavelength = [
            (BaseUnit::Kilogram, 1),
            (BaseUnit::Metre, -1),
            (BaseUnit::Second, -3),
        ];
        [
            named("Jy", 1e-26, &per_frequency),
            named("AB", 3.630_780_547_701_002_6e-23, &per_frequency),
            named("ST", 3.630_780_547_701_003e-2, &per_wavelength),
        ]
    }

    /// Only the plain `mag`, `dex` and `dB` take a reference, and only one that is no logarithm.
    #[test]
    fn a_plain_logarithm_takes_a_reference() {
        let [mag, dex, decibel, prefixed] = logarithms();
        let [jansky, ab, _] = fluxes();
        assert_eq!(mag.logarithm_of(&ab).unwrap().to_string(), "mag(AB)");
        assert_eq!(decibel.logarithm_of(&jansky).unwrap().to_string(), "dB(Jy)");
        assert_eq!(mag.logarithm_of(&Unit::number()), Some(mag.clone()));
        assert_eq!(prefixed.logarithm_of(&ab), None);
        assert_eq!(ab.logarithm_of(&jansky), None);
        assert_eq!(mag.logarithm_of(&dex), None);
        let ab_mag = mag.logarithm_of(&ab).unwrap();
        assert_eq!(mag.logarithm_of(&ab_mag), None);
        assert_eq!(ab_mag.logarithm_of(&ab), None);
        assert!(ab_mag.is_logarithmic() && prefixed.is_logarithmic() && !ab.is_logarithmic());
        assert!(!mag.divide(&jansky).unwrap().is_logarithmic());
    }

    /// A sum multiplies the references and a difference divides them; the plain magnitude is left
    /// where they cancel.
    #[test]
    fn references_join_as_astropy_joins_them() {
        let [mag, dex, _, prefixed] = logarithms();
        let [jansky, ab, _] = fluxes();
        let ab_mag = mag.logarithm_of(&ab).unwrap();
        let flux_mag = mag.logarithm_of(&jansky).unwrap();
        let shown = |unit: Option<Unit>| unit.map(|unit| unit.to_string());
        let text = |text: &str| Some(text.to_owned());
        assert_eq!(ab_mag.logarithms_subtracted(&ab_mag), Some(mag.clone()));
        assert_eq!(shown(ab_mag.logarithms_added(&mag)), text("mag(AB)"));
        assert_eq!(shown(mag.logarithms_added(&ab_mag)), text("mag(AB)"));
        assert_eq!(shown(prefixed.logarithms_added(&ab_mag)), text("mag(AB)"));
        // The side that has a reference keeps its function, on the right too (`AstroPy`'s answer).
        assert_eq!(shown(dex.logarithms_added(&ab_mag)), text("mag(AB)"));
        assert_eq!(shown(ab_mag.logarithms_added(&dex)), text("mag(AB)"));
        assert_eq!(
            shown(dex.logarithms_subtracted(&ab_mag)),
            text("mag(1 / AB)")
        );
        assert_eq!(shown(ab_mag.logarithms_added(&ab_mag)), text("mag(AB2)"));
        assert_eq!(
            shown(ab_mag.logarithms_subtracted(&flux_mag)),
            text("mag(AB / Jy)")
        );
        assert_eq!(
            shown(mag.logarithms_subtracted(&ab_mag)),
            text("mag(1 / AB)")
        );
        let half = Exponent::new(1, 2).unwrap();
        assert_eq!(shown(ab_mag.logarithm_times(half)), text("mag(AB(1/2))"));
        assert_eq!(mag.logarithm_times(half), Some(mag.clone()));
        let twice = ab_mag.logarithms_added(&ab_mag).unwrap();
        assert_eq!(twice.logarithm_times(half), Some(ab_mag));
    }

    /// The values `AstroPy` 8.0.3's `.to()` gives, to the last bit but one: 20 AB magnitudes in
    /// janskys and back, in `mag(Jy)`, in `dex(Jy)`, and a color as a ratio.
    #[test]
    fn conversions_give_astropys_values() {
        let [mag, dex, decibel, _] = logarithms();
        let [jansky, ab, st] = fluxes();
        let ab_mag = mag.logarithm_of(&ab).unwrap();
        let close = |found: f64, expected: f64| {
            assert!(
                ((found - expected) / expected).abs() <= 2.0 * f64::EPSILON,
                "{found} {expected}"
            );
        };
        let to_flux = ab_mag.conversion(&jansky).unwrap();
        close(to_flux.apply(20.0), 3.630_780_547_701_003e-5);
        assert_eq!(to_flux.curve(), Curve::Power);
        let to_magnitude = jansky.conversion(&ab_mag).unwrap();
        assert!((to_magnitude.apply(3631.0) - -6.562_228_223_391_705e-5).abs() < 1e-15);
        assert!(!to_magnitude.is_straight());
        let flux_mag = ab_mag
            .conversion(&mag.logarithm_of(&jansky).unwrap())
            .unwrap();
        close(flux_mag.apply(20.0), 11.1);
        assert!(flux_mag.is_straight());
        close(
            ab_mag
                .conversion(&dex.logarithm_of(&jansky).unwrap())
                .unwrap()
                .apply(20.0),
            -4.44,
        );
        let (watt, milliwatt) = (named("W", 1.0, &[]), named("mW", 0.001, &[]));
        let decibels = decibel.logarithm_of(&watt).unwrap();
        close(
            decibels
                .conversion(&decibel.logarithm_of(&milliwatt).unwrap())
                .unwrap()
                .apply(3.0),
            33.0,
        );
        close(
            mag.conversion(&Unit::number()).unwrap().apply(2.0),
            0.158_489_319_246_111_35,
        );
        assert!(ab_mag.conversion(&mag.logarithm_of(&st).unwrap()).is_err());
        assert!(ab_mag.conversion(&mag).is_err() && ab_mag.conversion(&st).is_err());
        assert!(mag.conversion(&jansky).is_err());
        assert!(ab_mag.conversion(&ab_mag).unwrap().is_identity());
        assert_eq!(mag.conversion(&dex), Ok(Conversion::scale(-0.4)));
        assert!(
            ab_mag
                .conversion_factor(&mag.logarithm_of(&jansky).unwrap())
                .is_err()
        );
    }

    /// Zero and negative fluxes give `inf` and NaN, as in `AstroPy`.
    #[test]
    fn a_flux_without_a_logarithm_gives_infinity_or_nan() {
        let [mag, ..] = logarithms();
        let [jansky, ab, _] = fluxes();
        let conversion = jansky.conversion(&mag.logarithm_of(&ab).unwrap()).unwrap();
        assert!(conversion.apply(0.0).is_infinite() && conversion.apply(0.0) > 0.0);
        assert!(conversion.apply(-1.0).is_nan());
    }

    /// No unit multiplies, divides or scales a magnitude with a reference, and no power raises it.
    #[test]
    fn a_magnitude_with_a_reference_makes_no_product() {
        let [mag, ..] = logarithms();
        let [jansky, ab, _] = fluxes();
        let ab_mag = mag.logarithm_of(&ab).unwrap();
        assert_eq!(ab_mag.multiply(&jansky), None);
        assert_eq!(jansky.multiply(&ab_mag), None);
        assert_eq!(ab_mag.divide(&jansky), None);
        assert_eq!(jansky.divide(&ab_mag), None);
        assert_eq!(ab_mag.scaled(2.0), None);
        assert_eq!(ab_mag.power(Exponent::whole(2).unwrap()), None);
        let one = Unit::number();
        assert_eq!(ab_mag.multiply(&one), Some(ab_mag.clone()));
        assert_eq!(one.multiply(&ab_mag), Some(ab_mag.clone()));
        assert_eq!(ab_mag.divide(&one), Some(ab_mag.clone()));
        assert_eq!(ab_mag.power(Exponent::ONE), Some(ab_mag));
    }

    /// Two conversions in a row are one where the second does not bend.
    #[test]
    fn conversions_join() {
        let first = Conversion::straight(2.0, 3.0);
        let second = Conversion::straight(4.0, 5.0);
        assert_eq!(first.then(&second), Some(Conversion::straight(8.0, 17.0)));
        let bent = Conversion::bent(1.0, Curve::Logarithm, -2.5);
        let joined = bent.then(&second).unwrap();
        assert_eq!(
            joined.apply(100.0).to_bits(),
            second.apply(bent.apply(100.0)).to_bits()
        );
        assert_eq!(first.then(&bent), None);
    }
}
