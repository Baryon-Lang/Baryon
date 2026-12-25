//! Cubics through points with known slopes, and one polynomial through every point, of the
//! `interpolate` module (roadmap 3.21.14), against `SciPy` 1.18.1:
//! `tests/fixtures/scipy/through_points.byn` is a Python program too, and `record.py` wrote what it
//! prints there.

use super::scipy::{matches_scipy, page_example_runs};
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Values and derivatives inside and outside the points, repeated points, points and values added
/// later, and 400 points whose weights pass through numbers no `f64` holds.
#[test]
fn curves_through_points_match_scipy() -> io::Result<()> {
    matches_scipy(
        "through-points",
        include_str!("../fixtures/scipy/through_points.byn"),
        include_str!("../fixtures/scipy/through_points.txt"),
        2e-12,
    )
}

/// The derivatives of `pchip_interpolate` have `SciPy`'s bits, which come from the derivative's own
/// coefficients: evaluating the curve's derivative directly rounds these six differently.
#[test]
fn derivatives_of_pchip_interpolate_have_scipys_bits() -> io::Result<()> {
    matches_scipy("pchip-derivatives", SLOPES, SLOPES_IN_SCIPY, 0.0)
}

/// Slopes and curvatures of one curve, at a point and at an array of one.
const SLOPES: &str = r#"from interpolate import pchip_interpolate


def main():
    y = Array([1.7, 4.1, 1.7, -6.5, 4.5])
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    for der in [1, 2]:
        for at in [1.7, 3.3, 1.6]:
            print(pchip_interpolate(x, y, at, der), pchip_interpolate(x, y, Array([at]), der)[0])
"#;

/// What `SciPy` 1.18.1 gives for [`SLOPES`].
const SLOPES_IN_SCIPY: &str = "\
-3.2839245283018856 -3.2839245283018856
7.061999999999996 7.061999999999996
-3.0104150943396224 -3.0104150943396224
-2.4090566037735854 -2.4090566037735854
22.28 22.28
-3.0611320754716975 -3.0611320754716975
";

/// The program of the page prints what the page shows.
#[test]
fn the_polynomials_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "polynomials-page",
        include_str!("../../../../docs/reference/interpolation-polynomials.md"),
    )
}

/// Each case of [`PROGRAM`] stops with its message.
#[test]
fn points_that_do_not_fit_stop_the_program() {
    let directory = package("through-points-refused", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in REFUSED.iter().enumerate() {
        let run = Command::new(&executable)
            .arg(case.to_string())
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
}

/// The message of each case of [`PROGRAM`], counted from 0.
const REFUSED: [&str; 7] = [
    "The shapes of `y` and `dydx` must be identical.",
    "Elements of `xi` can't be equal.",
    "x and y arrays must be equal in length along interpolation axis.",
    "Interpolation points xi must be distinct.",
    "no values yet: give them to `set_yi`",
    "No update to yi provided!",
    "Interpolation points xi must be distinct.",
];

/// Builds an interpolator that cannot be, chosen by the program's argument.
const PROGRAM: &str = r"import sys

from interpolate import BarycentricInterpolator, CubicHermiteSpline, KroghInterpolator


def main() -> Raises[None, ValueError]:
    case = int(sys.argv[1])
    x = Array([0.0, 1.0, 2.0])
    back = Array([0.0, 1.0, 0.0])
    if case == 0:
        print(CubicHermiteSpline(x, x, x[:2])(0.5))
    elif case == 1:
        print(KroghInterpolator(back, x)(0.5))
    elif case == 2:
        print(BarycentricInterpolator(x, x[:2])(0.5))
    elif case == 3:
        print(BarycentricInterpolator(back, x)(0.5))
    elif case == 4:
        print(BarycentricInterpolator(x)(0.5))
    else:
        curve = BarycentricInterpolator(x, x)
        if case == 5:
            curve.add_xi(Array([3.0]))
        else:
            curve.add_xi(Array([1.0]), Array([3.0]))
";
