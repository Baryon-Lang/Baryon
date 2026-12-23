//! `special` at the sixth pre-tag re-scan's findings of severity 3, five inside the stated
//! ranges (roadmap 1.9.370, 1.9.371, 1.9.374, 1.9.376 and 1.9.377) and two past them (1.9.381
//! and 1.9.382), and `zeta` near 0 (1.9.385). Each true value is mpmath's at 40 digits or more;
//! each test fails without its fix.

use super::examples::prints;
use super::special_sweep::matches;
use std::io;

/// The Bessel functions at a negative order with a tiny x (roadmap 1.9.370, issue #1116): Steed's
/// method gave NaN there, or 0 and ∞ that the reflection multiplied, where the value is 0 or
/// ±∞. Negative orders now reflect the series' leading terms, or the series of the first kind
/// where the second passes e⁶⁹⁰.
#[test]
fn bessel_functions_at_a_negative_order_and_a_tiny_x() -> io::Result<()> {
    let program = "\
from special import iv, ive, jv, yv


def main():
    print(jv(-10.0, 1e-100))
    print(jv(-100.0, 1e-50))
    print(jv(-2132.0, 8.703518160078448e-57))
    print(jv(-20.3, 1e-50))
    print(yv(-20.5, 1e-50))
    print(yv(-1.5, 1e-300))
    print(yv(-20.3, 1e-50))
    print(iv(-1000.0, 1e-50))
    print(iv(-171.5, 1e-20))
    print(iv(-668.5, 5.860984088324211e-272))
    print(ive(-668.5, 5.860984088324211e-272))
    print(jv(-20.3, 1e-20))
";
    matches(
        "special-rescan6-bessel-tiny",
        program,
        &[
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (f64::INFINITY, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (0.0, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
            (f64::INFINITY, 0.0),
        ],
    )
}

/// `jn` at a tiny |x| from order 2 (roadmap 1.9.377, issue #1123): Miller's step 2k/x, 1e57 or
/// more from |x| = 1e-56, overflowed before its rescaling test, and ∞ − ∞ gave NaN. Below 1e-8
/// the series is taken.
#[test]
fn jn_at_a_tiny_x() -> io::Result<()> {
    let program = "\
from special import jn


def main():
    print(jn(2, 1e-60))
    print(jn(2, 2.6037381577144735e-119))
    print(jn(-2, 1e-99))
    print(jn(3, -1e-80))
    print(jn(5, 1e-60))
    print(jn(30, 1e-100))
    print(jn(2, 1e-50))
";
    matches(
        "special-rescan6-jn-tiny",
        program,
        &[
            (1.25e-121, 1e-15),
            (8.474_315_492_422_951e-239, 1e-15),
            (1.25e-199, 1e-15),
            (-2.083_333_333_333_333_4e-242, 1e-15),
            (2.604_166_666_666_666_7e-304, 1e-15),
            (0.0, 0.0),
            (1.25e-101, 1e-15),
        ],
    )
}

/// The Laguerre polynomials near x = 0 at high degree (roadmap 1.9.374, issue #1120): the
/// recurrence on the values cancelled where neighbours are nearly equal, and its error grew as
/// n², to 3e-10 at degree 1,877. It now runs on their differences, as `SciPy` does.
#[test]
fn laguerre_polynomials_near_zero() -> io::Result<()> {
    let program = "\
from special import eval_genlaguerre, eval_laguerre


def main():
    print(eval_genlaguerre(1140, -0.0008065683421594194, 1.3246492551603648e-65))
    print(eval_genlaguerre(990, 0.8787088617685064, 0.00332625109884961))
    print(eval_genlaguerre(1957, 0.5947606532783436, -8.421192310885938e-249))
    print(eval_genlaguerre(1877, 0.7773071973171972, 0.04929841623064368))
    print(eval_laguerre(673, 1.5116304300605632e-09))
    print(eval_laguerre(636, 0.012475584652692096))
";
    matches(
        "special-rescan6-laguerre",
        program,
        &[
            (0.993_875_121_468_752_8, 1e-12),
            (3.837_576_630_066_492, 1e-12),
            (101.623_372_670_187_67, 1e-12),
            (-0.366_488_767_398_335_6, 1e-12),
            (0.999_998_982_672_978_9, 1e-12),
            (0.039_141_641_909_672_74, 1e-12),
        ],
    )
}

/// `kl_div` where x / y over- or underflows (roadmap 1.9.371, issue #1117): its logarithm was
/// ±∞ where the value is finite. There the logarithms are taken apart, as `rel_entr` does.
#[test]
fn kl_div_where_the_ratio_leaves_the_range() -> io::Result<()> {
    let program = "\
from special import kl_div


def main():
    print(kl_div(8.716773974753645e+167, 1.2780522040121614e-141))
    print(kl_div(1e200, 1e-200))
    print(kl_div(1.4088984508469284e-194, 1.086470917485356e+148))
    print(kl_div(1e-200, 1e200))
";
    matches(
        "special-rescan6-kl-div",
        program,
        &[
            (6.189_921_719_546_109e170, 1e-15),
            (9.200_340_371_976_18e202, 1e-15),
            (1.086_470_917_485_356e148, 1e-15),
            (1e200, 1e-15),
        ],
    )
}

/// `hyperu` where the value has overflowed at a negative a (roadmap 1.9.376, issue #1122): the
/// small-x leading term Γ(b − 1)/Γ(a) x^(1−b) overflowed in a factor and met a 0 or an ∞ of
/// the other sign. For b above 2 it now gives ∞ with the sign of Γ(a), as for a above 0.
#[test]
fn hyperu_where_the_value_overflows() -> io::Result<()> {
    let program = "\
from special import hyperu


def main():
    print(hyperu(-20.522659759008462, 148.53136601259342, 1.2653980487628e-121))
    print(hyperu(-20.52, 148.53, 0.001))
    print(hyperu(-20.5, 148.0, 0.5))
    print(hyperu(-2.5, 12.0, 1e-100))
    print(hyperu(-20.5, 3.0, 1e-200))
    print(hyperu(-20.5, 12.0, 1e-20))
";
    matches(
        "special-rescan6-hyperu-overflow",
        program,
        &[
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (-1.280_155_075_144_927_7e245, 1e-13),
        ],
    )
}

/// Past the stated ranges, what the page says and at once (roadmap 1.9.381 and 1.9.382, issues
/// #1127 and #1128): `eval_chebyt` at the least `int` ran 63 doublings that left no digit, where
/// every other degree past 1e9 is NaN; the Bessel derivatives took time growing as n², an hour
/// at n = 1e6, and are NaN past n = 10,000. Order 10,000 itself still sums.
#[test]
fn chebyt_and_bessel_derivatives_past_their_ranges() -> io::Result<()> {
    let program = "\
from special import eval_chebyt, ivp, jvp, kvp, yvp


def main():
    print(eval_chebyt(-9223372036854775807 - 1, 0.3))
    print(eval_chebyt(-9223372036854775807 - 1, 0.7))
    print(jvp(1.5, 2.5, 1000000))
    print(yvp(1.5, 2.5, 3000000000))
    print(ivp(1.5, 2.5, 9223372036854775807))
    print(kvp(1.5, 2.5, 10001))
    print(jvp(1.5, 2.5, 2))
";
    matches(
        "special-rescan6-past-ranges",
        program,
        &[
            (f64::NAN, 0.0),
            (f64::NAN, 0.0),
            (f64::NAN, 0.0),
            (f64::NAN, 0.0),
            (f64::NAN, 0.0),
            (f64::NAN, 0.0),
            (-0.330_834_068_290_547_5, 1e-14),
        ],
    )
}

/// `zeta` within 0.01 of 0 (roadmap 1.9.385, issue #1131): the Euler–Maclaurin sum lost up to
/// 35 ULP above 0. ζ is now its Taylor series at 0 there.
#[test]
fn zeta_near_zero() -> io::Result<()> {
    let program = "\
from special import zeta


def main():
    print(zeta(7.8e-9))
    print(zeta(1e-12))
    print(zeta(0.0099))
    print(zeta(-0.009))
    print(zeta(1e-300))
";
    matches(
        "special-rescan6-zeta-near-zero",
        program,
        &[
            (-0.500_000_007_167_720_6, 4.5e-16),
            (-0.500_000_000_000_918_9, 4.5e-16),
            (-0.509_196_793_738_572_2, 4.5e-16),
            (-0.491_810_087_566_901_14, 4.5e-16),
            (-0.5, 0.0),
        ],
    )
}

/// The Hurwitz zeta function at a negative `q` that is not whole is NaN at once for an `s` that is
/// not whole, where the sum took `s` steps to say so, months at 1e15 (issue #2226); a whole `s`
/// still has its value.
#[test]
fn hurwitz_zeta_of_a_negative_shift_ends_at_once() {
    let program = r"from special import zeta


def main():
    print(zeta(1e15 + 0.5, -2.5), zeta(1.5, -1e-9))
    print(zeta(3.0, -2.5) > 0.0, zeta(1.5, -2.0))
";
    prints("special-zeta-negative", program, "nan nan\nTrue inf\n").unwrap();
}
