//! `special` at the third pre-tag re-scan's findings P47, P48, P52 to P55, P57, P58 and P61
//! (roadmap 1.9.285, 1.9.286, 1.9.290 to 1.9.293, 1.9.295, 1.9.296 and 1.9.299). Each true
//! value is mpmath's at 40 digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// I and J of a large order where Steed's downward recurrence is rescaled once or more
/// (roadmap 1.9.285, issue #993). The ends were divided by the rescaling factor one time too
/// few, so a value that underflows came out 1e500 too large, and I at an x past 745 was ∞
/// because e⁻ˣ K had become 0.
#[test]
fn first_kind_bessel_through_a_rescaled_recurrence() -> io::Result<()> {
    let program = "\
from special import iv, ivp, jv, jvp, spherical_in


def main():
    print(iv(1200.0, 378.0))
    print(iv(1700.0, 700.0))
    print(jv(1900.0, 700.0))
    print(iv(500.0, 30.0))
    print(ivp(1200.0, 378.0))
    print(jvp(1900.0, 700.0))
    print(spherical_in(1200, 378.0))
    print(iv(448.9981998396266, 765.0977792954077))
    print(iv(1200.0, 800.0))
    print(iv(1500.0, 1100.0))
    print(iv(2000.0, 1500.0))
";
    matches(
        "special-rescan3-first-kind-bessel-through-a-rescaled-recurrence",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (4.808_212_054_423_868_4e274, 1e-13),
            (51.869_343_832_028_61, 1e-13),
            (2.290_008_159_845_952_4e78, 1e-13),
            (2.486_760_321_554_661e129, 1e-13),
        ],
    )
}

/// K of a large order at an x from about 700 (roadmap 1.9.292, issue #1000). e⁻ˣ was applied
/// before the upward recurrence in the order, where it is subnormal from 708 and 0 from 745,
/// and `kn` returned ∞ once the scaled K overflowed. At x = ∞ the power of 2 of e⁻ˣ must not
/// be formed as an int: `kn(2, inf)` is 0, and a NaN x gives NaN.
#[test]
fn second_kind_modified_bessel_at_a_large_x() -> io::Result<()> {
    let program = "\
from math import inf, nan
from special import iv, kn, kv, kvp, spherical_kn


def main():
    print(kv(900.0, 740.0))
    print(kv(900.0, 746.0))
    print(kv(1191.0, 906.6195914631858))
    print(kv(2200.0, 1450.5618125954138))
    print(kv(2518.6539065388884, 841.93550472329))
    print(kvp(900.0, 740.0))
    print(kvp(2200.0, 1450.5618125954138))
    print(spherical_kn(900, 740.0))
    print(kn(2200, 1450.5618125954138))
    print(kn(2, inf))
    print(kn(5, 2e6))
    print(kn(2, nan))
    print(kv(900.0, nan))
    print(iv(900.0, nan))
";
    matches(
        "special-rescan3-second-kind-modified-bessel-at-a-large-x",
        program,
        &[
            (4.918_876_748_028_082e-107, 1e-13),
            (3.963_931_178_607_61e-111, 1e-13),
            (3.754_570_994_962_855_6e-90, 1e-13),
            (18_775.796_840_586_4, 1e-13),
            (f64::INFINITY, 0.0),
            (-7.746_318_215_880_884e-107, 1e-13),
            (-34_111.123_156_128_42, 1e-13),
            (3.785_696_066_812_548e-108, 1e-13),
            (18_775.796_840_586_4, 1e-13),
            (0.0, 0.0),
            (0.0, 0.0),
            (f64::NAN, 0.0),
            (f64::NAN, 0.0),
            (f64::NAN, 0.0),
        ],
    )
}

/// `betainc` and its followers with both shapes huge, at the mean (roadmap 1.9.286, issue
/// #994). The series for one large shape was used with no bound on the other shape, where its
/// 29 terms are far from converged: `betainc(1e9, 1e12, x)` was 0.987 for 0.5000042.
#[test]
fn incomplete_beta_with_both_shapes_huge() -> io::Result<()> {
    let program = "\
from special import bdtr, betainc, betaincc, betaincinv, fdtr, nbdtr


def main():
    a = 1.0e9
    b = 1.0e12
    x = a / (a + b)
    print(betainc(a, b, x))
    print(betaincc(a, b, x))
    print(betainc(b, a, b / (a + b)))
    print(betainc(1.9e9, b, 1.9e9 / (1.9e9 + b)))
    print(betainc(1.0e11, 1.0e15, 1.0e11 / (1.0e11 + 1.0e15)))
    print(betainc(1.0e12, 1.0e15, 1.0e12 / (1.0e12 + 1.0e15)))
    print(fdtr(2.0 * a, 2.0 * b, 1.0))
    print(bdtr(a - 1.0, a + b - 1.0, x))
    print(nbdtr(b - 1.0, a, x))
    print(betaincinv(a, b, 0.5))
";
    matches(
        "special-rescan3-incomplete-beta-with-both-shapes-huge",
        program,
        &[
            (0.500_004_198_916_704_5, 1e-10),
            (0.499_995_801_083_295_5, 1e-10),
            (0.499_995_801_083_295_5, 1e-8),
            (0.500_003_042_103_656_2, 1e-10),
            (0.500_000_420_465_863_6, 1e-8),
            (0.500_000_132_781_059_1, 1e-8),
            (0.500_004_198_916_704_5, 1e-10),
            (0.499_995_801_083_295_5, 1e-10),
            (0.500_004_198_916_704_5, 1e-10),
            (0.000_999_000_998_668_668_6, 1e-10),
        ],
    )
}

/// `binom(n, k)` is 0 where k + 1 or n − k + 1 is a pole of Γ (roadmap 1.9.290 and 1.9.291,
/// issues #998 and #999). At a non-whole k past 1,000 a rounded sin π(k − n) of 1e-17 was
/// multiplied by a ratio of 1e100 and more, and at a whole k above a whole n, or below 0, the
/// sign of Γ was taken at a pole, NaN. `binom(0.0, 2.0)` is +0.0 as in `SciPy`.
#[test]
fn binom_is_zero_at_a_pole() -> io::Result<()> {
    let program = "\
from math import copysign
from special import binom


def main():
    print(binom(-61.75, 1061.25))
    print(binom(-61.75, 100061.25))
    print(binom(-61.75, 30195302379621.25))
    print(binom(5.0, 7.0))
    print(binom(63.0, 70.0))
    print(binom(5.5, -2.0))
    print(binom(64.0, -3.0))
    print(binom(-57.5, -5.0))
    print(binom(-5.5, -128.0))
    print(copysign(1.0, binom(0.0, 2.0)))
";
    let mut expected = [(0.0, 0.0); 10];
    expected[9] = (1.0, 0.0);
    matches(
        "special-rescan3-binom-is-zero-at-a-pole",
        program,
        &expected,
    )
}

/// `binom(n, k)` at a non-whole n near ±90 and a whole k from 1,000 (roadmap 1.9.299, issue
/// #1008): k^(−n−1) left the `f64` range though the product with 1/Γ(−n) fits, giving 0, −∞
/// or seven digits.
#[test]
fn binom_at_a_large_whole_k() -> io::Result<()> {
    let program = "\
from special import binom


def main():
    print(binom(88.5, 3537.0))
    print(binom(99.5, 5000.0))
    print(binom(-88.5, 3537.0))
    print(binom(50.5, 3537.0))
";
    matches(
        "special-rescan3-binom-at-a-large-whole-k",
        program,
        &[
            (4.293_489_650_969_341e-183, 1e-12),
            (1.455_571_798_965_010_3e-215, 1e-12),
            (-4.804_417_786_230_276e177, 1e-12),
            (1.755_420_100_534_195_3e-118, 1e-12),
        ],
    )
}

/// `poch(z, m)` at a negative whole z and a whole m past 64 (roadmap 1.9.295, issue #1004):
/// both Γ are at poles there, and their ratio was formed as ∞ · 0.
#[test]
fn poch_at_a_negative_whole_z() -> io::Result<()> {
    let program = "\
from special import poch


def main():
    print(poch(-96.0, 85.0))
    print(poch(-100.0, 65.0))
    print(poch(-70.0, 65.0))
    print(poch(-3.0, -70.0))
    print(poch(-200.0, 150.0))
    print(poch(-70.0, 80.0))
    print(poch(-3.0, 2.5))
";
    matches(
        "special-rescan3-poch-at-a-negative-whole-z",
        program,
        &[
            (-2.484_362_310_783_806e142, 1e-13),
            (-9.031_731_254_360_767e117, 1e-13),
            (-9.982_143_058_308_243e97, 1e-13),
            (1.342_247_208_525_035_4e-105, 1e-13),
            (f64::INFINITY, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
        ],
    )
}

/// `eval_chebyu` and `eval_hermitenorm` where the recurrence overflows (roadmap 1.9.293, issue
/// #1002): two infinite neighbours gave ∞ − ∞ where the value is ±∞.
#[test]
fn chebyshev_u_and_hermitenorm_past_the_range() -> io::Result<()> {
    let program = "\
from special import eval_chebyu, eval_hermitenorm


def main():
    print(eval_chebyu(28, 1.0e80))
    print(eval_chebyu(28, -1.0e40))
    print(eval_chebyu(27, -1.0e40))
    print(eval_chebyu(3, 1.0e110))
    print(eval_hermitenorm(17, 1.0e80))
    print(eval_hermitenorm(17, -8.895727387509732e256))
    print(eval_chebyu(28, 1.0e10))
";
    matches(
        "special-rescan3-chebyshev-u-and-hermitenorm-past-the-range",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (2.684_354_56e288, 1e-13),
        ],
    )
}

/// `polygamma(n, x)` at a negative x next to 0 (roadmap 1.9.296, issue #1005): the reflection's
/// cotangent overflowed into ∞ − ∞ where the pole's own term n!/|x|ⁿ⁺¹ is the value.
#[test]
fn polygamma_just_left_of_zero() -> io::Result<()> {
    let program = "\
from special import polygamma


def main():
    print(polygamma(1, -1e-310))
    print(polygamma(2, -1e-310))
    print(polygamma(5, -5e-324))
    print(polygamma(10, -1e-310))
    print(polygamma(2, -1e-101))
    print(polygamma(2, -1e-99))
    print(polygamma(3, -1e-70))
";
    matches(
        "special-rescan3-polygamma-just-left-of-zero",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (2e303, 1e-14),
            (2e297, 1e-14),
            (6e280, 1e-14),
        ],
    )
}
