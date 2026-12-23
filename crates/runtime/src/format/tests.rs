//! Each formatting function against what Python writes for the same value and specification.

use super::{FormatSpec, boolean, float, signed, text};

/// What Python 3 writes for `format(value, spec)` across integers, `bool`s, floats, text and
/// complex numbers.
const PYTHON: &str = include_str!("python.tsv");

/// The [`FormatSpec`] of `text`, a specification the compiler would accept.
fn spec(text: &str) -> FormatSpec {
    super::parsing::parts(text).unwrap()
}

/// A specification made as the program ran is refused with the compiler's messages.
#[test]
fn a_bad_specification_says_what_is_wrong() {
    use super::parsing::{Class, parse};
    for (written, class, message) in [
        ("5>>", Class::Integer, "`5>>` is not a format specification"),
        (".f", Class::Float, "`.f` is not a format specification"),
        ("5q", Class::Float, "`5q` is not a format specification"),
        (
            "99999999999",
            Class::Text,
            "`99999999999` is not a format specification",
        ),
        ("n", Class::Integer, "format code `n` is not supported yet"),
        ("z.1f", Class::Float, "the `z` flag is not supported yet"),
        ("d", Class::Text, "format code `d` cannot format a `str`"),
        ("+5", Class::Text, "a sign cannot format a `str`"),
        ("=5", Class::Text, "`=` alignment cannot format a `str`"),
        ("#", Class::Text, "`#` cannot format a `str`"),
        ("_", Class::Text, "the grouping `_` cannot format a `str`"),
        ("s", Class::Bool, "format code `s` cannot format a `bool`"),
        (".2", Class::Integer, "a precision cannot format an integer"),
        (
            ",x",
            Class::Integer,
            "the grouping `,` with format code `x` cannot format an integer",
        ),
        ("d", Class::Float, "format code `d` cannot format a float"),
        (
            "%",
            Class::Complex,
            "format code `%` cannot format a complex number",
        ),
        (
            "05",
            Class::Complex,
            "zero padding `0` cannot format a complex number",
        ),
    ] {
        assert_eq!(parse(written, class), Err(message.to_owned()), "{written}");
    }
}

#[test]
fn every_value_formats_as_python_formats_it() {
    let mut failures = Vec::new();
    for line in PYTHON.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [kind, value, specification, expected] = fields[..] else {
            panic!("a malformed case: {line}");
        };
        let spec = spec(specification);
        let written = match kind {
            "signed" => signed(value.parse().unwrap(), &spec),
            "unsigned" => super::unsigned(value.parse().unwrap(), &spec),
            "bool" => boolean(value == "true", &spec),
            "float" => float(value.parse().unwrap(), false, &spec),
            "text" => text(value, &spec),
            "complex" => {
                let (real, imaginary) = value.split_once(',').unwrap();
                super::complex(
                    real.parse().unwrap(),
                    imaginary.parse().unwrap(),
                    false,
                    &spec,
                )
            }
            _ => panic!("an unknown kind: {kind}"),
        };
        if written != expected {
            failures.push(format!(
                "{kind} {value} `{specification}`: {written:?}, Python {expected:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn an_f32_keeps_its_own_shortest_digits() {
    assert_eq!(float(f64::from(0.1_f32), true, &FormatSpec::DEFAULT), "0.1");
    assert_eq!(
        float(f64::from(0.1_f32), false, &FormatSpec::DEFAULT),
        "0.10000000149011612"
    );
    let (real, imaginary) = (f64::from(0.1_f32), f64::from(0.2_f32));
    let written = super::complex(real, imaginary, true, &FormatSpec::DEFAULT);
    assert_eq!(written, "(0.1+0.2j)");
}

/// A precision past the 65535 Rust's formatting takes is written as Python writes it, the exact
/// digits and then zeros (roadmap 1.9.921, Neon's issue #1266): it panicked in a runtime function
/// that cannot unwind, which ended the program.
#[test]
fn a_precision_past_65535_writes_zeros_after_the_exact_digits() {
    let zeros = |count: usize| "0".repeat(count);
    assert_eq!(
        float(1.5, false, &spec(".65536e")),
        format!("1.5{}e+00", zeros(65535))
    );
    assert_eq!(
        float(1.5, false, &spec(".65536%")),
        format!("150.{}%", zeros(65536))
    );
    assert_eq!(float(1.5, false, &spec(".65537g")), "1.5");
    assert_eq!(float(1.5, false, &spec(".65537")), "1.5");
    assert_eq!(
        float(0.001, false, &spec(".65535g")),
        "0.001000000000000000020816681711721685132943093776702880859375"
    );
    let tiny = float(5e-324, false, &spec(".70000f"));
    assert_eq!(tiny.len(), 70002);
    assert!(tiny.starts_with("0.000") && tiny.ends_with(&zeros(68000)));
    assert_eq!(
        super::complex(1.0, 2.0, false, &spec(".65536f")),
        format!("1.{0}+2.{0}j", zeros(65536))
    );
}

/// Zero padding is counted, not grown a zero at a time (roadmap 1.9.922, Neon's issue #1267):
/// a width of a million took seconds and gigabytes. A separator never leads, so a grouped
/// number can come out one longer than the width, as in Python.
#[test]
fn zero_padding_fills_the_width_at_once() {
    let padded = signed(1, &spec("01000000d"));
    assert_eq!(padded.len(), 1_000_000);
    assert!(padded.starts_with("0000") && padded.ends_with("01"));
    let grouped = signed(1, &spec("0100000,d"));
    assert_eq!(grouped.len(), 100_001);
    assert!(grouped.starts_with("0,000") && grouped.ends_with(",001"));
    assert_eq!(float(1.5, false, &spec("01000000f")).len(), 1_000_000);
    assert_eq!(signed(-1, &spec("010,d")), "-0,000,001");
    assert_eq!(signed(1, &spec("04,d")), "0,001");
    assert_eq!(signed(1, &spec("05,d")), "0,001");
    assert_eq!(signed(255, &spec("#012_x")), "0x0_0000_00ff");
}

/// A specification whose width and precision the program computed means what its text with those
/// numbers in it means, and one that is no specification as text is refused.
#[test]
fn computed_numbers_mean_what_their_text_means() {
    use super::parsing::{Class, filled, parse};
    let numbers = [i64::MIN, -70_000, -5, 0, 1, 9, 70_000, i64::MAX];
    for (before, after) in [
        ("", ""),
        ("0", "f"),
        ("*>", ",.2f"),
        ("+", "e"),
        ("<", "g"),
        ("#", ""),
    ] {
        for number in numbers {
            let text = format!("{before}{number}{after}");
            let mut spec = spec(&format!("{before}7{after}"));
            spec.width = number;
            let result = filled(&mut spec, (true, false), Class::Float);
            match parse(&text, Class::Float) {
                Ok(read) => {
                    assert!(result.is_ok(), "{text}");
                    assert_eq!(float(1.5, false, &spec), float(1.5, false, &read), "{text}");
                }
                Err(_) => assert!(result.is_err(), "{text}"),
            }
        }
    }
    for number in numbers {
        let mut spec = spec(".7f");
        spec.precision = number;
        let result = filled(&mut spec, (false, true), Class::Float);
        assert_eq!(
            result.is_ok(),
            parse(&format!(".{number}f"), Class::Float).is_ok()
        );
    }
}
