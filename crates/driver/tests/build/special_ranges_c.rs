//! `special` far out in the ranges that `docs/reference/special-ranges.md` states: arguments where
//! the functions gave NaN or lost digits until roadmap 3.18.22 and 3.18.29. The corners are read as
//! in `special_ranges`; the true values are mpmath's at 120 digits.

use super::special_ranges::corners_hold;
use std::io;

/// `beta`, `betaln` and `poch` at large negative arguments, `poch` past 1e10 and `binom` past n of
/// 2,000 (roadmap 3.18.22), at the tolerances of `gamma_beta_and_relatives`. The logarithms of Γ
/// cancelled at the negative ones and lost up to nine digits.
#[test]
fn gamma_beta_far_ends() -> io::Result<()> {
    corners_hold(
        "special-ranges-gamma-far",
        &[
            ("beta(-60.7, -80.45)", 9.344_475_725_059_853e40, 4.4e-14),
            ("beta(-150.4, 130.2)", 8.531_995_861_074_442e-28, 2.9e-14),
            ("beta(-200.3, 150.7)", -2.448_136_376_876_988e-50, 5.2e-14),
            ("beta(-1000.25, 3.5)", 1.054_624_153_586_097_3e-10, 1.2e-14),
            ("beta(-5000.5, 5002.25)", -2.032_927_441_483_952e3, 5.1e-15),
            (
                "beta(-4476.999, 144.12062985027356)",
                5.615_066_530_807_357e-276,
                1.8e-15,
            ),
            ("beta(-0.7, 1e15)", -1.351_453_111_230_997_2e11, 1.3e-14),
            ("betaln(-55.37, 0.0922)", 1.785_792_190_622_693_6, 1.8e-15),
            ("betaln(-35.6, 20.3)", -2.548_691_448_207_381e1, 1.8e-15),
            ("betaln(-250.3, -300.4)", 3.772_512_931_437_597_9e2, 1.8e-15),
            (
                "betaln(-1000000.5, 7.25)",
                -9.345_682_065_349_187e1,
                1.8e-15,
            ),
            (
                "betaln(-10000000000.5, 10000000003.25)",
                4.096_475_434_665_839e1,
                1.8e-15,
            ),
            (
                "poch(-292.01499637133645, -48.85050096168075)",
                8.074_708_073_749_239e-124,
                1.8e-15,
            ),
            (
                "poch(-1000000.25, 0.75)",
                -2.236_068_606_393_909_5e4,
                1.8e-15,
            ),
            (
                "poch(-1000.3, -50.5)",
                1.193_827_699_735_519_3e-152,
                1.8e-15,
            ),
            ("poch(-1000000.25, -1000.5)", 0.0, 0.0),
            ("poch(-400.6, 200.3)", f64::INFINITY, 0.0),
            ("poch(1e16, 3.5)", 1.000_000_000_000_000_4e56, 1.8e-15),
            (
                "poch(10000000000.5, -20.25)",
                3.162_277_725_004_954e-203,
                1.8e-15,
            ),
            ("binom(31786.7, 100.66)", 6.839_899_266_634_443e293, 4.6e-13),
            (
                "binom(10000000.5, 40.25)",
                2.729_735_624_772_315e233,
                3.6e-13,
            ),
            (
                "binom(-10000000.5, 30.25)",
                6.372_667_392_447_395e178,
                2.8e-13,
            ),
            (
                "binom(10000000.5, 9999970.25)",
                9.011_515_269_520_013e178,
                2.8e-13,
            ),
        ],
    )
}

/// `lambertw` next to 0, where branches other than 0 gave NaN, and on far branches, and Hurwitz's
/// `zeta`, `expn`, `sici`, `shichi` and `spence` past the older ranges (roadmap 3.18.29): 8 ULP of
/// the value, of |w| for `lambertw`. The true `expn` is its continued fraction (DLMF 8.19.17):
/// mpmath's own is wrong at large orders.
#[test]
fn zeta_integrals_and_lambertw_far_ends() -> io::Result<()> {
    corners_hold(
        "special-ranges-zeta-far",
        &[
            ("zeta(1e4, 0.95)", 5.806_936_962_092_154e222, 1.8e-15),
            ("zeta(1.0001, 1e300)", 9.332_543_007_971_01e3, 1.8e-15),
            ("zeta(2.5, 1e100)", 6.666_666_666_666_667e-151, 1.8e-15),
            ("zeta(100.5, 700.25)", 8.511_148_696_421_503e-286, 1.8e-15),
            ("expn(100000, 0.001)", 9.990_104_799_479_698e-6, 1.8e-15),
            ("expn(100000, 630.0)", 2.464_638_436_027_008e-279, 1.8e-15),
            ("expn(1000, 500.0)", 4.751_828_589_470_989e-221, 1.8e-15),
            ("exp1(1e-300)", 6.901_983_122_333_122e2, 1.8e-15),
            ("expi(1e-300)", -6.901_983_122_333_122e2, 1.8e-15),
            ("sici(1e15)[1]", 8.582_727_931_702_364e-16, 1.8e-15),
            ("shichi(1e-300)[0]", 1e-300, 1.8e-15),
            ("shichi(1e-300)[1]", -6.901_983_122_333_122e2, 1.8e-15),
            ("spence(1e300)", -2.385_870_599_055_947_6e5, 1.8e-15),
            (
                "lambertw(complex(-1e-300, 0.0), -1).real",
                -6.973_227_762_954_601e2,
                1.8e-15,
            ),
            (
                "lambertw(complex(-5e-324, 0.0), -1).real",
                -7.510_615_595_398_791e2,
                1.8e-15,
            ),
            (
                "lambertw(complex(1e-300, 1e-300), -1).real",
                -6.969_757_106_002_139e2,
                1.8e-15,
            ),
            (
                "lambertw(complex(1e-300, 1e-300), -1).imag",
                -2.359_579_932_298_650_5,
                5.2e-13,
            ),
            (
                "lambertw(complex(-5e-324, 0.0), 2).imag",
                1.258_312_282_753_888_5e1,
                1e-13,
            ),
            (
                "lambertw(complex(1.0, 2.0), 1000).imag",
                6.282_720_395_653_769e3,
                1.8e-15,
            ),
            (
                "lambertw(complex(1e-300, 0.0), -1000).real",
                -6.995_270_552_792_093e2,
                1.6e-14,
            ),
            (
                "lambertw(complex(1.7e308, 0.0), 1000).real",
                7.009_752_492_143_227e2,
                1.6e-14,
            ),
        ],
    )
}
