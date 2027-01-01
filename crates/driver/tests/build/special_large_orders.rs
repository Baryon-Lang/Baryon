//! `special` at orders and degrees in the hundreds and thousands, where the value fits an `f64`
//! but a part of it does not (roadmap 1.9.2150 and 1.9.2152): `struve`, `modstruve` and
//! `sph_harm_y`; `struve` where its method for them begins (1.9.2240); the derivatives of the
//! Bessel functions (3.18.19); `hyperu` where 1/Γ(a) and a power of x each leave the range (3.18.32
//! and 3.18.33); `hyp1f1` at an x where its polynomial does (3.18.36); and `betaincc` at shapes 1e24
//! and more apart (3.18.34). Each true value is mpmath's or Arb's at 40 digits or more; each test
//! fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `struve` below its order from about 700 (issue #2315): a factor of Neumann's sum overflowed
/// although its product with the Bessel value is small, so H was 0 or NaN. The last four took
/// up to 20 seconds for a NaN whose value is 0, or were NaN past x = 1e154.
#[test]
fn struve_at_a_large_order() -> io::Result<()> {
    let program = "\
from special import struve


def main():
    print(struve(700.5, 700.0))
    print(struve(770.0, 693.0))
    print(struve(1500.0, 1100.0))
    print(struve(20000.0, 14715.0))
    print(struve(1e6, 735800.0))
    print(struve(1e6, 1e6))
    print(struve(1e7, 1e6))
    print(struve(1e20, 1e15))
    print(struve(1.92e61, 3.63e43))
    print(struve(1e301, 1e300))
";
    matches(
        "special-large-orders-struve",
        program,
        &[
            (8.792_058_504_291_275e89, 1e-12),
            (1.564_750_541_867_654_4e64, 1e-12),
            (2.896_917_770_795_816_4e-6, 1e-12),
            (2.403_401_038_735_308e-5, 5e-12),
            (1.138_521_779_487_889e18, 2e-10),
            (f64::INFINITY, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
        ],
    )
}

/// `struve` from below its order to above it, at a whole number and a half and just beside one
/// (issue #3207). The expansion of Kᵥ ends there, and its sum was taken for H, without the Yᵥ that
/// belongs to it: line one was 2,000,000 times too large and line four was 0.936. In the last three
/// lines the sum settled past its middle term, where it has lost Yᵥ too, up to 1.5e-8 of H.
#[test]
fn struve_across_the_change_of_method() -> io::Result<()> {
    let program = "\
from special import struve


def main():
    print(struve(0.5, 0.001))
    print(struve(0.5, 0.3))
    print(struve(1.5, 1.4))
    print(struve(1.5, 1.4545))
    print(struve(1.5, 1.5))
    print(struve(1.5, 1.6))
    print(struve(2.5, 2.47))
    print(struve(7.500000000000001, 7.4925))
    print(struve(9.5, 9.0))
    print(struve(9.5, 9.499))
    print(struve(20.5, 20.4))
    print(struve(39.5, 39.4))
    print(struve(60.5, 60.4))
    print(struve(69.5, 69.49865263706826))
    print(struve(75.72196560272853, 75.72090325168003))
    print(struve(92.0, 91.99857091502031))
";
    matches(
        "special-large-orders-struve-half",
        program,
        &[
            (1.261_566_155_879_561_8e-5, 1e-14),
            (0.065_062_731_614_068_53, 1e-14),
            (0.207_311_567_317_416_76, 1e-14),
            (0.226_095_511_323_925_44, 1e-14),
            (0.242_355_670_467_480_97, 1e-14),
            (0.279_863_398_276_995_9, 1e-14),
            (0.304_966_833_888_008_27, 1e-14),
            (0.792_637_431_565_864_6, 1e-14),
            (0.733_878_048_237_391, 1e-14),
            (1.159_530_074_827_507_3, 1e-14),
            (12.403_852_534_397_789, 1e-14),
            (2_015.105_918_315_055, 1e-14),
            (807_863.982_034_959_2, 1e-14),
            (12_200_437.194_562_597, 1e-13),
            (75_373_929.791_114_99, 1e-13),
            (9_108_477_744.819_977, 1e-13),
        ],
    )
}

/// `modstruve` below its order (issue #2315): the first term of the power series underflowed
/// from an order of about 1,600, and L was 0 although the later terms grow back, to 1e142 in
/// line four. Where the first term was subnormal, its lost digits stayed in a sum of ordinary
/// size: line five was 30% off, and line six by 3e-10.
#[test]
fn modstruve_at_a_large_order() -> io::Result<()> {
    let program = "\
from special import modstruve


def main():
    print(modstruve(700.0, 200.0))
    print(modstruve(3287.5, 1892.25))
    print(modstruve(8926.25, 5996.25))
    print(modstruve(15617.25, 10536.25))
    print(modstruve(5517.936436530426, 3548.9571223405073))
    print(modstruve(3764.0, 2285.92497185006))
    print(modstruve(1e20, 1e18))
    print(modstruve(1e300, 1e299))
";
    matches(
        "special-large-orders-modstruve",
        program,
        &[
            (5.621_708_217_964_699e-284, 1e-12),
            (1.304_801_140_874_722_8e-239, 1e-12),
            (3.345_712_091_580_932e60, 5e-12),
            (6.339_688_391_801_595e142, 5e-12),
            (7.620_879_162_687_178e-89, 5e-12),
            (4.598_318_035_977_199e-172, 5e-12),
            (0.0, 0.0),
            (0.0, 0.0),
        ],
    )
}

/// `modstruve` and `struve` at a negative order with x below its size (issue #3214). The power
/// series cancels to nothing there: line two was -1.97 for 7e7, and `modstruve(-2439.4375, 1533.5)`
/// had 95 digits too many. In the first line a subnormal power lost digits; in the last three
/// the first term is 0 or infinite where the sum is neither, and H came out as that.
#[test]
fn struve_functions_at_a_large_negative_order() -> io::Result<()> {
    let program = "\
from special import modstruve, struve


def main():
    print(modstruve(-171.25, 141.75))
    print(modstruve(-228.0, 163.5))
    print(modstruve(-322.0, 221.75))
    print(modstruve(-932.4999999999, 402.75))
    print(modstruve(-2439.4375, 1533.5))
    print(modstruve(-1582.75, 1428.0))
    print(modstruve(-12.25, 9.5))
    print(modstruve(-1021.0, 374.5))
    print(modstruve(-60.25, 40.0))
    print(struve(-3772.0, 3533.5))
    print(struve(-3078.625, 2954.0))
    print(struve(-2151.75, 2066.5))
";
    matches(
        "special-large-orders-struve-negative",
        program,
        &[
            (1.064_090_861_118_419_1e19, 1e-11),
            (72_370_072.576_870_59, 1e-11),
            (-7_263_118.615_399_588, 1e-11),
            (-3.842_311_221_402_636e203, 1e-11),
            (5.949_638_597_793_615e162, 1e-11),
            (4.222_860_692_097_807e266, 1e-11),
            (1.039_470_623_066_912_2, 1e-11),
            (1.110_281_423_955_840_4e306, 1e-11),
            (-8.557_844_052_868_173, 1e-11),
            (-4.251_074_722_275_523e23, 1e-11),
            (299_405_848.346_515_2, 1e-11),
            (-275_181.902_747_963_73, 1e-11),
        ],
    )
}

/// `sph_harm_y` at a large degree (issue #2322): sinᵐθ, the start of its recurrence, underflowed
/// to 0, and with it every value above, of ordinary size in the first two lines.
#[test]
fn sph_harm_y_at_a_large_degree() -> io::Result<()> {
    let program = "\
from special import sph_harm_y


def main():
    print(sph_harm_y(2400, 600, 0.25, 0.0).real)
    print(sph_harm_y(5000, 1500, 0.35, 0.0).real)
    print(sph_harm_y(154, -126, 0.0026790004884507247, 0.0).real)
";
    matches(
        "special-large-orders-sph-harm-y",
        program,
        &[
            (0.429_372_110_620_694_5, 5e-12),
            (0.780_421_716_714_267_2, 5e-12),
            (1.531_553_680_094_244_5e-305, 1e-12),
        ],
    )
}

/// `jvp` and `yvp` near x = v, where the sum over the orders cancels: six to none of the digits
/// were left. The last four are ∞ or 0 past the `f64` range, where the sum gave NaN.
#[test]
fn derivatives_of_bessel_functions_near_their_order() -> io::Result<()> {
    let program = "\
from special import jvp, kvp, yvp


def main():
    print(jvp(200.0, 190.0, 20))
    print(jvp(1000.0, 1000.0, 20))
    print(yvp(1000.0, 1000.0, 20))
    print(jvp(-1000.0, -1000.0, 21))
    print(yvp(-1000.5, 1010.0, 12))
    print(jvp(-1000.5, 900.0, 5))
    print(yvp(300.0, 10.0, 7))
    print(yvp(300.0, 10.0, 8))
    print(jvp(300.0, 0.001, 8))
    print(kvp(2000.0, 600.0, 9999))
";
    matches(
        "special-large-orders-derivatives",
        program,
        &[
            (-5.521_534_164_388_43e-11, 1e-11),
            (-5.354_873_915_323_172e-15, 1e-12),
            (-1.327_859_583_985_598e-14, 1e-12),
            (5.930_549_931_672_727e-15, 1e-11),
            (-3.540_114_812_545_999e-10, 1e-12),
            (-53_655_324_662.248_38, 1e-12),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (0.0, 0.0),
            (f64::NEG_INFINITY, 0.0),
        ],
    )
}

/// Derivatives at orders of millions take as long as a few functions, where each of the n + 1
/// terms of the sum took as many steps as its order: this program took minutes.
#[test]
fn derivatives_of_bessel_functions_at_an_order_of_millions() -> io::Result<()> {
    let program = "\
from special import ivp, jvp, kvp, yvp


def main():
    print(ivp(12000.0, 8000.0, 30))
    print(kvp(12000.0, 8000.0, 31))
    print(jvp(1e6, 1e4, 10000))
    print(yvp(1e6, 1e4, 10000))
    print(ivp(1e6, 1e4, 10000))
    print(kvp(1e6, 1e4, 9999))
    print(kvp(1e6, 1e8, 10000))
";
    matches(
        "special-large-orders-far-derivatives",
        program,
        &[
            (1.335_551_369_977_508_6e42, 1e-12),
            (-1.065_006_370_239_648_5e-31, 1e-12),
            (0.0, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (0.0, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (0.0, 0.0),
        ],
    )
}

/// `hyperu` at a tiny a below its large b, where the one term that holds 1/Γ(a) is the value: the
/// sum for large x ended before it and gave 1, and the power beside it overflowed. At b = -923
/// it was 1/Γ(924) that was 0. The others are places the page of ranges used to name: a b just
/// below 1, a b next to 0, values near the largest `f64`, and a power that is 0 beside a
/// polynomial.
#[test]
fn hyperu_where_its_factors_leave_the_range() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(1e-20, 20.0, 0.1))
    print(hyperu(1e-20, 20.5, 0.1))
    print(hyperu(-1e-20, 25.0, 0.1))
    print(hyperu(1e-20, 10.0, 30.0))
    print(hyperu(1e-300, 200.0, 1.0))
    print(hyperu(1.2e-200, 3.0, 2.6e-222))
    print(hyperu(1e-310, 3.0, 1e-200))
    print(hyperu(1e-200, 2.5, 1e-210))
    print(hyperu(-1e-30, 300.0, 0.5))
    print(hyperu(0.25, -923.0, 0.55))
    print(hyperu(7.28, 373.28, 21.28))
    print(hyperu(1.96e-09, 3.197, 3.44e-144))
    print(hyperu(0.25, 1e-300, 1e-20))
    print(hyperu(-0.9819888166871485, 0.9999999999999609, 1.0215775811314002e-165))
    print(hyperu(1.9471621540400639, 0.9999999999998838, 2.1955054102075308e-245))
    print(hyperu(-284.0, -2.0, 3.2e-162))
";
    matches(
        "special-large-orders-hyperu",
        program,
        &[
            (711_525_945_386_530.2, 1e-14),
            (9_741_930_731_662_406.0, 1e-14),
            (-2.869_568_570_956_626_3e26, 1e-14),
            (1.0, 1e-15),
            (5.413_760_895_494_399e70, 1e-14),
            (1.775_147_928_994_083e243, 1e-14),
            (9.999_999_999_999_97e89, 1e-14),
            (8.862_269_254_527_58e114, 1e-14),
            (f64::NEG_INFINITY, 0.0),
            (0.181_368_306_249_275_33, 1e-12),
            (1.361_241_774_253_112_1e306, 1e-13),
            (3.332_981_421_084_459e306, 1e-14),
            (1.103_262_651_320_837_2, 1e-14),
            (-7.750_683_304_340_358, 1e-13),
            (573.972_989_145_905_7, 1e-13),
            (-5.833_791_930_271_996e89, 1e-13),
        ],
    )
}

/// `hyp1f1` where a polynomial overflows: beside an eˣ that is 0 the value is 0, and alone it is ∞
/// with the sign of its last term. All but the last two were NaN, and those stay as they were.
#[test]
fn hyp1f1_where_its_polynomial_overflows() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(3.5, 1.5, -1e250))
    print(hyp1f1(4.5, 1.5, -1e250))
    print(hyp1f1(-3.0, 1.5, -1e250))
    print(hyp1f1(-3.0, 1.5, 1e250))
    print(hyp1f1(2.0, -2.5, 1e16))
    print(hyp1f1(2.5, 1.5, 1e308))
    print(hyp1f1(-3.5, -1.5, -1e250))
    print(hyp1f1(-2.0, 1.5, -1e150))
    print(hyp1f1(2.25, 1.5, -1e20))
";
    matches(
        "special-large-orders-hyp1f1",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (2.666_666_666_666_666_4e299, 1e-14),
            (-1.833_264_501_462_982_2e-46, 1e-14),
        ],
    )
}

/// `betaincc` at a tiny shape beside a huge one, formed as 1 minus a value next to 1: 5e-7 off in
/// the first line, and no digit right in the others, the second of them below 0.
#[test]
fn betaincc_at_shapes_far_apart() -> io::Result<()> {
    let program = "\
from special import betainc, betaincc


def main():
    print(betaincc(2.96e-12, 1.256e13, 1e-300))
    print(betaincc(1.4700160374282736e-20, 44266972370943.48, 1.8522127761148524e-117))
    print(betaincc(2.965157368208194e-17, 4.479888827019431e18, 6.085663264422786e-50))
    print(betainc(2.965157368208194e-17, 4.479888827019431e18, 6.085663264422786e-50))
";
    matches(
        "special-large-orders-betaincc",
        program,
        &[
            (1.953_708_849_002_295e-9, 1e-14),
            (3.480_815_683_257_961e-18, 1e-14),
            (2.069_679_053_084_925e-15, 1e-14),
            (1.0, 1e-14),
        ],
    )
}

/// The quantiles of Student's t and of F in tails so heavy that the variable of the beta function
/// is below the smallest `f64` while the quantile is not: -∞ in the first three lines before, and
/// 3e-6 and 5e-8 off in the sixth and seventh.
#[test]
fn quantiles_of_heavy_tails() -> io::Result<()> {
    let program = "\
from special import stdtrit, fdtri


def main():
    print(stdtrit(0.1, 1e-16))
    print(stdtrit(0.5, 1e-100))
    print(stdtrit(1.0, 1e-200))
    print(stdtrit(0.5, 1e-60))
    print(stdtrit(3.0, 1e-300))
    print(fdtri(0.5, 2e10, 1e-77))
    print(fdtri(1.0, 2e12, 1e-152))
    print(fdtri(3.0, 0.02, 0.9990234375))
";
    matches(
        "special-large-orders-quantiles",
        program,
        &[
            (-1.604_425_705_666_537_2e156, 2e-13),
            (-1.028_491_156_316_34e199, 2e-13),
            (-3.183_098_861_837_907e199, 2e-13),
            (-1.028_491_156_316_34e119, 2e-13),
            (-1.033_110_836_044_653e100, 2e-13),
            (2.699_879_157_345_936_6e-308, 2e-13),
            (1.570_796_326_795_289_4e-304, 2e-13),
            (1.314_930_069_810_538_1e299, 1e-12),
        ],
    )
}

/// The beta function and its followers where one shape is far larger than the other, and both of
/// any size from 1e-14 on, which the reference promises to 100 ULP for each unit of the result's
/// logarithm.
#[test]
fn distributions_at_shapes_of_different_size() -> io::Result<()> {
    let program = "\
from special import betainc, betaincc, fdtr, fdtrc, bdtr, stdtr


def main():
    print(betainc(0.24806333046478923, 99.38293739294068, 0.01127842795447909))
    print(betaincc(0.0341845865423109, 20082.176104708094, 3.890621767929557e-05))
    print(fdtr(109.6558570112908, 0.09302197676578548, 0.045787291688301))
    print(fdtrc(0.8671331502631772, 13241545481.266844, 4.473583906219556))
    print(bdtr(4.0, 19308654.0, 3.016154647587526e-07))
    print(stdtr(148.1979573346822, -29.52781478749057))
";
    matches(
        "special-large-orders-different-shapes",
        program,
        &[
            (0.943_851_298_457_877_4, 1e-14),
            (0.011_294_790_164_567_884, 5e-14),
            (0.010_722_893_306_888_245, 2e-13),
            (0.039_703_519_329_678_8, 5e-14),
            (0.309_334_893_777_523_3, 1e-14),
            (2.941_116_278_818_709_7e-64, 2e-13),
        ],
    )
}
