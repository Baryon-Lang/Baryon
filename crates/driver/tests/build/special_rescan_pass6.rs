//! `special` at the sixth pre-tag re-scan's findings (roadmap 1.9.370 to 1.9.383), judged against
//! the stated ranges of `docs/reference/special-ranges.md`. Each true value is mpmath's at 40
//! digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `hyp0f1` for b above 0 at a hugely negative x (roadmap 1.9.380, issue #1126): the downward
/// recurrence took `int` of −x − b before testing it against its step limit, and `int` of a
/// float past 9.2e18 stopped the program; from |x| = 1.7e7 it gave NaN. The value has
/// underflowed there, and the Bessel form's ±0 stands.
#[test]
fn hyp0f1_at_a_hugely_negative_x() -> io::Result<()> {
    let program = "\
from special import hyp0f1


def main():
    print(hyp0f1(100.5, -1e20))
    print(hyp0f1(10.0, -1e100))
    print(hyp0f1(30.0, -1e300))
    print(hyp0f1(100.5, -1e15))
    print(hyp0f1(10.0, -1e60))
    print(hyp0f1(1000.0, -2.4e4))
";
    matches(
        "special-rescan6-hyp0f1-huge-x",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (-9.800_860_365_239_435e-281, 1e-14),
            (2.804_147_282_807_449e-11, 1e-14),
        ],
    )
}

/// `polygamma(1, x)` where the value is subnormal (roadmap 1.9.379, issue #1125): the product
/// n!/xⁿ⁺¹ started from 1/x, itself subnormal from x = 4.5e307, and 1/x² was 0. Past 2⁶⁰⁰ the
/// product is now formed from x 2⁻⁶⁰⁰.
#[test]
fn polygamma_where_the_value_is_subnormal() -> io::Result<()> {
    let program = "\
from special import polygamma


def main():
    print(polygamma(1, 1.7976931348623157e308))
    print(polygamma(1, 1e308))
    print(polygamma(1, 5e307))
    print(polygamma(2, 1e155))
    print(polygamma(5, 1e60))
";
    matches(
        "special-rescan6-polygamma-subnormal",
        program,
        &[
            (5.562_684_646_268_003e-309, 1e-15),
            (1e-308, 1e-15),
            (2e-308, 1e-15),
            (-1e-310, 1e-5),
            (2.4e-299, 1e-15),
        ],
    )
}

/// `ive` at a negative order that is not whole (roadmap 1.9.372, issue #1118): I₋ν e⁻ˣ was
/// formed as Iν e⁻ˣ plus (2/π) sin(νπ) Kν eˣ times e⁻²ˣ, and from order −300 the second
/// overflowed or the third underflowed, giving ∞, NaN or a value 227 orders of magnitude off. The
/// reflected term now carries Kν's own power of 2. `iv` at −800.5 moves from 12 ULP to 1, since
/// the upward recurrence for K forms 2(μ + k)/x as one quotient.
#[test]
fn ive_at_a_negative_order_that_is_not_whole() -> io::Result<()> {
    let program = "\
from special import iv, ive


def main():
    print(ive(-300.5, 20.0))
    print(ive(-400.5, 50.0))
    print(ive(-800.5, 300.0))
    print(ive(-1000.5, 400.0))
    print(ive(-1800.25, 900.0))
    print(ive(-800.5, 400.0))
    print(ive(-800.5, 500.0))
    print(ive(-600.5, 400.0))
    print(iv(-800.5, 400.0))
";
    matches(
        "special-rescan6-ive-negative",
        program,
        &[
            (2.624_801_242_418_609e303, 1e-13),
            (5.499_121_789_919_312e284, 1e-13),
            (4.705_679_317_307_938e90, 1e-13),
            (4.566_975_010_004_582e72, 1e-13),
            (8.389_418_724_434_654e-139, 1e-13),
            (1.404_014_848_012_389_9e-62, 1e-13),
            (5.850_531_218_576_454e-195, 1e-13),
            (1.101_049_253_464_102_2e-174, 1e-13),
            (7.331_020_972_875_505e111, 2e-15),
        ],
    )
}

/// `hyp0f1` at b below about −500 with x above 0 (roadmap 1.9.378, issue #1124): the Bessel
/// form Γ(b) (z/2)^μ I₋μ(z) had a factor past the `f64` range, ∞, or a value 4 times off. The
/// reflected form 2 (z/2)^μ/Γ(μ) Kμ(z) + π/sin(πμ) (z/2)^μ/Γ(μ) Iμ(z) is now summed with its
/// first part run up a positive recurrence in two `f64`s, to 16 ULP out to b = −20,000.
#[test]
fn hyp0f1_at_a_very_negative_b() -> io::Result<()> {
    let program = "\
from special import hyp0f1


def main():
    print(hyp0f1(-500.5, 1800.0))
    print(hyp0f1(-1571.5, 3000.0))
    print(hyp0f1(-10000.5, 20000.0))
    print(hyp0f1(-1000.5, 20000.0))
    print(hyp0f1(-19999.5, 29000.0))
    print(hyp0f1(-1136.3199823936104, 23277.76160990014))
    print(hyp0f1(-619.9017975680105, 8440.272138934266))
    print(hyp0f1(-19273.015980172495, 15802.550343458546))
";
    matches(
        "special-rescan6-hyp0f1-negative-b",
        program,
        &[
            (0.027_776_098_028_163_204, 5e-15),
            (0.148_399_728_326_635_3, 5e-15),
            (0.135_375_880_664_11, 5e-15),
            (2.529_487_762_713_845e-9, 5e-15),
            (0.234_574_114_689_560_9, 5e-15),
            (1.519_766_342_228_04e-9, 5e-15),
            (1.412_769_412_742_831_2e-6, 5e-15),
            (0.440_469_565_778_711_5, 5e-15),
        ],
    )
}

/// `hyperu` with b − a − 1 a whole number where x^(−a) underflows (roadmap 1.9.383, issue
/// #1129): the Kummer mirror's polynomial started from x^(−a) as one `f64`, 0 or subnormal from
/// a ln x of about 708, so the sum was 0/0, NaN, or rounded its digits away. The power is now a
/// fraction and a power of 2.
#[test]
fn hyperu_where_the_power_of_x_underflows() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(150.0, 551.0, 200.0))
    print(hyperu(140.0, 541.0, 300.0))
    print(hyperu(118.5, 487.5, 546.1091223658038))
    print(hyperu(119.5, 329.5, 470.6650996950756))
    print(hyperu(140.5, 356.5, 176.06874516451236))
    print(hyperu(104.5, 411.5, 5646.858391614206))
";
    matches(
        "special-rescan6-hyperu-underflow",
        program,
        &[
            (1.074_625_738_393_762e-199, 1e-13),
            (8.349_406_958_779_276e-249, 1e-13),
            (2.935_936_948_176_607e-283, 1e-13),
            (9.451_713_169_564_685e-296, 1e-13),
            (6.338_002_543_994_785e-246, 1e-13),
            (0.0, 0.0),
        ],
    )
}
