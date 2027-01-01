//! `special` at the fourth pre-tag re-scan's findings P63 to P70 (roadmap 1.9.318 to 1.9.325).
//! Each true value is mpmath's at 60 digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `kv` and its followers past x = 1e6 at an order from about 1.5e6 (roadmap 1.9.318, issue
/// #1050). The e⁻ˣ helper returned a fixed e^(−1e6) past x = 1e6, so the result was e^(x − 1e6)
/// times too large, ∞ where it is 0.
#[test]
fn kv_and_kn_past_x_one_million() -> io::Result<()> {
    let program = "\
from special import kn, kv, kvp, spherical_kn


def main():
    print(kv(1509000.0, 1000001.0))
    print(kv(1508811.2930781462, 1000010.0))
    print(kv(1700000.0, 1300000.0))
    print(kv(16000000.0, 15000000.0))
    print(kvp(1700000.0, 1300000.0))
    print(kn(3000000, 2738661.6096881293))
    print(spherical_kn(3000000, 2738661.6096881293))
";
    matches(
        "special-rescan4-k-past-x-one-million",
        program,
        &[
            (8.606_764_257_439_883e58, 1e-10),
            (3.465_438_256_854_006e-47, 1e-10),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
        ],
    )
}

/// `struve` at an order above 1 and a huge x (roadmap 1.9.320, issue #1052): (x/2)ᵛ overflowed
/// before the division by x.
#[test]
fn struve_at_a_huge_x() -> io::Result<()> {
    let program = "\
from special import struve


def main():
    print(struve(2.5, 1e150))
    print(struve(1.5, 1e300))
    print(struve(1.2, 1e305))
    print(struve(3.0, -1e120))
";
    matches(
        "special-rescan4-struve-at-a-huge-x",
        program,
        &[
            (9.973_557_010_035_817e223, 1e-14),
            (3.989_422_804_014_327e149, 1e-14),
            (5.405_399_770_060_121e60, 1e-14),
            (4.244_131_815_783_875_5e238, 1e-14),
        ],
    )
}

/// `poch(z, m)` with a whole m below −64 and z + m next to a pole of Γ (roadmap 1.9.321, issue
/// #1053): the rounding of z + m was corrected with ψ, which is not small there, and gave ∞ where
/// the sum rounded onto the pole.
#[test]
fn poch_next_to_a_pole() -> io::Result<()> {
    let program = "\
from special import poch


def main():
    print(poch(1e-15, -136.0))
    print(poch(5e-324, -70.0))
    print(poch(-200.00000000000003, -93.0))
    print(poch(1e-12, -136.0))
    print(poch(-29.999999999999815, -143.0))
    print(poch(2.0000000001, -70.0))
";
    matches(
        "special-rescan4-poch-next-to-a-pole",
        program,
        &[
            (2.732_955_125_867_185e-233, 1e-14),
            (8.348_240_738_142_311e-101, 1e-14),
            (-5.251_843_912_494_3e-223, 1e-13),
            (2.732_955_125_882_183_4e-233, 1e-14),
            (-7.183_025_689_739_909e-282, 1e-13),
            (4.032_199_944_430_888e-87, 1e-14),
        ],
    )
}

/// `poch(z, m)` from Stirling's series where z^m alone underflows (roadmap 1.9.322, issue #1054):
/// `poch(170.0, -150.0)` was 0.
#[test]
fn poch_where_the_power_underflows() -> io::Result<()> {
    let program = "\
from special import poch


def main():
    print(poch(170.0, -150.0))
    print(poch(200.0, -145.5))
    print(poch(180.5, -140.25))
    print(poch(150.0, -139.5))
";
    matches(
        "special-rescan4-poch-where-the-power-underflows",
        program,
        &[
            (2.849_453_326_867_764_4e-288, 1e-13),
            (7.947_987_957_358_529e-303, 1e-13),
            (3.420_160_738_555_494e-282, 1e-13),
            (2.975_325_300_000_758_5e-255, 1e-13),
        ],
    )
}

/// `binom(n, k)` where n − k rounds to a negative whole number without being one (roadmap
/// 1.9.323, issue #1055): it was NaN; Γ beside the pole now comes from its reflection formula.
#[test]
fn binom_where_n_minus_k_rounds_to_a_pole() -> io::Result<()> {
    let program = "\
from special import binom


def main():
    print(binom(0.1, 5.1))
    print(binom(0.7, 20.7))
    print(binom(-5.283364017404405, 65.71663598259559))
    print(binom(0.25, 3.25))
";
    matches(
        "special-rescan4-binom-rounded-onto-a-pole",
        program,
        &[
            (5.783_318_705_689_23e-17, 1e-13),
            (-3.610_219_711_305_42e-18, 1e-13),
            (-3.495_705_557_531_08e-08, 1e-13),
            (0.0, 0.0),
        ],
    )
}

/// `poch(z, m)` at a pole with a whole m from −64 to −1 (roadmap 1.9.325, issue #1057): +∞ as
/// `SciPy` gives, where the signs of the factors after the zero one made it −∞.
#[test]
fn poch_at_a_pole_is_positive_infinity() -> io::Result<()> {
    let program = "\
from special import poch


def main():
    print(poch(2.0, -3.0))
    print(poch(5.0, -64.0))
    print(poch(1.0, -1.0))
";
    matches(
        "special-rescan4-poch-at-a-pole",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
        ],
    )
}

/// `pbdv` and `pbvv` at an order below about −19 with |x| from 33 to 37 (roadmap 1.9.319, issue
/// #1051): the ₁F₁ in V passed the largest `f64` while the Gaussian beside it was tiny, which
/// gave ∞ or NaN where the value fits. Past the largest `f64`, the derivative of `pbvv` is ∞
/// with the value's sign above 0 and the other below (roadmap 1.9.324, issue #1056).
#[test]
fn parabolic_cylinder_where_the_series_overflow() -> io::Result<()> {
    let program = "\
from special import pbdv, pbvv


def main():
    print(pbdv(-22.5, -36.75)[0])
    print(pbvv(-22.5, -36.75)[0])
    print(pbdv(-35.0, -35.9)[0])
    print(pbvv(-22.0, 35.9)[1])
    print(pbvv(-64.0, 36.9)[0])
    print(pbdv(-58.0, -33.5)[1])
    print(pbvv(2.0, 60.0)[1])
    print(pbvv(54.719598804191364, -115.9209775471801)[1])
";
    matches(
        "special-rescan4-parabolic-cylinder-overflow",
        program,
        &[
            (2.400_686_810_115_627e160, 1e-13),
            (8.762_750_984_135_417e-163, 1e-13),
            (8.267_372_895_106_004e154, 1e-13),
            (6.717_315_285_615_108e173, 1e-13),
            (1.138_258_963_729_962e247, 1e-13),
            (-2.625_463_033_518_266e134, 1e-13),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
        ],
    )
}

/// `pbdv` and `pbvv` where `hyperu` or the Gaussian lost digits (roadmap 1.9.319, issue #1051):
/// D at a whole order from about 130 past the turning point was up to 10% off, D past x of 54
/// was 0 where it is a normal number, and V at −72.5 underflowed to 0.
#[test]
fn parabolic_cylinder_where_the_digits_were_lost() -> io::Result<()> {
    let program = "\
from special import pbdv, pbvv


def main():
    print(pbdv(158.0, -28.609185900389793)[0])
    print(pbdv(159.0, 28.018507759950538)[0])
    print(pbdv(100.0, 60.83451110142054)[0])
    print(pbdv(100.0, -54.47062291225133)[0])
    print(pbvv(-72.5, -43.90580709200266)[0])
";
    matches(
        "special-rescan4-parabolic-cylinder-digits",
        program,
        &[
            (5.115_273_346_489_024e132, 1e-13),
            (4.972_846_714_921_218e135, 1e-13),
            (1.010_605_681_405_322_6e-224, 1e-13),
            (5.284_276_240_872_802e-150, 1e-13),
            (2.508_825_187_495_242e-227, 1e-13),
        ],
    )
}

/// `pbdv` and `pbvv` outside the orders −170 to 160 (roadmap 1.9.319 and 3.18.21), where they gave
/// ∞, NaN or a wrong number and then NaN alone; the ends at x = ±∞ keep their values, and the
/// orders inside the range their digits. The true values are Arb's.
#[test]
fn parabolic_cylinder_outside_the_order_range() -> io::Result<()> {
    let program = "\
from math import inf
from special import pbdv, pbvv


def main():
    print(pbdv(170.0, -30.5)[0])
    print(pbdv(-179.0, -3.25)[0])
    print(pbvv(216.5, 37.5)[0])
    print(pbdv(200.0, inf)[0])
    print(pbdv(150.0, 10.0)[0])
    print(pbdv(-170.0, -20.0)[0])
";
    matches(
        "special-rescan4-parabolic-cylinder-outside-the-order-range",
        program,
        &[
            (6.110_037_144_792_712e142, 1e-13),
            (9.798_212_002_832_402e-145, 1e-13),
            (1.485_330_322_458_054_6e-181, 1e-13),
            (0.0, 0.0),
            (-6.266_441_407_631_485e130, 1e-13),
            (3.218_988_582_015_375_4e-30, 1e-13),
        ],
    )
}
