//! The hypergeometric functions of `special` (roadmap 3.18.8), the confluent `hyp0f1`, `hyp1f1`
//! and `hyperu` and Gauss's `hyp2f1`, built and run and checked against the values mpmath
//! records, as [`super::special`] checks the other families, with its tolerances.

use super::examples::prints;
use super::special::check;
use super::special_ranges::corners_hold;
use super::special_sweep::matches;
use std::io;

/// The program: reads `cases.txt`, one case a line, the name, the arguments, the size its error
/// is measured against and the reference, and prints the value, one line each.
const HYPERGEOMETRIC: &str = "\
from special import hyp0f1, hyp1f1, hyperu


def main() -> Raises[None, OSError | ValueError]:
    with open(\"cases.txt\") as cases:
        for line in cases:
            fields = line.split()
            name = fields[0].copy()
            if name == \"hyp0f1\":
                print(hyp0f1(float(fields[1]), float(fields[2])))
            elif name == \"hyp1f1\":
                print(hyp1f1(float(fields[1]), float(fields[2]), float(fields[3])))
            else:
                print(hyperu(float(fields[1]), float(fields[2]), float(fields[3])))
";

/// `hyp0f1`, `hyp1f1` and `hyperu` at the cases of `hypergeometric.txt`: parameters from −150
/// to 150, a of `hyp1f1` to ±100 and a of `hyperu` from −35, arguments from 1e-5 to ±3e4, and
/// the ends.
#[test]
fn hypergeometric_functions_match_the_recorded_values() {
    check(
        "special-hypergeometric",
        HYPERGEOMETRIC,
        "hypergeometric.txt",
    )
    .unwrap();
}

/// The program for `hyp2f1`: the name, a, b, c and x, the size and the reference.
const GAUSS: &str = "\
from special import hyp2f1


def main() -> Raises[None, OSError | ValueError]:
    with open(\"cases.txt\") as cases:
        for line in cases:
            fields = line.split()
            a = float(fields[1])
            b = float(fields[2])
            c = float(fields[3])
            print(hyp2f1(a, b, c, float(fields[4])))
";

/// `hyp2f1` at the 1,253 cases of `gauss.txt`: parameters up to 20 in size, c − a − b whole
/// and near whole, x across (−1, 1), within 1e-8 of 1 and down to −1e4, polynomials past 1,
/// and the ends.
#[test]
fn gauss_function_matches_the_recorded_values() {
    check("special-gauss", GAUSS, "gauss.txt").unwrap();
}

/// `hyp2f1` as a polynomial whose c is a whole number at or below its last term (roadmap
/// 1.9.1320, issue #1877), where Euler's form would pass c's pole. The values are the
/// exact finite sums, rounded; `SciPy` 1.18.1 is off by 1 in 10⁹ at the last two.
#[test]
fn gauss_polynomials_with_a_whole_c_below_zero() {
    prints(
        "gauss-whole-c",
        "\
from special import hyp2f1


def main():
    print(hyp2f1(-1.0, 2.0, -2.0, -0.5), hyp2f1(-1.0, 5.0, -2.0, -0.5))
    print(hyp2f1(-3.0, 5.0, -4.0, -0.5), hyp2f1(-2.0, 5.0, -3.0, -0.5))
    print(f\"{hyp2f1(-12.0, -9.3, -12.0, -1.0):.12g}\")
    print(f\"{hyp2f1(-12.0, -9.3, -12.0, 0.3):.12g}\")
",
        "0.5 -0.25\n-0.09375 0.5833333333333334\n630.346038143\n0.0362586618289\n",
    )
    .unwrap();
}

/// Values that are exactly 0 or 1 and came out NaN: `hyp2f1` at a zero of its polynomial or of
/// its infinite series (roadmap 1.9.1321, issue #1878), `beta` with a + b at a pole of Γ, its
/// sign that of Γ(a) Γ(b) (1.9.1322, issue #1879), and `hyp1f1` at x = 0 (1.9.1323, issue
/// #1880). `SciPy` 1.18.1 prints the same, but for up to 5e-15 at the first zero of a series.
#[test]
fn exact_zeros_and_ones_are_not_nan() {
    prints(
        "special-exact-values",
        "\
from special import beta, hyp1f1, hyp2f1


def main():
    print(hyp2f1(-0.5, 1.5, 0.5, 0.5), hyp2f1(1.5, 1.5, 0.5, -0.5))
    print(hyp2f1(2.5, -1.5, 1.5, 0.5), hyp2f1(2.5, 3.0, 1.5, -1.0))
    print(hyp2f1(-1.5, 2.5, -4.5, 0.5), hyp2f1(1.0, 3.5, -1.5, -1.0))
    print(beta(-0.5, -0.5), beta(-0.25, -0.75), beta(-0.5, -1.5), beta(-1.5, -0.5))
    print(beta(-300.5, -0.5), beta(300.5, -301.5), beta(20.5, -22.5))
    print(hyp1f1(-1.0, -1.0, 0.0), hyp1f1(-2.0, -2.0, 0.0), hyp1f1(-2.0, -3.0, -0.0))
",
        "0.0 0.0\n0.0 0.0\n0.0 0.0\n0.0 0.0 -0.0 -0.0\n0.0 0.0 -0.0\n1.0 1.0 1.0\n",
    )
    .unwrap();
}

/// Past x = 1 `hyp2f1` is real, and `SciPy` 1.18.1 gives its value, where c − a or c − b is a
/// whole number at most 0 and c − a − b is whole; where it is complex this gives NaN (roadmap
/// 1.9.2010, issue #1885). The first is 1/(1 − x).
#[test]
fn gauss_function_past_one_where_it_is_real() {
    prints(
        "gauss-past-one",
        "\
from special import hyp2f1


def main():
    print(hyp2f1(1.0, -3.5, -3.5, 1.5), hyp2f1(-3.5, 1.0, -3.5, 1.5))
    print(hyp2f1(3.0, 3.0, 2.0, 1.25), hyp2f1(4.0, 5.0, 1.0, 1.25), hyp2f1(4.0, -0.5, -2.5, 3.0))
    print(hyp2f1(2.5, 1.0, -1.25, 1.25), hyp2f1(2.5, -1.5, 0.5, 1.25))
",
        "-2.0 -2.0\n416.0 3403776.0 1.1125\nnan nan\n",
    )
    .unwrap();
}

/// `hyp2f1` with a, b and c all negative whole numbers and x from 0.5 to 1, where Euler's form is
/// the one that keeps its digits (roadmap 1.9.2087, issue #2079): against exact fractions, the
/// first of which came out as 7.6e-14, and for every b ≥ a = c from −20 to −1, where the
/// function is (1 − x)⁻ᵇ.
#[test]
fn hyp2f1_of_negative_whole_numbers() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(-15.0, -13.0, -15.0, 0.9341236461736626))
    print(hyp2f1(-14.0, -14.0, -25.0, 0.9982255188058277))
    print(hyp2f1(-20.0, -18.0, -31.0, 0.9375))
    worst = 0.0
    for c in range(1, 21):
        for b in range(1, c + 1):
            for x in [0.5, 0.75, 0.9375, 0.9990234375]:
                error = hyp2f1(-1.0 * c, -1.0 * b, -1.0 * c, x) / (1.0 - x) ** b - 1.0
                worst += 0.0 if abs(error) < 1e-13 else 1.0
    print(worst)
";
    let expected = [
        (4.400_319_343_489_503_5e-16, 1e-13),
        (4.812_131_381_544_7e-13, 1e-13),
        (3.766_876_572_273_401e-12, 1e-13),
        (0.0, 0.0),
    ];
    matches("special-hyp2f1-whole", program, &expected)
}

/// `hyp2f1` with a or b and c tiny and x near 1 (roadmap 1.9.2088, issue #2080): 1 + e/b, which
/// is (c − a)/b, was formed from a rounded e, 2e-6 off in the first; and the logarithms of two such
/// factors whose product is near 1 cancelled, 1e-11 off in the last two. The values are mpmath's.
#[test]
fn hyp2f1_of_tiny_parameters() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    tiny = -5.842885290067782e-15
    print(hyp2f1(1.4013840362390387e-15, 0.0008930619749552935, tiny, 0.9994265580399286))
    tiny = -4.0365812564969423e-16
    print(hyp2f1(-1.1123280454474431e-13, -0.0008108535831278132, tiny, 0.9998216691021209))
    tiny = 9.975395079184333e-12
    print(hyp2f1(-2.3158647077548723e-05, -2.3102500363382645e-08, tiny, 0.9902007188520002))
    tiny = 2.805817235942755e-16
    print(hyp2f1(-7.053456154589801e-06, 2.5739037652963977e-05, tiny, 0.9741535987997697))
";
    let expected = [
        (0.998_395_932_023_586_1, 1e-13),
        (-0.921_974_141_719_909_8, 1e-13),
        (1.248_068_956_555_714, 1e-13),
        (-2_365_409.317_545_074_5, 1e-13),
    ];
    matches("special-hyp2f1-tiny", program, &expected)
}

/// `hyp2f1` at large parameters and far below 0, where the power beside the series in 1/(1 − x)
/// is below every `f64` and the value is not (roadmap 1.9.2103, issue #2097): each gave 0. The
/// values are mpmath's.
#[test]
fn hyp2f1_beside_a_power_below_the_range() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(147.0, 9.5, 49.14211378454016, -164.44225617557015))
    print(hyp2f1(87.0, 17.7, 45.1, -7725.0))
    print(hyp2f1(145.0, 56.085253029103676, 2.061698773063661, -531.9523390349178))
";
    let expected = [
        (1.249_538_564_976_873_8e-26, 1e-12),
        (1.439_510_595_132_957_6e-75, 1e-12),
        (-1.964_321_329_230_559_7e-199, 1e-12),
    ];
    matches("special-hyp2f1-power", program, &expected)
}

/// `hyp1f1` next to a negative whole b, where M(b − a, b, −x) is near the largest `f64` and its
/// slope past it (roadmap 1.9.2104, issue #2098): both gave ∞. The values are mpmath's.
#[test]
fn hyp1f1_with_a_slope_past_the_range() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(225.0, -3.9998763710274283, -1241.8225229690404))
    print(hyp1f1(175.0, -8.000026770303714, -1136.3378638337604))
";
    let expected = [
        (-1.481_541_530_239_059_3e-232, 1e-9),
        (-6.643_925_142_272_34e-189, 1e-9),
    ];
    matches("special-hyp1f1-slope", program, &expected)
}

/// `hyp2f1` with one parameter the same huge negative number as c, and with one so near 0 that
/// products of it leave the range: NaN, 0 and a 1 with 6 digits (roadmap 1.9.2103). The last two
/// lost digits as their terms canceled where b − a passes a pole of Γ. The values are mpmath's.
#[test]
fn hyp2f1_of_parameters_at_the_ends_of_the_range() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(24.0, -1.55547830651729e+42, -1.55547830651729e+42, -0.7177486632211945))
    print(hyp2f1(1e-300, -0.9999997158045709, -4.000000850618212, 0.999999999596459))
    print(hyp2f1(4.613056985865588e-258, -4.300576761673421e-09, -48.5, -319854.1994569688))
    print(hyp2f1(1e-60, 21.0, 14.048547939015208, 0.9999999994917563))
    print(hyp2f1(38.999999999999886, -30.00006033530679, -1.63e-180, 0.7951387326171249))
    print(hyp2f1(61.0, 45.000000021968106, -29.999999998818996, -30.358051143118452))
";
    let expected = [
        (2.295_985_485_599_269_3e-06, 1e-11),
        (1.0, 1e-13),
        (1.0, 1e-13),
        (1.077_142_577_581_889_8, 1e-13),
        (-3.552_476_266_097_956_7e183, 1e-11),
        (6.897_580_961_011_429e-48, 1e-11),
    ];
    matches("special-hyp2f1-ends", program, &expected)
}

/// `hyperu` for a whole a from −171 down and b at or next to a whole number at most 0, where a
/// factor of the value passes the largest `f64` and the value does not (roadmap 1.9.2106,
/// issue #2100): each gave ∞. The values are mpmath's.
#[test]
fn hyperu_with_a_factor_past_the_range() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(-171.0, -1e-300, 0.0036749266521570643))
    print(hyperu(-171.0, 0.0, 3.2467592417892974))
    print(hyperu(-180.0, -9.0, 0.001))
";
    let expected = [
        (3.276_148_503_737_181e306, 1e-12),
        (7.332_082_676_489_979e307, 1e-12),
        (5.451_198_025_198_119e292, 1e-12),
    ];
    matches("special-hyperu-factor", program, &expected)
}

/// `hyp2f1` with a and c negative whole numbers, below x = 1 (roadmap 1.9.2103, issue #2097).
/// Euler's form has terms on both sides of c's pole there: 0.4.1 left the late ones out, which
/// made the last two wrong, and dropping the form made the others wrong. The values are the sums
/// in fractions.
#[test]
fn hyp2f1_of_a_polynomial_before_the_pole_of_c() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(-166.0, 43.0, -191.0, -0.6705439295292903))
    print(hyp2f1(-54.0, 164.99999999918126, -82.0, -0.20801244882892264))
    print(hyp2f1(47.0, -171.0, -178.0, -0.5058099365005817))
    print(hyp2f1(-26.0, -103.0, -66.0, 0.47455502))
    print(hyp2f1(-129.0, 176.0, -204.0, -0.74762974))
";
    let expected = [
        (2.415_938_759_849_355_6e-09, 1e-12),
        (2.003_210_181_456_842_6e-10, 1e-12),
        (8.031_452_282_237_193e-09, 1e-12),
        (2.275_355_352_066_374_7e-13, 1e-12),
        (-0.592_421_637_764_996_6, 1e-11),
    ];
    matches("special-hyp2f1-before-pole", program, &expected)
}

/// `hyp2f1` just past x = 1 for negative whole a, b and c, where it is near a zero of high order
/// and the sums in x and in 1 − x cancel to nothing (roadmap 1.9.2098, issue #2091): each was
/// wrong in every digit or, at x = 1.153, by 0.8%. The values are the sums in fractions.
#[test]
fn hyp2f1_of_whole_parameters_just_past_one() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(-18.0, -18.0, -26.0, 1.1532411012589847))
    print(hyp2f1(-20.0, -18.0, -22.0, 1.00001))
    print(hyp2f1(-27.0, -27.0, -29.0, 1.0625))
";
    let expected = [
        (7.010_712_262_683_997e-11, 1e-13),
        (6.623_345_455_265_683e-81, 1e-13),
        (-6.754_454_523_777_469e-31, 1e-13),
    ];
    matches("special-hyp2f1-past-one", program, &expected)
}

/// `hyp2f1` where a whole c far below 0 equals a or b or is next to it, so that c − a − b and
/// c − b lose the other parameter in an `f64` (roadmap 1.9.2107, issue #2103): the first came out
/// as 7976644 and the next three as NaN. The last has b = c − 1. The values are (1 − x)⁻ᵃ, or
/// mpmath's.
#[test]
fn hyp2f1_of_a_huge_whole_c_beside_a_parameter() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(-14.0, -1.0e17, -1.0e17, 3.7))
    print(hyp2f1(-21.6, -1.0e17, -1.0e17, 0.067))
    print(hyp2f1(-1.0e307, -21.6, -1.0e307, 0.067))
    print(hyp2f1(-8.730624537400814, -1.0e16, -1.0000000000000024e16, -0.39182134530187523))
    print(hyp2f1(-5.0, -21.0, -20.0, 0.5))
";
    let expected = [
        (1_094_189.891_315_125, 1e-13),
        (0.223_585_432_932_215_22, 1e-13),
        (0.223_585_432_932_215_22, 1e-13),
        (17.929_722_340_039_25, 1e-13),
        (0.024_838_348_168_214_654, 1e-13),
    ];
    matches("special-hyp2f1-huge-whole-c", program, &expected)
}

/// `hyp2f1` beside poles of c. The first came out 0.12% off (roadmap 1.9.2108, issue #2105), the
/// second as 0 (roadmap 1.9.2064, issue #2123) and the next three as ∞, −∞ and 0.02% off. The last
/// cancels to nothing in every form: it was 7.2e53, where the value is 1.6e24. The values are
/// mpmath's.
#[test]
fn hyp2f1_beside_a_pole_of_c() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(86.0, -34.000000000001634, 1e-20, 0.7543759239013021))
    print(hyp2f1(-2.0225697334771104, 2.8190911306070546e-24, -172.0000000482748, 0.90335943986655))
    print(hyp2f1(-40.527912391141996, -55.81887331706225, 48.36733484410662, 0.937243889765933))
    print(hyp2f1(6.528590886241901, 21.973468996276758, -158.6572818373914, -14.452444048920652))
    print(hyp2f1(-24.120546628471153, 7.271965612554524, -156.92995288784738, -12.951690981961637))
    print(hyp2f1(95.0245686440588, -56.99994517336168, -5.7986113571102585e-21, 0.337436282208758))
";
    let expected = [
        (-2.399_224_305_438_285e36, 1e-12),
        (3.495_487_253_044_055e140, 1e-12),
        (19_231_720_137.309_16, 1e-12),
        (-17.208_375_292_695_553, 1e-12),
        (29.056_492_410_830_025, 1e-12),
        (f64::NAN, 0.0),
    ];
    matches("special-hyp2f1-beside-pole", program, &expected)
}

/// `hyperu` for an a below 0 that is not whole, with b away from 1 (roadmap 3.18.24): the
/// recurrence in a lost every digit there, inside the stated range too, and x^(1 − b) underflowed
/// beside a huge M at the third and fourth. The true values are mpmath's at 300 digits and more;
/// each may be off by what one rounding of a, b and x moves it, and 64 ULP.
#[test]
fn hyperu_far_below_with_b_away_from_one() -> io::Result<()> {
    corners_hold(
        "special-hyperu-far-below",
        &[
            (
                "hyperu(-58.04433169796295, 120.0, 32.592806346068855)",
                3.309_628_168_752_15e116,
                3.2e-14,
            ),
            (
                "hyperu(-33.065860050803586, 138.0, 42.183753511347454)",
                1.277_946_504_137_654_8e70,
                1.1e-13,
            ),
            (
                "hyperu(-14.379386734214407, 121.93115981895335, 674.9448134996358)",
                1.845_353_478_299_427_4e39,
                2.7e-14,
            ),
            (
                "hyperu(-21.538415301154135, 132.15836726695977, 455.9810301856182)",
                1.914_442_431_183_188_7e53,
                3.3e-14,
            ),
            (
                "hyperu(-118.58265856236879, 22.0, 3.121970373340972)",
                -3.458_166_966_874_654e212,
                1.3e-13,
            ),
            (
                "hyperu(-20.25, 21.0, 5.125)",
                6.675_997_204_154_124e26,
                2.9e-14,
            ),
            (
                "hyperu(-117.91, -42.0, 0.25)",
                -4.248_724_055_221_556e159,
                1.5e-13,
            ),
            (
                "hyperu(-43.1, -8.5, 587.0)",
                1.510_995_973_771_690_5e118,
                5e-14,
            ),
            (
                "hyperu(-89.0, 1.5, 456.7)",
                6.282_243_069_033_478e226,
                2.8e-14,
            ),
            (
                "hyperu(-80.25, 150.0, 900.0)",
                1.067_810_557_350_822_7e226,
                9e-14,
            ),
            ("hyperu(-124.4, 135.0, 9.2)", f64::NEG_INFINITY, 0.0),
        ],
    )
}

/// Large parameters beside tiny ones (roadmap 3.18.18): forms that sum logarithms of Γ, or step
/// from a tiny parameter, kept few digits though another form had them all, `hyp2f1` was NaN beside
/// a pole of Γ, and `hyperu` was 3% off beside a subnormal factor. The values are Arb's.
#[test]
fn large_parameters_beside_tiny_ones() -> io::Result<()> {
    corners_hold(
        "special-large-beside-tiny",
        &[
            (
                "hyp2f1(161.0, 0.5, -1.01e-23, -125.39)",
                1.970_421_997_199_137_7e20,
                1e-13,
            ),
            (
                "hyp2f1(613.71, 49.5, 909.27, 0.9435)",
                5.025_206_395_052_643e22,
                1e-13,
            ),
            (
                "hyp2f1(2.4423752832911656e-07, 160.0, 173.1315470957684, 0.9305510365640717)",
                1.000_000_482_283_889_7,
                1e-15,
            ),
            (
                "hyp2f1(-6.854736518627253e-122, -236.470649564278, 193.0, -629.3421715301533)",
                f64::NEG_INFINITY,
                0.0,
            ),
            (
                "hyp2f1(-368.3038, 2e-55, 386.416, -12.2753645)",
                1.851_981_738_478_646_8e144,
                1e-13,
            ),
            (
                "hyperu(-116.11793294915674, 547.7879624300642, 490.08629695253876)",
                2.615_573_777_666_95e256,
                1e-13,
            ),
        ],
    )
}
