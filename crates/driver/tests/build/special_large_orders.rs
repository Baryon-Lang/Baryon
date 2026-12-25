//! `special` at orders and degrees in the hundreds and thousands, where the value fits an `f64`
//! but a part of it does not (roadmap 1.9.2150 and 1.9.2152): `struve`, `modstruve` and
//! `sph_harm_y`; and `struve` where its method for them begins (1.9.2240). Each true value is
//! mpmath's at 40 digits or more; each test fails without its fix.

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
