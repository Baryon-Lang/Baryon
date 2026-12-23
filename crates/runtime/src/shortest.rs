//! The fewest digits that read back as a float, chosen as Python's `repr` chooses them.
//!
//! Rust's `{:e}` gives the fewest significant digits that read back as the same value, and every
//! place the runtime writes a float as text starts from it: `print`, f-strings and printed
//! arrays. When two strings of that length both read back and lie equally far from
//! the value, Rust takes the upper one, while Python's `repr` and `NumPy` take the one whose last
//! digit is even. `1125899906842624.25` lies halfway between `...4.2` and `...4.3`: Rust writes
//! `...4.3`, Python `...4.2`. The same happens to an `f32` such as `45635.3125`, often enough
//! (about 1 in 300 random values) that printed `f32` arrays disagreed with `NumPy`.
//!
//! [`shortest`] keeps Rust's length and takes the correctly rounded digits of that length, which
//! Rust's `{:.Ne}` rounds halves to even, whenever they read back. They are then the closest
//! string of the fewest digits, with ties to even, which is exactly Python's choice. When they do
//! not read back, which happens only next to a power of two where the values below are closer
//! together, the other candidate is the only one that does, and it is Rust's.
//!
//! A tie needs the value to lie exactly halfway between two strings of the fewest digits, which
//! [`Binary::may_tie`] decides from the value's bits in a few integer operations. Only then is
//! the value formatted a second time and parsed, so almost every value costs one `{:e}`.

use std::fmt::{LowerExp, Write};
use std::str::FromStr;

/// A binary floating-point type whose exact value [`shortest`] can test for a tie.
pub(crate) trait Binary: Copy {
    /// The value as `odd * 2^power`, `odd` an odd whole number, or `None` for zero, an infinity
    /// or NaN.
    fn odd_parts(self) -> Option<(u64, i32)>;

    /// Whether the value can lie exactly halfway between two strings of `digits` significant
    /// digits whose first digit stands for `10^exponent`: whether it is an odd multiple of
    /// `5 * 10^(exponent - digits)`. That needs `odd * 2^power` to hold exactly that power of
    /// two, so `power == exponent - digits`, and, where that is not negative, `odd` to be a
    /// multiple of `5^(power + 1)`.
    fn may_tie(self, digits: i32, exponent: i32) -> bool {
        let Some((odd, power)) = self.odd_parts() else {
            return false;
        };
        if power != exponent - digits {
            return false;
        }
        match u32::try_from(power + 1) {
            Ok(times) => 5_u64.checked_pow(times).is_some_and(|five| odd % five == 0),
            Err(_) => true,
        }
    }
}

impl Binary for f64 {
    fn odd_parts(self) -> Option<(u64, i32)> {
        if self == 0.0 || !self.is_finite() {
            return None;
        }
        let bits = self.to_bits();
        let stored = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
        let fraction = bits & ((1 << 52) - 1);
        let (whole, power) = if stored == 0 {
            (fraction, -1074)
        } else {
            (fraction | (1 << 52), stored - 1075)
        };
        let zeros = whole.trailing_zeros();
        Some((whole >> zeros, power + i32::try_from(zeros).unwrap_or(0)))
    }
}

impl Binary for f32 {
    fn odd_parts(self) -> Option<(u64, i32)> {
        if self == 0.0 || !self.is_finite() {
            return None;
        }
        let bits = self.to_bits();
        let stored = i32::try_from((bits >> 23) & 0xff).unwrap_or(0);
        let fraction = u64::from(bits & ((1 << 23) - 1));
        let (whole, power) = if stored == 0 {
            (fraction, -149)
        } else {
            (fraction | (1 << 23), stored - 150)
        };
        let zeros = whole.trailing_zeros();
        Some((whole >> zeros, power + i32::try_from(zeros).unwrap_or(0)))
    }
}

/// `value` in Rust's `{:e}` form, with the fewest digits that read back as `value`, a tie between
/// two such strings going to the even last digit as in Python's `repr`. `inf` and `NaN` are
/// written as `{:e}` writes them.
///
/// It formats `value` once, and a second time with a parse only when the value lies exactly
/// halfway between two strings of the fewest digits, which [`Binary::may_tie`] decides.
pub(crate) fn shortest<T>(value: T) -> String
where
    T: Binary + LowerExp + FromStr + PartialEq,
{
    shortest_with(value, str::to_owned)
}

/// [`shortest`]'s text handed to `use_text`, formatted on the stack: no allocation, unless the
/// value is a tie. The plain f-string and CSV paths use it for every float they write.
pub(crate) fn shortest_with<T, R>(value: T, use_text: impl FnOnce(&str) -> R) -> R
where
    T: Binary + LowerExp + FromStr + PartialEq,
{
    let mut held = Held::default();
    if write!(held, "{value:e}").is_err() {
        return use_text(&tied(value, format!("{value:e}")));
    }
    let fewest = held.text();
    let Some((mantissa, exponent)) = fewest.split_once('e') else {
        return use_text(fewest);
    };
    let digits = mantissa.bytes().filter(u8::is_ascii_digit).count();
    let (Ok(count), Ok(exponent)) = (i32::try_from(digits), exponent.parse::<i32>()) else {
        return use_text(fewest);
    };
    if value.may_tie(count, exponent) {
        use_text(&tied(value, fewest.to_owned()))
    } else {
        use_text(fewest)
    }
}

/// `fewest`, or the correctly rounded string of as many digits when it differs and reads back
/// as `value`: the choice between two strings of the fewest digits at a tie.
fn tied<T: LowerExp + FromStr + PartialEq + Copy>(value: T, fewest: String) -> String {
    let Some((mantissa, _)) = fewest.split_once('e') else {
        return fewest;
    };
    let digits = mantissa.bytes().filter(u8::is_ascii_digit).count();
    let nearest = format!("{value:.*e}", digits.saturating_sub(1));
    if nearest != fewest && nearest.parse::<T>().is_ok_and(|read| read == value) {
        nearest
    } else {
        fewest
    }
}

/// Room on the stack for a float's `{:e}` text, the longest of which, an `f64` such as
/// `-2.2250738585072014e-308`, takes 24 bytes. Writing past it fails, and the caller formats
/// on the heap instead.
#[derive(Default)]
struct Held {
    /// The bytes written so far.
    bytes: [u8; 32],
    /// How many of `bytes` hold text.
    length: usize,
}

impl Held {
    /// The text written so far.
    fn text(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.length]).unwrap_or("")
    }
}

impl Write for Held {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.length + text.len();
        let room = self
            .bytes
            .get_mut(self.length..end)
            .ok_or(std::fmt::Error)?;
        room.copy_from_slice(text.as_bytes());
        self.length = end;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::shortest;
    use std::fmt::LowerExp;
    use std::str::FromStr;

    /// The rule without the tie test: both candidates formatted, the nearer parsed, for every
    /// value. [`shortest`] must agree with it everywhere.
    fn reference<T: Copy + LowerExp + FromStr + PartialEq>(value: T) -> String {
        let fewest = format!("{value:e}");
        let Some((mantissa, _)) = fewest.split_once('e') else {
            return fewest;
        };
        let digits = mantissa.bytes().filter(u8::is_ascii_digit).count();
        let nearest = format!("{value:.*e}", digits.saturating_sub(1));
        if nearest != fewest && nearest.parse::<T>().is_ok_and(|read| read == value) {
            nearest
        } else {
            fewest
        }
    }

    /// A step of xorshift64, for bit patterns spread over every exponent.
    fn next(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    #[test]
    fn the_tie_test_changes_no_value() {
        let mut state = 0x9e37_79b9_7f4a_7c15;
        for _ in 0..400_000 {
            let bits = next(&mut state);
            let wide = f64::from_bits(bits);
            assert_eq!(shortest(wide), reference(wide), "{bits:#x}");
            let narrow = f32::from_bits(u32::try_from(bits >> 32).unwrap_or(0));
            assert_eq!(shortest(narrow), reference(narrow), "{bits:#x}");
        }
        // Values with few decimal digits, where ties live: k / 2^j and k * 2^j for small k.
        for whole in 1..2_000_u32 {
            for power in -40..40 {
                let wide = f64::from(whole) * 2.0_f64.powi(power);
                assert_eq!(shortest(wide), reference(wide), "{whole} {power}");
                #[allow(clippy::cast_possible_truncation, reason = "a test value, any f32")]
                let narrow = wide as f32;
                assert_eq!(shortest(narrow), reference(narrow), "{whole} {power}");
            }
        }
    }

    #[test]
    fn a_tie_between_the_fewest_digits_goes_to_the_even_one() {
        // Built by arithmetic, since a literal of these values has more digits than clippy
        // allows: 2^50 + 0.25, 45635.3125 and 2425435.25, each exact.
        let large = 2.0_f64.powi(50) + 0.25;
        let single = 730_165.0_f32 / 16.0;
        let wide = 9_701_741.0_f32 / 4.0;
        assert_eq!(shortest(large), "1.1258999068426242e15");
        assert_eq!(shortest(single), "4.5635312e4");
        assert_eq!(shortest(wide), "2.4254352e6");
        assert_eq!(shortest(-single), "-4.5635312e4");
    }

    #[test]
    fn values_without_a_tie_keep_rusts_digits() {
        for value in [
            0.1,
            0.3,
            0.1 + 0.2,
            1e16,
            5e-324,
            f64::MAX,
            2.0_f64.powi(60),
            -0.0,
        ] {
            assert_eq!(shortest(value), format!("{value:e}"));
        }
        for value in [0.1_f32, 16_777_216.0, f32::MIN_POSITIVE, f32::MAX] {
            assert_eq!(shortest(value), format!("{value:e}"));
        }
        assert_eq!(shortest(f64::NAN), "NaN");
        assert_eq!(shortest(f64::NEG_INFINITY), "-inf");
    }
}
