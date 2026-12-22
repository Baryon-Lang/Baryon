//! The hypergeometric functions of `special` (roadmap 3.18.8), the confluent `hyp0f1`, `hyp1f1`
//! and `hyperu` and Gauss's `hyp2f1`, built and run and checked against the values mpmath
//! records, as [`super::special`] checks the other families, with its tolerances.

use super::examples::prints;
use super::special::check;
use super::special_sweep::matches;
use std::io;

/// The program: reads `cases.txt`, one case a line, the name, the arguments, the size its error
/// is measured against and the reference, and prints the value, one line each.
const HYPERGEOMETRIC: &str = "\
from special import hyp0f1, hyp1f1, hyperu


def main() -> Raises[None, OSError | ValueError]:
    with open(\"cases.txt\") as cases:
        for line in cases:
            fields = line.split()
            name = fields[0].copy()
            if name == \"hyp0f1\":
                print(hyp0f1(float(fields[1]), float(fields[2])))
            elif name == \"hyp1f1\":
                print(hyp1f1(float(fields[1]), float(fields[2]), float(fields[3])))
            else:
                print(hyperu(float(fields[1]), float(fields[2]), float(fields[3])))
";

/// `hyp0f1`, `hyp1f1` and `hyperu` at the cases of `hypergeometric.txt`: parameters from −150
/// to 150, a of `hyp1f1` to ±100 and a of `hyperu` from −35, arguments from 1e-5 to ±3e4, and
/// the ends.
#[test]
fn hypergeometric_functions_match_the_recorded_values() {
    check(
        "special-hypergeometric",
        HYPERGEOMETRIC,
        "hypergeometric.txt",
    )
    .unwrap();
}

/// The program for `hyp2f1`: the name, a, b, c and x, the size and the reference.
const GAUSS: &str = "\
from special import hyp2f1


def main() -> Raises[None, OSError | ValueError]:
    with open(\"cases.txt\") as cases:
        for line in cases:
            fields = line.split()
            a = float(fields[1])
            b = float(fields[2])
            c = float(fields[3])
            print(hyp2f1(a, b, c, float(fields[4])))
";

/// `hyp2f1` at the 1,253 cases of `gauss.txt`: parameters up to 20 in size, c − a − b whole
/// and near whole, x across (−1, 1), within 1e-8 of 1 and down to −1e4, polynomials past 1,
/// and the ends.
#[test]
fn gauss_function_matches_the_recorded_values() {
    check("special-gauss", GAUSS, "gauss.txt").unwrap();
}

/// `hyp2f1` as a polynomial whose c is a whole number at or below its last term (roadmap
/// 1.9.1320, issue #1877), where Euler's form would pass c's pole. The values are the
/// exact finite sums, rounded; `SciPy` 1.18.1 is off by 1 in 10⁹ at the last two.
#[test]
fn gauss_polynomials_with_a_whole_c_below_zero() {
    prints(
        "gauss-whole-c",
        "\
from special import hyp2f1


def main():
    print(hyp2f1(-1.0, 2.0, -2.0, -0.5), hyp2f1(-1.0, 5.0, -2.0, -0.5))
    print(hyp2f1(-3.0, 5.0, -4.0, -0.5), hyp2f1(-2.0, 5.0, -3.0, -0.5))
    print(f\"{hyp2f1(-12.0, -9.3, -12.0, -1.0):.12g}\")
    print(f\"{hyp2f1(-12.0, -9.3, -12.0, 0.3):.12g}\")
",
        "0.5 -0.25\n-0.09375 0.5833333333333334\n630.346038143\n0.0362586618289\n",
    )
    .unwrap();
}

/// Values that are exactly 0 or 1 and came out NaN: `hyp2f1` at a zero of its polynomial or of
/// its infinite series (roadmap 1.9.1321, issue #1878), `beta` with a + b at a pole of Γ, its
/// sign that of Γ(a) Γ(b) (1.9.1322, issue #1879), and `hyp1f1` at x = 0 (1.9.1323, issue
/// #1880). `SciPy` 1.18.1 prints the same, but for up to 5e-15 at the first zero of a series.
#[test]
fn exact_zeros_and_ones_are_not_nan() {
    prints(
        "special-exact-values",
        "\
from special import beta, hyp1f1, hyp2f1


def main():
    print(hyp2f1(-0.5, 1.5, 0.5, 0.5), hyp2f1(1.5, 1.5, 0.5, -0.5))
    print(hyp2f1(2.5, -1.5, 1.5, 0.5), hyp2f1(2.5, 3.0, 1.5, -1.0))
    print(hyp2f1(-1.5, 2.5, -4.5, 0.5), hyp2f1(1.0, 3.5, -1.5, -1.0))
    print(beta(-0.5, -0.5), beta(-0.25, -0.75), beta(-0.5, -1.5), beta(-1.5, -0.5))
    print(beta(-300.5, -0.5), beta(300.5, -301.5), beta(20.5, -22.5))
    print(hyp1f1(-1.0, -1.0, 0.0), hyp1f1(-2.0, -2.0, 0.0), hyp1f1(-2.0, -3.0, -0.0))
",
        "0.0 0.0\n0.0 0.0\n0.0 0.0\n0.0 0.0 -0.0 -0.0\n0.0 0.0 -0.0\n1.0 1.0 1.0\n",
    )
    .unwrap();
}

/// Past x = 1 `hyp2f1` is real, and `SciPy` 1.18.1 gives its value, where c − a or c − b is a
/// whole number at most 0 and c − a − b is whole; where it is complex this gives NaN (roadmap
/// 1.9.2010, issue #1885). The first is 1/(1 − x).
#[test]
fn gauss_function_past_one_where_it_is_real() {
    prints(
        "gauss-past-one",
        "\
from special import hyp2f1


def main():
    print(hyp2f1(1.0, -3.5, -3.5, 1.5), hyp2f1(-3.5, 1.0, -3.5, 1.5))
    print(hyp2f1(3.0, 3.0, 2.0, 1.25), hyp2f1(4.0, 5.0, 1.0, 1.25), hyp2f1(4.0, -0.5, -2.5, 3.0))
    print(hyp2f1(2.5, 1.0, -1.25, 1.25), hyp2f1(2.5, -1.5, 0.5, 1.25))
",
        "-2.0 -2.0\n416.0 3403776.0 1.1125\nnan nan\n",
    )
    .unwrap();
}

/// `hyp2f1` with a, b and c all negative whole numbers and x from 0.5 to 1, where Euler's form is
/// the one that keeps its digits (roadmap 1.9.2087, issue #2079): against exact fractions, the
/// first of which came out as 7.6e-14, and for every b ≥ a = c from −20 to −1, where the
/// function is (1 − x)⁻ᵇ.
#[test]
fn hyp2f1_of_negative_whole_numbers() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    print(hyp2f1(-15.0, -13.0, -15.0, 0.9341236461736626))
    print(hyp2f1(-14.0, -14.0, -25.0, 0.9982255188058277))
    print(hyp2f1(-20.0, -18.0, -31.0, 0.9375))
    worst = 0.0
    for c in range(1, 21):
        for b in range(1, c + 1):
            for x in [0.5, 0.75, 0.9375, 0.9990234375]:
                error = hyp2f1(-1.0 * c, -1.0 * b, -1.0 * c, x) / (1.0 - x) ** b - 1.0
                worst += 0.0 if abs(error) < 1e-13 else 1.0
    print(worst)
";
    let expected = [
        (4.400_319_343_489_503_5e-16, 1e-13),
        (4.812_131_381_544_7e-13, 1e-13),
        (3.766_876_572_273_401e-12, 1e-13),
        (0.0, 0.0),
    ];
    matches("special-hyp2f1-whole", program, &expected)
}

/// `hyp2f1` with a or b and c tiny and x near 1 (roadmap 1.9.2088, issue #2080): 1 + e/b, which
/// is (c − a)/b, was formed from a rounded e, 2e-6 off in the first; and the logarithms of two such
/// factors whose product is near 1 cancelled, 1e-11 off in the last two. The values are mpmath's.
#[test]
fn hyp2f1_of_tiny_parameters() -> io::Result<()> {
    let program = "\
from special import hyp2f1


def main():
    tiny = -5.842885290067782e-15
    print(hyp2f1(1.4013840362390387e-15, 0.0008930619749552935, tiny, 0.9994265580399286))
    tiny = -4.0365812564969423e-16
    print(hyp2f1(-1.1123280454474431e-13, -0.0008108535831278132, tiny, 0.9998216691021209))
    tiny = 9.975395079184333e-12
    print(hyp2f1(-2.3158647077548723e-05, -2.3102500363382645e-08, tiny, 0.9902007188520002))
    tiny = 2.805817235942755e-16
    print(hyp2f1(-7.053456154589801e-06, 2.5739037652963977e-05, tiny, 0.9741535987997697))
";
    let expected = [
        (0.998_395_932_023_586_1, 1e-13),
        (-0.921_974_141_719_909_8, 1e-13),
        (1.248_068_956_555_714, 1e-13),
        (-2_365_409.317_545_074_5, 1e-13),
    ];
    matches("special-hyp2f1-tiny", program, &expected)
}
