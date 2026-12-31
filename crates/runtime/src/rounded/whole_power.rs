//! A number to a whole power from 2 to 16 or from -16 to -2, such as `x**3` and `r**-6` (roadmap
//! 1.13.47).
//!
//! `power` goes by way of a logarithm. A few products of [`Pair`]s take a fifth of the time, and a
//! base below zero needs nothing else.
//!
//! # The error
//!
//! The low part of `x**n` is at most `n * 2**-53` of the high part in size, so what a product of
//! pairs leaves out, the product of the two low parts, and what it rounds away are below `2**-99`
//! together. A square doubles the error of the pair it squares, and 16 is four squares: the error
//! stays below `2**-95` of the result, and one division more keeps it there. [`ERROR`] is twice
//! that. A result that lies halfway between two floats, or nearer to there than the error, is left
//! to `power`.

use super::arithmetic::{Arithmetic, power_of_two};
use super::pair::Pair;
use super::settled;

/// The error of the pair that holds a power, as a part of its size.
pub(super) const ERROR: f64 = power_of_two(-94);

/// Between these a power, before the division for a negative exponent, has a low part that is a
/// normal float, and so has its inverse.
pub(super) const RANGE: (f64, f64) = (power_of_two(-900), power_of_two(900));

/// `y` without its sign, when it is one of the exponents this module is for.
#[inline(always)]
pub(super) fn whole(y: f64) -> Option<u8> {
    let size = y.abs();
    if !(2.0..=16.0).contains(&size) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 2 to 16"
    )]
    let count = size as u8;
    (f64::from(count) == size).then_some(count)
}

/// The bits of `count`, 2 or more, below its highest one, from the highest: each asks for a square,
/// and a set one for a product with the base too.
#[inline(always)]
pub(super) fn steps(count: u8) -> impl Iterator<Item = bool> {
    (0..count.ilog2())
        .rev()
        .map(move |bit| count >> bit & 1 == 1)
}

/// `x` to the power `y`, or `None` where `y` is not one of the exponents this module is for or the
/// result is not settled.
#[inline(always)]
pub(super) fn whole_power(arithmetic: impl Arithmetic, x: f64, y: f64) -> Option<f64> {
    let count = whole(y)?;
    let base = Pair { high: x, low: 0.0 };
    let mut power = base;
    for odd in steps(count) {
        power = power.times(arithmetic, power);
        if odd {
            power = power.times(arithmetic, base);
        }
    }
    let size = power.high.abs();
    if !(size > RANGE.0 && size < RANGE.1) {
        return None;
    }
    if y < 0.0 {
        power = Pair {
            high: 1.0,
            low: 0.0,
        }
        .over(arithmetic, power);
    }
    settled(power, ERROR * power.high.abs())
}

#[cfg(test)]
mod tests {
    use super::super::arithmetic::{Fused, Separate};
    use super::super::power::wide_power;
    use super::whole_power;

    /// The next of a fixed row of random bits (splitmix64).
    fn next(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mixed = (*state ^ (*state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// Random bases of both signs to every exponent, from near 1.0 to near the ends of `RANGE`,
    /// have the bits of the accurate step, with and without fused multiply-add.
    #[test]
    fn whole_powers_are_correctly_rounded() {
        let mut state = 7;
        for count in 2..=16_i32 {
            let reach = 899 / count;
            let mut settled = 0;
            for turn in 0..2_000 {
                let bits = next(&mut state);
                let size = if turn % 2 == 0 {
                    0
                } else {
                    i32::try_from(bits >> 53).expect("11 bits") % (2 * reach) - reach
                };
                let fraction = f64::from_bits(1.0_f64.to_bits() | bits & ((1 << 52) - 1));
                let x = fraction * 2.0_f64.powi(size);
                for y in [f64::from(count), f64::from(-count)] {
                    let expected = wide_power(x, y).to_float();
                    for (base, expected) in [
                        (x, expected),
                        (-x, if count % 2 == 0 { expected } else { -expected }),
                    ] {
                        let results = [whole_power(Fused, base, y), whole_power(Separate, base, y)];
                        for result in results.into_iter().flatten() {
                            settled += 1;
                            assert_eq!(result.to_bits(), expected.to_bits(), "{base:e}**{y}");
                        }
                    }
                }
            }
            assert!(settled > 15_900, "{settled} of 16,000 for {count}");
        }
    }

    /// Exact powers are settled, those halfway between two floats are not, and neither are other
    /// exponents and powers without a full low part.
    #[test]
    fn what_is_not_settled_is_left_to_the_logarithm() {
        assert_eq!(whole_power(Separate, -3.0, 3.0), Some(-27.0));
        assert_eq!(whole_power(Separate, 2.0, -16.0), Some(1.0 / 65_536.0));
        // The square of 2**27 + 1 has 55 bits, of which the last is a 1 and the one before a 0.
        assert_eq!(
            whole_power(Separate, 134_217_729.0, 2.0),
            Some(18_014_398_777_917_440.0)
        );
        // This odd number's square has 54 bits: halfway.
        assert_eq!(whole_power(Separate, 94_906_267.0, 2.0), None);
        for (x, y) in [
            (3.0, 1.0),
            (3.0, 0.0),
            (3.0, 2.5),
            (3.0, 17.0),
            (3.0, f64::NAN),
            (3.0, f64::INFINITY),
            (0.0, -2.0),
            (-0.0, 3.0),
            (f64::NAN, 2.0),
            (f64::INFINITY, 2.0),
            (f64::NEG_INFINITY, -3.0),
            (1e200, 2.0),
            (1e-160, 2.0),
        ] {
            assert_eq!(whole_power(Separate, x, y), None, "{x}**{y}");
        }
    }
}
