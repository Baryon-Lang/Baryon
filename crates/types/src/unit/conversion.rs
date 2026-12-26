//! How a value in one unit becomes a value in another: a [`Conversion`].

/// What turns a value in one unit into the same value in another, worked out when the program is
/// compiled (decisions 0078 and 0119): `offset + factor * curve(before * x)`.
///
/// Between two units of one kind it is one multiplication, and between two magnitudes with
/// references of one kind an addition too. Only `.to()` between a flux and a magnitude bends, by a
/// [`Curve`].
///
/// ```
/// use types::Conversion;
///
/// // Kilometres to metres, and then to centimetres.
/// let metres = Conversion::scale(1000.0);
/// assert_eq!(metres.apply(2.5), 2500.0);
/// assert_eq!(metres.then(&Conversion::scale(100.0)), Some(Conversion::scale(100_000.0)));
/// assert!(Conversion::scale(1.0).is_identity());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub struct Conversion {
    /// The bits of the number the value is multiplied by before the curve; one without a curve.
    before: u64,
    /// What the product goes through.
    curve: Curve,
    /// The bits of the number the result of the curve is multiplied by.
    factor: u64,
    /// The bits of the number added at the end.
    offset: u64,
}

/// What a [`Conversion`] puts a value through between its two multiplications.
///
/// ```
/// use types::Curve;
///
/// assert_eq!(Curve::Logarithm.apply(1000.0), 3.0);
/// assert_eq!(Curve::Power.apply(3.0), 1000.0);
/// assert_eq!(Curve::Straight.apply(3.0), 3.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum Curve {
    /// Nothing: the value itself.
    Straight,
    /// The base-10 logarithm, from a flux to its magnitude.
    Logarithm,
    /// Ten to the value, from a magnitude to its flux.
    Power,
}

impl Curve {
    /// The curve at `value`.
    #[must_use]
    pub fn apply(self, value: f64) -> f64 {
        match self {
            Self::Straight => value,
            Self::Logarithm => value.log10(),
            Self::Power => 10.0_f64.powf(value),
        }
    }
}

impl Conversion {
    /// The conversion that multiplies by `factor`.
    #[must_use]
    pub fn scale(factor: f64) -> Self {
        Self::straight(factor, 0.0)
    }

    /// The conversion that multiplies by `factor` and adds `offset`.
    pub(super) fn straight(factor: f64, offset: f64) -> Self {
        Self {
            before: 1.0_f64.to_bits(),
            curve: Curve::Straight,
            factor: factor.to_bits(),
            // Minus zero adds nothing either, and two conversions that do the same are equal.
            offset: if offset == 0.0 { 0.0 } else { offset }.to_bits(),
        }
    }

    /// The conversion that multiplies by `before`, goes through `curve` and multiplies by
    /// `factor`.
    pub(super) fn bent(before: f64, curve: Curve, factor: f64) -> Self {
        Self {
            before: before.to_bits(),
            curve,
            factor: factor.to_bits(),
            offset: 0.0_f64.to_bits(),
        }
    }

    /// The number the value is multiplied by before the curve.
    #[must_use]
    pub fn before(&self) -> f64 {
        f64::from_bits(self.before)
    }

    /// What the value goes through.
    #[must_use]
    pub fn curve(&self) -> Curve {
        self.curve
    }

    /// The number the result of the curve is multiplied by.
    #[must_use]
    pub fn factor(&self) -> f64 {
        f64::from_bits(self.factor)
    }

    /// The number added at the end.
    #[must_use]
    pub fn offset(&self) -> f64 {
        f64::from_bits(self.offset)
    }

    /// Whether the conversion is at most a multiplication and an addition, which a program gets
    /// without asking where a unit is named. A curve needs `.to()` (decision 0119, rule 6).
    #[must_use]
    pub fn is_straight(&self) -> bool {
        self.curve == Curve::Straight
    }

    /// Whether the conversion leaves every value as it is.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        *self == Self::scale(1.0)
    }

    /// This conversion and then `next`, as one. `None` when `next` bends, which would take two
    /// curves or a curve of a sum; a program writes that as two calls of `.to()`.
    #[must_use]
    pub fn then(&self, next: &Self) -> Option<Self> {
        if !next.is_straight() {
            return None;
        }
        let mut both = *self;
        both.factor = (self.factor() * next.factor()).to_bits();
        let offset = if self.offset == 0.0_f64.to_bits() {
            next.offset()
        } else {
            self.offset() * next.factor() + next.offset()
        };
        both.offset = offset.to_bits();
        Some(both)
    }

    /// The value `value` becomes.
    #[must_use]
    pub fn apply(&self, value: f64) -> f64 {
        let bent = match self.curve {
            Curve::Straight => value,
            curve => curve.apply(value * self.before()),
        };
        let scaled = bent * self.factor();
        if self.offset == 0.0_f64.to_bits() {
            scaled
        } else {
            scaled + self.offset()
        }
    }
}
