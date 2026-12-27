//! `special` at both ends of the stated ranges of the remaining families (roadmap 3.18.30);
//! see `special_ranges` for where the true values come from and how the allowance is set.

use super::special_ranges::corners_hold;
use std::io;

/// Parabolic cylinder functions at both ends of their stated ranges (roadmap 3.18.25): 32 ULP
/// of the larger of |f| and |t ∂f/∂t|.
#[test]
fn parabolic_cylinder() -> io::Result<()> {
    corners_hold(
        "special-ranges-parabolic",
        &[
            ("pbdv(-170.0, 100.0)[0]", 0.0, 0.0),
            ("pbdv(160.0, -100.0)[0]", 0.0, 0.0),
            ("pbdv(159.5, 10.0)[0]", -3.050_589_859_559_845e140, 9.7e-12),
            ("pbdv(-169.5, -3.0)[0]", 5.100_553_576_751_211e-136, 3e-12),
            ("pbdv(0.5, 1e300)[0]", 0.0, 0.0),
        ],
    )
}

/// Orthogonal polynomials at both ends of their stated ranges (roadmap 3.18.26): 8 ULP per
/// degree of the largest value the three-term recurrence passes.
#[test]
fn orthogonal_polynomials() -> io::Result<()> {
    corners_hold(
        "special-ranges-orthogonal",
        &[
            (
                "eval_legendre(2000, 0.7)",
                1.524_238_432_262_057e-2,
                2.4e-10,
            ),
            ("eval_chebyt(2000, 0.7)", 4.068_642_198_106_109e-1, 8.8e-12),
            ("eval_chebyu(2000, 0.7)", 1.302_262_190_539_513, 3.9e-12),
            ("eval_legendre(2, -1e150)", 1.5e300, 3.6e-15),
            (
                "eval_chebyt(2, -1e150)",
                1.999_999_999_999_999_8e300,
                3.6e-15,
            ),
            (
                "eval_chebyu(2, -1e150)",
                3.999_999_999_999_999_6e300,
                3.6e-15,
            ),
            (
                "eval_genlaguerre(2000, 3.5, 10.0)",
                7.322_536_153_046_394e4,
                3.7e-12,
            ),
            (
                "eval_genlaguerre(2, 3.5, 1e150)",
                4.999_999_999_999_999_5e299,
                3.6e-15,
            ),
            ("eval_hermite(400, 30.0)", f64::INFINITY, 0.0),
            ("eval_hermitenorm(400, 30.0)", f64::NEG_INFINITY, 0.0),
            (
                "eval_hermite(2, 1e150)",
                3.999_999_999_999_999_6e300,
                3.6e-15,
            ),
            (
                "eval_hermitenorm(2, 1e150)",
                9.999_999_999_999_999e299,
                3.6e-15,
            ),
            ("eval_hermite(400, -0.3)", f64::NEG_INFINITY, 0.0),
            ("eval_hermitenorm(400, -0.3)", f64::INFINITY, 0.0),
            ("eval_laguerre(1000, 3000.0)", f64::INFINITY, 0.0),
            (
                "eval_laguerre(1000, 0.5)",
                1.530_641_781_102_511e-1,
                1.2e-11,
            ),
            (
                "eval_laguerre(2, 1e150)",
                4.999_999_999_999_999_5e299,
                3.6e-15,
            ),
            (
                "eval_jacobi(2000, 0.5, -0.5, 0.3)",
                1.400_739_961_290_592_2e-2,
                2.6e-10,
            ),
            ("eval_jacobi(2, 0.5, -0.5, 1e150)", 1.5e300, 3.6e-15),
            (
                "eval_gegenbauer(2000, 2.5, 0.2)",
                1.148_395_815_838_354_2e4,
                7.5e-12,
            ),
            ("eval_gegenbauer(2, 2.5, 1e150)", 1.75e301, 3.6e-15),
        ],
    )
}

/// Incomplete gamma and beta functions and the distributions at both ends of their stated
/// ranges (roadmap 3.18.27): 16 or 32 ULP per unit of the logarithm.
#[test]
fn incomplete_functions_and_distributions() -> io::Result<()> {
    corners_hold(
        "special-ranges-incomplete",
        &[
            ("gammainc(1e16, 1e16)", 5.000_000_013_298_076e-1, 3.6e-15),
            ("gammaincc(1e16, 1e16)", 4.999_999_986_701_924e-1, 3.6e-15),
            ("gammainc(1e4, 9000.0)", 2.073_299_202_433_928e-25, 2.1e-13),
            ("gammaincc(1e4, 9000.0)", 1.0, 3.6e-15),
            ("gammainc(1e4, 11000.0)", 1.0, 3.6e-15),
            (
                "gammaincc(1e4, 11000.0)",
                1.692_853_149_646_932_8e-22,
                1.8e-13,
            ),
            (
                "gammainc(0.01, 1e-300)",
                1.005_706_528_500_384_8e-3,
                2.5e-14,
            ),
            ("gammaincc(0.01, 1e-300)", 9.989_942_934_714_996e-1, 3.6e-15),
            (
                "pdtr(9999.0, 11000.0)",
                1.692_853_149_646_932_8e-22,
                7.2e-14,
            ),
            ("betainc(0.01, 2.0, 0.5)", 9.980_579_579_142_21e-1, 7.2e-15),
            (
                "betainc(1e15, 2.0, 0.999999999999998)",
                4.064_387_045_963_7e-1,
                7.2e-15,
            ),
            ("betainc(1e15, 1e15, 0.5)", 5e-1, 7.2e-15),
            (
                "betainc(2.0, 1e15, 1e-15)",
                2.642_411_176_571_158e-1,
                9.5e-15,
            ),
            (
                "betainc(0.01, 1e15, 1e-17)",
                9.603_474_235_215_091e-1,
                7.2e-15,
            ),
            (
                "bdtr(500000.0, 1000000.0, 0.5)",
                5.003_989_421_806_658e-1,
                1.5e-14,
            ),
            ("kolmogorov(0.04)", 1.0, 7.2e-15),
            ("kolmogorov(10.0)", 2.767_793_053_473_475e-87, 1.5e-12),
        ],
    )
}

/// Elliptic integrals and functions at both ends of their stated ranges (roadmap 3.18.28): 8
/// ULP of the value, 16 of the larger of the value and 1 for `ellipj`.
#[test]
fn elliptic() -> io::Result<()> {
    corners_hold(
        "special-ranges-elliptic",
        &[
            (
                "ellipk(0.9999999999999999)",
                1.975_469_464_595_844e1,
                1.8e-15,
            ),
            ("ellipe(0.9999999999999999)", 1.000_000_000_000_001, 1.8e-15),
            ("ellipk(-1e300)", 3.467_740_583_102_267_6e-148, 1.8e-15),
            ("ellipe(-1e300)", 1e150, 1.8e-15),
            ("ellipkm1(1e-300)", 3.467_740_583_102_267_4e2, 1.8e-15),
            ("ellipkm1(1e300)", 3.467_740_583_102_267_6e-148, 1.8e-15),
            ("ellipkinc(20.0, -0.5)", 1.805_803_053_066_155_8e1, 1.8e-15),
            ("ellipeinc(20.0, -0.5)", 2.226_312_233_298_370_2e1, 1.8e-15),
            ("ellipkinc(-20.0, 0.999)", -5.963_753_950_185_524e1, 1.8e-15),
            (
                "ellipeinc(-20.0, 0.999)",
                -1.293_931_056_682_260_6e1,
                1.8e-15,
            ),
            ("ellipkinc(1.5, 1.0)", 3.340_677_542_798_311, 1.8e-15),
            ("ellipeinc(1.5, 1.0)", 9.974_949_866_040_544e-1, 1.8e-15),
            ("ellipj(20.0, 1.0)[0]", 1.0, 3.6e-15),
            ("ellipj(-20.0, 0.0)[0]", -9.129_452_507_276_277e-1, 3.9e-15),
            ("ellipj(0.5, 0.999)[0]", 4.621_343_806_708_533e-1, 7.7e-15),
            ("elliprc(1e20, 1e-20)", 4.674_484_904_044_086e-9, 1.8e-15),
            ("elliprc(1e-20, 1e20)", 1.570_796_326_794_896_7e-10, 1.8e-15),
            (
                "elliprf(1e-20, 1.0, 1e20)",
                2.441_214_529_096_035e-9,
                1.8e-15,
            ),
            ("elliprd(1e20, 1e-20, 1.0)", 2.999_999_999_7e-10, 1.8e-15),
            ("elliprg(1e-320, 1e308, 1.0)", 5e153, 1.8e-15),
            (
                "elliprg(1e-320, 1e-320, 1e-320)",
                9.999_944_335_758_49e-161,
                1.8e-15,
            ),
            ("elliprj(1e-300, 1e300, 1.0, 1e-300)", 3.0, 1.8e-15),
            ("elliprj(1e300, 1e300, 1e300, 1e300)", 0.0, 0.0),
        ],
    )
}

/// Elliptic integrals and functions at the far ends that row 3.18.28 added, with the same
/// tolerances. An `ellipj` that takes its half periods off in plain `f64`s is 5e-9 off at
/// u = 4e7 and has no digit right at 1e15. The Carlson rows gave 0, NaN or half their digits
/// before the arguments were scaled.
#[test]
fn elliptic_far_ends() -> io::Result<()> {
    corners_hold(
        "special-ranges-elliptic-far",
        &[
            ("ellipkinc(1e15, 0.7)", 1_321_217_206_769_961.8, 1.8e-15),
            ("ellipeinc(1e15, 0.7)", 790_472_034_321_195.0, 1.8e-15),
            (
                "ellipkinc(30000.0, -1e300)",
                6.623_037_052_080_139e-144,
                1.8e-15,
            ),
            (
                "ellipj(41795262.0, 0.17199977909986486)[0]",
                -0.671_830_441_163_846_8,
                5.3e-15,
            ),
            (
                "ellipj(41795262.0, 0.17199977909986486)[1]",
                -0.740_704_973_876_637_9,
                4.8e-15,
            ),
            (
                "ellipj(70674024.0, 0.6858845482435398)[2]",
                0.637_160_275_955_944_2,
                5.6e-15,
            ),
            (
                "ellipj(70674024.0, 0.6858845482435398)[3]",
                54_019_887.936_539_575,
                3.6e-15,
            ),
            ("ellipj(1e15, 0.5)[0]", -0.885_113_475_412_586_8, 4e-15),
            ("ellipj(1e15, 0.5)[2]", 0.779_927_604_218_190_3, 4.6e-15),
            (
                "ellipj(6.375844623474699, 0.9999999999999883)[3]",
                1.567_391_967_111_642,
                3.6e-15,
            ),
            ("ellipj(1e-300, 0.5)[0]", 1.0e-300, 1.8e-15),
            (
                "elliprc(1.4566611317918705e-208, -8.05959152160444e195)",
                1.497_497_943_675_534_8e-300,
                1.8e-15,
            ),
            (
                "elliprc(1.7e308, 1.7e308)",
                7.669_649_888_473_705e-155,
                1.8e-15,
            ),
            (
                "elliprc(1.7e308, -1.7e308)",
                4.779_919_393_535_516_5e-155,
                1.8e-15,
            ),
            (
                "elliprc(1e-310, -1e-310)",
                6.232_252_401_402_315e154,
                1.8e-15,
            ),
            (
                "elliprf(1.7e308, 1.7e308, 1.7e308)",
                7.669_649_888_473_705e-155,
                1.8e-15,
            ),
            (
                "elliprf(5e-324, 5e-324, 1.7e308)",
                5.581_791_731_202_138e-152,
                1.8e-15,
            ),
            (
                "elliprf(1e-320, 2e-320, 3e-320)",
                7.269_499_819_808_444e159,
                1.8e-15,
            ),
            (
                "elliprd(9.167270042466662e-53, 5.395664946966096e150, 1.5912621726123104e206)",
                9.602_166_329_917_226e-308,
                1.8e-15,
            ),
            (
                "elliprd(1.7e308, 1.7e308, 1e-300)",
                1.764_705_882_352_941e-158,
                1.8e-15,
            ),
        ],
    )
}

/// One corner for each class of finding the sixth pre-tag re-scan made inside a stated range
/// (roadmap 1.9.370 to 1.9.383), at the end of the range where the class lives: a negative
/// order that is not whole for `ive`, a b far below 0 with x above 0 for `hyp0f1`, x⁻ᵃ past the
/// `f64` range for `hyperu`, the Laguerre polynomials next to x = 0 at the top degree, a ratio
/// past the range for `kl_div`, a tiny x for `jn`, and the limits at a negative order and the
/// least x. The allowances are the accuracy table's, as in `special_ranges`.
#[test]
fn classes_the_sixth_rescan_found() -> io::Result<()> {
    corners_hold(
        "special-ranges-rescan6",
        &[
            ("ive(-1500.5, 800.0)", 8.740_029_799_549_398e-185, 5.7e-14),
            ("ive(-3500.5, 3500.0)", 0.0, 0.0),
            ("hyp0f1(-20000.5, 1000.0)", 0.951_230_672_958_743_4, 3.6e-15),
            (
                "hyp0f1(-20000.25, 30000.0)",
                0.223_146_894_387_488_15,
                3.6e-15,
            ),
            ("hyperu(150.0, 551.0, 3e4)", 0.0, 0.0),
            (
                "hyperu(150.0, 551.0, 200.0)",
                1.074_625_738_393_762e-199,
                1.1e-13,
            ),
            (
                "eval_genlaguerre(2000, 0.5, 1e-3)",
                5.490_126_125_769_624,
                3.6e-12,
            ),
            (
                "eval_laguerre(2000, 1e-6)",
                0.998_000_999_278_138_7,
                3.6e-12,
            ),
            (
                "kl_div(1e300, 1e-300)",
                1.380_551_055_796_427_5e303,
                1.8e-15,
            ),
            ("jn(2, 1e-9)", 1.25e-19, 3.6e-15),
            ("iv(-3500.5, 1e-300)", f64::INFINITY, 0.0),
            ("jv(-3500.3, 1e-300)", f64::INFINITY, 0.0),
        ],
    )
}

/// One corner for each class of finding the seventh pre-tag re-scan made inside a stated range
/// (roadmap 1.9.396 to 1.9.400), at the end of the range where the class lives: `hyperu` with
/// b − a − 1 whole at a = 150 and a degree of 400, `hyp1f1` at a = −150 past the polynomial's
/// last zero, an odd Hermite polynomial at the top degree and the least x, and `hyp1f1` at a
/// large negative x with a and b near 100. Then the looser figures the ranges page states
/// (1.9.399), each at its own figure: `struve` at order 400 and −600 (4,000 and 8,500 ULP),
/// `modstruve` at 400, `betaln` below −200 and `beta` near −178 (2,500 ULP), and `spherical_in`
/// at ∞ within a factor of 30 of the largest `f64`.
#[test]
fn classes_the_seventh_rescan_found() -> io::Result<()> {
    corners_hold(
        "special-ranges-rescan7",
        &[
            (
                "hyperu(150.0, 551.0, 50.0)",
                9.378_407_755_782_657e87,
                1.1e-13,
            ),
            (
                "hyperu(139.5, 321.5, 5.0)",
                2.332_338_584_030_447e202,
                1.1e-13,
            ),
            (
                "hyp1f1(-150.0, 150.0, 1000.0)",
                2.633_654_927_107_913e71,
                1.4e-14,
            ),
            (
                "hyp1f1(-150.0, 0.5, 1000.0)",
                7.012_347_102_449_957e176,
                1.4e-14,
            ),
            (
                "eval_hermite(399, 5e-324)",
                -4.011_531_387_122_979_7e170,
                7.2e-13,
            ),
            (
                "hyp1f1(102.0, 105.0, -41.113897528707035)",
                6.055_715_343_224_396e-18,
                1.4e-14,
            ),
            ("struve(399.5, 500.0)", 1.341_410_825_715_863_8e89, 8.9e-13),
            (
                "modstruve(399.5, 500.0)",
                1.457_141_965_429_484_9e149,
                8.9e-13,
            ),
            (
                "struve(-599.7, 500.0)",
                -2.916_461_297_390_913_2e16,
                1.9e-12,
            ),
            ("betaln(-357.2, 0.39)", -1.514_918_914_908_223, 5.6e-13),
            ("beta(-177.5, 300.5)", 1.203_209_851_339_161_3e87, 5.6e-13),
            ("spherical_in(2, 715.18)", f64::INFINITY, 0.0),
        ],
    )
}

/// One corner for each class of finding the eighth pre-tag re-scan made (roadmap 1.9.405 to
/// 1.9.410), at the end of the range where the class lives: `eval_gegenbauer` at the top
/// degree, an α below 0 and x near 1, `hyp1f1` at a = −150 with b below 0 and x = 1,000,
/// `hyperu` at the least x with b just above 1 and at a = 150, and `betainc` at a shape of
/// 1e-300 with the other far larger. Then the figures the ranges page states for it (1.9.411):
/// `betaln` from −18 to −80 at 200 ULP, `hyp1f1` at a whole a of −2,000 and a small x, and
/// `spherical_yn` at −∞ within a factor of 30 of the largest `f64`.
#[test]
fn classes_the_eighth_rescan_found() -> io::Result<()> {
    corners_hold(
        "special-ranges-rescan8",
        &[
            (
                "eval_gegenbauer(2000, -0.25, 0.9992)",
                -4.474_469_553_830_208e-6,
                3.6e-12,
            ),
            (
                "hyp1f1(-150.0, -150.5, 1000.0)",
                1.611_482_855_132_088_6e186,
                1.4e-14,
            ),
            (
                "hyperu(0.05, 1.000001, 1e-300)",
                36.484_544_069_425_984,
                1.1e-13,
            ),
            (
                "hyperu(150.0, 1.5, 1e-300)",
                4.653_425_704_671_473e-111,
                1.1e-13,
            ),
            (
                "betainc(500.0, 1e-300, 0.99)",
                1.121_470_139_831_429_7e-303,
                1e-12,
            ),
            (
                "betaln(-55.37489179235297, 0.09218970346140842)",
                1.792_151_202_224_694_3,
                2.5e-14,
            ),
            (
                "hyp1f1(-2000.0, 0.5, 0.01)",
                -0.891_465_005_385_191_1,
                1e-11,
            ),
            (
                "spherical_yn(1617, 817.7642548053956)",
                f64::NEG_INFINITY,
                0.0,
            ),
        ],
    )
}
