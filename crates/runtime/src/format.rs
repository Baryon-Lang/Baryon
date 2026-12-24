//! Formatting a value with a format specification, as Python's `format` does: the work behind
//! each value of an f-string (decision 0022).
//!
//! The compiler parses and checks each specification (`types::FormatSpec`) and passes its parts
//! as a [`FormatSpec`], or has the [`parsing`] module do both for one the program made as it ran,
//! so nothing else here can meet a specification Python would reject. Every rule
//! follows Python's format specification mini-language: the default alignment is right for
//! numbers and left for text, `0` pads after the sign, `,` and `_` group digits in threes (`_` in
//! fours for binary, octal and hexadecimal), and `g` drops trailing zeros. A value with the empty
//! specification is written as `print` writes it, so `f"{x}"` and `print(x)` agree.

mod fixed;
mod layout;
pub(crate) mod parsing;

use self::layout::{number, pad, sign};
use crate::shortest::{shortest, shortest_with};
use crate::{complex, print};
use std::fmt::Write as _;

/// A format specification's parts, laid out for C: the form the compiler passes them in, as a
/// constant `{ i32, i8, i8, i8, i8, i8, i8, i64, i64 }`. A null pointer in its place means the
/// empty specification.
///
/// # Example
///
/// `.6f`:
///
/// ```
/// let spec = runtime::FormatSpec { presentation: b'f', precision: 6, ..runtime::FormatSpec::DEFAULT };
/// assert_eq!(spec.width, -1);
/// ```
///
/// Each field holds a character's code, or 0 or -1 where the specification leaves the part out,
/// as each field says.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatSpec {
    /// The fill character's code point; a space by default, and `0` when the `0` flag is
    /// written without a fill, as Python sets it.
    pub fill: u32,
    /// `<`, `>`, `^` or `=`, or 0 for the default.
    pub align: u8,
    /// `+`, `-` or a space.
    pub sign: u8,
    /// 1 for `#`, the alternate form; 0 otherwise.
    pub alternate: u8,
    /// 1 for `0` before the width; 0 otherwise.
    pub zero: u8,
    /// `,` or `_`, or 0 for no grouping.
    pub grouping: u8,
    /// The type letter, such as `f`, or 0 for none.
    pub presentation: u8,
    /// The width, or -1 for none.
    pub width: i64,
    /// The precision, or -1 for none.
    pub precision: i64,
}

impl FormatSpec {
    /// The empty specification, which writes a value as `print` does.
    pub const DEFAULT: Self = Self {
        fill: b' ' as u32,
        align: 0,
        sign: b'-',
        alternate: 0,
        zero: 0,
        grouping: 0,
        presentation: 0,
        width: -1,
        precision: -1,
    };

    /// The precision, if the specification has one.
    fn precision(&self) -> Option<usize> {
        usize::try_from(self.precision).ok()
    }

    /// The precision when it asks for digits after the point and nothing else, as `.3f` does.
    fn plain_fixed(&self) -> Option<usize> {
        let plain = Self {
            presentation: b'f',
            precision: self.precision,
            ..Self::DEFAULT
        };
        self.precision().filter(|_| *self == plain)
    }

    /// Whether it is the empty specification.
    pub(crate) fn is_default(&self) -> bool {
        *self == Self::DEFAULT
    }
}

/// `text` formatted with `spec`: cut to the precision, then padded to the width.
pub(crate) fn text(text: &str, spec: &FormatSpec) -> String {
    let end = spec
        .precision()
        .and_then(|precision| text.char_indices().nth(precision))
        .map_or(text.len(), |(at, _)| at);
    pad(&text[..end], ["", ""], spec, b'<')
}

/// The signed integer `value` formatted with `spec`.
pub(crate) fn signed(value: i64, spec: &FormatSpec) -> String {
    integer(value < 0, value.unsigned_abs(), spec)
}

/// The unsigned integer `value` formatted with `spec`.
pub(crate) fn unsigned(value: u64, spec: &FormatSpec) -> String {
    integer(false, value, spec)
}

/// `value` as a `bool`: `True` or `False` with the empty specification, and the integer 1 or 0
/// with any other, as Python formats a `bool`.
pub(crate) fn boolean(value: bool, spec: &FormatSpec) -> String {
    if spec.is_default() {
        print::bool(value).to_owned()
    } else {
        unsigned(u64::from(value), spec)
    }
}

/// An integer, negative when `negative`, of magnitude `magnitude`, formatted with `spec`.
fn integer(negative: bool, magnitude: u64, spec: &FormatSpec) -> String {
    if spec.is_default() {
        // As `print` writes it, with no padding or grouping to apply.
        return if negative {
            format!("-{magnitude}")
        } else {
            magnitude.to_string()
        };
    }
    let (digits, prefix, group) = match spec.presentation {
        b'b' => (format!("{magnitude:b}"), "0b", 4),
        b'o' => (format!("{magnitude:o}"), "0o", 4),
        b'x' => (format!("{magnitude:x}"), "0x", 4),
        b'X' => (format!("{magnitude:X}"), "0X", 4),
        0 | b'd' => (magnitude.to_string(), "", 3),
        _ => {
            // A float presentation: the integer is converted, as Python converts it.
            #[allow(
                clippy::cast_precision_loss,
                reason = "Python rounds a large integer to the nearest float here too"
            )]
            let value = magnitude as f64;
            return float(if negative { -value } else { value }, false, spec);
        }
    };
    let prefix = if spec.alternate == 1 { prefix } else { "" };
    let sign = sign(negative, spec);
    number([sign, prefix], &digits, "", group, spec)
}

/// `value` formatted with `spec`. `single` says the value is an `f32`, whose empty
/// specification writes its own shortest digits, as `print` does.
pub(crate) fn float(value: f64, single: bool, spec: &FormatSpec) -> String {
    let magnitude = value.abs();
    if magnitude.is_finite() && spec.is_default() {
        // The empty specification, as `print` writes the value, without the general path's
        // padding and grouping: the cost of every float written to a CSV file or an f-string.
        let mut text = String::with_capacity(24);
        if value.is_sign_negative() {
            text.push('-');
        }
        if single {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "an `f32` value widened to `f64` narrows back exactly"
            )]
            let value = magnitude as f32;
            let scientific = print::float32_is_scientific(value);
            shortest_with(value, |digits| {
                print::place_into(&mut text, digits, |_| scientific);
            });
        } else {
            shortest_with(magnitude, |digits| {
                print::place_into(&mut text, digits, |exponent| !(-4..16).contains(&exponent));
            });
        }
        return text;
    }
    if let Some(precision) = spec.plain_fixed()
        && magnitude.is_finite()
    {
        // `.3f` and its like, with nothing to pad or group.
        let mut text = String::with_capacity(24);
        if value.is_sign_negative() {
            text.push('-');
        }
        if fixed::write(&mut text, magnitude, precision) {
            return text;
        }
    }
    let sign = sign(value.is_sign_negative() && !value.is_nan(), spec);
    let upper = spec.presentation.is_ascii_uppercase();
    // A percentage past the largest `f64` is `inf%`, and its zeros are not grouped either.
    let is_percentage = spec.presentation == b'%';
    if !magnitude.is_finite() || (is_percentage && !(magnitude * 100.0).is_finite()) {
        let word = if magnitude.is_nan() { "nan" } else { "inf" };
        let word = if upper {
            word.to_uppercase()
        } else {
            word.to_owned()
        };
        let suffix = if is_percentage { "%" } else { "" };
        return pad(&format!("{word}{suffix}"), [sign, ""], spec, b'>');
    }
    let alternate = spec.alternate == 1;
    let (body, suffix) = match (spec.presentation, spec.precision()) {
        (0, None) => {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "an `f32` value widened to `f64` narrows back exactly"
            )]
            // An `f32` places its digits as `print` does, `2.1474836e+09` (roadmap 1.9.477,
            // issue #1631); before, it took the `f64` rule and wrote `2147483600.0`.
            let mut body = if single {
                let value = magnitude as f32;
                print::float32(value, &shortest(value))
            } else {
                print::float(&shortest(magnitude))
            };
            // `#` keeps a point in every form, as Python writes `1.e+16` (roadmap 1.9.106).
            if alternate && !body.contains('.') {
                let at = body.find('e').unwrap_or(body.len());
                body.insert(at, '.');
            }
            (body, "")
        }
        (0, Some(precision)) => (general(magnitude, precision, alternate, true), ""),
        (b'f' | b'F', precision) => (fixed(magnitude, precision.unwrap_or(6), alternate), ""),
        (b'e' | b'E', precision) => (exponent(magnitude, precision.unwrap_or(6), alternate), ""),
        (b'g' | b'G', precision) => (
            general(magnitude, precision.unwrap_or(6), alternate, false),
            "",
        ),
        (b'%', precision) => (
            fixed(magnitude * 100.0, precision.unwrap_or(6), alternate),
            "%",
        ),
        _ => (print::float(&shortest(magnitude)), ""),
    };
    let mut body = if upper { body.to_uppercase() } else { body };
    body.push_str(suffix);
    // Only the digits before the point are grouped.
    let split = body
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(body.len());
    let (digits, rest) = body.split_at(split);
    number([sign, ""], digits, rest, 3, spec)
}

/// The complex number `real + imaginary j` formatted with `spec`, as Python's
/// `complex.__format__` does. `single` says the parts are `f32`s.
///
/// With no type letter, each part is written as `repr` writes it in a complex number, inside
/// parentheses, or alone when the real part is `+0.0`, as `print` writes the number; a precision
/// then means `g` with that precision, still in parentheses. With a type letter, each part is
/// formatted with it and there are no parentheses: `f"{1+2j:.2f}"` is `1.00+2.00j`. The
/// imaginary part always has a sign, unless it stands alone. The sign, grouping and precision
/// apply to each part; the width, fill and alignment to the whole. The compiler has rejected
/// `0`, `#`, `=` and `%`, as Python does.
pub(crate) fn complex(real: f64, imaginary: f64, single: bool, spec: &FormatSpec) -> String {
    let typed = spec.presentation != 0;
    let alone = !typed && real == 0.0 && real.is_sign_positive();
    let part_spec = FormatSpec {
        fill: u32::from(b' '),
        align: 0,
        width: -1,
        presentation: if typed || spec.precision < 0 {
            spec.presentation
        } else {
            b'g'
        },
        ..*spec
    };
    let imaginary_spec = FormatSpec {
        sign: if alone { spec.sign } else { b'+' },
        ..part_spec
    };
    let part = |value: f64, part_spec: &FormatSpec| {
        if part_spec.presentation != 0 {
            return float(value, single, part_spec);
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "an `f32` part widened to `f64` narrows back exactly"
        )]
        let body = if single {
            let value = value.abs() as f32;
            complex::part32(value, &shortest(value))
        } else {
            complex::part(&shortest(value.abs()))
        };
        let sign = sign(value.is_sign_negative() && !value.is_nan(), part_spec);
        let split = body
            .find(|character: char| !character.is_ascii_digit())
            .unwrap_or(body.len());
        let (digits, rest) = body.split_at(split);
        // `#` keeps a point in every finite part, as Python writes `1.e+20` and `2.j`.
        let pointed;
        let rest = if part_spec.alternate == 1 && value.is_finite() && !rest.starts_with('.') {
            pointed = format!(".{rest}");
            pointed.as_str()
        } else {
            rest
        };
        number([sign, ""], digits, rest, 3, part_spec)
    };
    let imaginary = format!("{}j", part(imaginary, &imaginary_spec));
    let body = if alone {
        imaginary
    } else if typed {
        format!("{}{imaginary}", part(real, &part_spec))
    } else {
        format!("({}{imaginary})", part(real, &part_spec))
    };
    pad(&body, ["", ""], spec, b'>')
}

/// More digits than any `f64` has after its point, 1074 for the smallest, or in all, 767: past
/// this many, every digit of the exact value is a zero. Rust's formatting takes a precision of
/// at most 65535 and panics past it, which ended the program from a runtime function that
/// cannot unwind (roadmap 1.9.921), so a longer precision is formatted to this many digits and
/// the zeros are written after them, as Python writes them.
const EXACT_DIGITS: usize = 1100;

/// `text` with `count` zeros added at its end.
fn zeros_after(mut text: String, count: usize) -> String {
    text.extend(std::iter::repeat_n('0', count));
    text
}

/// `value`, not negative, in fixed point with `precision` digits after the point; a point with
/// no digits after it when `alternate` and the precision is 0. `inf`, which `%` makes of a value
/// past 1.8e306, gets no point (roadmap 1.9.1317).
fn fixed(value: f64, precision: usize, alternate: bool) -> String {
    let shown = precision.min(EXACT_DIGITS);
    let mut text = String::new();
    if !fixed::write(&mut text, value, shown) {
        text = format!("{value:.shown$}");
    }
    if value.is_finite() {
        text = zeros_after(text, precision - shown);
        if alternate && precision == 0 {
            text.push('.');
        }
    }
    text
}

/// `value`, not negative, in scientific notation with `precision` digits after the point and a
/// signed exponent of at least two digits, as `1.500000e+03`.
fn exponent(value: f64, precision: usize, alternate: bool) -> String {
    let shown = precision.min(EXACT_DIGITS);
    let mut text = format!("{value:.shown$e}");
    let end = text.find('e').unwrap_or(text.len());
    let power: i32 = text[end..].trim_start_matches('e').parse().unwrap_or(0);
    text.truncate(end);
    let mut text = zeros_after(text, precision - shown);
    if alternate && precision == 0 {
        text.push('.');
    }
    let sign = if power < 0 { '-' } else { '+' };
    // Writing to a `String` cannot fail.
    let _ = write!(text, "e{sign}{:02}", power.unsigned_abs());
    text
}

/// How many digits `value`, from 1 to 1e15, has before its point.
fn whole_digits(value: f64) -> i32 {
    let mut digits = 1;
    let mut power = 10.0;
    while value >= power {
        digits += 1;
        // Exact: a power of ten up to 1e22 is an `f64`.
        power *= 10.0;
    }
    digits
}

/// [`general`] without `alternate`, for a value from 0.0001 up whose digits all fit the quick way
/// of [`fixed::write`], or `None`. One number is formatted where [`general`] formats two.
fn general_quickly(value: f64, precision: usize, keep_point: bool) -> Option<String> {
    let power = match value {
        1.0..1e15 => whole_digits(value) - 1,
        0.1..1.0 => -1,
        0.01..0.1 => -2,
        0.001..0.01 => -3,
        0.0001..0.001 => -4,
        _ => return None,
    };
    let limit = i32::try_from(precision).ok()? - i32::from(keep_point);
    // Rounding can add one to the exponent, `9.9999999` to `10`. Where fixed point serves both,
    // the digit too many it then writes is a zero, which goes with the others.
    let is_last = power + 1 >= limit;
    if power >= limit || (is_last && power < 0) {
        return None;
    }
    let decimals = usize::try_from(limit + i32::from(keep_point) - 1 - power).ok()?;
    let mut text = String::with_capacity(24);
    if !fixed::write(&mut text, value, decimals) {
        return None;
    }
    let whole = text.find('.').unwrap_or(text.len());
    if is_last && whole > usize::try_from(power + 1).ok()? {
        return None;
    }
    if whole < text.len() {
        let end = text.trim_end_matches('0').trim_end_matches('.').len();
        text.truncate(end);
    }
    if keep_point && !text.contains('.') {
        text.push_str(".0");
    }
    Some(text)
}

/// `value`, not negative, with `precision` significant digits, in fixed point when its exponent
/// is from -4 up to the precision and in scientific notation otherwise, without trailing zeros
/// unless `alternate`. `keep_point` is the empty type letter's rule: fixed point keeps one digit
/// after the point, and scientific notation starts one exponent sooner.
fn general(value: f64, precision: usize, alternate: bool, keep_point: bool) -> String {
    let precision = precision.max(1);
    let quick = if alternate {
        None
    } else {
        general_quickly(value, precision, keep_point)
    };
    quick.unwrap_or_else(|| general_exactly(value, precision, alternate, keep_point))
}

/// [`general`] for any value and any `precision` from 1.
fn general_exactly(value: f64, precision: usize, alternate: bool, keep_point: bool) -> String {
    // Rounded past every digit `value` has, the exponent no longer changes.
    let rounded = format!("{value:.*e}", (precision - 1).min(EXACT_DIGITS));
    let power: i64 = rounded
        .split_once('e')
        .and_then(|(_, power)| power.parse().ok())
        .unwrap_or(0);
    let limit = i64::try_from(precision).unwrap_or(i64::MAX) - i64::from(keep_point);
    let mut text = if (-4..limit).contains(&power) || (value == 0.0 && !keep_point) {
        let decimals =
            usize::try_from(i64::try_from(precision).unwrap_or(i64::MAX) - 1 - power).unwrap_or(0);
        fixed(value, decimals, alternate)
    } else {
        exponent(value, precision - 1, alternate)
    };
    if !alternate {
        let (mantissa, power) = match text.find('e') {
            Some(at) => (text[..at].to_owned(), text[at..].to_owned()),
            None => (text.clone(), String::new()),
        };
        let mut mantissa = if mantissa.contains('.') {
            mantissa
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
        } else {
            mantissa
        };
        if keep_point && power.is_empty() && !mantissa.contains('.') {
            mantissa.push_str(".0");
        }
        text = format!("{mantissa}{power}");
    }
    text
}

#[cfg(test)]
mod tests;
