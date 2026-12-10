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
/// ULP of the value, 128 of the larger of the value and 1 for `ellipj`.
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
            ("ellipj(20.0, 1.0)[0]", 1.0, 2.9e-14),
            ("ellipj(-20.0, 0.0)[0]", -9.129_452_507_276_277e-1, 3.2e-14),
            ("ellipj(0.5, 0.999)[0]", 4.621_343_806_708_533e-1, 6.2e-14),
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
