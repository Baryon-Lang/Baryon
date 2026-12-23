//! Range reduction: an angle as a whole number of steps of pi/128 and a small remainder, which
//! is where every trigonometric function starts.
//!
//! `sin(x)` repeats every 2 pi, which is 256 steps, so only the count modulo 256 matters. For a
//! large `x` the count has hundreds of digits and most of them do not matter, so `x` is
//! multiplied by only those digits of 128/pi that do (Payne and Hanek's method).

use super::arithmetic::{Arithmetic, Portable};
use super::pair::Pair;
use super::reduction_tables::TURNS_PER_ANGLE;
use super::wide::{Wide, biased_exponent};

/// The exponent field of `2**16`. An angle below it goes to [`reduce`], one above to
/// [`reduce_large`].
pub(super) const LARGE: i32 = 1023 + 16;

/// 128/pi, the steps in one radian.
const STEPS_PER_RADIAN: f64 = 40.743_665_431_525_21;

/// pi/128, one step in radians.
const STEP: Pair = Pair {
    high: 0.024_543_692_606_170_26,
    low: 9.567_553_118_338_697e-19,
};

/// pi/128 to 128 bits.
const WIDE_STEP: Wide = Wide::new(false, -133, 0xc90f_daa2_2168_c234_c4c6_628b_80dc_1cd1);

/// An angle as `steps * pi / 128 + remainder`.
#[derive(Clone, Copy)]
pub(super) struct Reduced<Remainder> {
    /// The number of steps modulo 256, so `sin(steps * pi / 128)` is a table's entry.
    pub(super) steps: usize,
    /// What is left, in radians, about pi/256 in size at most.
    pub(super) remainder: Remainder,
}

/// The angle `x`, below `2**16` in size, reduced, the remainder right to about `2**-110`.
#[inline(always)]
pub(super) fn reduce(arithmetic: impl Arithmetic, x: f64) -> Reduced<Pair> {
    /// The first 32 bits of -pi/128. A count has at most 22 bits, so a product of the two is
    /// exact.
    const FIRST: f64 = -0.024_543_692_605_220_713;
    /// The next 32 bits of -pi/128.
    const SECOND: f64 = -9.495_469_541_099_947e-13;
    /// What is left of -pi/128.
    const THIRD: f64 = -3.159_791_013_743_673e-23;

    let (count, whole) = nearest(x * STEPS_PER_RADIAN);
    let rest = arithmetic.multiply_add(count, FIRST, x);
    let high = arithmetic.multiply_add(count, SECOND, rest);
    let low = arithmetic.multiply_add(count, SECOND, rest - high);
    Reduced {
        steps: usize::from(whole.to_le_bytes()[0]),
        remainder: Pair {
            high,
            low: arithmetic.multiply_add(count, THIRD, low),
        },
    }
}

/// The finite angle `x`, at least `2**16` in size, reduced, the remainder right to about
/// `2**-110`.
pub(super) fn reduce_large(x: f64) -> Reduced<Pair> {
    let arithmetic = Portable;
    let turns = Turns::new(x);
    let last = arithmetic.multiply_add(turns.scaled, turns.last, turns.third);
    let fraction = Pair::sum(turns.first, turns.second.high);
    let fraction = Pair {
        high: fraction.high,
        low: fraction.low + (turns.second.low + last),
    };
    Reduced {
        steps: turns.steps,
        remainder: fraction.times(arithmetic, STEP),
    }
}

/// The finite angle `x` reduced, the remainder right to about 120 bits.
pub(super) fn reduce_wide(x: f64) -> Reduced<Wide> {
    let (steps, fraction) = if biased_exponent(x) >= LARGE {
        let turns = Turns::new(x);
        let low = Wide::from_float(turns.third)
            .plus(Wide::from_float(turns.scaled * turns.last))
            .plus(Wide::from_float(turns.second.low));
        let high = Wide::from_float(turns.first).plus(Wide::from_float(turns.second.high));
        (turns.steps, high.plus(low))
    } else {
        let (count, whole) = nearest(x * STEPS_PER_RADIAN);
        let [first, second, third, _] =
            TURNS_PER_ANGLE[3].map(|part| Wide::from_float(x).times(Wide::from_float(part)));
        let high = first.plus(Wide::from_float(-count));
        (
            usize::from(whole.to_le_bytes()[0]),
            high.plus(second.plus(third)),
        )
    };
    Reduced {
        steps,
        remainder: fraction.times(WIDE_STEP),
    }
}

/// A large angle in steps: the count modulo 256 and the fraction left, as the sum
/// `first + second + third + scaled * last`.
struct Turns {
    /// The nearest whole number of steps, modulo 256.
    steps: usize,
    /// The first part of the fraction, exact.
    first: f64,
    /// The next part, exact.
    second: Pair,
    /// The part after it, exact.
    third: f64,
    /// The angle divided by a power of two, so a product with a table's entry never overflows.
    scaled: f64,
    /// The last digits of 128/pi used, which `scaled` multiplies.
    last: f64,
}

impl Turns {
    /// The angle `x`, of at least `2**16`, in steps.
    fn new(x: f64) -> Self {
        // Row `i` of the table serves the angles from `2**(16 * i + 14)`, divided by
        // `2**(16 * (i - 3))` so all lie from `2**62` to `2**78`.
        let above = biased_exponent(x) - (1023 + 62);
        let row = usize::try_from((above >> 4) + 3).unwrap_or(0);
        let field = u64::from(((above & 15) + 1023 + 62).unsigned_abs());
        let scaled = f64::from_bits((x.to_bits() & !(0x7ff << 52)) | (field << 52));
        let [high, middle, low, last] = TURNS_PER_ANGLE[row];
        // The high part of the first product is a multiple of 256 steps, so it is dropped.
        let high = Pair::product(Portable, scaled, high);
        let middle = Pair::product(Portable, scaled, middle);
        let low = Pair::product(Portable, scaled, low);
        let (count, whole) = nearest(high.low + middle.high);
        Self {
            steps: usize::from(whole.to_le_bytes()[0]),
            first: (high.low - count) + middle.high,
            second: Pair::sum(middle.low, low.high),
            third: low.low,
            scaled,
            last,
        }
    }
}

/// The whole number nearest `value`, which is below `2**51` in size, as a float and as the last
/// 32 bits of the integer.
///
/// Adding `1.5 * 2**52` leaves no room for a fraction, so the addition rounds to a whole number,
/// whose binary digits are then the last ones of the sum. This takes one addition and one
/// subtraction, where a processor without SSE4.1 needs a call to round a float.
#[inline(always)]
pub(super) fn nearest(value: f64) -> (f64, i32) {
    /// `1.5 * 2**52`.
    const SHIFT: f64 = 6_755_399_441_055_744.0;
    let shifted = value + SHIFT;
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the last 32 bits are what is asked for"
    )]
    let last = shifted.to_bits() as i32;
    (shifted - SHIFT, last)
}
