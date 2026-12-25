//! `special` where the fitted formulas and faster methods of roadmap 3.18.37 to 3.18.43 meet:
//! on both sides of each point where one takes over from the next, against mpmath's value at 60
//! digits. The recorded cases of `fixtures/special` fall on such points only by chance.

use super::special_sweep::matches;
use std::io;

/// `zeta` on both sides of each point where one fitted polynomial takes over from the next,
/// beside its pole, and below 0, where its reflection uses them (roadmap 3.18.37).
#[test]
fn zeta_where_its_polynomials_meet() -> io::Result<()> {
    let program = "\
from special import zeta


def main():
    print(zeta(0.01))
    print(zeta(0.02))
    print(zeta(0.9999999))
    print(zeta(1.0000001))
    print(zeta(4.999999))
    print(zeta(5.0))
    print(zeta(11.99999))
    print(zeta(12.0))
    print(zeta(23.99999))
    print(zeta(24.0))
    print(zeta(53.99999))
    print(zeta(54.0))
    print(zeta(-0.5))
    print(zeta(-3.3))
    print(zeta(-20.7))
";
    matches(
        "special-fitted-zeta",
        program,
        &[
            (-0.509_290_714_039_839_9, 5e-15),
            (-0.518_788_211_482_831_3, 5e-15),
            (-9_999_999.428_047_901, 5e-15),
            (10_000_000.571_377, 5e-15),
            (1.036_927_783_717_162_2, 5e-15),
            (1.036_927_755_143_37, 5e-15),
            (1.000_246_088_267_142_5, 5e-15),
            (1.000_246_086_553_308, 5e-15),
            (1.000_000_059_608_602_3, 5e-15),
            (1.000_000_059_608_189, 5e-15),
            (1.0, 5e-15),
            (1.0, 5e-15),
            (-0.207_886_224_977_354_57, 5e-15),
            (0.006_208_678_127_736_984, 5e-15),
            (-173.748_705_614_847_04, 5e-15),
        ],
    )
}

/// `ndtri` on both sides of each point where one fitted formula takes over from the next, and
/// at the smallest `f64` (roadmap 3.18.38).
#[test]
fn ndtri_where_its_formulas_meet() -> io::Result<()> {
    let program = "\
from special import ndtri


def main():
    print(ndtri(0.975))
    print(ndtri(0.0500001))
    print(ndtri(0.05))
    print(ndtri(0.0499999))
    print(ndtri(0.95))
    print(ndtri(0.9500001))
    print(ndtri(1.3e-14))
    print(ndtri(1.2e-14))
    print(ndtri(1e-300))
    print(ndtri(5e-324))
    print(ndtri(0.5000001))
";
    matches(
        "special-fitted-ndtri",
        program,
        &[
            (1.959_963_984_540_053_8, 5e-15),
            (-1.644_852_657_355_318_6, 5e-15),
            (-1.644_853_626_951_472_6, 5e-15),
            (-1.644_854_596_549_173_2, 5e-15),
            (1.644_853_626_951_472_2, 5e-15),
            (1.644_854_596_549_173_2, 5e-15),
            (-7.616_820_747_478_583, 5e-15),
            (-7.627_150_152_734_785, 5e-15),
            (-37.047_096_299_361_2, 5e-15),
            (-38.467_405_617_144_344, 5e-15),
            (2.506_628_273_311_648e-7, 5e-15),
        ],
    )
}

/// The gamma family on both sides of the points where one fitted formula takes over from the
/// next (roadmap 3.18.39).
#[test]
fn gamma_family_where_its_formulas_meet() -> io::Result<()> {
    let program = "\
from special import digamma, gamma, gammaln, rgamma


def main():
    print(gamma(2.4999))
    print(gamma(2.5))
    print(gamma(3.5))
    print(gamma(5.51))
    print(gamma(23.99))
    print(gamma(24.0))
    print(gamma(170.6))
    print(gammaln(0.4999))
    print(gammaln(0.5))
    print(gammaln(1.0000001))
    print(gammaln(1.9999999))
    print(gammaln(2.4999))
    print(gammaln(2.5))
    print(gammaln(9.999))
    print(gammaln(10.0))
    print(gammaln(39.99))
    print(gammaln(40.0))
    print(gammaln(159.9))
    print(gammaln(160.0))
    print(digamma(0.9999))
    print(digamma(1.0))
    print(digamma(1.4616))
    print(digamma(2.9999))
    print(digamma(3.0))
    print(digamma(7.999))
    print(digamma(8.0))
    print(digamma(31.99))
    print(digamma(32.0))
    print(digamma(127.9))
    print(digamma(128.0))
    print(rgamma(1.4999))
    print(rgamma(1.5001))
    print(rgamma(9.7))
";
    matches(
        "special-fitted-gamma",
        program,
        &[
            (1.329_246_921_272_306_1, 5e-15),
            (1.329_340_388_179_137, 5e-15),
            (3.323_350_970_447_842_6, 5e-15),
            (53.193_428_252_500_8, 5e-15),
            (2.504_865_125_756_576_8e22, 5e-15),
            (2.585_201_673_888_498e22, 5e-15),
            (9.295_995_953_500_918e305, 5e-15),
            (0.572_561_318_604_118_4, 5e-15),
            (0.572_364_942_924_700_1, 5e-15),
            (-5.772_155_829_918_507e-8, 5e-15),
            (-4.227_843_030_986_129_6e-8, 5e-15),
            (0.284_612_557_260_682_63, 5e-15),
            (0.284_682_870_472_919_2, 5e-15),
            (12.799_575_780_077_413, 5e-15),
            (12.801_827_480_081_469, 5e-15),
            (106.594_998_252_765_12, 5e-15),
            (106.631_760_260_643_46, 5e-15),
            (649.902_509_694_064_4, 5e-15),
            (650.409_682_895_655_2, 5e-15),
            (-0.577_380_170_329_869_1, 5e-15),
            (-0.577_215_664_901_532_9, 5e-15),
            (-3.110_625_123_034_165e-5, 5e-15),
            (0.922_744_840_921_193_4, 5e-15),
            (0.922_784_335_098_467_1, 5e-15),
            (2.015_508_332_090_348, 5e-15),
            (2.015_641_477_955_61, 5e-15),
            (3.449_712_046_481_284_5, 5e-15),
            (3.450_029_530_534_987_3, 5e-15),
            (4.847_334_310_252_445, 5e-15),
            (4.848_118_927_687_639, 5e-15),
            (1.128_383_279_281_437_7, 5e-15),
            (1.128_375_044_376_498_8, 5e-15),
            (5.389_355_730_058_136e-6, 5e-15),
        ],
    )
}

/// `j0` and `j1` on both sides of the points where one fitted formula takes over from the next,
/// and `kv` and `kve` in each range of their own path (roadmap 3.18.40).
#[test]
fn bessel_functions_where_their_formulas_meet() -> io::Result<()> {
    let program = "\
from special import j0, j1, kv, kve


def main():
    print(j0(0.001))
    print(j0(1.9999))
    print(j0(2.0))
    print(j0(4.9999))
    print(j0(5.0))
    print(j1(0.001))
    print(j1(1.9999))
    print(j1(2.0))
    print(j1(4.9999))
    print(j1(5.0))
    print(kv(0.5, 30.1))
    print(kv(1.3, 1.99))
    print(kv(1.3, 2.0))
    print(kv(-2.5, 650.0))
    print(kv(0.0, 0.01))
    print(kv(3.7, 0.2))
    print(kv(12.25, 40.0))
    print(kv(150.5, 3.0))
    print(kve(0.3, 1.5))
    print(kve(2.5, 900.0))
    print(kve(40.2, 50.0))
    print(kve(1.0, 5000.0))
";
    matches(
        "special-fitted-bessel",
        program,
        &[
            (0.999_999_750_000_015_6, 5e-15),
            (0.223_948_451_944_302_77, 5e-15),
            (0.223_890_779_141_235_67, 5e-15),
            (-0.177_629_528_667_636_5, 5e-15),
            (-0.177_596_771_314_338_3, 5e-15),
            (0.000_499_999_937_500_002_6, 5e-15),
            (0.576_731_252_917_793_5, 5e-15),
            (0.576_724_807_756_873_4, 5e-15),
            (-0.327_567_927_812_631_67, 5e-15),
            (-0.327_579_137_591_465_23, 5e-15),
            (1.934_250_801_237_162e-14, 1e-14),
            (0.163_047_146_279_283_57, 1e-14),
            (0.160_824_363_611_046_43, 1e-14),
            (2.524_601_972_986_579_5e-284, 1e-14),
            (4.721_244_730_161_095, 1e-14),
            (10_412.791_636_449_134, 1e-14),
            (5.282_743_489_667_625e-18, 1e-14),
            (7.230_786_075_989_302e234, 1e-14),
            (0.981_211_838_805_349_8, 1e-14),
            (0.041_916_549_767_025_475, 1e-14),
            (779_790.994_859_126_2, 1e-14),
            (0.017_725_867_766_374_102, 1e-14),
        ],
    )
}

/// The error functions on both sides of the points where one fitted formula takes over from the
/// next (roadmap 3.18.41).
#[test]
fn error_functions_where_their_formulas_meet() -> io::Result<()> {
    let program = "\
from special import erf, erfc, erfcx


def main():
    print(erf(1e-10))
    print(erf(0.9999))
    print(erf(1.0))
    print(erf(2.9999))
    print(erf(3.0))
    print(erf(5.999))
    print(erf(-0.9999))
    print(erf(-3.0))
    print(erfc(0.4999))
    print(erfc(0.5))
    print(erfc(3.9999))
    print(erfc(4.0))
    print(erfc(26.5))
    print(erfc(-0.9999))
    print(erfc(-1.0))
    print(erfc(-2.9999))
    print(erfc(-3.0))
    print(erfcx(0.5))
    print(erfcx(3.9999))
    print(erfcx(4.0))
    print(erfcx(1000.0))
    print(erfcx(-2.0))
";
    matches(
        "special-fitted-error",
        program,
        &[
            (1.128_379_167_095_512_6e-10, 5e-15),
            (0.842_659_278_048_759_5, 5e-15),
            (0.842_700_792_949_714_9, 5e-15),
            (0.999_977_895_573_517_8, 5e-15),
            (0.999_977_909_503_001_4, 5e-15),
            (1.0, 5e-15),
            (-0.842_659_278_048_759_5, 5e-15),
            (-0.999_977_909_503_001_4, 5e-15),
            (0.479_588_004_838_613_4, 5e-15),
            (0.479_500_122_186_953_5, 5e-15),
            (1.542_996_121_555_817_6e-8, 5e-15),
            (1.541_725_790_028_002e-8, 5e-15),
            (2.210_907_664_263_734_3e-307, 5e-15),
            (1.842_659_278_048_759_4, 5e-15),
            (1.842_700_792_949_714_8, 5e-15),
            (1.999_977_895_573_518, 5e-15),
            (1.999_977_909_503_001_5, 5e-15),
            (0.615_690_344_192_925_9, 5e-15),
            (0.137_002_696_050_326_92, 5e-15),
            (0.136_999_457_625_061_38, 5e-15),
            (0.000_564_189_301_453_387_6, 5e-15),
            (108.940_904_389_977_97, 5e-15),
        ],
    )
}

/// The incomplete gamma and beta functions and the distributions built on them on both sides of
/// where the series hands over to the continued fraction, and where that fraction takes many steps
/// (roadmap 3.18.42).
#[test]
fn incomplete_functions_by_their_fractions() -> io::Result<()> {
    let program = "\
from special import betainc, betaincc, fdtr, gammainc, gammaincc, stdtr


def main():
    print(gammainc(3.7, 4.6999))
    print(gammainc(3.7, 4.7))
    print(gammainc(250.0, 255.0))
    print(gammainc(20.0, 3.0))
    print(gammaincc(3.7, 4.7))
    print(gammaincc(0.3, 2.5))
    print(gammaincc(900.0, 960.0))
    print(gammaincc(20.0, 200.0))
    print(betainc(2.5, 3.5, 0.4))
    print(betainc(2.5, 3.5, 0.45))
    print(betainc(0.5, 60.0, 0.02))
    print(betainc(40.0, 3.0, 0.7))
    print(betainc(12.0, 5000.0, 0.001))
    print(betaincc(2.0, 3.0, 0.9))
    print(stdtr(5.0, -1.2))
    print(stdtr(1.0, -300.0))
    print(stdtr(40.0, 2.0))
    print(fdtr(1957.0, 155.0, 0.9861))
    print(fdtr(55.0, 1285.0, 1.1078))
";
    matches(
        "special-fitted-incomplete",
        program,
        &[
            (0.742_151_626_337_781_5, 5e-15),
            (0.742_165_858_977_651_7, 5e-15),
            (0.631_260_178_183_367_2, 5e-15),
            (8.314_423_588_191_7e-11, 5e-15),
            (0.257_834_141_022_348_25, 5e-15),
            (0.011_845_321_845_311_337, 5e-15),
            (0.024_519_144_106_993_573, 5e-15),
            (6.586_907_311_440_731e-61, 5e-14),
            (0.486_904_191_526_117_4, 5e-15),
            (0.581_094_058_172_055_7, 5e-15),
            (0.879_765_352_632_795_6, 5e-15),
            (5.526_387_400_469_024e-5, 5e-15),
            (0.005_519_369_580_692_24, 5e-15),
            (0.003_699_999_999_999_997_6, 5e-15),
            (0.141_945_528_353_051_08, 5e-15),
            (0.001_061_029_024_220_485_9, 5e-15),
            (0.973_838_828_392_475_4, 5e-15),
            (0.439_448_726_584_802_05, 1e-14),
            (0.723_424_066_102_787_8, 1e-14),
        ],
    )
}

/// `eval_legendre` on both sides of the degree and the end of [−1, 1] where its recurrence without
/// divisions stops, `hyp2f1` where its terms are all positive and in the series with a logarithm,
/// and the complete elliptic integrals below 0 (roadmap 3.18.43).
#[test]
fn polynomials_hypergeometrics_and_elliptic_integrals() -> io::Result<()> {
    let program = "\
from special import ellipe, ellipk, eval_legendre, hyp2f1


def main():
    print(eval_legendre(10, 0.3))
    print(eval_legendre(160, 0.3))
    print(eval_legendre(161, 0.3))
    print(eval_legendre(160, -1.0))
    print(eval_legendre(160, 1.0))
    print(eval_legendre(12, 1.25))
    print(eval_legendre(-4, 0.5))
    print(eval_legendre(33, 0.0))
    print(eval_legendre(33, -0.0))
    print(eval_legendre(21, 1e-20))
    print(eval_legendre(57, 0.6999))
    print(eval_legendre(57, 0.7))
    print(hyp2f1(0.5, 1.5, 2.5, -0.7))
    print(hyp2f1(0.5, 1.5, 2.5, 0.95))
    print(hyp2f1(0.5, 1.5, 2.5, -20.0))
    print(hyp2f1(0.1, 0.2, 0.3, 0.95))
    print(hyp2f1(2.5, 3.25, 4.0, 0.6))
    print(hyp2f1(-0.5, 1.5, 1.0, 0.97))
    print(ellipk(-3.0))
    print(ellipk(-100000.0))
    print(ellipk(0.999))
    print(ellipe(-3.0))
    print(ellipe(-100000.0))
    print(ellipe(0.999))
";
    matches(
        "special-fitted-legendre",
        program,
        &[
            (0.251_476_349_516_015_6, 2e-14),
            (0.013_361_870_301_238_168, 1e-13),
            (-0.055_994_460_442_042_836, 1e-13),
            (1.0, 1e-13),
            (1.0, 1e-13),
            (768.064_751_875_994_3, 2e-14),
            (-0.4375, 2e-14),
            (0.0, 2e-14),
            (0.0, 2e-14),
            (3.700_138_092_041_015_5e-20, 2e-14),
            (0.070_003_294_846_062_53, 2e-14),
            (0.070_834_831_815_472_23, 2e-14),
            (0.844_765_881_868_825_3, 5e-15),
            (1.826_248_983_978_926_9, 5e-15),
            (0.306_742_960_233_569_7, 5e-15),
            (1.202_703_440_116_620_1, 5e-15),
            (6.143_063_098_760_504, 5e-15),
            (-0.684_990_923_235_182_4, 5e-15),
            (1.078_257_823_749_821_7, 5e-15),
            (0.022_587_332_626_623_26, 5e-15),
            (4.841_132_560_550_297, 5e-15),
            (2.422_112_055_136_919, 5e-15),
            (316.239_850_264_212_8, 5e-15),
            (1.002_170_790_834_445_3, 5e-15),
        ],
    )
}

/// Γ, 1/Γ and log|Γ| below 0, by an exact product down to −24 and by reflection further left
/// (roadmap 3.18.54): next to a pole, at a half, and on both sides of −24. mpmath's values.
#[test]
fn gamma_below_zero_is_an_exact_product() -> io::Result<()> {
    let program = "\
from special import gamma, gammaln, rgamma


def main():
    for x in [-0.6, -1.4999, -3.5, -7.3, -8.000000001, -23.999999, -24.3]:
        print(gamma(x))
        print(rgamma(x))
        print(gammaln(x))
";
    matches(
        "special-gamma-below-zero",
        program,
        &[
            (-3.696_932_572_929_48, 2e-15),
            (-0.270_494_519_516_646_66, 2e-15),
            (1.307_503_441_467_774_4, 2e-15),
            (2.363_438_092_912_162_3, 2e-15),
            (0.423_112_415_340_580_36, 2e-15),
            (0.860_117_377_936_740_1, 2e-15),
            (0.270_088_205_852_269_1, 2e-15),
            (3.702_494_142_032_150_7, 2e-15),
            (-1.309_006_684_993_042, 2e-15),
            (0.000_418_387_873_013_548, 2e-15),
            (2_390.126_637_268_998, 2e-15),
            (-7.779_101_629_826_852, 2e-15),
            (-24_801.585_196_403_63, 2e-15),
            (-4.032_000_342_240_244e-5, 2e-15),
            (10.118_662_849_320_152, 2e-15),
            (1.611_742_724_983_674_5e-18, 2e-15),
            (6.204_464_177_185_158e17, 2e-15),
            (-40.969_215_642_431_86, 2e-15),
            (-2.392_948_504_859_619_5e-24, 2e-15),
            (-4.178_944_920_750_245e23, 2e-15),
            (-54.389_515_942_234_85, 2e-15),
        ],
    )
}
