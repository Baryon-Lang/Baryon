//! `special` at the rest of the second pre-tag re-scan's findings (P39 to P46, roadmap 1.9.263
//! to 1.9.271) and at two bugs found while fixing them (roadmap 1.9.272 and 1.9.273). Each true
//! value is mpmath's at 50 digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// J and I of an order above 0 at an x where Y and K overflow (roadmap 1.9.263). J came out as
/// 0 · ∞, NaN, from x = 1e-100 up to where Y is finite, and the spherical forms multiplied
/// √(π/(2x)) by a J or I that had underflowed, giving 0 for values that fit an `f64`.
#[test]
fn first_kind_bessel_at_a_small_x() -> io::Result<()> {
    let program = "\
from special import iv, ive, jv, spherical_in, spherical_jn


def main():
    print(jv(10.0, 1e-94))
    print(jv(100.0, 1e-30))
    print(iv(50.0, 1e-58))
    print(ive(30.0, 1e-58))
    print(jv(170.0, 2.0))
    print(jv(1029.0, 30.0))
    print(spherical_jn(10, 1e-68))
    print(spherical_in(10, 1e-30))
    print(spherical_jn(2, 1.1131409804933105e-145))
    print(spherical_jn(1, 3.2539194191491093e-289))
    print(spherical_in(1, 4.343832911979123e-241))
    print(spherical_jn(3, 1e-100))
";
    matches(
        "special-rescan2-first-kind-bessel-at-a-small-x",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (1.369_866_446_455_962_8e-307, 1e-13),
            (0.0, 0.0),
            (0.0, 0.0),
            (7.273_091_945_557_6e-311, 1e-13),
            (8.260_552_283_024_057e-292, 1e-14),
            (1.084_639_806_383_036_4e-289, 1e-14),
            (1.447_944_303_993_041e-241, 1e-14),
            (9.523_809_523_809_524e-303, 1e-14),
        ],
    )
}

/// I and J of a large order at an x well below it (roadmap 1.9.272, issue #967). Steed's
/// downward recurrence starts at 1e-300, and the ratio of its two ends underflowed, so
/// `iv(636.2, 190.0)` was 0 and `iv(613.5, 178.9…)` 3e-7 off.
#[test]
fn modified_bessel_far_below_its_order() -> io::Result<()> {
    let program = "\
from special import iv, jv


def main():
    print(iv(636.2, 190.0))
    print(iv(613.5, 178.94556627148057))
    print(jv(636.2, 190.0))
";
    matches(
        "special-rescan2-modified-bessel-far-below-its-order",
        program,
        &[
            (1.457_124_994_915_744e-245, 1e-13),
            (1.924_300_172_114_142e-243, 1e-13),
            (7.197_328_015_144_670_5e-258, 1e-13),
        ],
    )
}

/// `polygamma` from order 160 (roadmap 1.9.264): the reflection's polynomial overflowed from
/// 164 (NaN) and cost n², and n! ζ(n + 1, x) was formed after one factor had left the range.
#[test]
fn polygamma_at_a_large_order() -> io::Result<()> {
    let program = "\
from special import polygamma


def main():
    print(polygamma(164, -1.5))
    print(polygamma(170, -30.5))
    print(polygamma(165, -1.5))
    print(polygamma(171, -1.3))
    print(polygamma(20000, -1.5))
    print(polygamma(2147483648, -1.5))
    print(polygamma(171, 2.5))
    print(polygamma(250, 30.0))
    print(polygamma(400, 100.0))
    print(polygamma(120, 1000.0))
    print(polygamma(50, 1e7))
    print(polygamma(165, 100.0))
    print(polygamma(160, 100.0))
    print(polygamma(4611686018427387904, 0.5))
";
    matches(
        "special-rescan2-polygamma-at-a-large-order",
        program,
        &[
            (-7.189_971_233_730_077e227, 1e-12),
            (-4.484_955_618_955_078e50, 1e-12),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (4.447_301_916_348_266_5e240, 1e-12),
            (-5.652_846_756_635_947e121, 1e-12),
            (-6.524_230_071_367_436e66, 1e-12),
            (-5.915_804_469_286_735_5e-164, 1e-12),
            (-6.082_833_847_402_203e-288, 1e-12),
            (6.716_633_092_514_245e-37, 1e-12),
            (-5.910_461_551_069_954e-38, 1e-12),
            (f64::NEG_INFINITY, 0.0),
        ],
    )
}

/// Whole-number orders at the least and largest `int` (roadmap 1.9.265): each negated the
/// least or added 1 to the largest, which panics in a debug build and wraps in a release one.
#[test]
fn whole_orders_at_the_ends_of_int() -> io::Result<()> {
    let program = "\
from special import eval_chebyt, lpmv, polygamma, spherical_jn, spherical_yn, sph_harm_y, yn


def main():
    print(lpmv(-9223372036854775807 - 1, 0.0, 0.3))
    print(yn(-9223372036854775807 - 1, 0.5))
    print(abs(sph_harm_y(3, -9223372036854775807 - 1, 0.5, 0.3)))
    print(eval_chebyt(-9223372036854775807 - 1, 2.0))
    print(spherical_jn(9223372036854775807, 2.5, True))
    print(spherical_yn(9223372036854775807, 2.5, True))
    print(polygamma(9223372036854775807, 0.5))
";
    matches(
        "special-rescan2-whole-orders-at-the-ends-of-int",
        program,
        &[
            (f64::NAN, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
        ],
    )
}

/// `jvp` and `ivp` from derivative order 1,029 (roadmap 1.9.266): the weights C(n, k)
/// overflowed, so the sum was 0 or NaN; they now carry 2⁻ⁿ with them.
#[test]
fn derivatives_at_a_high_order() -> io::Result<()> {
    let program = "\
from special import ivp, jvp, yvp


def main():
    print(jvp(0.0, 30.0, 1030))
    print(jvp(0.0, 30.0, 1029))
    print(ivp(2.0, 0.5, 1030))
    print(yvp(1.5, 2.5, 150))
";
    matches(
        "special-rescan2-derivatives-at-a-high-order",
        program,
        &[
            (-0.003_475_711_111_144_09, 1e-11),
            (0.024_617_596_557_861_85, 1e-11),
            (0.027_969_854_252_332_664, 1e-11),
            (-3.254_551_145_143_881_5e203, 1e-11),
        ],
    )
}

/// `elliprg` with two or three huge arguments, all tiny, or of mixed scale (roadmap 1.9.268):
/// its products of two arguments over- or underflowed, giving ∞, NaN or a wrong value.
#[test]
fn elliprg_at_extreme_scales() -> io::Result<()> {
    let program = "\
from special import elliprg


def main():
    print(elliprg(1e200, 1e200, 1e200))
    print(elliprg(1e160, 2e160, 3e160))
    print(elliprg(1e-170, 2e-170, 3e-170))
    print(elliprg(1e-200, 2e-200, 0.0))
    print(elliprg(1.1872407234260298e265, 7.490090009073516e253, 1.132764081155427e-232))
    print(elliprg(2.2994527593244438e167, 1.4741645817845956e175, 1.7645300117035577e-24))
";
    matches(
        "special-rescan2-elliprg-at-extreme-scales",
        program,
        &[
            (1.0e100, 1e-14),
            (1.401_847_099_990_895e80, 1e-14),
            (1.401_847_099_990_895e-85, 1e-14),
            (9.550_494_472_569_28e-101, 1e-14),
            (1.722_817_984_821_125_4e132, 1e-14),
            (1.919_742_696_848_005_4e87, 1e-14),
        ],
    )
}

/// Values at the ends of the range (roadmap 1.9.270, 1.9.271): NaN where the value is 0, 1
/// or an infinity, from 0 · ∞ or ∞ − ∞ along the way, and `chdtri` of an infinite shape at
/// the ends of its range, where `SciPy` gives ∞ and 0.
#[test]
fn extreme_ends() -> io::Result<()> {
    let program = "\
from math import inf
from special import chdtri, eval_chebyt, eval_hermite, hyp1f1, modstruve
from special import spherical_yn, stdtr, struve


def main():
    print(struve(0.5, 5e-324))
    print(struve(-39.0, 1.4933211762239102e-167))
    print(modstruve(-44.0, 3.263846984060622e-97))
    print(modstruve(30.0, 1e16))
    print(struve(0.5, 1.7976931348623157e308))
    print(struve(1.7976931348623157e308, 0.5))
    print(stdtr(1e19, 1e300))
    print(stdtr(9007199254740992.0, -1e300))
    print(stdtr(0.001, 1e200))
    print(eval_hermite(21, 6.518858969854293e254))
    print(eval_chebyt(9, -1e112))
    print(spherical_yn(200, 2.5, True))
    print(hyp1f1(-1.4464864270003086, -100.5, 1132.0449011021542))
    print(chdtri(inf, 0.0))
    print(chdtri(inf, 1.0))
    print(chdtri(inf, 0.5))
";
    matches(
        "special-rescan2-extreme-ends",
        program,
        &[
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (1.190_171_657_83e-154, 1e-10),
            (0.0, 0.0),
            (1.0, 0.0),
            (0.0, 0.0),
            (0.685_826_787_513_884_9, 1e-13),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (0.0, 0.0),
            (f64::NAN, 0.0),
        ],
    )
}

/// `hyp1f1` at a b below 0 and not whole with x past −b (roadmap 1.9.273): the series' terms
/// change sign until b + k passes 0 and cancel past every `f64`, and the recurrence that takes
/// their place overflowed on the way, so a value past the `f64` range came out as NaN, not as
/// its signed infinity. For a above 0 the series' sum was given whatever its cancellation.
#[test]
fn hyp1f1_past_the_range_at_a_negative_b() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(-0.2746, -1500.5, 1369.5))
    print(hyp1f1(-3.275, -1500.5, 2844.7))
    print(hyp1f1(2.95, -700.3, 1126.0))
    print(hyp1f1(1.0, -700.3, 1126.0))
    print(hyp1f1(5.3, -50.5, 60.0))
    print(hyp1f1(30.2, -100.5, 150.0))
    print(hyp1f1(2.0, -50.5, 60.0))
    print(hyp1f1(7.0, -15.5, 13.5))
    print(hyp1f1(-2.3, -50.5, 60.0))
";
    matches(
        "special-rescan2-hyp1f1-past-the-range-at-a-negative-b",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (-1.186_547_008_438_597_5e60, 1e-13),
            (-3.162_090_553_372_593_4e167, 1e-13),
            (-6.997_858_776_929_472e54, 1e-13),
            (4.597_996_089_169_337_3e18, 1e-13),
            (8.081_879_045_413_043e45, 1e-13),
        ],
    )
}
