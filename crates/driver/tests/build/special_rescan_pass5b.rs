//! `special` at the fifth pre-tag re-scan's later findings (roadmap 1.9.342 to 1.9.350). Each
//! true value is mpmath's at 60 digits or more, from the re-scan's reproducers; each test fails
//! without its fix. Most sit at an order, degree or parameter past about 135, where 1/Γ, a
//! factorial ratio or a power leaves the `f64` range before the value does.

use super::special_sweep::matches;
use std::io;

/// `rgamma` next to the negative whole numbers past −170.6 (roadmap 1.9.342, issue #1080): the
/// product −x sin(πx) Γ(−x) passed the largest `f64` before the division by π, and past −171.62
/// Γ(−x) was ∞, so 1/Γ was ±∞ where it is finite.
#[test]
fn rgamma_next_to_the_far_negative_whole_numbers() -> io::Result<()> {
    let program = "\
from special import rgamma


def main():
    print(rgamma(-170.7))
    print(rgamma(-170.9))
    print(rgamma(-172.0001))
    print(rgamma(-173.000001))
    print(rgamma(-175.0000000001))
    print(rgamma(-176.00000000000003))
    print(rgamma(-170.64))
    print(rgamma(-180.5))
";
    matches(
        "special-rescan5b-rgamma",
        program,
        &[
            (-6.829_996_422_928_566e307, 1e-14),
            (-7.297_881_156_067_733e307, 1e-14),
            (-2.135_650_707_835_412_2e307, 1e-14),
            (3.692_792_401_059_704_6e307, 1e-14),
            (1.124_309_765_055_951_6e308, 1e-14),
            (-5.624_744_700_046_411e306, 1e-14),
            (-5.610_773_179_299_273e307, 1e-14),
            (f64::NEG_INFINITY, 0.0),
        ],
    )
}

/// `struve` and `modstruve` from order 172 (roadmap 1.9.343, issue #1081): 1/Γ(ν + 3/2) was
/// subnormal from ν + 3/2 of about 171.6 and 0 from 178, and a 0 ended the power law, so the
/// result lost digits and then was 0 or the Bessel part alone. Past 171 the power law is taken
/// by logarithms, which keep about 1e-12.
#[test]
fn struve_past_order_171() -> io::Result<()> {
    let program = "\
from special import modstruve, struve


def main():
    print(struve(180.0, 200.0))
    print(struve(180.0, 150.0))
    print(struve(250.5, 200.0))
    print(struve(306.0, -276.68398642720734))
    print(struve(300.0, 1000.0))
    print(struve(180.0, 1e5))
    print(struve(175.0, 276.0))
    print(modstruve(190.0, 50.0))
    print(struve(171.0, 300.0))
";
    matches(
        "special-rescan5b-struve",
        program,
        &[
            (3.805_223_847_828_49e29, 1e-11),
            (16_580_047.173_452_348, 1e-11),
            (1_767_858.629_316_982_8, 1e-11),
            (-4.076_298_138_391_491e24, 1e-11),
            (3.138_018_005_654_536_6e193, 1e-11),
            (f64::INFINITY, 0.0),
            (1.456_425_428_006_695e55, 1e-11),
            (1.064_812_481_39e-85, 1e-11),
            (5.147_991_048_903_557e61, 1e-11),
        ],
    )
}

/// `hyperu(a, b, x)` where b − a − 1 is a whole number from about 135 (roadmap 1.9.344, issue
/// #1082): the polynomial in Kummer's mirror started from (−x)ⁿ, which overflowed, while x¹⁻ᵇ
/// underflowed, and the product was ∞, NaN or 0. The leading term times x¹⁻ᵇ is x⁻ᵃ, one power.
#[test]
fn hyperu_with_a_long_mirror_polynomial() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(1.0, 150.0, 120.0))
    print(hyperu(2.0, 150.0, 120.0))
    print(hyperu(19.0, 150.0, 200.0))
    print(hyperu(19.0, 154.0, 147.522484490588))
    print(hyperu(12.5, 173.5, 647.9530360051601))
    print(hyperu(1.5, 175.5, 10.0))
    print(hyperu(2.0, 150.0, 110.0))
";
    matches(
        "special-rescan5b-hyperu",
        program,
        &[
            (5.277_274_337_603_483, 1e-12),
            (1.005_160_009_816_875_1, 1e-12),
            (3.647_247_641_362_393_6e-37, 1e-12),
            (1.896_822_694_780_219_5e-30, 1e-12),
            (2.351_482_724_707_51e-34, 1e-12),
            (3.713_839_455_601_46e144, 1e-12),
            (26.425_910_799_045_46, 1e-12),
        ],
    )
}

/// `hyp1f1` next to a negative whole b near −750 (roadmap 1.9.345, issue #1083): one term was
/// 1/(b − round(b)) times the sum, so a partial sum or the sum of sizes passed the `f64` range
/// and the value came back NaN. `elliprg` just above its scaling bound (roadmap 1.9.346, issue
/// #1084): (x − z)(y − z) was a subnormal number with a few digits. The last two `hyp1f1` rows
/// are where the scaled sum is NaN too and the recurrences hold; the first fix sent them to it.
#[test]
fn hyp1f1_next_to_a_pole_and_elliprg_above_its_scaling() -> io::Result<()> {
    let program = "\
from special import elliprg, hyp1f1


def main():
    print(hyp1f1(-4.25, -753.001, -720.6))
    print(hyp1f1(-0.25, -753.001, -708.573941))
    print(hyp1f1(-4.25, -772.001, -736.4))
    print(hyp1f1(-748.751, -753.001, 720.6))
    print(hyp1f1(-586.2245809515721, -295.1, 496.68765980075426))
    print(hyp1f1(-381.67427604767204, -286.999, 460.63094794428343))
    print(elliprg(1e-150, 0.0, 1.01e-170))
    print(elliprg(1.1e-150, 1e-169, 1e-169))
    print(elliprg(1e-149, 0.0, 1e-168))
    print(elliprg(5e-150, 0.0, 1e-165))
";
    matches(
        "special-rescan5b-hyp1f1-elliprg",
        program,
        &[
            (-6.691_891_680_115_068e-06, 1e-11),
            (-2.940_288_050_287_990_5, 1e-11),
            (1.746_519_319_155_324e-08, 1e-11),
            (-6.000_018_120_957_998e307, 1e-11),
            (-9.256_601_510_054_48e293, 1e-11),
            (5.136_812_959_039_649e240, 1e-11),
            (5e-76, 1e-14),
            (5.244_044_240_850_758e-76, 1e-14),
            (1.581_138_830_084_189_7e-75, 1e-14),
            (1.118_033_988_749_897e-75, 1e-14),
        ],
    )
}

/// `poch` for a negative z that is not whole and a count past 2⁵³ (roadmap 1.9.347, issue
/// #1085): the first-order correction 1 + ψ δ for the rounding of z + m was below 0 there and
/// flipped the sign of ∞, and of the 0 for a whole negative count.
#[test]
fn poch_keeps_the_sign_at_a_huge_count() -> io::Result<()> {
    let program = "\
from special import poch


def main():
    print(poch(-0.5, 9007199254740992.0))
    print(poch(-0.5, 1e16))
    print(poch(-1.5, 3e16))
    print(poch(-170.5, 1e19))
    print(poch(-0.5, 1e300))
    print(poch(-0.001, 1e17))
";
    matches(
        "special-rescan5b-poch-sign",
        program,
        &[
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
        ],
    )
}

/// `lpmv` at a large order (roadmap 1.9.348 and 1.9.349, issues #1086 and #1087): at a negative
/// order the ratio (v − |m|)!/(v + |m|)! underflowed while the positive-order value overflowed,
/// which gave 0.0 or NaN for an ordinary number; past the `f64` range the recurrence reached
/// ∞ − ∞, NaN. Now the ratio's factors go into the start and the pair is carried under 2^(600k).
#[test]
fn lpmv_at_a_large_order() -> io::Result<()> {
    let program = "\
from special import lpmv


def main():
    print(lpmv(-100, 100.0, 0.0))
    print(lpmv(-90, 90.0, 0.3))
    print(lpmv(-120, 120.0, 0.5))
    print(lpmv(-149, 149.0, 0.0))
    print(lpmv(-88, 88.0, 0.3))
    print(lpmv(160, 162.0, 0.3))
    print(lpmv(155, 160.0, 0.3))
    print(lpmv(140, 236.0, 0.5))
    print(lpmv(145, 150.0, 0.1))
";
    matches(
        "special-rescan5b-lpmv",
        program,
        &[
            (8.452_725_758_442_83e-189, 1e-12),
            (7.802_382_815_340_15e-168, 1e-12),
            (3.586_596_138_820_736e-243, 1e-12),
            (3.678_989_041_364_536_6e-306, 1e-12),
            (2.747_124_674_763_718_8e-163, 1e-12),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (9.891_305_274_045_31e298, 1e-12),
        ],
    )
}

/// Hermite and Laguerre polynomials past the `f64` range inside their zeros (roadmap 1.9.350,
/// issue #1088): two infinite neighbours made the recurrence ∞ − ∞, NaN. Carried under 2^(600k),
/// it gives the signed infinity.
#[test]
fn hermite_and_laguerre_past_the_range_inside_their_zeros() -> io::Result<()> {
    let program = "\
from special import eval_hermite, eval_hermitenorm, eval_laguerre


def main():
    print(eval_hermite(363, 1.8027934226140214))
    print(eval_hermite(300, 0.0))
    print(eval_hermite(258, 12.2))
    print(eval_hermitenorm(363, 1.8027934226140214))
    print(eval_hermitenorm(250, 30.0))
    print(eval_laguerre(895, 1729.588984447162))
    print(eval_hermite(250, 10.0))
";
    matches(
        "special-rescan5b-hermite-laguerre",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (7.627_775_831_983_029e304, 1e-13),
        ],
    )
}

/// `poch` and `binom` within a few ULP of a pole of Γ, with m or k not whole (roadmap 1.9.353):
/// the first-order correction for the rounding of z + m, and a sine of n − k from the two
/// fractions' sines, lost up to 1e-2 of the value there. The sine is now of the exact sum.
#[test]
fn poch_and_binom_next_to_a_pole() -> io::Result<()> {
    let program = "\
from special import binom, poch


def main():
    print(poch(-1.0979325258947497, -32.90206747410524))
    print(poch(28.801150455258508, -161.80115045525827))
    print(poch(-1.1957666693748833e-07, -105.99999988042458))
    print(binom(84.67611995877738, 1028.6761199587775))
    print(binom(68.3, 2060.3))
    print(binom(0.1, 5.1))
";
    matches(
        "special-rescan5b-poch-binom-pole",
        program,
        &[
            (2.650_446_305_170_852e-26, 1e-13),
            (-1.775_815_147_349_769_3e-243, 1e-13),
            (8.352_545_294_179_017e-166, 1e-13),
            (1.779_528_239_002_233e-142, 1e-12),
            (1.151_171_503_240_215e-145, 1e-12),
            (5.783_318_705_689_228e-17, 1e-13),
        ],
    )
}
