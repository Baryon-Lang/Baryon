//! What kind of characters a text is made of, for `text.isalpha()` and the tests beside it
//! (roadmap 1.7.91), each as Python 3.13 answers it.
//!
//! ASCII is answered without a table. Rust's own tests are used where they are Python's: its
//! `is_alphabetic` is not, since it counts marks that are no letters, such as `"ः"`.

mod tables;

use super::{digits, is_python_whitespace, title};
use tables::{DIGITS_ONLY, LETTERS, NUMERALS};

/// A test Python makes of every character of a text, which has at least one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `isalpha`: a letter.
    Alphabetic,
    /// `isalnum`: a letter or a character that stands for a number.
    Alphanumeric,
    /// `isdecimal`: a digit that writes numbers in base ten, in any script.
    Decimal,
    /// `isnumeric`: a digit, a fraction or any other character that stands for a number.
    Numeric,
    /// `isspace`: whitespace, as `split` sees it.
    Whitespace,
    /// `islower`: no letter in upper or title case. At least one is in lower case; characters
    /// with no case are allowed beside it.
    Lower,
    /// `isupper`: as [`Lower`](Self::Lower), with the cases the other way round.
    Upper,
}

impl Kind {
    /// The kind compiled code passes as `code`, in the order they are declared: 0 for `isalpha`
    /// up to 6 for `isupper`, which any other value means too.
    pub(crate) fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Alphabetic,
            1 => Self::Alphanumeric,
            2 => Self::Decimal,
            3 => Self::Numeric,
            4 => Self::Whitespace,
            5 => Self::Lower,
            _ => Self::Upper,
        }
    }
}

/// Whether `text` is of `kind`, as Python's method of that name says. Empty text is of none.
///
/// Cost: one pass, which stops at the first character that settles it; a character outside
/// ASCII may take a search of a table of a few hundred ranges.
pub(crate) fn is_kind(text: &str, kind: Kind) -> bool {
    let all = |test: fn(char) -> bool| !text.is_empty() && text.chars().all(test);
    match kind {
        Kind::Alphabetic => all(is_letter),
        Kind::Alphanumeric => all(|character| is_letter(character) || is_numeric(character)),
        Kind::Decimal => {
            all(|character| digits::is_digit(character) && !within(&DIGITS_ONLY, character))
        }
        Kind::Numeric => all(is_numeric),
        Kind::Whitespace => all(is_python_whitespace),
        Kind::Lower => one_case(text, char::is_lowercase, char::is_uppercase),
        Kind::Upper => one_case(text, char::is_uppercase, char::is_lowercase),
    }
}

/// Whether `text` has a character that `wanted` accepts, and none that `other` accepts or that
/// is in title case.
fn one_case(text: &str, wanted: fn(char) -> bool, other: fn(char) -> bool) -> bool {
    let mut found = false;
    for character in text.chars() {
        if other(character) || title::is_title_letter(character) {
            return false;
        }
        found = found || wanted(character);
    }
    found
}

/// Whether `character` is a letter, as Python's `isalpha` sees it.
fn is_letter(character: char) -> bool {
    if character.is_ascii() {
        return character.is_ascii_alphabetic();
    }
    within(&LETTERS, character)
}

/// Whether `character` stands for a number, as Python's `isnumeric` sees it.
fn is_numeric(character: char) -> bool {
    digits::is_digit(character) || (!character.is_ascii() && within(&NUMERALS, character))
}

/// Whether `character` is inside one of `ranges`, the first and last characters of each, in
/// order.
fn within(ranges: &[u32], character: char) -> bool {
    let code = u32::from(character);
    let before = ranges.partition_point(|&edge| edge < code);
    // An odd number of edges below it means a range has begun and not ended; an edge itself is
    // inside its range.
    before % 2 == 1 || ranges.get(before) == Some(&code)
}
