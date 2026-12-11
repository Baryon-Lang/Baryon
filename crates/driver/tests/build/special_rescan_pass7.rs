//! `special` at the seventh pre-tag re-scan's findings inside the stated ranges (roadmap 1.9.396
//! to 1.9.398), `hyp1f1` at a large negative x where its expansion dropped a term that was not
//! small (1.9.400), and the Kelvin derivatives at a tiny x (1.9.399). Each true value is
//! mpmath's at 60 digits; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `hyperu` with b − a − 1 a whole number where the polynomial's sum passes the largest `f64`
/// times xᵃ (roadmap 1.9.398, issue #1150, a regression from #1136): its terms started from
/// x⁻ᵃ carried under a power of 2 but were summed as plain `f64`s, which overflowed to ∞ or
/// gave ∞ − ∞. The running term and sum are now scaled down by 2⁴⁰⁰ as they grow.
#[test]
fn hyperu_whole_polynomial_past_the_range() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(150.0, 551.0, 50.0))
    print(hyperu(100.0, 501.0, 40.0))
    print(hyperu(139.5, 321.5, 5.0))
    print(hyperu(60.0, 400.0, 20.0))
    print(hyperu(150.0, 551.0, 200.0))
";
    matches(
        "special-rescan7-hyperu",
        program,
        &[
            (9.378_407_755_782_657e87, 1.1e-13),
            (1.577_964_159_769_715_3e188, 1.1e-13),
            (2.332_338_584_030_447e202, 1.1e-13),
            (5.252_660_497_334_94e271, 1.1e-13),
            (1.074_625_738_393_762e-199, 1.1e-13),
        ],
    )
}

/// `hyp1f1` at a negative whole a, a polynomial, past its last zero (roadmap 1.9.396, issue
/// #1148): the downward recurrence in b amplified its start values' rounding there, up to 1e94
/// times and with the wrong sign. The recurrence in a from M(0) = 1 and M(−1) = 1 − x/b,
/// Laguerre's recurrence in the degree, keeps the digits.
#[test]
fn hyp1f1_at_a_negative_whole_a() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(-96.0, 5.5, 524.6539898038022))
    print(hyp1f1(-150.0, 5.5, 1000.0))
    print(hyp1f1(-80.0, 150.0, 900.0))
    print(hyp1f1(-121.0, 15.019154177218736, 989.1688749826509))
";
    matches(
        "special-rescan7-hyp1f1-whole",
        program,
        &[
            (3.768_395_211_184_242e93, 1.4e-14),
            (9.078_356_242_657_359e166, 1.4e-14),
            (2.480_415_237_811_206_3e43, 1.4e-14),
            (-3.510_298_063_461_851_7e134, 1.4e-14),
        ],
    )
}

/// `hyp1f1` at x below −40 with a and b near 100 (roadmap 1.9.400, issue #1151): the large-x
/// expansion was taken where the term it drops is not small, and gave 27.4 for 6.1e-18.
#[test]
fn hyp1f1_where_the_dropped_term_is_not_small() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(102.0, 105.0, -41.113897528707035))
    print(hyp1f1(150.0, 150.5, -41.0))
";
    matches(
        "special-rescan7-hyp1f1-dropped",
        program,
        &[
            (6.055_715_343_224_396e-18, 1.4e-14),
            (1.831_631_931_079_522_4e-18, 1.4e-14),
        ],
    )
}

/// The Hermite polynomials at an odd degree from 151 and a tiny x (roadmap 1.9.397, issue
/// #1149): the recurrence's rescaling by its even members pushed the odd ones to the subnormal
/// numbers, 0 or 10 times off. Below |x| = 1e-150 the value is its first term, x times the
/// derivative at 0.
#[test]
fn hermite_at_an_odd_degree_and_a_tiny_x() -> io::Result<()> {
    let program = "\
from special import eval_hermite, eval_hermitenorm


def main():
    print(eval_hermite(151, 1e-300))
    print(eval_hermite(399, 1e-300))
    print(eval_hermite(399, 5e-324))
    print(eval_hermitenorm(171, 1e-300))
    print(eval_hermitenorm(399, 1e-323))
";
    matches(
        "special-rescan7-hermite",
        program,
        &[
            (-6.954_863_805_900_58e-145, 7.2e-13),
            (-8.119_429_919_666_926e193, 7.2e-13),
            (-4.011_531_387_122_979_7e170, 7.2e-13),
            (-1.138_742_621_225_583_4e-145, 7.2e-13),
            (-4.992_764_221_937_16e110, 7.2e-13),
        ],
    )
}

/// The Kelvin derivatives at a tiny x (roadmap 1.9.399): the turn e^{iπ/4} as a rounded complex
/// product left parts of x 1e-17 and 1e-17/x that cancel, past the true `berp` of −x³/16 and
/// `keip` of about x ln x, which were 0 from x = 1e-8. It is now taken exactly.
#[test]
fn kelvin_derivatives_at_a_tiny_x() -> io::Result<()> {
    let program = "\
from special import beip, berp, keip, kerp


def main():
    print(berp(1e-7))
    print(keip(1e-8))
    print(beip(1e-8))
    print(kerp(1e-8))
";
    matches(
        "special-rescan7-kelvin",
        program,
        &[
            (-6.25e-23, 1.8e-15),
            (9.518_306_129_805_39e-8, 1.8e-15),
            (5e-9, 1.8e-15),
            (-1e8, 1.8e-15),
        ],
    )
}
