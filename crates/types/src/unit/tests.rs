//! Tests of the unit arithmetic, most of them against values recorded from `AstroPy`.

use super::{BaseUnit, Decomposed, Dimension, Exponent, IncompatibleUnits, Unit};
use std::collections::HashMap;

/// The recorded values: see `tests/fixtures/units/README.md`.
const RECORDED: &str = include_str!("../../tests/fixtures/units/astropy_units.txt");

/// How far a computed scale may sit from `AstroPy`'s, in rounding steps (units in the last
/// place). `AstroPy` multiplies a composite unit's scales in the order its definitions nest,
/// and this module multiplies two already-decomposed scales, so the last digit can differ.
const STEPS: f64 = 4.0;

/// A dimension written as the fixture writes it: `m:2 s:-1`, or `-` for a plain number.
fn parse_dimension(text: &str) -> Dimension {
    let mut dimension = Dimension::DIMENSIONLESS;
    if text == "-" {
        return dimension;
    }
    for part in text.split(' ') {
        let (symbol, power) = part.split_once(':').unwrap();
        let unit = Dimension::base(BaseUnit::from_symbol(symbol).unwrap());
        dimension = dimension
            .multiply(&unit.power(parse_exponent(power)).unwrap())
            .unwrap();
    }
    dimension
}

/// A power written as `2`, `-1` or `1/2`.
fn parse_exponent(text: &str) -> Exponent {
    match text.split_once('/') {
        Some((numerator, denominator)) => {
            Exponent::new(numerator.parse().unwrap(), denominator.parse().unwrap()).unwrap()
        }
        None => Exponent::whole(text.parse().unwrap()).unwrap(),
    }
}

/// Whether two scales agree within [`STEPS`] rounding steps of the larger.
fn close(computed: f64, expected: f64) -> bool {
    (computed - expected).abs() <= STEPS * f64::EPSILON * computed.abs().max(expected.abs())
}

/// A scale, a dimension and `AstroPy`'s text for the dimension: `1000.0 m:1 | m`.
fn parse_result(fields: &[&str]) -> (f64, Dimension, Option<String>) {
    let scale = fields[0].parse().unwrap();
    let rest = fields[1..].join(" ");
    let (dimension, shown) = match rest.split_once(" | ") {
        Some((dimension, shown)) => (dimension.to_owned(), Some(shown.to_owned())),
        None => (rest, None),
    };
    (scale, parse_dimension(&dimension), shown)
}

/// The fixture's named units, then every other line split into fields.
fn recorded() -> (HashMap<String, Decomposed>, Vec<Vec<String>>) {
    let mut units = HashMap::new();
    let mut checks = Vec::new();
    for line in RECORDED.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split(' ').collect();
        if fields[0] == "unit" {
            let (scale, dimension, _) = parse_result(&fields[2..]);
            units.insert(
                fields[1].to_owned(),
                Decomposed::new(scale, dimension).unwrap(),
            );
        } else {
            checks.push(fields.iter().map(|&field| field.to_owned()).collect());
        }
    }
    (units, checks)
}

#[test]
fn products_quotients_and_powers_match_astropy() {
    let (units, checks) = recorded();
    let mut counted = 0;
    for check in checks.iter().filter(|check| check[0] != "to") {
        let fields: Vec<&str> = check.iter().map(String::as_str).collect();
        let left = units[fields[1]];
        let result = match fields[0] {
            "mul" => left.multiply(&units[fields[2]]),
            "div" => left.divide(&units[fields[2]]),
            "pow" => left.power(parse_exponent(fields[2])),
            other => panic!("unknown line kind {other}"),
        }
        .unwrap();
        let (scale, dimension, shown) = parse_result(&fields[3..]);
        assert_eq!(result.dimension(), dimension, "{}", check.join(" "));
        assert!(
            close(result.scale(), scale),
            "{}: computed {}",
            check.join(" "),
            result.scale()
        );
        let shown = shown.unwrap();
        let expected = if shown == "-" { "" } else { shown.as_str() };
        assert_eq!(dimension.to_string(), expected, "{}", check.join(" "));
        counted += 1;
    }
    assert!(counted > 1000, "only {counted} recorded operations");
}

#[test]
fn conversion_factors_match_astropy() {
    let (units, checks) = recorded();
    let mut counted = 0;
    for check in checks.iter().filter(|check| check[0] == "to") {
        let factor = units[&check[1]]
            .conversion_factor(&units[&check[2]])
            .unwrap();
        let expected: f64 = check[3].parse().unwrap();
        assert!(
            close(factor, expected),
            "{}: computed {factor}",
            check.join(" ")
        );
        counted += 1;
    }
    assert!(counted >= 500, "only {counted} recorded conversions");
}

#[test]
fn every_base_unit_has_its_astropy_symbol() {
    for (index, unit) in BaseUnit::ALL.into_iter().enumerate() {
        assert_eq!(unit.index(), index);
        assert_eq!(BaseUnit::from_symbol(unit.symbol()), Some(unit));
    }
    assert_eq!(BaseUnit::from_symbol("km"), None);
}

#[test]
fn a_scale_next_to_one_is_one_and_a_bad_scale_makes_no_unit() {
    let metre = Dimension::base(BaseUnit::Metre);
    let next = Decomposed::new(1.0 + 2.0 * f64::EPSILON, metre).unwrap();
    assert_eq!(next.scale().to_bits(), 1.0_f64.to_bits());
    assert!(
        Decomposed::new(1.0 + 8.0 * f64::EPSILON, metre)
            .unwrap()
            .scale()
            > 1.0
    );
    for scale in [0.0, -0.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert!(Decomposed::new(scale, metre).is_none(), "{scale}");
    }
}

/// `AstroPy`'s magnitude is `-0.4 dex`, a negative scale (card 179): it converts to and from the
/// dex by `AstroPy`'s factors, its whole powers are units, and a fractional power of it, which
/// has no real value, is not.
#[test]
fn a_negative_scale_is_a_unit() {
    let dex = Decomposed::new(1.0, Dimension::base(BaseUnit::Dex)).unwrap();
    let magnitude = Decomposed::new(-0.4, dex.dimension()).unwrap();
    assert_eq!(magnitude.scale().to_bits(), (-0.4_f64).to_bits());
    assert_eq!(magnitude.conversion_factor(&dex), Ok(-0.4));
    assert_eq!(dex.conversion_factor(&magnitude), Ok(-2.5));
    let squared = magnitude.power(Exponent::whole(2).unwrap()).unwrap();
    assert_eq!(squared.scale().to_bits(), (0.4_f64 * 0.4).to_bits());
    assert!(magnitude.power(Exponent::new(1, 2).unwrap()).is_none());
    assert_eq!(magnitude.to_string(), "-0.4 dex");
}

/// A fractional power of a unit made of negative scales is a unit when the signs cancel, as
/// in `(mag / mmag) ** 0.5`, whose scale is the square root of 1,000 (roadmap 1.9.1113,
/// Neon's issue #1531), and is not when they do not, as in `mag ** 0.5`.
#[test]
fn negative_scales_whose_signs_cancel_take_fractional_powers() {
    let dex = Decomposed::new(1.0, Dimension::base(BaseUnit::Dex)).unwrap();
    let magnitude = Unit::named("mag", Decomposed::new(-0.4, dex.dimension()).unwrap());
    let millimagnitude = Unit::named("mmag", Decomposed::new(-0.0004, dex.dimension()).unwrap());
    let half = Exponent::new(1, 2).unwrap();
    let root = magnitude
        .divide(&millimagnitude)
        .unwrap()
        .power(half)
        .unwrap();
    let plain = Decomposed::new(1.0, Dimension::DIMENSIONLESS).unwrap();
    assert_eq!(
        root.decomposed().conversion_factor(&plain),
        Ok(31.622_776_601_683_793)
    );
    assert!(magnitude.power(half).is_none());
}

#[test]
fn a_ratio_of_one_kind_is_a_plain_number() {
    let metre = Decomposed::new(1.0, Dimension::base(BaseUnit::Metre)).unwrap();
    let kilometre = Decomposed::new(1000.0, metre.dimension()).unwrap();
    let ratio = kilometre.divide(&metre).unwrap();
    assert!(ratio.dimension().is_dimensionless());
    assert_eq!(ratio.to_string(), "1000");
    let plain = Decomposed::new(1.0, Dimension::DIMENSIONLESS).unwrap();
    assert_eq!(plain.to_string(), "1");
    assert_eq!(
        ratio.conversion_factor(&metre),
        Err(IncompatibleUnits {
            from: Dimension::DIMENSIONLESS,
            to: metre.dimension()
        })
    );
    assert_eq!(
        ratio.conversion_factor(&metre).unwrap_err().to_string(),
        "cannot convert a plain number to m: they are different kinds of unit"
    );
}

#[test]
fn exponents_stay_in_lowest_terms_and_refuse_overflow() {
    let third = Exponent::new(-2, -6).unwrap();
    assert_eq!((third.numerator(), third.denominator()), (1, 3));
    assert_eq!(Exponent::new(3, -6).unwrap().to_string(), "-1/2");
    assert!(Exponent::new(-128, 1).is_none());
    assert!(Exponent::new(i32::MIN, 1).is_none());
    assert!(Exponent::whole(128).is_none());
    let big = Exponent::whole(127).unwrap();
    assert_eq!(big.negated(), Exponent::whole(-127).unwrap());
    assert!(big.checked_add(Exponent::ONE).is_none());
    assert!(big.checked_mul(Exponent::whole(2).unwrap()).is_none());
    assert!(Exponent::new(1, 2).unwrap() < Exponent::ONE);
    assert!(Exponent::whole(-1).unwrap() < Exponent::ZERO);
    assert_eq!(Exponent::new(4, 2).unwrap().as_suffix(), "2");
    assert_eq!(Exponent::ONE.as_suffix(), "");
}

#[test]
fn a_dimension_power_that_overflows_is_refused() {
    let metre = Dimension::base(BaseUnit::Metre);
    let huge = metre.power(Exponent::whole(127).unwrap()).unwrap();
    assert!(huge.multiply(&metre).is_none());
    assert!(huge.power(Exponent::whole(2).unwrap()).is_none());
    assert_eq!(huge.divide(&huge), Some(Dimension::DIMENSIONLESS));
}

/// A written unit's scale in base units is the one `AstroPy` 8.0.3 computes, to the last bit:
/// each named unit's scale raised to its power, the highest power first, so `AU / km` is
/// `1.495978707e11 * 1000.0 ** -1`, one step above `1.495978707e11 / 1000.0` (roadmap
/// 1.9.454). The expected values were printed by `repr(unit.decompose().scale)`.
#[test]
fn written_units_decompose_to_astropys_scale_exactly() {
    use super::Unit;
    let length = Dimension::base(BaseUnit::Metre);
    let time = Dimension::base(BaseUnit::Second);
    let named = |symbol: &str, scale: f64, dimension| {
        Unit::named(symbol, Decomposed::new(scale, dimension).unwrap())
    };
    let s = Unit::base(BaseUnit::Second);
    let km = named("km", 1000.0, length);
    let cm = named("cm", 0.01, length);
    let au = named("AU", 1.495_978_707e11, length);
    let pc = named("pc", 3.085_677_581_491_367e16, length);
    let kpc = Unit::named("kpc", pc.scaled(1000.0).unwrap().decomposed());
    let yr = named("yr", 31_557_600.0, time);
    let myr = Unit::named("Myr", yr.scaled(1.0e6).unwrap().decomposed());
    let square = Exponent::whole(2).unwrap();
    let cases = [
        (au.divide(&km), 149_597_870.700_000_02),
        (
            au.multiply(&s).and_then(|unit| unit.divide(&km)),
            149_597_870.700_000_02,
        ),
        (
            km.divide(&s).and_then(|speed| au.divide(&speed)),
            149_597_870.700_000_02,
        ),
        (km.divide(&au), 6.684_587_122_268_445e-9),
        (pc.divide(&km), 30_856_775_814_913.67),
        (kpc.divide(&myr), 977_792.221_680_789_1),
        (
            km.power(square).and_then(|area| area.divide(&au)),
            6.684_587_122_268_445e-6,
        ),
        (Unit::number().divide(&au), 6.684_587_122_268_445e-12),
        (cm.divide(&km), 1e-5),
    ];
    for (index, (unit, expected)) in cases.into_iter().enumerate() {
        let scale = unit.unwrap().decomposed().scale();
        assert_eq!(
            scale.to_bits(),
            f64::to_bits(expected),
            "case {index}: {scale}"
        );
    }
}
