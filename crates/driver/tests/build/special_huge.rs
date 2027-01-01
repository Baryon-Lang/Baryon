//! `special` at huge arguments (issues #849 and #850, roadmap 1.9.180 and 1.9.181): each call
//! panicked with "the value does not fit in `i64`", from an `int` or `floor` of an argument past
//! 2⁶³, or ran for hours, stepping a recurrence once per unit of an argument. Each now returns
//! at once, with `SciPy` 1.18's value where `SciPy` has one, NaN where `SciPy` gives NaN or
//! does not return, and the limit where the function has under- or overflowed: J, Y, I and K at
//! an order far above the argument. A recurrence longer than 2²⁴ steps gives NaN.

use super::examples::prints;

/// The calls, one group a line. The whole program runs in milliseconds.
const PROGRAM: &str = r"
from math import inf
from special import betaincinv, betainccinv, bdtri, fdtri, hyp0f1, hyp1f1, hyp2f1, hyperu
from special import iv, ive, jv, kv, kve, mathieu_a, mathieu_b, mathieu_cem, mathieu_even_coef
from special import yv


def main():
    print(hyp0f1(-1e19, 1.0), hyp0f1(-1e300, 1.0), hyp0f1(1e19, 1e30))
    print(hyp1f1(1e19, 0.5, -1.5), hyp1f1(-1e19, -1.5, 30.0), hyp1f1(1e300, 0.5, -1.5))
    print(hyp1f1(-0.5, -1e19 - 0.5, 1.5), hyp1f1(-0.5, 0.7, 1e19))
    print(hyp2f1(1e19, -1.5, 30.0, 0.5), hyp2f1(-1e19, -3.0, 1.0, 10.0))
    print(hyperu(-1e19, -1.5, 30.0), hyperu(-8.1, 1e300, 171.0), hyperu(1e300, -0.002, 85.0))
    print(hyperu(0.044, 2.0**53, 0.44), hyperu(2.0**53, 0.7, 0.08), hyperu(1e19, 0.0, 0.3))
    print(jv(1e19, 5.0), yv(1e19, 5.0), jv(3e7, 2e7), jv(3e7, 2.9e7))
    print(iv(2.0**53, 28.8), kv(1e15, 19.5), ive(1e12, 3.0), kve(1e12, 3.0), iv(1e9, 1e9))
    print(mathieu_a(1e19, 1.0), mathieu_b(3.0, 1e300), mathieu_cem(2.0, 1e300, 10.0))
    try:
        print(mathieu_even_coef(2.0, 1e10))
    except ValueError as error:
        print(error.message)
    print(bdtri(2.5, inf, 0.3), betainccinv(2.5, inf, 0.3), betaincinv(2.5, inf, 0.3))
    print(fdtri(2.5, inf, 0.3), fdtri(2.5, 5e-324, 0.3))
";

/// What [`PROGRAM`] prints. `SciPy` prints the same, except: `hyp1f1(-0.5, 0.7, 1e19)` does
/// not return there; `jv(1e19, 5.0)`, `yv(1e19, 5.0)`, `kv(1e15, 19.5)`, `ive(1e12, 3.0)` and
/// `kve(1e12, 3.0)` are NaN there and their limits here, as are `hyp0f1(1e19, 1e30)` and the
/// three zeros of `hyperu`; and `mathieu_even_coef(2.0, 1e10)`
/// tries to allocate 3.7e12 coefficients there.
const OUTPUT: &str = "\
nan nan inf
nan nan nan
inf -inf
nan 1.6666666666666667e+59
nan nan 0.0
nan 0.0 0.0
0.0 -inf 0.0 0.0
0.0 inf 0.0 inf inf
nan nan (nan, nan)
q is too large: the coefficients would number more than 2**24
nan nan nan
nan nan
";

/// No call panics or runs long, and each prints the value [`OUTPUT`] lists.
#[test]
fn huge_arguments_return_at_once() {
    prints("special-huge", PROGRAM.trim_start(), OUTPUT).unwrap();
}
