//! `print`: how numbers, `bool` and text appear on standard output.
//!
//! The language prints values as Python does (decision 0004, Python's spelling and behavior where
//! Python has them), so a script ported from Python prints the same lines. Compiled code calls
//! one runtime function per argument, and prints the separator and the line end, which may be
//! `sep=` and `end=`, with [`baryon_rt_print_str`](crate::baryon_rt_print_str): `print(a, b)` is
//! four calls. Each call names
//! its stream: 1 for standard output, where `print` writes, 2 for standard error, where
//! `print(..., file=sys.stderr)` and the report of an error that ends `main` go, or 3 to hold the
//! text for `print(..., file=f)`, which then writes it to the file in one piece ([`captured`]).
//!
//! A float prints as Python's `repr` writes it: the fewest digits that read back as the same
//! value, `.0` on a whole number, and an exponent below `1e-4` and from `1e16` up. An `f32`
//! prints as `NumPy`'s `str` writes a `float32`, with an exponent from `1e6` up instead.
//!
//! Output goes through Rust's standard output, which holds a line until it ends and then writes
//! it, so a program that prints many lines makes one system call per line. What is held when
//! the program ends, a line `end=""` left open, is written by [`flush`]. Each argument is a
//! separate call, so the pieces of lines printed by different threads of a `prange` loop can
//! interleave. A failed write, such as to a closed pipe, is ignored: the program carries on, as
//! one printing to `head` should.

mod printable;

use crate::shortest::{Decimal, Digits};
use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::Write as _;

/// Writes `text` to standard error when `stream` is 2, the POSIX number of standard error,
/// holds it for [`captured`] when `stream` is 3, and writes it to standard output otherwise,
/// ignoring a failed write.
pub(crate) fn write(stream: i32, text: &str) {
    if stream == CAPTURE {
        return CAPTURED.with_borrow_mut(|held| held.push_str(text));
    }
    #[cfg(feature = "race-check")]
    let _streams = crate::streams::standard_streams();
    // A program whose output is closed has nowhere to report it; it carries on.
    let _ = if stream == STDERR {
        std::io::stderr().lock().write_all(text.as_bytes())
    } else {
        std::io::stdout().lock().write_all(text.as_bytes())
    };
}

thread_local! {
    /// What this thread has printed to stream 3 since [`captured`] last took it: the text of
    /// one `print(..., file=f)` on its way to the file. Each thread holds its own, so the
    /// passes of a `prange` loop that print to their own files never mix their lines.
    static CAPTURED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Takes the text this thread printed to stream 3, leaving none held. Compiled code prints the
/// values of a `print(..., file=f)` to stream 3 and then hands the whole text to the file, so a
/// file sees one write for each `print`, whatever the values are.
pub(crate) fn captured() -> String {
    CAPTURED.take()
}

thread_local! {
    /// The text held in [`CAPTURED`] at each call of a class's `__str__` or `__repr__` this
    /// thread is inside, the outermost first.
    static SHOWING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The most calls of `__str__` and `__repr__` inside one another, which is Python's limit on
/// calls. A method that shows its own value would otherwise run until the stack ended.
const DEEPEST: usize = 1000;

/// Sets aside the text held for [`captured`], since the `__str__` or `__repr__` about to be called
/// may hold text of its own, and says whether the call is at most [`DEEPEST`] deep.
pub(crate) fn show_begin() -> bool {
    SHOWING.with_borrow_mut(|showing| {
        showing.push(CAPTURED.take());
        showing.len() <= DEEPEST
    })
}

/// Holds again the text the matching [`show_begin`] set aside.
pub(crate) fn show_end() {
    if let Some(held) = SHOWING.with_borrow_mut(Vec::pop) {
        CAPTURED.set(held);
    }
}

/// Writes out what standard output holds back: the start of a line that `print(..., end="")`
/// left unended. The C `main` calls it through [`baryon_rt_flush`](crate::baryon_rt_flush)
/// before it returns, and a panic before it exits, since the process ends without running
/// Rust's own clean-up. A failed flush is ignored, as a failed write is.
pub(crate) fn flush() {
    #[cfg(feature = "race-check")]
    let _streams = crate::streams::standard_streams();
    let _ = std::io::stdout().lock().flush();
}

/// The stream number of standard error, as POSIX numbers it. `print` writes to 1, standard
/// output; the report of an error that ends `main` writes to 2.
pub(crate) const STDERR: i32 = 2;

/// The stream number that holds text for [`captured`] in place of writing it.
const CAPTURE: i32 = 3;

/// `text` as Python's `repr` writes a `str`: in single quotes, or in double quotes when it holds
/// a single quote and no double quote, with the backslash, that quote, and each character
/// `str.isprintable` calls not printable escaped as `\n`, `\r`, `\t`, `\xNN`, `\uNNNN` or
/// `\UNNNNNNNN`, the shortest that holds it. Other characters, accented letters included, are
/// written as they are.
pub(crate) fn quoted(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut written = String::from(quote);
    for character in text.chars() {
        match character {
            '\\' => written.push_str("\\\\"),
            '\n' => written.push_str("\\n"),
            '\r' => written.push_str("\\r"),
            '\t' => written.push_str("\\t"),
            _ if character == quote => {
                written.push('\\');
                written.push(character);
            }
            _ if !printable::is_printable(character) => {
                let code = u32::from(character);
                let _ = match code {
                    0..0x100 => write!(written, "\\x{code:02x}"),
                    0x100..0x1_0000 => write!(written, "\\u{code:04x}"),
                    _ => write!(written, "\\U{code:08x}"),
                };
            }
            _ => written.push(character),
        }
    }
    written.push(quote);
    written
}

/// `value` as Python writes a `bool`: `True` or `False`.
pub(crate) fn bool(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

/// `value` as Python's `repr` writes a float. `shortest` is its `{:e}` form from
/// [`shortest`](crate::shortest::shortest), which has the fewest digits that read back as the
/// same value at its own precision, a tie going to the even digit: the caller formats an `f32`
/// and an `f64` alike.
///
/// Those are the digits Python picks; the two differ only in where they put the point. Python
/// writes `d.ddde±XX` when the decimal exponent `X` is below -4 or at least 16, with at least
/// two exponent digits, and plain digits otherwise, with `.0` after a whole number.
pub(crate) fn float(shortest: &str) -> String {
    place(shortest, |exponent| !(-4..16).contains(&exponent))
}

/// `value` as `NumPy`'s `str` writes an `f32` scalar, where `print` of a `numpy.float32` goes:
/// the same shortest digits as [`float`], from `shortest`, its `{:e}` form, but in exponent form
/// when the value is below `1e-4` or from `1e6` up, so `f32(-2147483648)` prints
/// `-2.1474836e+09`, not `-2147483600.0` with digits the value does not hold (roadmap 1.9.188).
/// `NumPy` compares the value itself, so `f32(1e-4)`, just below `1e-4`, prints `1e-04`.
pub(crate) fn float32(value: f32, shortest: &str) -> String {
    let scientific = float32_is_scientific(value);
    place(shortest, |_| scientific)
}

/// Whether [`float32`] writes `value` in exponent form.
pub(crate) fn float32_is_scientific(value: f32) -> bool {
    value != 0.0 && !(1e-4..1e6).contains(&f64::from(value.abs()))
}

/// `shortest`, a float's `{:e}` form, written as `d.ddde±XX`, with at least two exponent
/// digits, where `scientific` says so for its decimal exponent `X`, and as plain digits with `.0`
/// after a whole number otherwise. `inf` and `NaN` are written `inf` and `nan`.
fn place(shortest: &str, scientific: impl Fn(i32) -> bool) -> String {
    let mut text = String::with_capacity(shortest.len() + 8);
    let (sign, unsigned) = match shortest.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", shortest),
    };
    text.push_str(sign);
    let Some((mantissa, exponent)) = unsigned.split_once('e') else {
        // `inf` and `NaN`, which have no exponent.
        text.push_str(&unsigned.to_lowercase());
        return text;
    };
    let Ok(exponent) = exponent.parse::<i32>() else {
        text.push_str(unsigned);
        return text;
    };
    // `d` or `d.ddd`: the first digit, then the rest after the point.
    let (first, rest) = mantissa.split_at(1);
    let rest = rest.strip_prefix('.').unwrap_or(rest);
    place_digits(&mut text, first, rest, exponent, scientific);
    text
}

/// The number `decimal`, which has no sign, added to `text` in the form [`place`] has. It needs no
/// buffer of its own, for callers that build one text from many numbers.
pub(crate) fn decimal_into(text: &mut String, decimal: Decimal, scientific: impl Fn(i32) -> bool) {
    let digits = Digits::of(decimal.digits);
    let (first, rest) = digits.text().split_at(1);
    place_digits(text, first, rest, decimal.first_exponent(), scientific);
}

/// Adds the number to `text` whose digits are `first` and `rest`, the first one standing for
/// `10^exponent`.
fn place_digits(
    text: &mut String,
    first: &str,
    rest: &str,
    exponent: i32,
    scientific: impl Fn(i32) -> bool,
) {
    if scientific(exponent) {
        text.push_str(first);
        if !rest.is_empty() {
            text.push('.');
            text.push_str(rest);
        }
        let exponent_sign = if exponent < 0 { '-' } else { '+' };
        let _ = write!(text, "e{exponent_sign}{:02}", exponent.unsigned_abs());
    } else if exponent < 0 {
        text.push_str("0.");
        text.extend(std::iter::repeat_n(
            '0',
            exponent.unsigned_abs() as usize - 1,
        ));
        text.push_str(first);
        text.push_str(rest);
    } else {
        let whole = exponent.unsigned_abs() as usize + 1;
        let count = 1 + rest.len();
        if count <= whole {
            text.push_str(first);
            text.push_str(rest);
            text.extend(std::iter::repeat_n('0', whole - count));
            text.push_str(".0");
        } else {
            let (integer, fraction) = rest.split_at(whole - 1);
            text.push_str(first);
            text.push_str(integer);
            text.push('.');
            text.push_str(fraction);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DEEPEST, bool, captured, float, float32, quoted, show_begin, show_end, write};
    use crate::format::{FormatSpec, float as formatted, signed};
    use crate::shortest::shortest;
    use std::fmt::Write;

    /// The placing of digits as it was written before it appended to one buffer, kept to check
    /// the new one against: it collects the digits into a text of their own.
    fn reference_place(shortest: &str, scientific: impl Fn(i32) -> bool) -> String {
        let (sign, unsigned) = match shortest.strip_prefix('-') {
            Some(rest) => ("-", rest),
            None => ("", shortest),
        };
        let Some((mantissa, exponent)) = unsigned.split_once('e') else {
            // `inf` and `NaN`, which have no exponent.
            return format!("{sign}{}", unsigned.to_lowercase());
        };
        let Ok(exponent) = exponent.parse::<i32>() else {
            return shortest.to_owned();
        };
        let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
        let mut text = String::from(sign);
        if scientific(exponent) {
            let (first, rest) = digits.split_at(1);
            text.push_str(first);
            if !rest.is_empty() {
                text.push('.');
                text.push_str(rest);
            }
            let exponent_sign = if exponent < 0 { '-' } else { '+' };
            let _ = write!(text, "e{exponent_sign}{:02}", exponent.unsigned_abs());
        } else if exponent < 0 {
            text.push_str("0.");
            text.extend(std::iter::repeat_n(
                '0',
                exponent.unsigned_abs() as usize - 1,
            ));
            text.push_str(&digits);
        } else {
            let whole = exponent.unsigned_abs() as usize + 1;
            if digits.len() <= whole {
                text.push_str(&digits);
                text.extend(std::iter::repeat_n('0', whole - digits.len()));
                text.push_str(".0");
            } else {
                let (integer, fraction) = digits.split_at(whole);
                text.push_str(integer);
                text.push('.');
                text.push_str(fraction);
            }
        }
        text
    }

    #[test]
    fn numbers_are_placed_as_before_and_the_plain_path_matches_the_general_one() {
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        // A width of 0 pads nothing but takes the general path.
        let general = FormatSpec {
            width: 0,
            ..FormatSpec::DEFAULT
        };
        #[allow(clippy::cast_possible_truncation, reason = "a test value, any f32")]
        let single = |value: f64| f64::from(value as f32);
        for _ in 0..200_000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let value = f64::from_bits(state);
            let digits = shortest(value);
            let expected = reference_place(&digits, |exponent| !(-4..16).contains(&exponent));
            assert_eq!(float(&digits), expected, "{state:#x}");
            assert_eq!(
                formatted(value, false, &FormatSpec::DEFAULT),
                formatted(value, false, &general),
                "{state:#x}"
            );
            let whole = i64::from_ne_bytes(state.to_ne_bytes()) >> (state % 64);
            assert_eq!(signed(whole, &FormatSpec::DEFAULT), signed(whole, &general));
            assert_eq!(signed(whole, &FormatSpec::DEFAULT), whole.to_string());
            assert_eq!(
                formatted(single(value), true, &FormatSpec::DEFAULT),
                formatted(single(value), true, &general),
                "{state:#x}"
            );
        }
    }

    #[test]
    fn stream_three_holds_text_until_it_is_taken() {
        write(3, "t = ");
        write(3, "0.5\n");
        assert_eq!(captured(), "t = 0.5\n");
        assert_eq!(captured(), "");
    }

    /// Python's `repr` of the same value, for `f64`.
    fn repr(value: f64) -> String {
        float(&format!("{value:e}"))
    }

    #[test]
    fn text_is_quoted_as_python_repr_writes_it() {
        assert_eq!(quoted("pressure"), "'pressure'");
        assert_eq!(quoted(""), "''");
        assert_eq!(quoted("it's"), "\"it's\"");
        assert_eq!(quoted("say \"hi\""), "'say \"hi\"'");
        assert_eq!(quoted("both ' and \""), "'both \\' and \"'");
        assert_eq!(quoted("a\\b"), "'a\\\\b'");
        assert_eq!(quoted("one\ntwo\tthree\r"), "'one\\ntwo\\tthree\\r'");
        assert_eq!(quoted("bell\u{7}"), "'bell\\x07'");
        assert_eq!(quoted("\u{7f}\u{85}"), "'\\x7f\\x85'");
        // Python 3.13's `repr` of each: separators, format characters, spaces other than the
        // space, a private-use and an unassigned code point.
        assert_eq!(quoted("a\u{2028}b"), "'a\\u2028b'");
        assert_eq!(
            quoted("\u{a0}\u{ad}\u{200d}\u{2003}\u{feff}\u{e000}\u{10ffff}"),
            "'\\xa0\\xad\\u200d\\u2003\\ufeff\\ue000\\U0010ffff'"
        );
        assert_eq!(quoted("é ü 中 😀 \u{301}"), "'é ü 中 😀 \u{301}'");
        assert_eq!(quoted("Ångström"), "'Ångström'");
        assert_eq!(quoted("a, b=1"), "'a, b=1'");
    }

    #[test]
    fn floats_print_as_python_writes_them() {
        assert_eq!(repr(0.0), "0.0");
        assert_eq!(repr(-0.0), "-0.0");
        assert_eq!(repr(1.0), "1.0");
        assert_eq!(repr(-2.5), "-2.5");
        assert_eq!(repr(0.1), "0.1");
        assert_eq!(repr(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(repr(123.456), "123.456");
        assert_eq!(repr(1e15), "1000000000000000.0");
        assert_eq!(repr(1e16), "1e+16");
        assert_eq!(repr(1.5e300), "1.5e+300");
        assert_eq!(repr(0.0001), "0.0001");
        assert_eq!(repr(0.00012), "0.00012");
        assert_eq!(repr(1.5e-5), "1.5e-05");
        assert_eq!(repr(5e-324), "5e-324");
        assert_eq!(repr(f64::INFINITY), "inf");
        assert_eq!(repr(f64::NEG_INFINITY), "-inf");
        assert_eq!(repr(f64::NAN), "nan");
    }

    #[test]
    fn f32_values_print_their_own_shortest_digits() {
        assert_eq!(float(&format!("{:e}", 0.1_f32)), "0.1");
        assert_eq!(float(&format!("{:e}", 16_777_216_f32)), "16777216.0");
    }

    /// Each `f32` with the text `print(numpy.float32(value))` gives, `NumPy` 2.5.
    #[test]
    fn f32_values_print_where_numpy_puts_the_point() {
        let numpy: [(f32, &str); 14] = [
            (-2_147_483_648.0, "-2.1474836e+09"),
            (1_234_567.0, "1.234567e+06"),
            (1_000_000.0, "1e+06"),
            (999_999.0, "999999.0"),
            (999_999.9, "999999.9"),
            (123_456.0, "123456.0"),
            (1e20, "1e+20"),
            (0.1, "0.1"),
            (0.000_123_45, "0.00012345"),
            (1e-4, "1e-04"),
            (1e-5, "1e-05"),
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (f32::INFINITY, "inf"),
        ];
        for (value, text) in numpy {
            assert_eq!(float32(value, &shortest(value)), text, "{value}");
        }
    }

    #[test]
    fn bools_print_capitalized() {
        assert_eq!(bool(true), "True");
        assert_eq!(bool(false), "False");
    }

    /// A call of `__repr__` in the middle of an f-string leaves the text held so far as it was,
    /// and one call too deep is told.
    #[test]
    fn text_is_set_aside_while_a_class_writes_itself() {
        write(3, "[");
        assert!(show_begin());
        write(3, "inner");
        assert_eq!(captured(), "inner");
        show_end();
        write(3, "]");
        assert_eq!(captured(), "[]");
        for _ in 0..DEEPEST {
            assert!(show_begin());
        }
        assert!(!show_begin());
        for _ in 0..=DEEPEST {
            show_end();
        }
        assert!(show_begin());
        show_end();
    }
}
