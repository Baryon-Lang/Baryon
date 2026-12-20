//! Each formatting function against what Python writes for the same value and specification.

use super::{FormatSpec, boolean, float, signed, text};

/// What Python 3 writes for `format(value, spec)` across integers, `bool`s, floats, text and
/// complex numbers.
const PYTHON: &str = include_str!("python.tsv");

/// The [`FormatSpec`] of `text`, a specification the compiler would accept: a small parser for the
/// tests, since the runtime gets specifications already parsed.
fn spec(text: &str) -> FormatSpec {
    let characters: Vec<char> = text.chars().collect();
    let mut spec = FormatSpec::DEFAULT;
    let mut at = 0;
    let is_align = |character: Option<&char>| matches!(character, Some('<' | '>' | '^' | '='));
    if is_align(characters.get(1)) {
        spec.fill = u32::from(characters[0]);
        spec.align = characters[1] as u8;
        at = 2;
    } else if is_align(characters.first()) {
        spec.align = characters[0] as u8;
        at = 1;
    }
    if let Some(&sign @ ('+' | '-' | ' ')) = characters.get(at) {
        spec.sign = sign as u8;
        at += 1;
    }
    if characters.get(at) == Some(&'#') {
        spec.alternate = 1;
        at += 1;
    }
    if characters.get(at) == Some(&'0') {
        spec.zero = 1;
        if !is_align(characters.get(1)) {
            spec.fill = u32::from(b'0');
        }
        at += 1;
    }
    let number = |at: &mut usize| {
        let start = *at;
        while characters.get(*at).is_some_and(char::is_ascii_digit) {
            *at += 1;
        }
        let digits: String = characters[start..*at].iter().collect();
        digits.parse::<i64>().unwrap_or(-1)
    };
    spec.width = number(&mut at);
    if let Some(&separator @ (',' | '_')) = characters.get(at) {
        spec.grouping = separator as u8;
        at += 1;
    }
    if characters.get(at) == Some(&'.') {
        at += 1;
        spec.precision = number(&mut at);
    }
    if let Some(&letter) = characters.get(at) {
        spec.presentation = letter as u8;
        at += 1;
    }
    assert_eq!(
        at,
        characters.len(),
        "the test parser does not read `{text}`"
    );
    spec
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
