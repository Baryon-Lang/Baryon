//! `special` at arguments next to the least and the largest numbers an `f64` holds, where an
//! intermediate value left its range and the answer came out NaN, ∞ or wrong (roadmap 1.9.1411
//! to 1.9.1415, 1.9.1418, 1.9.1419, 1.9.2086 and 1.9.2090), and the waves of `fresnel` and `airy`
//! at large ones, whose phase was lost (1.9.2205 and 1.9.2206). Each true value is mpmath's at 60
//! digits; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// The second and higher derivatives of J and Y at a tiny x, where terms of the sum are ∞ with
/// opposite signs, or 0 · ∞, and the value is the limit's: NaN before (roadmap 1.9.2086, issue
/// #2075).
#[test]
fn higher_bessel_derivatives_at_tiny_arguments() -> io::Result<()> {
    let program = "\
from special import jvp, yvp


def main():
    print(jvp(0.3, 1e-300, 2))
    print(jvp(0.3, 1e-310, 4))
    print(jvp(0.0, 1e-300, 4))
    print(jvp(1.0, 1e-160, 7))
    print(jvp(-0.3, 1e-80, 7))
    print(yvp(0.0, 1e-160, 3))
    print(yvp(0.0, 1e-160, 4))
    print(yvp(1.5, 1e-300, 2))
    print(yvp(2.0, 1e-300, 3))
    print(yvp(3.044648185045373, 1e-10, 28))
";
    let expected = [
        (f64::NEG_INFINITY, 0.0),
        (f64::NEG_INFINITY, 0.0),
        (0.375, 0.0),
        (-0.273_437_5, 0.0),
        (f64::NEG_INFINITY, 0.0),
        (f64::INFINITY, 0.0),
        (f64::NEG_INFINITY, 0.0),
        (f64::NEG_INFINITY, 0.0),
        (f64::INFINITY, 0.0),
        (f64::NEG_INFINITY, 0.0),
    ];
    matches("special-far-ends-derivatives", program, &expected)
}

/// `hyp1f1` where y⁻ᵃ, y = −x, is below the least number and a large Γ(b)/Γ(b − a) brings the
/// value back: 0 before, at four ordinary points and one where b − a is next to a pole of Γ
/// (roadmap 1.9.1418, issue #2068).
#[test]
fn hyp1f1_where_its_power_underflows() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(135.0, 137.0, -250.0))
    print(hyp1f1(149.0, 150.0, -300.0))
    print(hyp1f1(130.0, 129.5, -350.0))
    print(hyp1f1(140.0, 141.0, -380.0))
    print(hyp1f1(125.09942090348929, 126.09942090348929, -368.0039443731931))
";
    let near = 4e-15;
    let expected = [
        (3.193_185_585_704_132e-92, near),
        (3.088_411_768_222_149_8e-109, near),
        (-4.648_157_202_265_026e-115, near),
        (9.107_652_719_605_582e-121, near),
        (3.138_943_909_464_007_3e-112, near),
    ];
    matches("special-far-ends-hyp1f1", program, &expected)
}

/// The derivatives of `spherical_jn` and `spherical_in` where the function itself underflows or
/// has few digits left: 2.5 times off at ordinary small arguments, −∞ at smaller ones, and
/// NaN for ∞ where `spherical_in` overflows (roadmap 1.9.1419, issue #2069).
#[test]
fn spherical_slopes_where_the_function_leaves_the_range() -> io::Result<()> {
    let program = "\
from special import spherical_in, spherical_jn


def main():
    print(spherical_jn(1, 1e-308, True))
    print(spherical_jn(1, 5e-324, True))
    print(spherical_jn(2, 1e-165, True))
    print(spherical_jn(3, -1e-150, True))
    print(spherical_in(1, 1e-308, True))
    print(spherical_in(1, 5e-324, True))
    print(spherical_in(2, 1e-165, True))
    print(spherical_in(3, 1e-150, True))
    print(spherical_in(2, 800.0, True))
    print(spherical_in(2, -800.0, True))
";
    let near = 4e-15;
    let expected = [
        (1.0 / 3.0, near),
        (1.0 / 3.0, near),
        (1.333_333_333_333_333_3e-166, near),
        (2.857_142_857_142_857_2e-302, near),
        (1.0 / 3.0, near),
        (1.0 / 3.0, near),
        (1.333_333_333_333_333_3e-166, near),
        (2.857_142_857_142_857_2e-302, near),
        (f64::INFINITY, 0.0),
        (f64::NEG_INFINITY, 0.0),
    ];
    matches("special-far-ends-spherical", program, &expected)
}

/// The derivatives of the Bessel functions where Y's or K's passes the largest number, or x / 2
/// is 0 (roadmap 1.9.1413, issue #2061), at whole, half, small and negative orders.
#[test]
fn bessel_slopes_at_tiny_arguments() -> io::Result<()> {
    let program = "\
from special import ivp, jvp, kvp, yvp


def main():
    print(jvp(1.0, 5e-324))
    print(jvp(10.0, 5e-324))
    print(jvp(10.5, 1e-300))
    print(jvp(1.5, 1e-310))
    print(jvp(1.2, 1e-310))
    print(jvp(0.3, 1e-320))
    print(jvp(-0.4, 1e-200))
    print(yvp(10.5, 1e-300))
    print(yvp(-0.4, 1e-200))
    print(kvp(1.0, 1e-308))
    print(kvp(10.5, 1e-300))
    print(kvp(-0.4, 1e-200))
    print(ivp(100.0, 5e-324))
    print(ivp(1.0, 5e-324))
    print(ivp(1.2, 1e-310))
";
    let near = 4e-15;
    let expected = [
        (0.5, 0.0),
        (0.0, 0.0),
        (0.0, 0.0),
        (3.989_422_804_014_320_7e-156, near),
        (4.740_689_391_259_646_3e-63, near),
        (2.715_159_602_267_031e223, near),
        (-3.544_224_493_042_637_1e279, near),
        (f64::INFINITY, 0.0),
        (1.151_588_345_660_64e279, near),
        (f64::NEG_INFINITY, 0.0),
        (f64::NEG_INFINITY, 0.0),
        (-5.853_758_130_689_387e279, near),
        (0.0, 0.0),
        (0.5, 0.0),
        (4.740_689_391_259_646_3e-63, near),
    ];
    matches("special-far-ends-slopes", program, &expected)
}

/// `polygamma` near the largest x, ±∞ where the value is far below the least number (roadmap
/// 1.9.1411, issue #2059), and `owens_t` at an `a` whose square overflows, NaN for ¼ erfc(h/√2)
/// (roadmap 1.9.1412, issue #2060).
#[test]
fn polygamma_and_owens_t_at_huge_arguments() -> io::Result<()> {
    let program = "\
from special import owens_t, polygamma


def main():
    print(polygamma(3, 1e308))
    print(polygamma(10, 1e308))
    print(polygamma(200, 1e308))
    print(polygamma(1, 1e308))
    print(owens_t(1.0, 1e308))
    print(owens_t(1.0, 1e200))
    print(owens_t(1.0, -1e200))
    print(owens_t(1e-10, 1e200))
";
    let expected = [
        (0.0, 0.0),
        (0.0, 0.0),
        (0.0, 0.0),
        (1e-308, 1e-15),
        (0.079_327_626_965_728_53, 1e-15),
        (0.079_327_626_965_728_53, 1e-15),
        (-0.079_327_626_965_728_53, 1e-15),
        (0.249_999_999_980_052_9, 1e-15),
    ];
    matches("special-far-ends-owens", program, &expected)
}

/// The incomplete beta function where `a + b` overflows, a step at the mean a / (a + b), NaN
/// before (roadmap 1.9.1414, issue #2062), and its inverses at shapes near 0, which searched a
/// plateau for the root and stopped anywhere from 0 to 1 (roadmap 1.9.1415, issue #2063).
#[test]
fn incomplete_beta_at_huge_and_tiny_shapes() -> io::Result<()> {
    let program = "\
from math import inf
from special import bdtr, betainc, betaincc, betainccinv, betaincinv, nbdtr


def main():
    print(betainc(1e308, 1e308, 0.5))
    print(betaincc(1e308, 1e308, 0.5))
    print(betainc(1e308, 1e308, 0.4))
    print(betaincc(1e308, 1e308, 0.4))
    print(betaincinv(1e308, 1e308, 0.3))
    print(bdtr(3.0, inf, 0.5))
    print(nbdtr(3.0, inf, 0.5))
    for shape in [1e-6, 1e-10, 1e-15, 1e-17, 1e-100, 1e-300, 5e-324]:
        print(betaincinv(shape, shape, 0.5))
        print(betainccinv(shape, shape, 0.5))
";
    let mut expected = vec![(0.5, 0.0), (0.5, 0.0), (0.0, 0.0), (1.0, 0.0), (0.5, 0.0)];
    expected.extend([(f64::NAN, 0.0); 2]);
    expected.extend([(0.5, 2e-11); 2]);
    expected.extend([(0.5, 1e-14); 12]);
    matches("special-far-ends-beta", program, &expected)
}

/// The incomplete beta function with one shape far larger than the other, against mpmath at 60
/// digits, where logarithms of the size of the smaller shape or of log B cancelled and cost up
/// to 1e-13 (roadmap 3.18.57).
#[test]
fn incomplete_beta_with_one_shape_far_larger() -> io::Result<()> {
    let program = "\
from special import betaincc


def main():
    print(betaincc(592.25, 1000000000.0, 6.2137e-07))
    print(betaincc(751.5, 1000000000000000.0, 8.3078e-13))
    print(betaincc(9.4, 8611.5, 0.0023))
    print(betaincc(6.25, 35266.5, 0.0001925))
    print(betaincc(4.25, 175.75, 0.0276))
    print(betaincc(2788.5, 9.25, 0.9917))
";
    let expected = [
        (0.116_794_985_759_365_48, 4e-15),
        (0.002_490_984_466_264_929, 4e-15),
        (0.003_305_571_185_083_025_5, 4e-15),
        (0.365_818_500_958_272_06, 4e-15),
        (0.312_377_299_699_415_1, 4e-15),
        (0.999_679_500_654_995_8, 4e-15),
    ];
    matches("special-far-ends-beta-lopsided", program, &expected)
}

/// `mathieu_a` of order 0 at a tiny q, whose value −q²/2 is below every `f64`, and the
/// `mathieu_cem` that is 1/√2 there: 2e-300 and 0 before, from the 1e-300 that stands for a
/// pivot of 0 (roadmap 1.9.2090, issue #2082).
#[test]
fn mathieu_functions_of_order_0_at_a_tiny_q() -> io::Result<()> {
    let program = "\
from special import mathieu_a, mathieu_cem


def main():
    print(mathieu_a(0.0, 1e-300))
    print(mathieu_a(0.0, -1e-200))
    print(mathieu_a(0.0, 1e-140))
    print(mathieu_cem(0.0, 1e-157, 30.0)[0])
";
    let expected = [
        (0.0, 0.0),
        (0.0, 0.0),
        (-5e-281, 1e-15),
        (std::f64::consts::FRAC_1_SQRT_2, 1e-15),
    ];
    matches("special-far-ends-mathieu", program, &expected)
}

/// `fresnel` from 1e9 to 1e13, where x² needs all of its 106 bits for the phase of a wave that
/// still shows beside ½: off by up to 5e-13 before (roadmap 1.9.2205, issue #2934).
#[test]
fn fresnel_at_large_arguments() -> io::Result<()> {
    let program = "\
from special import fresnel


def main():
    for x in [1.2345678912e9, 9777798807.75525, 76543210987.6, 1499962787119.5, -5.4321987654e12]:
        s, c = fresnel(x)
        print(s)
        print(c)
";
    let expected = [
        (0.499_999_999_929_013_44, 4e-16),
        (0.499_999_999_752_133_6, 4e-16),
        (0.500_000_000_027_010_5, 4e-16),
        (0.500_000_000_018_171_9, 4e-16),
        (0.499_999_999_999_166_3, 4e-16),
        (0.499_999_999_995_925_86, 4e-16),
        (0.499_999_999_999_803_94, 4e-16),
        (0.500_000_000_000_081_2, 4e-16),
        (-0.499_999_999_999_941_4, 4e-16),
        (-0.5, 4e-16),
    ];
    matches("special-far-ends-fresnel", program, &expected)
}

/// `airy` far below 0, where the part of the phase one `f64` does not hold is no longer small: off
/// by 1e-9 at −1e8 before, and by more than its size past −1e13. Below −1e20 no value is right, and it
/// gives NaN (roadmap 1.9.2206, issue #2943).
#[test]
fn airy_far_below_zero() -> io::Result<()> {
    let program = "\
from special import airy, airye


def main():
    for x in [-5945788.644478248, -1e8, -2.5e10, -1e11]:
        ai, ai_slope, bi, bi_slope = airy(x)
        print(ai)
        print(ai_slope)
        print(bi)
        print(bi_slope)
    print(airye(-1e8)[0])
    print(airy(-1.1e20)[0])
    print(airye(-1e149)[2])
    print(airye(1e12)[0])
    print(airye(1e150)[2])
";
    let expected = [
        (-0.004_868_755_649_951_402, 1e-14),
        (25.203_627_104_462_147, 1e-14),
        (-0.010_336_138_304_760_527, 1e-14),
        (-11.871_967_871_510_615, 1e-14),
        (-0.005_554_128_800_056_995, 1e-14),
        (9.912_829_519_132_075, 1e-14),
        (-0.000_991_282_951_914_596, 1e-14),
        (-55.541_288_000_572_42, 1e-14),
        (0.000_707_098_751_848_782_1, 1e-14),
        (194.498_061_642_871_9, 1e-14),
        (-0.001_230_113_750_558_612_3, 1e-14),
        (111.802_129_325_217_4, 1e-14),
        (0.000_244_934_322_780_362_64, 1e-14),
        (307.667_258_513_782_4, 1e-14),
        (-0.000_972_929_298_363_383_6, 1e-14),
        (77.455_033_713_681_17, 1e-14),
        (-0.005_554_128_800_056_995, 1e-14),
        (f64::NAN, 0.0),
        (f64::NAN, 0.0),
        (0.000_282_094_791_773_878_14, 1e-14),
        (1.784_124_116_152_771e-38, 1e-14),
    ];
    matches("special-far-ends-airy", program, &expected)
}
