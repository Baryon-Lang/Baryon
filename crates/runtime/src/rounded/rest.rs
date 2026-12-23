//! The first step of a sine and a cosine: the sum of angles in as few operations as leave a result
//! that is nearly always decided (roadmap 1.13.31).
//!
//! The `reduction` module gives an angle as `a + r + l`: `a` a multiple of pi/128, `r` at most
//! pi/256 in size, which is below `2**-6.3`, and `l` a correction to `r`. With `S` and `s` the high
//! and low parts of `sin(a)` in the table, and `C` and `c` those of `cos(a)`,
//!
//! ```text
//! sin(a + r + l) = S + C*r + (s + S * (cos(r + l) - 1) + C * (sin(r + l) - r) + c*r)
//! ```
//!
//! Only `S + C*r` is computed exactly, as a pair. What is in the outer brackets is below
//! `2**-13.6`, so one float holds it to about 66 bits after the point. The cosine is the
//! same with `C` for `S` and `-S` for `C`.
//!
//! # The error bound
//!
//! With `u` for `2**-53`, half a unit in the last place of 1.0, these errors grow with `r**2`:
//!
//! | Error | Fused | Separate |
//! | --- | --- | --- |
//! | `cos(r + l) - 1`, about `r**2 / 2`, rounded 3 or 4 times | `1.5 u r**2` | `2 u r**2` |
//! | Its product with `S`, where that is rounded on its own | | `0.5 u r**2` |
//! | Six sums up to the test's own, each about `r**2 / 2` at most | `3 u r**2` | `3 u r**2` |
//! | `l * r**2 / 2`, left out of `sin(r + l)`; `l` is below `0.8 u` | `0.4 u r**2` | `0.4 u r**2` |
//! | All terms in `r**3` and higher powers, together | `0.1 u r**2` | `0.1 u r**2` |
//!
//! That is at most `6 u r**2`, and [`ERROR_PER_SQUARE`] allows `7 u r**2`. The six sums also hold
//! `s`, `l` and the two rounding errors of the exact pair, together below `2.2 u`, which adds
//! at most `10 u**2`. The reduction and the table are right to about `u**2 / 2` each.
//! [`ERROR_LEAST`] allows `16 u**2`. The tests measure the error against the accurate step's
//! result: the largest is 0.4 of the bound.
//!
//! The test leaves about one angle in a thousand undecided. The step of the `trigonometry` module
//! that computes everything in pairs, whose bound is a hundred times tighter, follows for those.

use super::arithmetic::{Arithmetic, power_of_two};
use super::pair::Pair;

/// The part of the error bound that grows with the square of the rest of the angle:
/// `7 * 2**-53`.
pub(super) const ERROR_PER_SQUARE: f64 = 7.0 * power_of_two(-53);

/// The part of the error bound that is always there.
pub(super) const ERROR_LEAST: f64 = power_of_two(-102);

/// The rest `r + l` of an angle past a multiple of pi/128, as the sum of angles needs it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rest {
    /// `r`, the high part.
    high: f64,
    /// `sin(r + l) - r`.
    sine: f64,
    /// `cos(r + l) - 1`.
    cosine: f64,
    /// A bound on the error of a result made from these.
    pub(super) error: f64,
}

impl Rest {
    /// What the sum of angles needs of `rest`, about pi/256 in size at most.
    #[inline(always)]
    pub(super) fn new(arithmetic: impl Arithmetic, rest: Pair) -> Self {
        let Pair { high, low } = rest;
        let square = high * high;
        // The Taylor series: -r**3/6 + r**5/120 - r**7/5040 + l.
        let odd = arithmetic.multiply_add(square, -1.0 / 5040.0, 1.0 / 120.0);
        let odd = arithmetic.multiply_add(square, odd, -1.0 / 6.0);
        // The Taylor series: -r**2/2 + r**4/24 - r**6/720 + r**8/40320 - r * l.
        let even = arithmetic.multiply_add(square, 1.0 / 40320.0, -1.0 / 720.0);
        let even = arithmetic.multiply_add(square, even, 1.0 / 24.0);
        let even = arithmetic.multiply_add(square, even, -0.5);
        Self {
            high,
            sine: arithmetic.multiply_add(square * high, odd, low),
            cosine: arithmetic.multiply_add(square, even, -(high * low)),
            error: arithmetic.multiply_add(square, ERROR_PER_SQUARE, ERROR_LEAST),
        }
    }

    /// The sine of `a` plus this rest, right to [`error`](Self::error), where `sine` and `cosine`
    /// are those of `a`. Given the cosine and the negated sine of `a`, it is the cosine.
    #[inline(always)]
    pub(super) fn sine_past(self, arithmetic: impl Arithmetic, sine: Pair, cosine: Pair) -> Pair {
        let product = Pair::product(arithmetic, cosine.high, self.high);
        // The sine of a multiple of pi/128 is 0 or at least twice the largest rest.
        let total = Pair::sum(sine.high, product.high);
        let low = arithmetic.multiply_add(sine.high, self.cosine, sine.low);
        let low = arithmetic.multiply_add(cosine.high, self.sine, low);
        let low = arithmetic.multiply_add(cosine.low, self.high, low);
        Pair {
            high: total.high,
            low: total.low + (low + product.low),
        }
    }
}
