//! The fewest digits that read back as a float, chosen as Python's `repr` chooses them.
//!
//! Every place the runtime writes a float as text starts from these digits: `print`, f-strings,
//! printed arrays and files. Of the numbers with the fewest digits that read back as the value,
//! Python's `repr` and `NumPy` take the nearest, and of two equally near the one whose last digit
//! is even. `1125899906842624.25` lies halfway between `...4.2` and `...4.3`, and Python writes
//! `...4.2`, where Rust's own `{:e}` writes `...4.3`. The same happens to about 1 in 300 `f32`
//! values, such as `45635.3125`.
//!
//! [`decimal`] finds them in a few multiplications of whole numbers, about a fifth of the time that
//! formatting with `{:e}` and testing for such a tie took before.

mod schubfach;

pub(crate) use schubfach::{Decimal, Digits};
use schubfach::{Parts, fewest};
use std::fmt::LowerExp;

/// A binary floating-point type whose exact value the shortest digits are worked out from.
pub(crate) trait Binary: Copy {
    /// The value without its sign, or `None` for an infinity or NaN.
    fn parts(self) -> Option<Parts>;

    /// Whether the value has a minus sign, `-0.0` included.
    fn is_negative(self) -> bool;
}

impl Binary for f64 {
    fn parts(self) -> Option<Parts> {
        let bits = self.to_bits();
        let stored = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
        let fraction = bits & ((1 << 52) - 1);
        match stored {
            0x7ff => None,
            0 => Some(Parts {
                whole: fraction,
                power: -1074,
                uneven: false,
            }),
            _ => Some(Parts {
                whole: fraction | (1 << 52),
                power: stored - 1075,
                uneven: fraction == 0 && stored > 1,
            }),
        }
    }

    fn is_negative(self) -> bool {
        self.is_sign_negative()
    }
}

impl Binary for f32 {
    fn parts(self) -> Option<Parts> {
        let bits = self.to_bits();
        let stored = i32::try_from((bits >> 23) & 0xff).unwrap_or(0);
        let fraction = u64::from(bits & ((1 << 23) - 1));
        match stored {
            0xff => None,
            0 => Some(Parts {
                whole: fraction,
                power: -149,
                uneven: false,
            }),
            _ => Some(Parts {
                whole: fraction | (1 << 23),
                power: stored - 150,
                uneven: fraction == 0 && stored > 1,
            }),
        }
    }

    fn is_negative(self) -> bool {
        self.is_sign_negative()
    }
}

/// The fewest digits that read back as `value` without its sign, as a number, or `None` for an
/// infinity or NaN. It allocates nothing: f-strings and the CSV writer use it for every float.
pub(crate) fn decimal<T: Binary>(value: T) -> Option<Decimal> {
    value.parts().map(fewest)
}

/// The length of the longest text of a float, `-1.2345678901234567e-308`.
const LONGEST: usize = 24;

/// [`decimal`]'s digits in the form Rust's `{:e}` has, such as `-1.5e-7`, with `inf` and `NaN`
/// written as `{:e}` writes them.
pub(crate) fn shortest<T: Binary + LowerExp>(value: T) -> String {
    let Some(decimal) = decimal(value) else {
        return format!("{value:e}");
    };
    let digits = Digits::of(decimal.digits);
    let (first, rest) = digits.text().split_at(1);
    let exponent = decimal.first_exponent();
    // Put together by hand: a call of `format!` takes longer than finding the digits.
    let mut text = String::with_capacity(LONGEST);
    if value.is_negative() {
        text.push('-');
    }
    text.push_str(first);
    if !rest.is_empty() {
        text.push('.');
        text.push_str(rest);
    }
    text.push_str(if exponent < 0 { "e-" } else { "e" });
    text.push_str(Digits::of(u64::from(exponent.unsigned_abs())).text());
    text
}

#[cfg(test)]
mod tests {
    use super::shortest;
    use std::fmt::LowerExp;
    use std::str::FromStr;

    /// The same rule by Rust's formatting: `{:e}` for the count of digits, and the correctly
    /// rounded number of as many digits where that reads back. [`shortest`] must agree everywhere.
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
    fn every_value_has_the_digits_of_the_reference() {
        let mut state = 0x9e37_79b9_7f4a_7c15;
        for _ in 0..400_000 {
            let bits = next(&mut state);
            let wide = f64::from_bits(bits);
            assert_eq!(shortest(wide), reference(wide), "{bits:#x}");
            let narrow = f32::from_bits(u32::try_from(bits >> 32).unwrap_or(0));
            assert_eq!(shortest(narrow), reference(narrow), "{bits:#x}");
        }
        // The powers of two, below which floats lie closer together, and their neighbours.
        for stored in 0..2047_u64 {
            for step in -2..=2_i64 {
                let wide = f64::from_bits((stored << 52).saturating_add_signed(step));
                assert_eq!(shortest(wide), reference(wide), "{stored} {step}");
            }
        }
        for stored in 0..255_u32 {
            for step in -2..=2_i32 {
                let narrow = f32::from_bits((stored << 23).saturating_add_signed(step));
                assert_eq!(shortest(narrow), reference(narrow), "{stored} {step}");
            }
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
