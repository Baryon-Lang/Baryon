//! Tests of [`super`]: what a unit's text says, and what is refused.

use super::{TextError, number_and_unit, unit_of_text};
use types::{BaseUnit, Decomposed, Dimension, Unit};

/// The unit `text` writes, as text, where the only names are `m`, `s`, `kg` and `mag`.
fn read(text: &str) -> Result<String, TextError> {
    let mut named = |name: &str| match name {
        "m" => Some(Unit::base(BaseUnit::Metre)),
        "s" => Some(Unit::base(BaseUnit::Second)),
        "kg" => Some(Unit::base(BaseUnit::Kilogram)),
        "mag" => {
            let kind = Dimension::base(BaseUnit::Dex);
            Some(Unit::named("mag", Decomposed::new(-0.4, kind)?))
        }
        _ => None,
    };
    unit_of_text(text, &mut named).map(|unit| unit.to_string())
}

#[test]
fn products_powers_and_divisions_are_read() {
    for (text, unit) in [
        ("m", "m"),
        ("m/s", "m / s"),
        ("m s-1", "m / s"),
        ("kg / (m s2)", "kg / (m s2)"),
        ("kg / m s2", "kg / (m s2)"),
        ("kg/m/s**2", "kg / (m s2)"),
        ("m^2.kg*s(-1)", "m2 kg / s"),
        ("s(1/2)", "s(1/2)"),
        ("s(-0.5)", "1 / s(1/2)"),
        ("/ s", "1 / s"),
        (" ( m  s ) ", "m s"),
        ("m / m", ""),
    ] {
        assert_eq!(read(text).as_deref(), Ok(unit), "{text}");
    }
}

#[test]
fn a_number_in_front_is_the_scale() {
    for (text, unit) in [
        ("1000 m", "1000 m"),
        ("1e-3 m", "0.001 m"),
        ("10**-3 m", "0.001 m"),
        ("10-3 m", "0.001 m"),
        ("10(-3) m", "0.001 m"),
        ("10^3 * m", "1000 m"),
        ("3 10**8 m / s", "300000000 m / s"),
        ("2.5 / s", "2.5 1 / s"),
        ("1", ""),
    ] {
        assert_eq!(read(text).as_deref(), Ok(unit), "{text}");
    }
}

#[test]
fn functions_take_a_whole_unit() {
    for (text, unit) in [
        ("mag(m)", "mag(m)"),
        ("mag (kg/m/s)", "mag(kg / (m s))"),
        ("mag(1e-3 m)", "mag(0.001 m)"),
        ("mag(/ s)", "mag(1 / s)"),
        ("mag(1)", "mag"),
        ("sqrt(m2 / s)", "m / s(1/2)"),
        ("kg / sqrt(s)", "kg / s(1/2)"),
    ] {
        assert_eq!(read(text).as_deref(), Ok(unit), "{text}");
    }
}

#[test]
fn text_that_is_no_unit_says_why() {
    for text in [
        "", "m /", "* m", "(m", "m)", "m (s)", "(m/s)", "(m s)2", "2**3 m", "m**", "m 2 3",
        "/ m s", "3 *", "10 (m s)",
    ] {
        assert_eq!(read(text), Err(TextError::Syntax), "{text}");
    }
    assert_eq!(read("-m"), Err(TextError::Character('-')));
    assert_eq!(read("m, s"), Err(TextError::Character(',')));
    assert_eq!(read("km"), Err(TextError::Name("km".to_owned())));
    assert_eq!(read("log(m)"), Err(TextError::Function("log".to_owned())));
    for text in [
        "mag(m) / s",
        "s mag(m)",
        "2 mag(m)",
        "mag(mag)",
        "mag(mag(m))",
        "sqrt(mag(m))",
    ] {
        assert_eq!(read(text), Err(TextError::Logarithm), "{text}");
    }
    for text in [
        "mag()",
        "mag(m",
        "mag(m)2",
        "mag((m / s))",
        "sqrt()",
        "mag m)",
    ] {
        assert_eq!(read(text), Err(TextError::Syntax), "{text}");
    }
    assert_eq!(read("m200"), Err(TextError::Range));
    assert_eq!(read("0 m"), Err(TextError::Range));
    let deep = "(".repeat(100_000);
    assert_eq!(read(&deep), Err(TextError::Syntax));
    assert_eq!(read(&"sqrt(".repeat(100_000)), Err(TextError::Syntax));
}

#[test]
fn a_number_is_split_from_its_unit() {
    assert_eq!(number_and_unit("3 m/s"), Some((3.0, "m/s")));
    assert_eq!(number_and_unit(" -1.5e3m "), Some((-1500.0, "m")));
    assert_eq!(number_and_unit("2.eV"), Some((2.0, "eV")));
    assert_eq!(number_and_unit("7"), Some((7.0, "")));
    assert_eq!(number_and_unit("km"), None);
    assert_eq!(number_and_unit("1-2 m"), None);
}
