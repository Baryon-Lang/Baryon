//! The Bessel functions of complex argument in `special` at orders in the hundreds and thousands
//! (roadmap 1.9.2241), against mpmath's values at 60 digits or more, on both sides of each point
//! where one method or one form of a value takes over from the next.

use super::special_ranges::corners_hold;
use std::io;

/// Values whose scaled form Iᵥ(w) e^−w or Kᵥ(w) eʷ is outside the `f64` range, or whose
/// exponential alone is (issue #3212): most were 0, the first two 0.6% and 6e-6 off, and
/// `kv(620.25, …)` 44%.
#[test]
fn values_whose_parts_leave_the_range() -> io::Result<()> {
    corners_hold(
        "special-complex-orders-range",
        &[
            (
                "kv(1500.25, complex(740.7455855748082, -2270.609273722235)).real",
                2.121_586_066_683_969e-254,
                2e-12,
            ),
            (
                "kv(1500.25, complex(740.7455855748082, -2270.609273722235)).imag",
                3.158_592_032_698_636e-254,
                2e-12,
            ),
            (
                "kv(311.6542147809746, complex(733.212185380493, 230.5647810036748)).real",
                -9.870_082_565_425_272e-295,
                2e-12,
            ),
            (
                "kv(311.6542147809746, complex(733.212185380493, 230.5647810036748)).imag",
                1.055_639_332_371_670_7e-294,
                2e-12,
            ),
            (
                "iv(1520.0442096419831, complex(1216.9995490957983, 383.7877095090136)).real",
                -3.697_498_780_977_123e176,
                2e-12,
            ),
            (
                "iv(1520.0442096419831, complex(1216.9995490957983, 383.7877095090136)).imag",
                -7.832_654_555_209_106e174,
                2e-12,
            ),
            (
                "iv(1139.574591200247, complex(598.6136858862214, 67.9921701499985)).real",
                5.975_109_580_452_076e-134,
                2e-12,
            ),
            (
                "iv(1139.574591200247, complex(598.6136858862214, 67.9921701499985)).imag",
                1.300_381_556_576_848_6e-133,
                2e-12,
            ),
            (
                "jv(800.5, complex(0.33991060498787734, 339.9104916843514)).real",
                2.300_772_946_857_223e-178,
                2e-12,
            ),
            (
                "jv(800.5, complex(0.33991060498787734, 339.9104916843514)).imag",
                -1.941_918_552_402_984_5e-179,
                2e-12,
            ),
            (
                "kv(757.25, complex(776.0, 0.0)).real",
                7.934_941_710_166_639e-189,
                2e-12,
            ),
            (
                "iv(2000.0, complex(1500.0, 0.0)).real",
                2.486_760_321_554_661_2e129,
                2e-12,
            ),
            (
                "jv(771.25, complex(72.5, -305.5)).real",
                1.391_973_201_993_876e-188,
                2e-12,
            ),
            (
                "jv(771.25, complex(72.5, -305.5)).imag",
                -7.016_770_712_524_122e-190,
                2e-12,
            ),
            (
                "jv(1372.0, complex(-277.0, -655.5)).real",
                -2.542_895_951_808_640_7e-183,
                2e-12,
            ),
            (
                "jv(1372.0, complex(-277.0, -655.5)).imag",
                -2.864_781_653_642_144_4e-183,
                2e-12,
            ),
            (
                "kv(620.25, complex(744.0, 200.0)).real",
                2.385_426_684_939_363_8e-224,
                2e-12,
            ),
            (
                "kv(620.25, complex(744.0, 200.0)).imag",
                7.684_185_569_857_122e-225,
                2e-12,
            ),
        ],
    )
}

/// The same functions on both sides of |Re w| = 700, where the exponential starts to be carried
/// with a power of 2, with a Kᵥ(w) eʷ that has one, and past either end of the range at
/// a real argument and a tiny one.
#[test]
fn values_across_the_change_of_form() -> io::Result<()> {
    corners_hold(
        "special-complex-orders-form",
        &[
            (
                "hankel1(900.25, complex(120.0, 500.0)).real",
                -4.300_720_105_197_849e69,
                2e-12,
            ),
            (
                "hankel1(900.25, complex(120.0, 500.0)).imag",
                2.979_734_438_958_819_2e69,
                2e-12,
            ),
            (
                "yv(900.25, complex(120.0, 500.0)).real",
                2.979_734_438_958_819_2e69,
                2e-12,
            ),
            (
                "yv(900.25, complex(120.0, 500.0)).imag",
                4.300_720_105_197_849e69,
                2e-12,
            ),
            (
                "kv(300.25, complex(699.9, 1.0)).real",
                8.375_006_705_218_462e-279,
                2e-12,
            ),
            (
                "kv(300.25, complex(699.9, 1.0)).imag",
                -1.600_626_970_241_296_2e-278,
                2e-12,
            ),
            (
                "kv(300.25, complex(700.1, 1.0)).real",
                6.736_915_720_834_23e-279,
                2e-12,
            ),
            (
                "kv(300.25, complex(700.1, 1.0)).imag",
                -1.287_404_083_290_586_4e-278,
                2e-12,
            ),
            (
                "jv(300.25, complex(200.0, 699.9)).real",
                -2.074_642_667_425_603_2e276,
                2e-12,
            ),
            (
                "jv(300.25, complex(200.0, 699.9)).imag",
                -2.499_235_579_388_357_7e276,
                2e-12,
            ),
            (
                "jv(300.25, complex(200.0, 700.1)).real",
                -2.543_706_212_591_67e276,
                2e-12,
            ),
            (
                "jv(300.25, complex(200.0, 700.1)).imag",
                -3.117_016_474_603_119_4e276,
                2e-12,
            ),
            ("ive(4068.75, complex(4741.75, 0.0)).real", 0.0, 0.0),
            (
                "iv(4068.75, complex(4741.75, 0.0)).real",
                f64::INFINITY,
                0.0,
            ),
            ("iv(200.0, complex(1e-300, 0.0)).real", 0.0, 0.0),
            ("iv(200.0, complex(1e-300, 1e-300)).real", 0.0, 0.0),
            ("jv(200.0, complex(0.0, 1e-300)).real", 0.0, 0.0),
            ("ive(1e12, complex(1e19, 0.0)).real", 0.0, 0.0),
            ("iv(1e12, complex(1e19, 0.0)).real", f64::INFINITY, 0.0),
        ],
    )
}

/// Arguments of size 100,000 and more at a lower order (issue #3205), where Debye's expansions
/// take over from the continued fractions and from Hankel's expansions: the continued fraction
/// stopped after 1,000,000 steps, and `jv` lost every digit. The phase of these values passes
/// 4,000, and the bound is its rounding.
#[test]
fn arguments_far_above_the_order() -> io::Result<()> {
    corners_hold(
        "special-complex-orders-far",
        &[
            (
                "jv(10000.0, complex(100000000.0, 1.0)).real",
                -1.063_668_535_948_527_7e-5,
                1e-11,
            ),
            (
                "jv(10000.0, complex(100000000.0, 1.0)).imag",
                -9.341_690_595_629_093e-5,
                1e-11,
            ),
            (
                "kve(10000.0, complex(100000000.0, 1.0)).real",
                0.000_206_636_566_845_138_92,
                1e-11,
            ),
            (
                "kve(400.0, complex(3.0, 99990.0)).real",
                -5.813_122_036_784_301e-5,
                1e-11,
            ),
            (
                "kve(400.0, complex(3.0, 99990.0)).imag",
                -0.003_963_210_177_709_277,
                1e-11,
            ),
            (
                "kve(400.0, complex(3.0, 100010.0)).real",
                -5.749_136_626_998_265_5e-5,
                1e-11,
            ),
            (
                "kve(400.0, complex(3.0, 100010.0)).imag",
                -0.003_962_823_081_313_13,
                1e-11,
            ),
            (
                "kve(30000.5, complex(20.0, 99990.0)).real",
                0.009_537_021_277_380_688,
                1e-11,
            ),
            (
                "kve(30000.5, complex(20.0, 99990.0)).imag",
                0.003_610_607_545_691_303_4,
                1e-11,
            ),
            (
                "kve(30000.5, complex(20.0, 100010.0)).real",
                0.002_891_510_632_125_266,
                1e-11,
            ),
            (
                "kve(30000.5, complex(20.0, 100010.0)).imag",
                0.009_773_900_465_898_124,
                1e-11,
            ),
            (
                "jv(30000.0, complex(3000000.0, -2.0)).real",
                -0.001_530_432_273_751_043_5,
                1e-11,
            ),
            (
                "jv(30000.0, complex(3000000.0, -2.0)).imag",
                -0.000_783_734_450_294_372_3,
                1e-11,
            ),
            (
                "kve(30000.0, complex(3000000.0, -2.0)).real",
                1.007_204_987_606_723_2e62,
                1e-11,
            ),
        ],
    )
}
