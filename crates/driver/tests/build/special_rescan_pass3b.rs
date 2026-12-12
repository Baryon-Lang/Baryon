//! `hyp1f1` and `hyp2f1` at the third pre-tag re-scan's findings P50, P51 and P59 (roadmap
//! 1.9.288, 1.9.289 and 1.9.297). Each true value is the series summed directly in mpmath at
//! 60 digits or more, raised to the largest term; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `hyp2f1` near x = 0.5 with c not whole and far below 0 (roadmap 1.9.288, issue #996). Where
/// the late terms' sum was about the first terms' in size, the double-double series took over
/// and stopped before the late terms, so the result was the first terms alone, about 1.
#[test]
fn hyp2f1_where_the_late_terms_cancel_the_first() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(1.0, 1.0, -2326.25, 0.4988))
    print(hyp2f1(1.0, 1.0, -2326.25, 0.4989))
    print(hyp2f1(1.0, 1.0, -2326.25, 0.49895))
    print(hyp2f1(1.0, 1.0, -2326.25, 0.499))
    print(hyp2f1(1.0, 1.0, -2326.25, 0.4991))
    print(hyp2f1(1.0, 1.0, -900.25, 0.4975))
    print(hyp2f1(1.0, 1.0, -1500.5, 0.4983))
    print(hyp2f1(1.0, 0.05, -2326.25, 0.5))
    print(hyp2f1(3.0940821615426026, -2.7648173125989537, -4775.999, 0.5))
    print(hyp2f1(2.5708897690315435, -1.7555498073113052, -7666.1, 0.5))
";
    matches(
        "special-rescan3-hyp2f1-where-the-late-terms-cancel-the-first",
        program,
        &[
            (0.709_336_102_170_825_8, 1e-12),
            (0.262_825_031_849_609_66, 1e-12),
            (-0.174_113_858_633_866_8, 1e-12),
            (-0.870_110_453_058_322_4, 1e-12),
            (-3.744_713_348_808_087, 1e-12),
            (0.028_351_357_965_073_694, 1e-12),
            (0.653_744_283_943_732_8, 1e-12),
            (0.651_903_512_690_881_2, 1e-12),
            (0.055_175_485_456_325_675, 1e-12),
            (0.562_220_009_050_712_2, 1e-12),
        ],
    )
}

/// `hyp1f1` where its value is past the `f64` range (roadmap 1.9.289, issue #997). For a below
/// 0 the series' own infinity was dropped for a recurrence in b that is not stable below
/// b = −x, so the sign was noise; a positive a with x below −b overflowed inside the series;
/// and a b within 1e-294 of 0 overflowed in the first ratio. All gave NaN or the wrong
/// infinity.
#[test]
fn hyp1f1_past_the_range_keeps_its_sign() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(-0.5, -1390.5, 620.0))
    print(hyp1f1(-3.152171478746299, -1390.5, 620.0))
    print(hyp1f1(-3.152171478746299, -1390.5, 811.4327376481372))
    print(hyp1f1(-20.3, -3000.3, 1500.15))
    print(hyp1f1(-0.15863271808144397, -2205.5, 1753.7985594909))
    print(hyp1f1(5.745810705872515, -2109.001, 1870.036675343636))
    print(hyp1f1(0.5, -1e-310, 30.0))
    print(hyp1f1(0.5, -1e-300, 30.0))
    print(hyp1f1(0.5, 1e-40, 3.0))
";
    matches(
        "special-rescan3-hyp1f1-past-the-range-keeps-its-sign",
        program,
        &[
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (1.766_943_753_772_921_7e41, 1e-13),
        ],
    )
}

/// `hyp1f1` at a negative x with b far below 0 (roadmap 1.9.297, issue #1006). Kummer's
/// eˣ M(b − a, b, −x) was formed with e^(x/2) twice, 0 from x = −1,490, so the result was 0
/// where it is 9.85, and ∞ where e^(x/2) was subnormal.
#[test]
fn hyp1f1_at_a_large_negative_x() -> io::Result<()> {
    let program = "\
from special import hyp1f1


def main():
    print(hyp1f1(-5.5, -599.25, -1498.125))
    print(hyp1f1(-5.5, -599.25, -2097.375))
    print(hyp1f1(-5.5, -1314.999, -1972.499))
    print(hyp1f1(-5.5, -1314.999, -4135.367134627672))
    print(hyp1f1(-40.3, -599.25, -1498.125))
    print(hyp1f1(-40.3, -1314.999, -3287.497))
    print(hyp1f1(-3.5, -1725.999, -1469.33670775839))
";
    matches(
        "special-rescan3-hyp1f1-at-a-large-negative-x",
        program,
        &[
            (9.847_343_791_968_8, 1e-12),
            (160.782_840_249_504, 1e-12),
            (-7.645_355_495_039_64, 1e-12),
            (-21_588.494_278_416_652, 1e-12),
            (-96_725_519.370_925_3, 1e-11),
            (16_732_281_637.950_8, 1e-11),
            (0.001_373_096_271_847_907_5, 1e-12),
        ],
    )
}
