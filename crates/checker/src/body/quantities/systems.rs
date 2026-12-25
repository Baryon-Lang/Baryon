//! A unit in SI or CGS units: `q.si`, `q.cgs` and `q.decompose()` (decision 0078).
//!
//! `q.decompose()` is in base units, `m2 kg / s3`. `q.si` is `AstroPy`'s choice of the simplest
//! SI units, `W`, and this file is the search `AstroPy` makes for it (`Unit.compose`): one named
//! unit alone, or one times a single base unit, and only when neither exists more of them. Among
//! equally short answers the smallest powers win, and base units alone win over a name, so a
//! speed is `m / s` and a pressure `Pa`.
//!
//! `AstroPy` goes through its units in the order of a Python set, which changes from run to
//! run, so for a few units, such as `J / (kg K)`, it prints `Gy / K` one time and `Sv / K` the
//! next. Here the first in the order of [`SI`] and [`CGS`] wins, always.
//!
//! Cost: compile time only, at most a few thousand small products for a unit of four or more
//! base units, and the program pays one multiply.

use types::{BaseUnit, Decomposed, Dimension, Exponent, Unit};

/// A system of units, as `AstroPy`'s modules `si` and `cgs` are.
pub(super) struct System {
    /// What the attribute that converts to it is called.
    name: &'static str,
    /// Its base units, by name: a unit made of these alone wins over one with other names.
    bases: &'static [&'static str],
    /// Every named unit a result may use, the base units among them, each with its scale in
    /// the compiler's base units and their powers.
    units: &'static [Named],
}

/// A named unit: its symbol, its scale, and the base units it reduces to with twice their
/// powers, which are whole for the units of electricity in CGS too.
type Named = (&'static str, f64, &'static [(BaseUnit, i32)]);

use BaseUnit::{Ampere, Candela, Kelvin, Kilogram, Metre, Mole, Radian, Second};

/// `AstroPy`'s SI units that have no prefix: `astropy.units.si`. Of the units of one kind that
/// are not the base one, such as `min` and `h`, none is here, since the base unit always wins.
pub(super) const SI: System = System {
    name: "si",
    bases: &["m", "kg", "s", "A", "K", "mol", "cd", "rad"],
    units: &[
        ("m", 1.0, &[(Metre, 2)]),
        ("kg", 1.0, &[(Kilogram, 2)]),
        ("s", 1.0, &[(Second, 2)]),
        ("A", 1.0, &[(Ampere, 2)]),
        ("K", 1.0, &[(Kelvin, 2)]),
        ("mol", 1.0, &[(Mole, 2)]),
        ("cd", 1.0, &[(Candela, 2)]),
        ("rad", 1.0, &[(Radian, 2)]),
        ("N", 1.0, &[(Kilogram, 2), (Metre, 2), (Second, -4)]),
        ("J", 1.0, &[(Metre, 4), (Kilogram, 2), (Second, -4)]),
        ("Pa", 1.0, &[(Kilogram, 2), (Metre, -2), (Second, -4)]),
        ("W", 1.0, &[(Metre, 4), (Kilogram, 2), (Second, -6)]),
        ("C", 1.0, &[(Ampere, 2), (Second, 2)]),
        (
            "V",
            1.0,
            &[(Metre, 4), (Kilogram, 2), (Ampere, -2), (Second, -6)],
        ),
        (
            "Ohm",
            1.0,
            &[(Metre, 4), (Kilogram, 2), (Ampere, -4), (Second, -6)],
        ),
        (
            "S",
            1.0,
            &[(Second, 6), (Ampere, 4), (Kilogram, -2), (Metre, -4)],
        ),
        (
            "F",
            1.0,
            &[(Second, 8), (Ampere, 4), (Kilogram, -2), (Metre, -4)],
        ),
        (
            "Wb",
            1.0,
            &[(Metre, 4), (Kilogram, 2), (Ampere, -2), (Second, -4)],
        ),
        ("T", 1.0, &[(Kilogram, 2), (Ampere, -2), (Second, -4)]),
        (
            "H",
            1.0,
            &[(Metre, 4), (Kilogram, 2), (Ampere, -4), (Second, -4)],
        ),
        ("lm", 1.0, &[(Radian, 4), (Candela, 2)]),
        ("lx", 1.0, &[(Radian, 4), (Candela, 2), (Metre, -4)]),
        ("kat", 1.0, &[(Mole, 2), (Second, -2)]),
        ("Hz", 1.0, &[(Second, -2)]),
        ("Gy", 1.0, &[(Metre, 4), (Second, -4)]),
    ],
};

/// `AstroPy`'s CGS units: `astropy.units.cgs`. It has no unit of current, so a unit with an
/// ampere in it has no CGS form.
pub(super) const CGS: System = System {
    name: "cgs",
    bases: &["cm", "g", "s", "K", "mol", "cd", "rad"],
    units: &[
        ("cm", 0.01, &[(Metre, 2)]),
        ("g", 0.001, &[(Kilogram, 2)]),
        ("s", 1.0, &[(Second, 2)]),
        ("K", 1.0, &[(Kelvin, 2)]),
        ("mol", 1.0, &[(Mole, 2)]),
        ("cd", 1.0, &[(Candela, 2)]),
        ("rad", 1.0, &[(Radian, 2)]),
        ("sr", 1.0, &[(Radian, 4)]),
        ("Gal", 0.01, &[(Metre, 2), (Second, -4)]),
        (
            "erg",
            1.000_000_000_000_000_1e-7,
            &[(Metre, 4), (Kilogram, 2), (Second, -4)],
        ),
        ("dyn", 1e-5, &[(Kilogram, 2), (Metre, 2), (Second, -4)]),
        ("Ba", 0.1, &[(Kilogram, 2), (Metre, -2), (Second, -4)]),
        ("P", 0.1, &[(Kilogram, 2), (Metre, -2), (Second, -2)]),
        ("St", 1e-4, &[(Metre, 4), (Second, -2)]),
        ("k", 100.0, &[(Metre, -2)]),
        (
            "Fr",
            3.162_277_660_168_379_5e-5,
            &[(Metre, 3), (Kilogram, 1), (Second, -2)],
        ),
        (
            "statA",
            3.162_277_660_168_379_5e-5,
            &[(Metre, 3), (Kilogram, 1), (Second, -4)],
        ),
        (
            "Bi",
            3.162_277_660_168_379_4e-3,
            &[(Kilogram, 1), (Metre, 1), (Second, -2)],
        ),
        (
            "abC",
            3.162_277_660_168_379_4e-3,
            &[(Kilogram, 1), (Metre, 1)],
        ),
    ],
};

/// The system the attribute `name` converts to, `si` or `cgs`; `None` for any other name.
pub(super) fn system(name: &str) -> Option<&'static System> {
    [&SI, &CGS].into_iter().find(|system| system.name == name)
}

/// `unit` in base units with a scale of one, and the factor that converts to it: what
/// `q.decompose()` gives. `None` when a power is out of range.
pub(super) fn decomposed(unit: &Unit) -> Option<Unit> {
    in_bases(&unit.decomposed().dimension())
}

/// The product of base units that `dimension` is.
fn in_bases(dimension: &Dimension) -> Option<Unit> {
    BaseUnit::ALL
        .into_iter()
        .try_fold(Unit::number(), |unit, base| {
            match dimension.exponent(base) {
                Exponent::ZERO => Some(unit),
                power => unit.multiply(&Unit::base(base).power(power)?),
            }
        })
}

/// `unit` as a product of powers of `bases`, each a unit of one base kind such as `u.cm`, with a
/// scale of one, and the factor that converts to it: what `q.decompose(bases=[...])` gives
/// (roadmap 3.35.14). The factor is the product of one for each base, as `AstroPy`'s is, so
/// newtons are 100000 `cm g / s2` where the ratio of the scales is 99999.99999999999.
///
/// # Errors
///
/// The first base unit that none of `bases` measures, or `None` when a power is out of range.
pub(super) fn decomposed_into(
    unit: &Unit,
    bases: &[Unit],
) -> Result<(Unit, f64), Option<BaseUnit>> {
    let dimension = unit.decomposed().dimension();
    let mut product = Unit::number();
    let (mut above, mut below) = (1.0, 1.0);
    for base in BaseUnit::ALL {
        let power = dimension.exponent(base);
        if power == Exponent::ZERO {
            continue;
        }
        let named = (bases.iter())
            .find(|named| named.decomposed().dimension() == Dimension::base(base))
            .ok_or(Some(base))?;
        let raised = named.power(power).ok_or(None)?;
        product = product.multiply(&raised).ok_or(None)?;
        // Each base's factor is raised as a number of at least one, often a whole number, so
        // joules in `km`, `kg` and `h` are 12960000 / 1000000 and not 12.959999999999999.
        let scale = named.decomposed().scale();
        let size = Decomposed::new(scale.max(1.0 / scale), Dimension::DIMENSIONLESS)
            .and_then(|size| {
                size.power(if power.is_positive() {
                    power
                } else {
                    power.negated()
                })
            })
            .ok_or(None)?
            .scale();
        if power.is_positive() == (scale < 1.0) {
            above *= size;
        } else {
            below *= size;
        }
    }
    Ok((product, unit.decomposed().scale() * above / below))
}

/// How many levels of units the search takes off a unit before it leaves the rest in base
/// units: `AstroPy`'s `max_depth`.
const DEPTH: usize = 2;

impl System {
    /// The base units of the system, `u.cgs.bases`.
    pub(super) fn base_units(&self) -> Vec<Unit> {
        (self.units.iter())
            .filter(|(symbol, ..)| self.bases.contains(symbol))
            .filter_map(Self::named)
            .collect()
    }

    /// The unit that `named` describes; `None` when its powers are out of range.
    fn named(&(symbol, scale, powers): &Named) -> Option<Unit> {
        let mut kind = Dimension::DIMENSIONLESS;
        for &(base, twice) in powers {
            let power = Dimension::base(base).power(Exponent::new(twice, 2)?)?;
            kind = kind.multiply(&power)?;
        }
        Some(Unit::named(symbol, Decomposed::new(scale, kind)?))
    }

    /// The simplest unit of the system for the kind of `unit`, with a scale of one; `None` when
    /// it has none, as counts have none in SI and amperes none in CGS.
    pub(super) fn simplest(&self, unit: &Unit) -> Option<Unit> {
        let dimension = unit.decomposed().dimension();
        let named: Vec<Unit> = (self.units.iter())
            .filter_map(Self::named)
            .filter(|named| shares_base(&named.decomposed().dimension(), &dimension))
            .collect();
        let mut found = Self::compositions(&dimension, &named, 0)?;
        found.sort_by(|left, right| {
            let (left, right) = (self.rank(unit, left), self.rank(unit, right));
            left.partial_cmp(&right)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        found.into_iter().next()
    }

    /// What decides between two answers, smallest first: the names that are not base units, then
    /// a scale other than one, a negative sum of powers, the sum of their sizes, and the scale.
    fn rank(&self, unit: &Unit, answer: &Unit) -> (usize, bool, bool, f64, f64) {
        let powers = || {
            answer
                .factors()
                .iter()
                .map(|(_, power)| f64::from(power.numerator()) / f64::from(power.denominator()))
        };
        let others = answer
            .factors()
            .iter()
            .filter(|(name, _)| !self.bases.contains(&name.as_str()));
        let scale = unit.conversion_factor(answer).unwrap_or(1.0);
        (
            others.count(),
            (scale - 1.0).abs() > 4.0 * f64::EPSILON,
            powers().sum::<f64>() < 0.0,
            powers().map(f64::abs).sum(),
            scale.abs(),
        )
    }

    /// The products of the units `named` that have the kind `dimension`, the shortest `AstroPy`
    /// finds, `depth` levels into its search. `None` when there is none.
    fn compositions(dimension: &Dimension, named: &[Unit], depth: usize) -> Option<Vec<Unit>> {
        let bases = in_bases(dimension)?;
        if depth >= DEPTH {
            return Some(vec![bases]);
        }
        let mut found = Vec::new();
        if dimension.is_dimensionless() {
            found.push(bases.clone());
        }
        let mut partial: Vec<(Dimension, Unit)> = Vec::new();
        for unit in named {
            let Some((rest, unit)) = without(dimension, unit) else {
                continue;
            };
            let whole = in_bases(&rest)?.multiply(&unit)?;
            if count(&rest) <= 1 && made_of(&whole, named) {
                add(&mut found, whole);
            } else {
                partial.push((rest, unit));
            }
        }
        if !found.is_empty() {
            return Some(found);
        }
        partial.sort_by_key(|(rest, _)| count(rest));
        let mut results: Vec<(usize, Unit, Unit)> = Vec::new();
        for (rest, unit) in partial {
            for part in (Self::compositions(&rest, named, depth + 1)).unwrap_or_default() {
                results.push((part.factors().len(), part, unit.clone()));
            }
        }
        let fewest = results.iter().map(|&(length, ..)| length).min()?;
        for (length, part, unit) in results {
            let whole = part.multiply(&unit)?;
            if length == fewest && made_of(&whole, named) {
                add(&mut found, whole);
            }
        }
        if found.is_empty() && made_of(&bases, named) {
            found.push(bases);
        }
        (!found.is_empty()).then_some(found)
    }
}

/// `dimension` divided by `unit`, with the unit it was divided by: a unit of one base unit,
/// such as `m`, is raised to the power that base has in `dimension` first.
fn without(dimension: &Dimension, unit: &Unit) -> Option<(Dimension, Unit)> {
    let kind = unit.decomposed().dimension();
    for base in BaseUnit::ALL {
        let power = dimension.exponent(base);
        if power != Exponent::ZERO && kind == Dimension::base(base) {
            return Some((dimension.divide(&kind.power(power)?)?, unit.power(power)?));
        }
    }
    Some((dimension.divide(&kind)?, unit.clone()))
}

/// Whether every name in `unit` is one of `named`: `AstroPy` looks only among the units that
/// share a base unit with the one it writes, so a unit without an ampere is never
/// `F / A2`.
fn made_of(unit: &Unit, named: &[Unit]) -> bool {
    (unit.factors().iter()).all(|(name, _)| named.iter().any(|known| known.factors()[0].0 == *name))
}

/// How many base units `dimension` has.
fn count(dimension: &Dimension) -> usize {
    (BaseUnit::ALL.into_iter())
        .filter(|&base| dimension.exponent(base) != Exponent::ZERO)
        .count()
}

/// Whether the two have a base unit in common, or either has none.
fn shares_base(left: &Dimension, right: &Dimension) -> bool {
    BaseUnit::ALL
        .into_iter()
        .any(|base| left.exponent(base) != Exponent::ZERO && right.exponent(base) != Exponent::ZERO)
}

/// Adds `unit` to `found` unless it is there.
fn add(found: &mut Vec<Unit>, unit: Unit) {
    if !found.iter().any(|other| other.factors() == unit.factors()) {
        found.push(unit);
    }
}
