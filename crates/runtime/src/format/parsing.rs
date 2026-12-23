//! Reading a format specification that the program made as it ran, as in `f"{x:{width}}"`
//! (roadmap 1.7.75).
//!
//! The compiler parses every specification written out (`types::FormatSpec`), and the runtime
//! gets its parts. One that holds a value exists only when the program runs, so it is parsed and
//! checked here, by the same rules and with the same messages. The runtime depends on no crate
//! of the compiler (decision 0021), so the rules stand twice; a test in the driver compares the
//! two on every kind of value.

use super::FormatSpec;

/// The kind of value a specification formats, as compiled code passes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    /// An integer of any width: 0.
    Integer,
    /// A float of any width: 1.
    Float,
    /// A `bool`: 2.
    Bool,
    /// A complex number: 3.
    Complex,
    /// A `str`: 4, and any other number.
    Text,
}

impl Class {
    /// The class compiled code passes as `code`.
    pub(crate) fn from_code(code: u8) -> Self {
        match code {
            0 => Self::Integer,
            1 => Self::Float,
            2 => Self::Bool,
            3 => Self::Complex,
            _ => Self::Text,
        }
    }

    /// The name of the class in a message.
    fn name(self) -> &'static str {
        match self {
            Self::Integer => "an integer",
            Self::Float => "a float",
            Self::Bool => "a `bool`",
            Self::Complex => "a complex number",
            Self::Text => "a `str`",
        }
    }
}

/// The parts of the specification `text`, for a value of `class`.
///
/// # Errors
///
/// The message of the panic when `text` is not a specification or holds a part that `class`
/// does not take.
pub(crate) fn parse(text: &str, class: Class) -> Result<FormatSpec, String> {
    let spec = parts(text)?;
    match refused(&spec, class) {
        Some(part) => Err(format!("{part} cannot format {}", class.name())),
        None => Ok(spec),
    }
}

/// The parts of `text`, read left to right:
/// `[[fill]align][sign][#][0][width][grouping][.precision][type]`.
///
/// Cost: one pass over the text, with no allocation, since `f"{x:{width}}"` in a loop reads one
/// for each value.
pub(super) fn parts(text: &str) -> Result<FormatSpec, String> {
    let invalid = || format!("`{text}` is not a format specification");
    let unsupported = |part: &str| Err(format!("{part} is not supported yet"));
    let mut spec = FormatSpec::DEFAULT;
    let mut rest = text;
    let mut first = text.chars();
    let (fill, second) = (first.next(), first.next());
    let filled = second.and_then(alignment);
    if let (Some(fill), Some(align)) = (fill, filled) {
        spec.fill = u32::from(fill);
        spec.align = align;
        rest = first.as_str();
    } else if let Some(align) = fill.and_then(alignment) {
        spec.align = align;
        rest = &text[1..];
    }
    if let Some(sign) = taken(&mut rest, "+- ") {
        spec.sign = sign;
    }
    if rest.starts_with('z') {
        return unsupported("the `z` flag");
    }
    spec.alternate = u8::from(taken(&mut rest, "#").is_some());
    if taken(&mut rest, "0").is_some() {
        spec.zero = 1;
        if filled.is_none() {
            spec.fill = u32::from('0');
        }
    }
    spec.width = number(&mut rest).ok_or_else(invalid)?;
    spec.grouping = taken(&mut rest, ",_").unwrap_or(0);
    if taken(&mut rest, ".").is_some() {
        spec.precision = number(&mut rest)
            .filter(|&precision| precision >= 0)
            .ok_or_else(invalid)?;
    }
    if rest.starts_with('n') {
        return unsupported("format code `n`");
    }
    if rest.starts_with('c') {
        return unsupported("format code `c`");
    }
    spec.presentation = taken(&mut rest, "sdboxXeEfFgG%").unwrap_or(0);
    if rest.is_empty() {
        Ok(spec)
    } else {
        Err(invalid())
    }
}

/// Checks the numbers of `spec` that the program computed, the width, the precision or both as
/// `computed` says, for a value of `class`, and leaves in `spec` what the text with those numbers
/// in it means. The compiler passes only a specification whose text holds no `-` of its own.
///
/// # Errors
///
/// The message of the panic when the text would not be a specification `class` takes.
#[inline]
pub(crate) fn filled(
    spec: &mut FormatSpec,
    computed: (bool, bool),
    class: Class,
) -> Result<(), String> {
    let fits = |number: i64| (0..=i64::from(u32::MAX)).contains(&number);
    if computed.1 && !fits(spec.precision) {
        return Err(format!(
            "{} is not a precision in a format specification",
            spec.precision
        ));
    }
    if !computed.0 || spec.width > 0 && fits(spec.width) {
        return Ok(());
    }
    if spec.width == 0 {
        // The text's `0` is the flag that pads with zeros, with no width to pad to. The flag
        // still matters: any specification but the empty one writes a `bool` as 1 or 0.
        spec.zero = 1;
        spec.width = -1;
        return Ok(());
    }
    // The text's `-` is a sign, which is the default for a number, and the digits the width.
    let signed = spec.sign == b'-' && spec.alternate == 0 && spec.zero == 0;
    if spec.width < 0 && signed && class != Class::Text && spec.width >= -i64::from(u32::MAX) {
        spec.width = -spec.width;
        return Ok(());
    }
    Err(format!(
        "{} is not a width in a format specification",
        spec.width
    ))
}

/// The alignment `character` stands for, as the byte a [`FormatSpec`] holds.
fn alignment(character: char) -> Option<u8> {
    match character {
        '<' => Some(b'<'),
        '>' => Some(b'>'),
        '^' => Some(b'^'),
        '=' => Some(b'='),
        _ => None,
    }
}

/// The first character of `rest`, taken off it, when it is one of `choices`, which are ASCII.
fn taken(rest: &mut &str, choices: &str) -> Option<u8> {
    let byte = *rest.as_bytes().first()?;
    if !choices.as_bytes().contains(&byte) {
        return None;
    }
    *rest = &rest[1..];
    Some(byte)
}

/// The decimal number at the start of `rest`, taken off it: -1 when there is none, and `None`
/// when it does not fit in 32 bits, as the compiler's parser refuses it.
fn number(rest: &mut &str) -> Option<i64> {
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (written, after) = rest.split_at(digits);
    *rest = after;
    if written.is_empty() {
        return Some(-1);
    }
    written.parse::<u32>().ok().map(i64::from)
}

/// The first part of `spec` that a value of `class` does not take, as a message names it.
fn refused(spec: &FormatSpec, class: Class) -> Option<String> {
    let letter = spec.presentation;
    let code = || format!("format code `{}`", char::from(letter));
    let grouping = || format!("the grouping `{}`", char::from(spec.grouping));
    let whole = b"dboxX".contains(&letter);
    let after_sign = spec.align == b'=';
    match class {
        Class::Text => {
            if !matches!(letter, 0 | b's') {
                Some(code())
            } else if spec.sign != b'-' {
                Some("a sign".to_owned())
            } else if spec.alternate == 1 {
                Some("`#`".to_owned())
            } else if spec.grouping != 0 {
                Some(grouping())
            } else {
                after_sign.then(|| "`=` alignment".to_owned())
            }
        }
        Class::Integer | Class::Bool => {
            if letter == b's' {
                Some(code())
            } else if (whole || letter == 0) && spec.precision >= 0 {
                Some("a precision".to_owned())
            } else {
                let digits = whole && letter != b'd' && spec.grouping == b',';
                digits.then(|| format!("{} with {}", grouping(), code()))
            }
        }
        Class::Float => (whole || letter == b's').then(code),
        Class::Complex => {
            if whole || matches!(letter, b's' | b'%') {
                Some(code())
            } else if spec.zero == 1 {
                Some("zero padding `0`".to_owned())
            } else {
                after_sign.then(|| "`=` alignment".to_owned())
            }
        }
    }
}
