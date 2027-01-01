//! `hyp1f1` and `hyp2f1` of `special` at parameters from about 20 to the thousands (roadmap
//! 3.18.24, issue #3945), where the terms of every series can cancel to nothing. Each true value is
//! Arb's at 40 digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `hyp1f1` for a above 0 and b below 0, where it falls as a grows: the first was 1.3e25 and the
/// second −1.36. The third is `hyp1f1(-1794.0, -1337.75, x)` by way of Kummer's transformation,
/// where late terms of the series matter, so it is NaN, and so is one of too many steps.
#[test]
fn hyp1f1_that_falls_as_a_grows() -> io::Result<()> {
    let program = "\
from math import isnan
from special import hyp1f1


def main():
    print(hyp1f1(1007.0, -1563.75, 139.85547913812695))
    print(hyp1f1(442.0, -1252.75, 107.09355999783787))
    print(1.0 if isnan(hyp1f1(-1794.0, -1337.75, -182.2)) else 0.0)
    print(1.0 if isnan(hyp1f1(1e300, -1.5, 0.5)) else 0.0)
";
    matches(
        "special-large-hyp1f1-falling",
        program,
        &[
            (2.695_376_143_057_183e-37, 2e-13),
            (2.868_014_994_895_360_7e-16, 1e-13),
            (1.0, 0.0),
            (1.0, 0.0),
        ],
    )
}

/// Polynomials of `hyp2f1` whose series lose every digit in `x`, in 1 − x and in Euler's form:
/// the recurrence between them keeps them all. The first was −12,986,153.97 and the second 1118.2.
#[test]
fn hyp2f1_polynomials_of_many_terms() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(-40.0, 33.0, -1.2074766995032669, 0.5337822769238911))
    print(hyp2f1(35.5, -48.0, 6.5, 0.5973179999266742))
    print(hyp2f1(233.0, -262.0, -46.651585949555106, 0.9300929194272749))
    print(hyp2f1(802.0, -832.0, 853.5, 0.40745712262680045))
";
    matches(
        "special-large-hyp2f1-polynomials",
        program,
        &[
            (80.422_299_515_656_05, 1e-14),
            (1.962_211_811_086_697_3e-11, 1e-14),
            (7.605_321_331_844_434e63, 1e-14),
            (1.396_266_173_314_232_3e-168, 1e-14),
        ],
    )
}

/// `hyp2f1` where a gamma function of its series in 1 − x or 1/x is past the range, and where
/// that in x/(x − 1) magnifies the rounding of its argument. They were 9.8e104, −1.1e113 and 0.43.
/// Where nothing holds it is NaN: the last two were −1.99e8 and 0.024% off.
#[test]
fn hyp2f1_of_large_parameters() -> io::Result<()> {
    let program = "\
from math import isnan
from special import hyp2f1


def main():
    print(hyp2f1(95.96835605780679, 197.0, 272.0, 0.9320844144693146))
    print(hyp2f1(-32.84937200643483, -74.73562521868122, 120.42620538992763, -6338.985028622906))
    print(hyp2f1(-41.546582974126174, -1.5, 140.51154815104377, -2.924285047183879))
    print(1.0 if isnan(hyp2f1(52.0, 56.0, -1.75, -0.731678579443481)) else 0.0)
    print(1.0 if isnan(hyp2f1(27.0, 24.0, -12.208302898165694, -3.920044480085987)) else 0.0)
";
    matches(
        "special-large-hyp2f1",
        program,
        &[
            (5.498_739_206_979_614e61, 1e-13),
            (-3.308_850_782_655_067_5e205, 2e-13),
            (0.029_659_214_659_759_688, 1e-14),
            (1.0, 0.0),
            (1.0, 0.0),
        ],
    )
}
