//! Reading a number from text for `int(text)` and `float(text)` (decision 0037), as Python's
//! `int` and `float` read it, with Python's message for text that is not a number.
//!
//! These functions are safe Rust over `&str`; `abi::numbers` turns compiled code's pointers into
//! `&str`s, calls these, and writes a failure as a raised `ValueError`. Each reads the text once,
//! and allocates only to take out underscores or to write a message.

use std::borrow::Cow;

use crate::print::quoted;

/// The digits of `text` with Python's underscores taken out, or `None` when an underscore is not
/// between two digits, as Python's `int` and `float` require (PEP 515): `1_000` is a thousand,
/// `_1`, `1_` and `1__0` are not numbers.
///
/// Text without an underscore, which is nearly all text, is given back as it is, borrowed, so
/// reading a number allocates nothing: a CSV file of ten million rows reads each cell through
/// here (roadmap 3.14.4.3).
fn without_underscores(text: &str) -> Option<Cow<'_, str>> {
    let bytes = text.as_bytes();
    if !bytes.contains(&b'_') {
        return Some(Cow::Borrowed(text));
    }
    for (at, &byte) in bytes.iter().enumerate() {
        if byte == b'_' {
            let before = at.checked_sub(1).and_then(|before| bytes.get(before));
            let after = bytes.get(at + 1);
            if !before.is_some_and(u8::is_ascii_digit) || !after.is_some_and(u8::is_ascii_digit) {
                return None;
            }
        }
    }
    Some(Cow::Owned(text.replace('_', "")))
}

/// `text` without the whitespace around it. Text that starts and ends with a visible ASCII
/// character, which is nearly all text, has none and is given back at once: `trim` alone takes a
/// sixth of the time of reading a short number (roadmap 2.43).
#[inline]
fn trimmed(text: &str) -> &str {
    let bytes = text.as_bytes();
    match (bytes.first(), bytes.last()) {
        (Some(first), Some(last)) if first.is_ascii_graphic() && last.is_ascii_graphic() => text,
        _ => text.trim(),
    }
}

/// The integer of up to 18 ASCII digits with an optional sign and nothing else, or `None` for
/// any other text, which [`parse_integer`] reads step by step.
///
/// Nearly every number is written so, and 18 digits always fit `i64`, so one pass checks the
/// digits and adds them up (roadmap 2.43).
#[inline]
fn short_integer(bytes: &[u8]) -> Option<i64> {
    let (negative, digits) = match bytes {
        [b'-', digits @ ..] => (true, digits),
        [b'+', digits @ ..] | digits => (false, digits),
    };
    if digits.is_empty() || digits.len() > 18 {
        return None;
    }
    let mut magnitude = 0;
    for &byte in digits {
        let digit = byte.wrapping_sub(b'0');
        if digit > 9 {
            return None;
        }
        magnitude = magnitude * 10 + i64::from(digit);
    }
    Some(if negative { -magnitude } else { magnitude })
}

/// The integer `text` writes, as Python's `int(text)` reads it: whitespace around it
/// ([`char::is_whitespace`], without the separators `\x1c` to `\x1f` that `str.strip` drops), an
/// optional `+` or `-`, then decimal digits with single underscores between them.
///
/// # Errors
///
/// The `ValueError` message for any other text, Python's
/// `invalid literal for int() with base 10: '12a'`, and for a number outside `i64`, which
/// Python's unbounded `int` would hold, `int() result out of range: '…'` (decision 0037). Only
/// the ASCII digits `0` to `9` count, where Python also reads other scripts' digits.
pub(crate) fn parse_integer(text: &str) -> Result<i64, String> {
    if let Some(value) = short_integer(text.as_bytes()) {
        return Ok(value);
    }
    let invalid = || format!("invalid literal for int() with base 10: {}", quoted(text));
    let trimmed = trimmed(text);
    let (negative, digits) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, &trimmed[1..]),
        Some(b'+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    if digits.is_empty()
        || !digits
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'_')
    {
        return Err(invalid());
    }
    let digits = without_underscores(digits).ok_or_else(invalid)?;
    let magnitude: Option<u64> = digits.parse().ok();
    let value = magnitude.and_then(|magnitude| {
        if negative {
            0_i64.checked_sub_unsigned(magnitude)
        } else {
            i64::try_from(magnitude).ok()
        }
    });
    value.ok_or_else(|| format!("int() result out of range: {}", quoted(text)))
}

/// The float `text` writes, as Python's `float(text)` reads it: whitespace around it, as
/// [`parse_integer`] takes it, an
/// optional sign, then a decimal number with an optional exponent, such as `1.5`, `.5`, `1.`,
/// `6.022e23` or `1_000.5`, or `inf`, `infinity` or `nan` in any case. The result is the nearest
/// float, and a number too large for `f64` is infinity, as in Python.
///
/// # Errors
///
/// Python's `ValueError` message for any other text,
/// `could not convert string to float: '12a'`.
pub(crate) fn parse_float(text: &str) -> Result<f64, String> {
    let invalid = || format!("could not convert string to float: {}", quoted(text));
    let trimmed = trimmed(text);
    // Nearly every number is digits, a point, a sign and an exponent, and nothing else. One
    // pass sees that, and then the text is a number exactly when Rust reads it as one: of
    // these bytes Rust accepts only what Python does. The slower steps below are for the
    // words and the underscores.
    let plain =
        |byte: u8| byte.is_ascii_digit() || matches!(byte, b'.' | b'e' | b'E' | b'+' | b'-');
    if !trimmed.is_empty() && trimmed.bytes().all(plain) {
        return trimmed.parse().map_err(|_| invalid());
    }
    let allowed =
        |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'+' | b'-');
    if trimmed.is_empty() || !trimmed.bytes().all(allowed) {
        return Err(invalid());
    }
    let unsigned = trimmed.trim_start_matches(['+', '-']);
    if trimmed.len() - unsigned.len() > 1 {
        return Err(invalid());
    }
    let is_word = |word: &str| unsigned.eq_ignore_ascii_case(word);
    if is_word("inf") || is_word("infinity") || is_word("nan") {
        return trimmed.parse().map_err(|_| invalid());
    }
    if !unsigned.bytes().all(|byte| {
        byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'e' | b'E' | b'+' | b'-')
    }) {
        return Err(invalid());
    }
    without_underscores(trimmed)
        .and_then(|digits| digits.parse().ok())
        .ok_or_else(invalid)
}

#[cfg(test)]
mod tests {
    use super::{parse_float, parse_integer};

    /// `int(text)` accepts what Python's does, and rejects the rest with Python's message.
    #[test]
    fn integers_parse_as_python_reads_them() {
        for (text, value) in [
            ("42", 42),
            ("  -17\n", -17),
            ("+3", 3),
            ("1_000_000", 1_000_000),
            ("007", 7),
            ("-9223372036854775808", i64::MIN),
            ("9223372036854775807", i64::MAX),
            ("\u{85}4\u{3000}\x0b", 4),
            ("-0", 0),
            // 18 digits are read in one pass, 19 step by step.
            ("-999999999999999999", -999_999_999_999_999_999),
            ("+1000000000000000000", 1_000_000_000_000_000_000),
        ] {
            assert_eq!(parse_integer(text), Ok(value), "{text}");
        }
        for text in [
            "",
            " ",
            "1.0",
            "1e3",
            "_1",
            "1_",
            "1__0",
            "--1",
            "+-1",
            "0x10",
            "1 2",
            "١٢",
            // Python strips the separators from a `str`, but not from a number (1.9.1401).
            "\x1c1\x1f",
            "2\x1e",
            "\x1d\u{3000}3",
        ] {
            assert!(parse_integer(text).is_err(), "{text}");
        }
        assert_eq!(
            parse_integer("12a"),
            Err("invalid literal for int() with base 10: '12a'".to_owned())
        );
        assert_eq!(
            parse_integer("x\n"),
            Err("invalid literal for int() with base 10: 'x\\n'".to_owned())
        );
        assert_eq!(
            parse_integer("9223372036854775808"),
            Err("int() result out of range: '9223372036854775808'".to_owned())
        );
        assert_eq!(
            parse_integer("-9_223_372_036_854_775_809"),
            Err("int() result out of range: '-9_223_372_036_854_775_809'".to_owned())
        );
    }

    /// `float(text)` accepts what Python's does, rounds to the nearest float, and rejects the
    /// rest with Python's message.
    #[test]
    fn floats_parse_as_python_reads_them() {
        for (text, value) in [
            ("1.5", 1.5),
            (" -0.25 ", -0.25),
            (".5", 0.5),
            ("1.", 1.0),
            ("6.022e23", 6.022e23),
            ("1E-3", 1e-3),
            ("1_000.5", 1000.5),
            ("1e1_0", 1e10),
            ("+7", 7.0),
            ("0.1", 0.1),
        ] {
            assert_eq!(parse_float(text), Ok(value), "{text}");
        }
        assert_eq!(parse_float("-Infinity"), Ok(f64::NEG_INFINITY));
        assert_eq!(parse_float("inf"), Ok(f64::INFINITY));
        assert_eq!(parse_float("1e400"), Ok(f64::INFINITY));
        assert!(parse_float("NaN").is_ok_and(f64::is_nan));
        for text in [
            "",
            ".",
            "e5",
            "1e",
            "1.5.2",
            "--1",
            "1_.5",
            "0x1p3",
            "nan1",
            "in f",
            "1,5",
            "\x1c1\x1f",
            "2\x1e",
        ] {
            assert!(parse_float(text).is_err(), "{text}");
        }
        // Text of digits, points, signs and exponent letters alone takes the one-pass way,
        // which must refuse what the slower way refuses.
        for text in [
            "+-1", "-", "+", "1e+", "-.", "1e5e5", "1-", "e", "++1", "1.e", "+ 1",
        ] {
            assert!(parse_float(text).is_err(), "{text}");
        }
        for (text, value) in [
            ("-.5e+2", -50.0),
            ("1.e2", 100.0),
            ("+0", 0.0),
            ("\t9\n", 9.0),
            ("\u{a0}2.5\u{2028}", 2.5),
        ] {
            assert_eq!(parse_float(text), Ok(value), "{text}");
        }
        assert_eq!(parse_float("+INF"), Ok(f64::INFINITY));
        assert!(parse_float("-nan").is_ok_and(f64::is_nan));
        assert_eq!(
            parse_float("1,5"),
            Err("could not convert string to float: '1,5'".to_owned())
        );
    }
}
