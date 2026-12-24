//! A unit written as text, `km / s` or `erg / (s cm2)`, read as `AstroPy`'s `u.Unit(text)` reads
//! it (decision 0078 as amended by card 299, roadmap 3.35.9).
//!
//! The grammar is the one `crates/driver/library/astrobaryon_units_text.byn` reads while a
//! program runs, for the units of a file: a number or none, then products divided by one another.
//!
//! - a product is written with spaces, `*` or `.`, and `/` divides what is before it by the whole
//!   product after it, so `J / m s` is `J / (m s)`;
//! - a power is written `m2`, `s-1`, `m**2`, `m^2`, `m(-1)`, `m(1/2)` or `m(0.5)`;
//! - parentheses hold a product, with no `/` in them and no power after them;
//! - the number in front may be a power of ten: `1e-17`, `10**-17`, `10^3` or `10-17`.
//!
//! This module knows no unit's name: its caller finds each (the `named_units` module), so the unit
//! read is the one the same names written with `u.` make.

use crate::units::fraction;
use types::{Exponent, Unit};

/// How deep parentheses may stand in one another: far past any real unit, and few enough that
/// reading them, a call for each, cannot run out of stack.
const DEEPEST: usize = 32;

/// `AstroPy`'s functions of a unit, which make the logarithmic units that are not built yet, or
/// `sqrt`, written here as a power.
const FUNCTIONS: [&str; 7] = ["sqrt", "ln", "exp", "log", "mag", "dB", "dex"];

/// Why a text is not a unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TextError {
    /// The text does not follow the grammar.
    Syntax,
    /// A character no unit's text has.
    Character(char),
    /// A name that is no unit's.
    Name(String),
    /// A function of a unit, such as `mag(AB)`.
    Function(String),
    /// A power or a scale outside the range units are kept in.
    Range,
}

/// One piece of a unit's text. Spaces only separate pieces.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece<'a> {
    /// A unit's name.
    Name(&'a str),
    /// The name of one of [`FUNCTIONS`] with its parenthesis after it.
    Function(&'a str),
    /// A number without a fraction, `10` or `10.`.
    Whole(f64),
    /// Any other number, `0.5` or `1e3`.
    Decimal(f64),
    /// A sign with a digit after it: whether it is `-`.
    Sign(bool),
    /// `*` or `.`.
    Times,
    /// `/`.
    Over,
    /// `**` or `^`.
    Power,
    /// `(`.
    Open,
    /// `)`.
    Close,
}

/// The unit that `text` writes, with `named` giving the unit each name in it stands for.
///
/// # Errors
///
/// [`TextError`] when the text is empty or no unit, or when `named` does not know a name.
pub(crate) fn unit_of_text(
    text: &str,
    named: &mut dyn FnMut(&str) -> Option<Unit>,
) -> Result<Unit, TextError> {
    let pieces = pieces(text)?;
    let mut reader = Reader {
        pieces: &pieces,
        at: 0,
        named,
    };
    let scale = reader.scale()?;
    let unit = if reader.at > 0 && reader.at == pieces.len() {
        Unit::number()
    } else if reader.takes(Piece::Over) {
        let under = reader.factor(0)?;
        Unit::number().divide(&under).ok_or(TextError::Range)?
    } else {
        let mut unit = reader.product(0)?;
        while reader.takes(Piece::Over) {
            let under = reader.product(0)?;
            unit = unit.divide(&under).ok_or(TextError::Range)?;
        }
        unit
    };
    if reader.at != pieces.len() {
        return Err(TextError::Syntax);
    }
    if scale.to_bits() == 1.0_f64.to_bits() {
        return Ok(unit);
    }
    unit.scaled(scale).ok_or(TextError::Range)
}

/// The number that `text` starts with, as `3` in `3 km / s`, and the text after it, for
/// `u.Quantity("3 km / s")`. `None` when it starts with none, or with one that `AstroPy` refuses:
/// a number with another point or sign right after it.
pub(crate) fn number_and_unit(text: &str) -> Option<(f64, &str)> {
    let text = text.trim();
    let sign = usize::from(text.starts_with(['+', '-']));
    let end = sign + number_length(&text[sign..]);
    let after = &text[end..];
    if end == sign || after.starts_with(['.', '+', '-']) {
        return None;
    }
    Some((text[..end].parse().ok()?, after.trim()))
}

/// How many bytes the number at the start of `text` takes: digits with a point after or among
/// them, or a point and digits, then an exponent when one follows. Zero when none starts there.
fn number_length(text: &str) -> usize {
    let digits = |from: usize| {
        let rest = text.as_bytes().get(from..).unwrap_or_default();
        rest.iter().take_while(|byte| byte.is_ascii_digit()).count()
    };
    let whole = digits(0);
    let mut end = whole;
    if text[end..].starts_with('.') {
        let after = digits(end + 1);
        if whole + after == 0 {
            return 0;
        }
        end += 1 + after;
    }
    if end > 0 && text[end..].starts_with(['e', 'E']) {
        let sign = usize::from(text[end + 1..].starts_with(['+', '-']));
        let power = digits(end + 1 + sign);
        if power > 0 {
            end += 1 + sign + power;
        }
    }
    end
}

/// The pieces of `text`.
fn pieces(text: &str) -> Result<Vec<Piece<'_>>, TextError> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(letter) = rest.chars().next() {
        let number = number_length(rest);
        let name = rest.find(|other| !in_name(other)).unwrap_or(rest.len());
        let (piece, length) = if number > 0 {
            let written = &rest[..number];
            let digits = written.strip_suffix('.').unwrap_or(written);
            let value = written.parse().map_err(|_| TextError::Syntax)?;
            if digits.bytes().all(|byte| byte.is_ascii_digit()) {
                (Piece::Whole(value), number)
            } else {
                (Piece::Decimal(value), number)
            }
        } else if name > 0 {
            let called = &rest[..name];
            let opens = rest[name..].trim_start_matches(' ').starts_with('(');
            if opens && FUNCTIONS.contains(&called) {
                (Piece::Function(called), name)
            } else {
                (Piece::Name(called), name)
            }
        } else {
            let after = &rest[letter.len_utf8()..];
            match letter {
                ' ' => {
                    rest = after;
                    continue;
                }
                '*' if after.starts_with('*') => (Piece::Power, 2),
                '^' => (Piece::Power, 1),
                '*' | '.' => (Piece::Times, 1),
                '/' => (Piece::Over, 1),
                '(' => (Piece::Open, 1),
                ')' => (Piece::Close, 1),
                '+' | '-' if after.starts_with(|next: char| next.is_ascii_digit()) => {
                    (Piece::Sign(letter == '-'), 1)
                }
                _ => return Err(TextError::Character(letter)),
            }
        };
        pieces.push(piece);
        rest = &rest[length..];
    }
    Ok(pieces)
}

/// Whether `letter` can be part of a unit's name: an ASCII letter, `_`, `%`, or one of the other
/// letters `AstroPy`'s names use.
fn in_name(letter: char) -> bool {
    letter.is_ascii_alphabetic() || "_%µÅΩμℓ".contains(letter)
}

/// Reads the pieces of a unit's text from left to right.
struct Reader<'a> {
    /// All the pieces of the text.
    pieces: &'a [Piece<'a>],
    /// The place of the next piece to read.
    at: usize,
    /// The unit a name stands for.
    named: &'a mut dyn FnMut(&str) -> Option<Unit>,
}

impl<'a> Reader<'a> {
    /// The next piece, without reading past it.
    fn next(&self) -> Option<Piece<'a>> {
        self.pieces.get(self.at).copied()
    }

    /// Reads past the next piece when it is `piece`, and says whether it was.
    fn takes(&mut self, piece: Piece<'_>) -> bool {
        let found = self.next() == Some(piece);
        self.at += usize::from(found);
        found
    }

    /// Reads past a sign, and returns whether it was `-`; `false` when there is none.
    fn negative(&mut self) -> bool {
        let Some(Piece::Sign(negative)) = self.next() else {
            return false;
        };
        self.at += 1;
        negative
    }

    /// The product at this place, up to its end, a `/` or a `)`; `depth` parentheses hold it.
    fn product(&mut self, depth: usize) -> Result<Unit, TextError> {
        let mut unit = self.factor(depth)?;
        loop {
            let times = self.takes(Piece::Times);
            let another = matches!(
                self.next(),
                Some(Piece::Name(_) | Piece::Function(_) | Piece::Open)
            );
            if !times && !another {
                return Ok(unit);
            }
            let factor = self.factor(depth)?;
            unit = unit.multiply(&factor).ok_or(TextError::Range)?;
        }
    }

    /// One unit with its power, or a product in parentheses.
    fn factor(&mut self, depth: usize) -> Result<Unit, TextError> {
        let piece = self.next().ok_or(TextError::Syntax)?;
        self.at += 1;
        match piece {
            Piece::Name(name) => {
                let found = (self.named)(name).ok_or_else(|| TextError::Name(name.to_owned()))?;
                let raised = self.takes(Piece::Power)
                    || matches!(
                        self.next(),
                        Some(Piece::Whole(_) | Piece::Sign(_) | Piece::Open)
                    );
                if !raised {
                    return Ok(found);
                }
                let power = self.power()?;
                found.power(power).ok_or(TextError::Range)
            }
            Piece::Open if depth < DEEPEST => {
                let inside = self.product(depth + 1)?;
                if self.takes(Piece::Close) {
                    Ok(inside)
                } else {
                    Err(TextError::Syntax)
                }
            }
            Piece::Function(name) => Err(TextError::Function(name.to_owned())),
            _ => Err(TextError::Syntax),
        }
    }

    /// A whole number with a sign or none.
    fn whole(&mut self) -> Result<f64, TextError> {
        let negative = self.negative();
        let Some(Piece::Whole(number)) = self.next() else {
            return Err(TextError::Syntax);
        };
        self.at += 1;
        Ok(if negative { -number } else { number })
    }

    /// A power: `2`, `-1`, `(-1)`, `(1/2)` or `(0.5)`.
    fn power(&mut self) -> Result<Exponent, TextError> {
        if !self.takes(Piece::Open) {
            return fraction(self.whole()?).ok_or(TextError::Range);
        }
        let before = self.at;
        let negative = self.negative();
        let power = if let Some(Piece::Decimal(number)) = self.next() {
            self.at += 1;
            fraction(if negative { -number } else { number })
        } else {
            self.at = before;
            let top = self.whole()?;
            let bottom = if self.takes(Piece::Over) {
                self.whole()?
            } else {
                1.0
            };
            if bottom == 0.0 {
                return Err(TextError::Syntax);
            }
            fraction(top / bottom)
        };
        if self.takes(Piece::Close) {
            power.ok_or(TextError::Range)
        } else {
            Err(TextError::Syntax)
        }
    }

    /// The number the text starts with, and the `*` after it when there is one: `1` when the text
    /// starts with a unit. A power written straight after a first number needs that number to be
    /// 10, and `3 10**8` is three times one, as in `AstroPy`.
    fn scale(&mut self) -> Result<f64, TextError> {
        let signed = matches!(self.next(), Some(Piece::Sign(_)));
        let negative = self.negative();
        let (mut value, whole) = match self.next() {
            Some(Piece::Whole(number)) => (number, true),
            Some(Piece::Decimal(number)) => (number, false),
            _ if signed => return Err(TextError::Syntax),
            _ => return Ok(1.0),
        };
        self.at += 1;
        if let Some(Piece::Whole(base)) = self.next() {
            self.at += 1;
            if !self.takes(Piece::Power) && !matches!(self.next(), Some(Piece::Sign(_))) {
                return Err(TextError::Syntax);
            }
            value *= as_power(base, self.power()?);
        } else if whole && !signed {
            // `10(-17)` is a power, and `AstroPy` refuses any other parenthesis here, `10 (m s)`.
            let raised = self.takes(Piece::Power);
            let signed = self.pieces.get(self.at + 1);
            if !raised
                && self.next() == Some(Piece::Open)
                && !matches!(signed, Some(Piece::Sign(_)))
            {
                return Err(TextError::Syntax);
            }
            if raised || matches!(self.next(), Some(Piece::Sign(_) | Piece::Open)) {
                if value.to_bits() != 10.0_f64.to_bits() {
                    return Err(TextError::Syntax);
                }
                value = as_power(value, self.power()?);
            }
        }
        if self.takes(Piece::Times) && self.next().is_none() {
            return Err(TextError::Syntax);
        }
        Ok(if negative { -value } else { value })
    }
}

/// `base` raised to `power`.
fn as_power(base: f64, power: Exponent) -> f64 {
    base.powf(f64::from(power.numerator()) / f64::from(power.denominator()))
}

#[cfg(test)]
mod tests {
    use super::{TextError, number_and_unit, unit_of_text};
    use types::{BaseUnit, Unit};

    /// The unit `text` writes, as text, where the only names are `m`, `s` and `kg`.
    fn read(text: &str) -> Result<String, TextError> {
        let mut named = |name: &str| match name {
            "m" => Some(Unit::base(BaseUnit::Metre)),
            "s" => Some(Unit::base(BaseUnit::Second)),
            "kg" => Some(Unit::base(BaseUnit::Kilogram)),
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
        assert_eq!(read("mag (m)"), Err(TextError::Function("mag".to_owned())));
        assert_eq!(read("m200"), Err(TextError::Range));
        assert_eq!(read("0 m"), Err(TextError::Range));
        let deep = "(".repeat(100_000);
        assert_eq!(read(&deep), Err(TextError::Syntax));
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
}
