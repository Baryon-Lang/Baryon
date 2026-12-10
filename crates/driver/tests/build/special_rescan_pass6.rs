//! `special` at the sixth pre-tag re-scan's findings (roadmap 1.9.370 to 1.9.383), judged against
//! the stated ranges of `docs/reference/special-ranges.md`. Each true value is mpmath's at 40
//! digits or more; each test fails without its fix.

use super::special_sweep::matches;
use std::io;

/// `hyp0f1` for b above 0 at a hugely negative x (roadmap 1.9.380, issue #1126): the downward
/// recurrence took `int` of −x − b before testing it against its step limit, and `int` of a
/// float past 9.2e18 stopped the program; from |x| = 1.7e7 it gave NaN. The value has
/// underflowed there, and the Bessel form's ±0 stands.
#[test]
fn hyp0f1_at_a_hugely_negative_x() -> io::Result<()> {
    let program = "\
from special import hyp0f1


def main():
    print(hyp0f1(100.5, -1e20))
    print(hyp0f1(10.0, -1e100))
    print(hyp0f1(30.0, -1e300))
    print(hyp0f1(100.5, -1e15))
    print(hyp0f1(10.0, -1e60))
    print(hyp0f1(1000.0, -2.4e4))
";
    matches(
        "special-rescan6-hyp0f1-huge-x",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (-9.800_860_365_239_435e-281, 1e-14),
            (2.804_147_282_807_449e-11, 1e-14),
        ],
    )
}

/// `polygamma(1, x)` where the value is subnormal (roadmap 1.9.379, issue #1125): the product
/// n!/xⁿ⁺¹ started from 1/x, itself subnormal from x = 4.5e307, and 1/x² was 0. Past 2⁶⁰⁰ the
/// product is now formed from x 2⁻⁶⁰⁰.
#[test]
fn polygamma_where_the_value_is_subnormal() -> io::Result<()> {
    let program = "\
from special import polygamma


def main():
    print(polygamma(1, 1.7976931348623157e308))
    print(polygamma(1, 1e308))
    print(polygamma(1, 5e307))
    print(polygamma(2, 1e155))
    print(polygamma(5, 1e60))
";
    matches(
        "special-rescan6-polygamma-subnormal",
        program,
        &[
            (5.562_684_646_268_003e-309, 1e-15),
            (1e-308, 1e-15),
            (2e-308, 1e-15),
            (-1e-310, 1e-5),
            (2.4e-299, 1e-15),
        ],
    )
}
