//! `special` against mpmath at the arguments the numerics hunt's wide sweep found wrong before
//! 0.4.0 (findings P6 to P15, roadmap 1.9.196 to 1.9.205). Each true value is mpmath's at 120
//! digits; each test fails without its fix.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds and runs `program`, which prints one value a line, and checks each against its
/// `(true value, allowed relative error)` in `expected`; a true value of 0 or ±∞ must be
/// printed exactly, and a NaN as NaN.
pub(super) fn matches(name: &str, program: &str, expected: &[(f64, f64)]) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let text = String::from_utf8_lossy(&ran.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), expected.len(), "{text}");
    for (index, (line, &(want, allowed))) in lines.iter().zip(expected).enumerate() {
        let value: f64 = line.parse().unwrap_or(f64::NAN);
        if want.is_nan() || want.is_infinite() {
            assert!(
                value.is_nan() == want.is_nan()
                    && (want.is_nan()
                        || (value.is_infinite()
                            && value.is_sign_negative() == want.is_sign_negative())),
                "line {}: got {line}, expected {want}",
                index + 1
            );
            continue;
        }
        assert!(
            (value - want).abs() <= allowed * want.abs(),
            "line {}: got {line}, expected {want:e}",
            index + 1
        );
    }
    Ok(())
}

/// `gammainc` for `a` below 1 where xᵃ is small, and the functions built on it (roadmap
/// 1.9.196): 1 + (xᵃ − 1) rounded xᵃ to a multiple of 1.1e-16, so the result was 6% off at
/// 7e-16 and exactly 0 below about 1e-17.
#[test]
fn gammainc_keeps_small_powers() -> io::Result<()> {
    let program = "\
from special import chdtr, gammainc, gammainccinv, gammaincinv, gdtr


def main():
    print(gammainc(0.9459261457863083, 1e-16))
    print(gammainc(0.9459261457863083, 1e-18))
    print(gammainc(0.6, 1e-13))
    print(gammainc(0.9, 1e-08))
    print(chdtr(1.9, 1e-18))
    print(chdtr(1.9, 1e-09))
    print(chdtr(1.0, 1e-18))
    print(gdtr(1.0, 0.95, 1e-21))
    print(gammaincinv(0.9459261457863083, 2.17004806634523e-15))
    print(gammainccinv(0.8583506207310763, 0.9999999999999569))
";
    matches(
        "special-sweep-gammainc",
        program,
        &[
            (7.493_697_038_446_279e-16, 1e-13),
            (9.612_665_709_136_55e-18, 1e-13),
            (1.773_772_765_878_650_8e-8, 1e-13),
            (6.560_405_044_127_262e-8, 1e-13),
            (4.196_124_080_819_993e-18, 1e-13),
            (1.488_841_006_397_695_6e-9, 1e-13),
            (7.978_845_608_028_654e-10, 1e-13),
            (1.145_056_240_109_231e-20, 1e-13),
            (3.077_304_570_886_691e-16, 1e-12),
            (2.521_336_881_496_207_4e-16, 1e-9),
        ],
    )
}

/// `zeta` and `zetac` just below 0 (roadmap 1.9.197): the reflection's ζ(1 − x) took its pole
/// term from the rounded 1 − x, so `zeta(-1e-15)` was 10% off and `zeta(-1e-16)` was −∞.
#[test]
fn zeta_just_below_zero() -> io::Result<()> {
    let program = "\
from special import zeta, zetac


def main():
    print(zeta(-1e-16))
    print(zeta(-1e-15))
    print(zeta(-1e-12))
    print(zeta(-1e-09))
    print(zeta(-1e-06))
    print(zeta(-9e-05))
    print(zeta(-0.00011))
    print(zeta(-0.05))
    print(zeta(-0.0999))
    print(zeta(-0.1001))
    print(zeta(-0.3))
    print(zetac(-1e-15))
";
    matches(
        "special-sweep-zeta",
        program,
        &[
            (-0.499_999_999_999_999_9, 1e-15),
            (-0.499_999_999_999_999_06, 1e-15),
            (-0.499_999_999_999_081_07, 1e-15),
            (-0.499_999_999_081_061_46, 1e-15),
            (-0.499_999_081_062_47, 1e-15),
            (-0.499_917_303_657_025_75, 1e-15),
            (-0.499_898_928_898_472_15, 1e-15),
            (-0.456_441_872_386_330_66, 1e-15),
            (-0.417_302_525_631_366_16, 1e-15),
            (-0.417_153_570_988_371_86, 1e-15),
            (-0.293_813_068_129_721_24, 1e-15),
            (-1.499_999_999_999_999_1, 1e-15),
        ],
    )
}

/// `hyperu(a, b, x)` where a − b + 1 is a whole number at most 0 (roadmap 1.9.198): U is then
/// x¹⁻ᵇ times a polynomial, but it went to the series whose terms cancel, wrong from 1e-8 up to
/// the sign and 97 orders of magnitude.
#[test]
fn hyperu_mirror_polynomials() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(-9.25, -3.25, 0.0010758416744339934))
    print(hyperu(-8.5, -2.5, 0.0029762423794318016))
    print(hyperu(-9.2342746080914, -4.2342746080914, 0.00036439276071188097))
    print(hyperu(-23.5, -14.5, 0.0031548830640849555))
    print(hyperu(-33.5, -25.5, 0.0009675190691716401))
    print(hyperu(-7.5, -0.5, 3.0))
    print(hyperu(-3.25, 1.75, 15.0))
    print(hyperu(-12.5, -7.5, 0.5))
";
    matches(
        "special-sweep-hyperu",
        program,
        &[
            (-4.400_058_951_246_953e-9, 1e-12),
            (-1.470_180_916_961_496_6e-5, 1e-12),
            (3.446_825_589_789_573_4e-15, 1e-12),
            (4.156_686_443_476_412e-29, 1e-12),
            (-3.187_196_264_820_799e-70, 1e-12),
            (8_665.477_253_560_96, 1e-12),
            (2_109.123_743_041_844_6, 1e-12),
            (31.846_735_978_068_736, 1e-12),
        ],
    )
}

/// `loggamma` of a complex number at Re z = 2k − ½ (roadmap 1.9.199): sin(πz) lay on the cut
/// of its logarithm there, with a zero imaginary part whose sign disagreed with the count of
/// turns, so the imaginary part was off by exactly 2π. Real and imaginary parts, a line each.
#[test]
fn loggamma_at_half_odd_real_parts() -> io::Result<()> {
    let program = "\
from special import loggamma


def main():
    for z in [complex(-0.5, 1.0), complex(-2.5, 1.0), complex(-2.5, -1.0)]:
        value = loggamma(z)
        print(value.real)
        print(value.imag)
    for z in [complex(-4.5, 0.001), complex(-1.5, 2.0), complex(-6.5, -7.0)]:
        value = loggamma(z)
        print(value.real)
        print(value.imag)
";
    matches(
        "special-sweep-loggamma",
        program,
        &[
            (-0.764_362_419_861_477_8, 1e-14),
            (-2.989_451_660_138_272, 1e-14),
            (-2.344_190_652_465_592_4, 1e-14),
            (-8.304_127_986_657_926, 1e-14),
            (-2.344_190_652_465_592_4, 1e-14),
            (8.304_127_986_657_926, 1e-14),
            (-2.813_088_916_892_206_6, 1e-14),
            (-15.706_352_174_793_784, 1e-14),
            (-3.862_406_087_395_576, 1e-14),
            (-4.622_609_407_486_976, 1e-14),
            (-24.618_831_117_232_98, 1e-14),
            (7.443_000_842_737_939, 1e-14),
        ],
    )
}

/// `binom(n, k)` with a whole `k` (roadmap 1.9.200): the denominator, k!, overflowed while the
/// numerator stayed small, giving 0 from k = 308, and each factor n − k + i carried the rounding
/// of n − k, so a tiny `n` lost its digits. A whole `n` still gives the exact count.
#[test]
fn binom_with_whole_k() -> io::Result<()> {
    let program = "\
from special import binom


def main():
    print(binom(143.017686915103, 308.0))
    print(binom(150.25, 400.0))
    print(binom(250.75, 600.0))
    print(binom(1e-10, 5.0))
    print(binom(-1e-08, 20.0))
    print(binom(1.5142944098136899e-12, 57.0))
    print(binom(50.5, 300.0))
    print(binom(-7.25, 999.0))
    print(binom(30.0, 12.0))
";
    matches(
        "special-sweep-binom",
        program,
        &[
            (9.880_056_134_148_922e-96, 1e-12),
            (-2.289_401_193_673_576_3e-117, 1e-12),
            (-1.584_521_380_875_248_8e-179, 1e-12),
            (1.999_999_999_583_333_5e-11, 1e-14),
            (5.000_000_177_386_985e-10, 1e-14),
            (2.656_656_859_303_711_3e-14, 1e-13),
            (-1.845_743_330_999_455e-61, 1e-12),
            (-4_947_505_657_956_752.0, 1e-12),
            (86_493_225.0, 0.0),
        ],
    )
}

/// The weights of `roots_gegenbauer` and `roots_jacobi` at large parameters (roadmap 1.9.205):
/// the integral of the weight function overflowed or underflowed on the way, Γ(α + 1) past
/// α = 170.6 and 2^(α + β + 1) at α + β + 1 = 1024, so the weights were 0, NaN or ∞. The true
/// weights are a 50-digit Golub–Welsch rule's; `w[0]` and `w[2]`, a line each.
#[test]
fn quadrature_weights_at_large_parameters() -> io::Result<()> {
    let program = "\
from special import roots_gegenbauer, roots_jacobi


def main():
    for alpha in [170.7, 171.0, 171.1]:
        nodes, weights = roots_gegenbauer(5, alpha)
        print(weights[0])
        print(weights[2])
    nodes, weights = roots_jacobi(5, 500.0, 523.0)
    print(weights[0])
    print(weights[2])
    nodes, weights = roots_jacobi(5, 1030.0, 20.0)
    print(weights[0])
    print(weights[2])
";
    matches(
        "special-sweep-quadrature",
        program,
        &[
            (0.001_590_419_255_207_217_4, 1e-11),
            (0.071_880_841_756_347_47, 1e-11),
            (0.001_588_912_293_147_550_2, 1e-11),
            (0.071_818_580_426_440_83, 1e-11),
            (0.001_588_410_918_738_372, 1e-11),
            (0.071_797_862_574_865_56, 1e-11),
            (0.001_143_724_715_716_105_2, 1e-11),
            (0.053_972_252_835_907_33, 1e-11),
            (1.404_443_373_927_595_2e270, 1e-11),
            (1.109_160_860_436_921_2e271, 1e-11),
        ],
    )
}

/// `rel_entr(x, y)` where x / y leaves the range of `f64` (roadmap 1.9.201): x log(x / y)
/// overflowed to ±∞ or lost digits to a subnormal quotient.
#[test]
fn rel_entr_far_apart() -> io::Result<()> {
    let program = "\
from special import rel_entr


def main():
    print(rel_entr(1e160, 1e-160))
    print(rel_entr(5.730365626947376e-153, 1.138945428794399e+178))
    print(rel_entr(7.780846218444046e-175, 4.1401104741259236e+148))
    print(rel_entr(0.5, 0.25))
";
    matches(
        "special-sweep-rel-entr",
        program,
        &[
            (7.368_272_297_580_946e162, 1e-14),
            (-4.358_172_212_116_042e-150, 1e-14),
            (-5.781_978_278_284_012e-172, 1e-14),
            (0.346_573_590_279_972_64, 1e-15),
        ],
    )
}

/// `eval_gegenbauer` for α near 0 (roadmap 1.9.202): the recurrence's coefficient at k = 1,
/// 2α, was formed as 1 + 2α − 1 and carried the rounding of 1 + 2α into every later value.
#[test]
fn gegenbauer_near_zero_alpha() -> io::Result<()> {
    let program = "\
from special import eval_gegenbauer


def main():
    print(eval_gegenbauer(40, -1e-14, -2.0))
    print(eval_gegenbauer(100, -1e-14, -2.0))
    print(eval_gegenbauer(13, -2.911425596929752e-12, -2.0))
    print(eval_gegenbauer(2, 1e-14, 0.3))
    print(eval_gegenbauer(7, 1e-9, 0.4))
    print(eval_gegenbauer(5, 2.5, 0.3))
";
    matches(
        "special-sweep-gegenbauer",
        program,
        &[
            (-18_873_042.157_455_564, 1e-12),
            (-1.565_866_573_483_696_8e41, 1e-12),
            (6.102_116_032_883_696e-6, 1e-12),
            (-8.199_999_999_999_982e-15, 1e-14),
            (-7.372_068_572_242_135e-11, 1e-12),
            (4.928_411_25, 1e-14),
        ],
    )
}

/// `smirnovi` near p = 1 solves on the complement, which 1 − p gives exactly (roadmap 1.9.203).
#[test]
fn smirnovi_near_one() -> io::Result<()> {
    let program = "\
from special import smirnovi


def main():
    print(smirnovi(182.0, 0.9999999999975312))
    print(smirnovi(81.0, 0.9999999999872388))
    print(smirnovi(1.0e9, 0.9999999999))
    print(smirnovi(3.0, 0.999))
    print(smirnovi(10.0, 0.75))
";
    matches(
        "special-sweep-smirnovi",
        program,
        &[
            (2.468_802_938_755_768_2e-12, 1e-14),
            (1.276_123_649_892_100_4e-11, 1e-14),
            (9.127_653_408_941_348e-11, 1e-14),
            (9.980_069_701_422_767e-4, 1e-14),
            (0.104_275_765_308_705_36, 1e-14),
        ],
    )
}

/// `hyp1f1` with `b` near 0 runs its recurrence in b on levels b + n, so the last step's b is
/// exact where M has its pole (roadmap 1.9.204).
#[test]
fn hyp1f1_near_zero_b() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(-62.35143752646923, -1.4464229469689834e-10, 41.36422139806024))
    print(hyp1f1(63.510822113490576, -5.176284491141847e-12, -143.84063550902295))
    print(hyp1f1(76.5, 5.204069166303253e-09, -95.14495157896644))
";
    matches(
        "special-sweep-hyp1f1",
        program,
        &[
            (-1.380_281_306_060_662_6e19, 1e-12),
            (5.048_123_333_993_302_4e-20, 1e-12),
            (7.470_324_684_014_95e-13, 1e-12),
        ],
    )
}
