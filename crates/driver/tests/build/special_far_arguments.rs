//! `special` at the 0.4.2 hunt's findings (roadmap 1.9.2035 and 1.9.2038 to 1.9.2042): the
//! inverses of the incomplete gamma functions at a large shape and a tiny probability, `hyp1f1`
//! at a large b, `wofz` far below the real axis, `hyp2f1` where a factor or a power of x leaves
//! the `f64` range, and the Bessel functions at subnormal x; and at those of its second pass
//! (1.9.2052, 1.9.2058 to 1.9.2061 and 1.9.1366): Bessel slopes at the edge of the range,
//! `hyperu` where it is a polynomial, the inverse gamma functions at a tiny or infinite shape,
//! `hyp2f1` near x = 1 with a tiny parameter, and `hyp1f1` beside a negative whole b.
//! Each true value is mpmath's at 50 digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// The upper inverses at a shape from 1e5, whose first guess was near a/2 and was given back as
/// the answer (roadmap 1.9.2035, issue #1936), and the lower one at the least subnormal number.
#[test]
fn inverse_gamma_at_a_large_shape() -> io::Result<()> {
    let program = "\
from special import chdtri, gammainccinv, gammaincinv, pdtri


def main():
    print(gammainccinv(1e5, 1e-100))
    print(gammainccinv(1e5, 1e-200))
    print(gammainccinv(1e6, 1e-50))
    print(gammainccinv(1e8, 1e-20))
    print(gammainccinv(1e9, 1e-15))
    print(gammainccinv(1e10, 1e-300))
    print(chdtri(2e6, 1e-20))
    print(pdtri(1000000, 1e-20))
    print(gammaincinv(1e5, 5e-324))
";
    matches(
        "special-far-inverse-gamma",
        program,
        &[
            (106_878.601_656_909_1, 1e-13),
            (109_858.011_724_060_85, 1e-13),
            (1_015_007.428_474_116_5, 1e-13),
            (100_092_651.666_572_87, 1e-13),
            (1_000_251_148.077_879_3, 1e-13),
            (10_003_705_166.806_435, 1e-13),
            (2_018_581.247_963_442_2, 1e-13),
            (1_009_291.628_612_879_9, 1e-13),
            (88_322.98, 1e-4),
        ],
    )
}

/// `hyp1f1` at a large b: x − b past the least `int` stopped the program (roadmap 1.9.2038,
/// issue #1939); ∞ came back for 0.995, 1.3 for 1.3975, and 5.7 times the value where b − a
/// rounds a away (roadmap 1.9.2039, issue #1940). The last is 0, eˣ times
/// a polynomial that overflows, and was NaN (roadmap 3.18.36).
#[test]
fn hyp1f1_at_a_large_b() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(-0.5, 1e19, 2.0))
    print(hyp1f1(-2.5, 1e308, 2e307))
    print(hyp1f1(1.5, 1e308, 2e307))
    print(hyp1f1(0.5, 1e17, -1e15))
    print(hyp1f1(0.5, 1e19, -1e17))
    print(hyp1f1(1.5, 1e18, -1e8))
    print(hyp1f1(-0.5, 1e17, -1e15))
    print(hyp1f1(-10.5, 7.572310735279688e16, -2.0335879973285418e17))
    print(hyp1f1(3.5, 1.5, -1e250))
";
    matches(
        "special-far-hyp1f1",
        program,
        &[
            (1.0, 1e-15),
            (0.572_433_402_239_946_2, 1e-14),
            (1.397_542_485_937_368_6, 1e-14),
            (0.995_037_190_209_989_1, 1e-14),
            (0.995_037_190_209_989_1, 1e-14),
            (0.999_999_999_85, 1e-14),
            (1.004_987_562_112_089, 1e-14),
            (887_736.701_694_242_7, 1e-13),
            (0.0, 0.0),
        ],
    )
}

/// `wofz` below the real axis where 2xy overflows: e^(−z²) is 0 there, and 0 times the cosine of
/// an infinite angle made both parts NaN (roadmap 1.9.2040, issue #1941).
#[test]
fn wofz_where_the_angle_overflows() -> io::Result<()> {
    let program = "\
from special import wofz


def main():
    print(wofz(complex(1e308, -3.0)).imag)
    print(wofz(complex(1e300, -1e8)).imag)
    print(wofz(complex(1e300, -1e8)).real)
";
    matches(
        "special-far-wofz",
        program,
        &[
            (5.641_895_835_477_563e-309, 1e-14),
            (5.641_895_835_477_563e-301, 1e-14),
            (0.0, 0.0),
        ],
    )
}

/// `hyp2f1` where a factor of the answer, but not the answer, passes the largest `f64`: −∞ for
/// −3.7e286; and a polynomial whose value does, NaN for ∞ with its sign (roadmap 1.9.2041, issue
/// #1942). The second line kept its value, which a first form of the fix lost.
#[test]
fn hyp2f1_where_a_factor_overflows() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(15.615032117599569, 18.50922987964813, -14.762968827148093, 0.9999959606489773))
    print(hyp2f1(238.66191766536602, 5.0950407850157975e-183, 103.49197633608814, 0.99989831971162))
    print(hyp2f1(-5.0, 11.763486179286296, 3.0, 1e300))
    print(hyp2f1(-4.0, 2.5, 3.5, 1e300))
    print(hyp2f1(-1.0, 2.0, 3.0, 1e300))
";
    matches(
        "special-far-hyp2f1",
        program,
        &[
            (-3.712_709_904_230_158e286, 1e-10),
            (1.000_490_621_398_751e286, 1e-11),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (-6.666_666_666_666_667e299, 1e-14),
        ],
    )
}

/// `hyp2f1` at a tiny a beside a c near −170, where Γ(c)/Γ(a) alone is below every `f64` (roadmap
/// 1.9.2063, issue #2106): 0 for −∞ and for the two values in range, which are mpmath's.
#[test]
fn hyp2f1_where_a_factor_underflows() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(-4.853105897141847e-28, -26.806981522263754, -170.62086254299192, 0.999))
    print(hyp2f1(4.853105897141847e-28, -26.806981522263754, -170.3, 0.9954))
    print(hyp2f1(4.853105897141847e-28, -26.806981522263754, -170.3, 0.996))
";
    matches(
        "special-far-hyp2f1-tiny",
        program,
        &[
            (f64::NEG_INFINITY, 0.0),
            (1.951_192_936_634_016_2e274, 1e-12),
            (1.108_911_537_662_414_2e283, 1e-12),
        ],
    )
}

/// `kv`, `kve`, `yv` and their derivatives at x below 1.1e-308, where 2/x is ∞: at a tiny order
/// the leading power alone was taken for the whole of K and Y, x = 5e-324 gave NaN, and so did
/// the derivatives, whose size is past the largest `f64` (roadmap 1.9.2042, issue #1943).
#[test]
fn bessel_functions_at_a_subnormal_x() -> io::Result<()> {
    let program = "\
from special import kv, kve, kvp, yv, yvp


def main():
    print(kv(1e-10, 1e-310))
    print(kv(1e-10, 5e-324))
    print(kv(0.0, 5e-324))
    print(kve(1e-10, 1e-310))
    print(yv(1e-10, 1e-310))
    print(yv(1e-10, 5e-324))
    print(yv(-1e-10, 5e-324))
    print(kvp(1e-10, 1e-310))
    print(yvp(0.0, 1e-310))
";
    matches(
        "special-far-bessel",
        program,
        &[
            (713.917_310_343_813_2, 1e-14),
            (744.556_003_437_040_4, 1e-14),
            (744.556_003_437_039_7, 1e-14),
            (713.917_310_343_813_2, 1e-14),
            (-454.493_875_600_511_35, 1e-14),
            (-473.999_073_423_161_8, 1e-14),
            (-473.999_073_422_847_7, 1e-14),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
        ],
    )
}

/// `yvp`, and `jvp` at a negative order, where Y at the next order overflows: both terms of the
/// slope were infinite and gave NaN, though it is ±∞ or, just inside the range, a value (roadmap
/// 1.9.2052).
#[test]
fn bessel_slopes_where_the_next_order_overflows() -> io::Result<()> {
    let program = "\
from special import jvp, yvp


def main():
    print(yvp(2.3, 1.3455698580999508e-94))
    print(yvp(70.8873016945214, 0.002591885529054423))
    print(yvp(-77.84696202311108, 0.00666928615057243))
    print(jvp(-2.3, 1.3455698580999508e-94))
    print(yvp(50.5, 3.727e-05))
";
    matches(
        "special-far-bessel-slopes",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (1.305_123_807_125_850_6e308, 1e-12),
        ],
    )
}

/// `hyperu` at a whole a below 0, a polynomial, with b a whole number at most 0 or next to one
/// (roadmap 1.9.2058): its sum lost every digit as its terms cancelled, a tiny b gave ∞, and at a
/// tiny x the sum a − b + 1 rounded a tiny b away.
#[test]
fn hyperu_at_a_whole_a_and_b_near_zero_or_below() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(-35.0, -1.0, 50.0))
    print(hyperu(-30.0, 0.0, 50.0))
    print(hyperu(-20.0, 1e-300, 50.0))
    print(hyperu(-35.0, -2.0, 1e-10))
    print(hyperu(-26.0, -36.0, 1e-12))
    print(hyperu(-1.0, 1e-100, 1e-300))
    print(hyperu(-23.0, -3.000000000000091, 1.2683126741931854e-169))
    print(hyperu(-1.0, 2.0, 2.0))
";
    matches(
        "special-far-hyperu-whole-a",
        program,
        &[
            (7.149_743_981_503_602e44, 1e-10),
            (-2.498_273_047_687_338e42, 1e-11),
            (3.536_538_057_289_033e28, 1e-12),
            (1_722_191_326.353_271_2, 1e-12),
            (1.025_113_885_554_921_5e35, 1e-11),
            (-1e-100, 1e-14),
            (-66_446.170_122_898, 1e-13),
            (0.0, 0.0),
        ],
    )
}

/// `gammaincinv` and `gammainccinv` at a tiny a, where the answer is near e^(−1/a) (roadmap
/// 1.9.2059): the search started at 1e-3 and ran out of steps at 1e-203, or stopped at 0.001. At
/// an infinite a no x reaches a probability between 0 and 1, which is NaN (roadmap 1.9.1366).
#[test]
fn inverse_gamma_at_a_tiny_or_infinite_shape() -> io::Result<()> {
    let program = "\
from math import inf
from special import chdtri, gammaincinv, gammainccinv


def main():
    print(gammaincinv(4e-4, 0.81))
    print(gammaincinv(0.0003, 0.81))
    print(gammaincinv(2.4934943452766363e-05, 0.9348430298883496))
    print(gammainccinv(5e-324, 1e-10))
    print(chdtri(1e-300, 1e-10))
    print(gammainccinv(1e-10, 1e-10))
    print(gammaincinv(inf, 0.5))
    print(gammainccinv(inf, 0.5))
    print(gammaincinv(inf, 1.0))
    print(gammainccinv(inf, 1.0))
";
    matches(
        "special-far-inverse-gamma-tiny-shape",
        program,
        &[
            (9.162_383_546_335_076e-230, 1e-11),
            (5.005_972_884_977_507e-306, 1e-11),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.264_737_010_454_888_07, 1e-12),
            (f64::NAN, 0.0),
            (f64::NAN, 0.0),
            (f64::INFINITY, 0.0),
            (0.0, 0.0),
        ],
    )
}

/// `hyp2f1` near x = 1 with one parameter next to 0 and c − a − b near a whole number (roadmap
/// 1.9.2060): c − b was rebuilt from a rounded sum, which kept few digits of the tiny parameter
/// or none, 4% off here. Moving c by its last digit moves these values by up to 1e-10.
#[test]
fn hyp2f1_near_one_with_a_tiny_parameter() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(14.02518744725289, -3.968682128437521e-14, -6.999994417508659, 0.9998703405307736))
    print(hyp2f1(4.02518744725289, -3.968682128437521e-14, -6.999994417508659, 0.99))
    print(hyp2f1(14.02518744725289, -3.968682128437521e-14, -6.999994417508659, 0.95))
    print(hyp2f1(-3.968682128437521e-14, 14.02518744725289, -6.999994417508659, 0.95))
";
    matches(
        "special-far-hyp2f1-tiny-parameter",
        program,
        &[
            (2.981_110_847_868_693e78, 1e-9),
            (9_114_114_240_809_478.0, 1e-9),
            (8.636_155_669_984_947e23, 1e-9),
            (8.636_155_669_984_947e23, 1e-9),
        ],
    )
}

/// `hyp1f1` at a negative x and a b next to a negative whole number (roadmap 1.9.2061): M has a
/// term over the distance to that number, and b − a was rounded to an `f64` before it was used, so
/// the first value was 4e-6 off, the second 0.1% and the third 0.6%.
#[test]
fn hyp1f1_beside_a_negative_whole_b() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(4.039966871538285, -44.99999999958056, -493.4287850107912))
    print(hyp1f1(4.58874477742464e-14, -126.00000000000037, -894.6976256771975))
    print(hyp1f1(2.1993426886975365e-10, -92.99999999999882, -386.6415958594579))
    print(hyp1f1(1.4139419966135572e-12, -119.99999999999628, -193.56044646152588))
    print(hyp1f1(-50.34692125600935, -10.999999999997497, -702.5680999565985))
";
    matches(
        "special-far-hyp1f1-beside-whole-b",
        program,
        &[
            (-11_485.005_034_393_48, 1e-8),
            (1.124_193_925_899_593_9, 1e-8),
            (-185.463_834_917_304_5, 1e-8),
            (0.620_239_229_878_449_9, 1e-8),
            (-1.509_870_548_420_089_8e103, 1e-8),
        ],
    )
}

/// `hyp1f1` where b, or b − a, is past every `i64`: looking for the whole number beside it must not
/// stop the program (roadmap 1.9.2061). `SciPy` gives the same values.
#[test]
fn hyp1f1_past_the_largest_int() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(1e308, -5.5, -20.0))
    print(hyp1f1(1e19, -5.5, -1e17))
    print(hyp1f1(2.5, -1e300, -1.5))
";
    matches(
        "special-far-hyp1f1-past-int",
        program,
        &[(f64::NAN, 0.0), (f64::NAN, 0.0), (f64::INFINITY, 0.0)],
    )
}

/// `hyp1f1` at a negative x and a b next to 0 with a whole a (roadmap 1.9.2062): b − a rounded b
/// away, so the first value was 0.01% off, the second 8e-8, and the third and fourth were 0. For an
/// a that is not whole, and past the range of the factors, the values are as they were.
#[test]
fn hyp1f1_beside_a_zero_b() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(2.0, 1e-12, -50.0))
    print(hyp1f1(3.0, 1e-10, -1000.0))
    print(hyp1f1(3.0, -1e-17, -1000.0))
    print(hyp1f1(3.0, -1e-17, -1e10))
    print(hyp1f1(2.5, -1e-17, -1e10))
    print(hyp1f1(170.0, -1e-17, -1e19))
";
    matches(
        "special-far-hyp1f1-beside-zero-b",
        program,
        &[
            (0.000_909_797_165_531_705_6, 1e-9),
            (-6.072_727_275_341_847e-9, 1e-11),
            (-6.072_727_276_457_013e-9, 1e-11),
            (-6.000_000_007_2e-30, 1e-11),
            (1.057_855_470_077_666_5e-8, 1e-11),
            (0.0, 0.0),
        ],
    )
}

/// `hyp1f1` at a negative x where b − a is next to a negative whole number: with a from 171 on and
/// b next to 0 a factorial passed the range, and the first four values, below every `f64`, were
/// ±∞ or NaN (issue #2040, roadmap 1.9.1397); with b just below 1 what b − a rounds away was not
/// added, 1% off in the fifth (issue #2042, roadmap 1.9.1399). The last is past the range for a
/// large negative a, where no pole is near.
#[test]
fn hyp1f1_where_b_less_a_is_near_a_pole() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(171.0, -1e-17, -100000.0))
    print(hyp1f1(172.0, -1e-17, -100000.0))
    print(hyp1f1(171.0, 1e-17, -100000.0))
    print(hyp1f1(200.0, 1e-17, -100000.0))
    print(hyp1f1(3.0, 0.999999999999999, -50.0))
    print(hyp1f1(3.0, 0.999999999999, -50.0))
    print(hyp1f1(2.0, 0.999999999999, -50.0))
    print(hyp1f1(-205.84491047403105, -3.3086728085303815e-13, -22417.498271267777))
";
    matches(
        "special-far-hyp1f1-near-a-pole",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (2.025_797_498_492_979e-19, 1e-13),
            (-1.921_246_248_871_875_2e-17, 1e-13),
            (4.352_131_622_957_493_7e-16, 1e-13),
            (f64::NEG_INFINITY, 0.0),
        ],
    )
}

/// `hyp1f1` at a huge negative x where a factor of its leading term passes the range: a
/// factorial over a power beside a pole, a whole a, and a large b. The values are below every
/// `f64`, and it gave NaN after seconds of summing (issue #2090, roadmap 1.9.2097).
#[test]
fn hyp1f1_vanishes_at_a_huge_negative_x() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(141.37367152003128, -71.62632847996873, -1.444134817918887e42))
    print(hyp1f1(238.0, -10.999999999999998, -7.551767801790644e55))
    print(hyp1f1(451.3027162619511, 189.30271626195108, -2.6137800779095404e140))
";
    matches("special-far-hyp1f1-vanishes", program, &[(0.0, 0.0); 3])
}

/// `hyperu` at a whole a below 0 where the polynomial passes the largest `f64` (roadmap 1.9.2058):
/// ∞ where every term is above 0, not NaN, and the value itself where only a step on the way
/// passes it.
#[test]
fn hyperu_where_the_polynomial_overflows() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(-3.0, -1.7e308, 1e10))
    print(hyperu(-170.0, -1.7e308, 2.5))
    print(hyperu(-1.0, -1.7e308, 1e300))
";
    matches(
        "special-far-hyperu-overflow",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (1.700_000_01e308, 1e-13),
        ],
    )
}

/// `hyp2f1` near x = 1, or far below 0, where c − a − b is near a whole number and a pole of Γ
/// lies between the parameters its two parts pair (issue #2020, roadmap 1.9.1384): the parts,
/// which grow as 1/(c − a − b − m), were then summed unjoined, 0.007% off in the first value.
#[test]
fn hyp2f1_near_one_across_a_pole() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(10.0, -1e-14, 5.00000000000001, 0.99))
    print(hyp2f1(10.0, -1e-14, 5.000000000001, 0.99))
    print(hyp2f1(10.0, -1e-14, 5.0000000001, 0.99))
    print(hyp2f1(9.312622413708574, -8.000000000193642, -1.6873775864851916, 0.9466454968437378))
    print(hyp2f1(5.5713281536794845, 5.571328153928414, -1.4286718465993429, -2414.697943505011))
";
    matches(
        "special-far-hyp2f1-across-a-pole",
        program,
        &[
            (0.999_999_830_937_897_9, 1e-14),
            (0.999_999_830_937_897_9, 1e-14),
            (0.999_999_830_937_898, 1e-14),
            (25_516.863_818_608_752, 1e-13),
            (-3.048_672_533_211_859e-17, 1e-13),
        ],
    )
}
