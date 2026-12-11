//! `special` at the eighth pre-tag re-scan's findings (roadmap 1.9.405 to 1.9.410, and 1.9.412
//! and 1.9.416 from its sweep of their neighbours): `eval_gegenbauer` near ±1 at an α just
//! below 0, `hyperu` at a tiny x, at a tiny a with b whole and at a tiny a with a large whole b,
//! `hyp2f1` at a tiny c and at x = 1, `betainc` at a tiny shape, and `hyp1f1` at a whole a
//! below 0 with b below 0 or with a subnormal large-x lead. Each true value is mpmath's at 60
//! digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `eval_gegenbauer` at α from −0.5 to 0 and x near ±1 (roadmap 1.9.405, issue #1159): its
/// series about the end summed terms of both signs, 8.6e-7 off at degree 200. Where
/// n²(1 − |x|)/2 passes 4, the value is now the Jacobi polynomial of α − ½ times its ratio.
#[test]
fn gegenbauer_near_the_end_at_a_negative_alpha() -> io::Result<()> {
    let program = "\
from special import eval_gegenbauer


def main():
    print(eval_gegenbauer(200, -0.25, 0.992))
    print(eval_gegenbauer(800, -0.25, 0.998))
    print(eval_gegenbauer(800, -0.1, -0.998))
    print(eval_gegenbauer(1500, -0.4, 0.999))
    print(eval_gegenbauer(2000, -0.01, 0.9992))
";
    matches(
        "special-rescan8-gegenbauer",
        program,
        &[
            (-3.284_783_170_970_234_6e-4, 1e-11),
            (-4.303_427_510_849_019e-5, 1e-11),
            (-8.598_022_069_463_445e-5, 1e-11),
            (-1.151_276_591_516_678_2e-6, 1e-11),
            (8.066_578_277_030_14e-7, 1e-11),
        ],
    )
}

/// `hyperu` at a tiny x with b just above 1 (roadmap 1.9.406, issue #1160): quadrature there
/// lost digits to xᵇ⁻¹ near 1, and the early return for a tiny x skipped the polynomial when
/// a − b + 1 is a whole number below 1. Below x = 1e-5 the small-x series takes over.
#[test]
fn hyperu_at_a_tiny_x() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(0.7, 1.01, 1e-20))
    print(hyperu(0.7, 1.0001, 1e-15))
    print(hyperu(0.05, 1.000001, 1e-100))
    print(hyperu(-2.5, 1.01, 1e-12))
    print(hyperu(46.5, 1.1, 1e-08))
    print(hyperu(-2.5, -0.5, 1e-40))
";
    matches(
        "special-rescan8-hyperu-tiny-x",
        program,
        &[
            (44.864_611_670_416_08, 1e-13),
            (26.703_194_994_122_157, 1e-13),
            (12.821_120_199_975_543, 1e-13),
            (-31.125_500_425_823_593, 1e-13),
            (5.482_115_584_485_147e-56, 1e-13),
            (-2.5e-60, 1e-13),
        ],
    )
}

/// `hyperu` at a tiny a with b a whole number (roadmap 1.9.407, issue #1161): 1/Γ(a − n) was
/// formed past a's digits. It is now (a − 1)(a − 2)…(a − n)/Γ(a) below |a| = ½.
#[test]
fn hyperu_at_a_tiny_a_and_a_whole_b() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(1e-15, 4.0, 1.0))
    print(hyperu(1e-15, 10.0, 1.0))
    print(hyperu(1e-09, 4.0, 1.0))
    print(hyperu(7.633228985871387e-10, 3.0, 0.00015267861206050273))
";
    matches(
        "special-rescan8-hyperu-whole-b",
        program,
        &[
            (1.000_000_000_000_008, 1e-14),
            (1.000_000_000_125_673, 1e-14),
            (1.000_000_008, 1e-14),
            (1.032_755_525_256_572_8, 1e-14),
        ],
    )
}

/// `hyp2f1` with a whole a below 0 and a tiny c (roadmap 1.9.408, issue #1162): the
/// polynomial's lead took c − b, which kept only c's last digits, and at x = 1 the overflow was
/// +∞ whatever the sign of Γ(c)Γ(a + b − c)/(Γ(a)Γ(b)).
#[test]
fn hyp2f1_at_a_tiny_c_and_at_one() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(-17.0, 14.0, 8.639527111076949e-11, 0.7853633999763092))
    print(hyp2f1(-17.0, 14.0, 1e-16, 0.7))
    print(hyp2f1(-17.0, 14.0, -1e-16, 0.7))
    print(hyp2f1(-0.43883871442874955, 6.236744438843432e-13, -11.99999999934752, 1.0))
";
    matches(
        "special-rescan8-hyp2f1",
        program,
        &[
            (-3_424_949_043.530_378, 1e-13),
            (4.496_839_076_674_663_3e15, 1e-13),
            (-4.496_839_076_674_667e15, 1e-13),
            (f64::NEG_INFINITY, 0.0),
        ],
    )
}

/// `betainc` with a shape below 1e-6 and x near the other end (roadmap 1.9.409, issue #1163):
/// 1 minus the continued fraction kept 2e-16 over the shape, down to a negative probability,
/// and log Γ(b + a) − log Γ(b) lost a tiny a in b + a. The series now reaches x b of 5 there,
/// and the logarithm is a ψ(b) + a² ψ′(b)/2.
#[test]
fn betainc_at_a_tiny_shape() -> io::Result<()> {
    let program = "\
from special import betainc, betaincc


def main():
    print(betainc(35.7, 1e-08, 0.98))
    print(betainc(35.7, 1e-15, 0.98))
    print(betainc(81.41887035781667, 4.1981961596525445e-16, 0.9885790604136788))
    print(betaincc(1e-14, 81.4, 0.001))
";
    matches(
        "special-rescan8-betainc",
        program,
        &[
            (3.659_466_597_630_792e-9, 1e-13),
            (3.659_466_570_036_889e-16, 1e-13),
            (1.038_055_210_761_493_3e-16, 1e-13),
            (2.016_150_890_003_982e-14, 1e-13),
        ],
    )
}

/// `hyp1f1` at a whole a below 0 with a b below 0 that is not whole (roadmap 1.9.410, issue
/// #1164, the rest of #1148): the downward recurrence in b was up to 1e88 times off. The
/// recurrence in the degree that serves b above 0 serves it too, since no step divides by 0.
#[test]
fn hyp1f1_at_a_whole_a_and_a_negative_b() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(-139.0, -9.025824179664452, 714.931922061872))
    print(hyp1f1(-150.0, -30.5, 1000.0))
    print(hyp1f1(-100.0, -9.5, 500.0))
    print(hyp1f1(-80.0, -2.5, 400.0))
";
    matches(
        "special-rescan8-hyp1f1",
        program,
        &[
            (-1.188_348_576_926_246e161, 1.4e-13),
            (-3.503_800_402_439_013e212, 1.4e-14),
            (1.251_693_291_064_790_1e117, 1.4e-14),
            (-1.698_925_354_412_665_2e87, 1.4e-14),
        ],
    )
}

/// `hyp1f1` at a whole a below 0 and x below −40 where Γ(b)/Γ(b − a) is subnormal (roadmap
/// 1.9.412, issue #1165, found by this pass's sweep of the neighbours): the large-x expansion
/// multiplied a lead of 1.5e-315, with 25 bits, by y⁻ᵃ, 1.3e-9 off. Each half of a now takes
/// its own lead.
#[test]
fn hyp1f1_where_the_large_x_lead_is_subnormal() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(-136.0, 142.76, -80.0))
    print(hyp1f1(-136.0, 142.76, -41.0))
";
    matches(
        "special-rescan8-hyp1f1-lead",
        program,
        &[
            (3.334_388_778_047_518_6e23, 1.4e-14),
            (5.952_811_031_398_637e13, 1.4e-14),
        ],
    )
}

/// `hyperu` at a tiny a with a large whole b (roadmap 1.9.416, issue #1171, found by the
/// sweep of this pass's fixes): a − b + 1 rounded the tiny a away and looked like a whole
/// number, so the polynomial of a = 0 gave 1 where the value is 3.5e54. The polynomial now
/// needs a − b + 1 to be whole exactly.
#[test]
fn hyperu_where_a_minus_b_plus_one_only_rounds_to_whole() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(1.8485669806866976e-15, 137.0, 17.41716666963463))
    print(hyperu(1e-10, 50.0, 3.0))
";
    matches(
        "special-rescan8-hyperu-mirror",
        program,
        &[
            (3.531_534_176_373_363e54, 1.1e-13),
            (1.111_528_992_017_156e29, 1.1e-13),
        ],
    )
}

/// What the confirmation run after #1170 found worse than before it (roadmap 1.9.421):
/// `eval_gegenbauer` handed over to the Jacobi form at n²(1 − |x|)/2 = 4, where the series
/// still keeps 1e-14 up to 16, 1.1e-8 off at degree 1,316; the first two lines sit just below
/// and above the handover at 16. `hyp1f1` far past x − b of 2²⁴ gave ∞ for 0 where the page
/// promises NaN; `hyp2f1` at x = ∞ took the sign of ∞/∞ past degree 300; `betainc` at a
/// subnormal shape was −1e-323.
#[test]
fn what_the_confirmation_run_found_worse() -> io::Result<()> {
    let program = "\
from math import inf
from special import betainc, eval_gegenbauer, hyp1f1, hyp2f1


def main():
    print(eval_gegenbauer(1000, -0.25, 0.9999682))
    print(eval_gegenbauer(1000, -0.25, 0.9999678))
    print(eval_gegenbauer(1316, -4.2412298469793336e-08, 0.9999935909060254))
    print(hyp1f1(0.5, -1.5, -1e300))
    print(hyp2f1(-1000.0, 0.5, 0.5, inf))
    print(hyp2f1(-1001.0, 0.5, 0.5, inf))
    print(betainc(2.5, 5e-324, 0.3))
";
    matches(
        "special-rescan8-confirmation",
        program,
        &[
            (1.308_109_253_740_245_6e-5, 1e-12),
            (1.419_672_469_136_169_4e-5, 1e-12),
            (5.013_294_525_344_824e-14, 1e-12),
            (f64::NAN, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (0.0, 0.0),
        ],
    )
}
