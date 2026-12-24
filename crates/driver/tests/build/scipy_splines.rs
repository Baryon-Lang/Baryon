//! The smooth curves and surfaces of `SciPy`'s user guide, against `SciPy` 1.18.1, as `scipy.rs` does it.

use super::examples::prints;
use super::scipy::{matches_scipy, page_example_runs};
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// `splprep` in two and three dimensions, the functions that read a `tck`, `make_splrep` with
/// `generate_knots`, and the zeros of piecewise polynomials.
#[test]
fn smooth_curves_match_scipy() -> io::Result<()> {
    matches_scipy(
        "smooth-curves",
        include_str!("../fixtures/scipy/smooth_curves.byn"),
        include_str!("../fixtures/scipy/smooth_curves.txt"),
        1e-11,
    )
}

/// A zero on a breakpoint comes once, and a stretch at the value gives its start and NaN.
#[test]
fn zeros_on_breakpoints_come_once() -> io::Result<()> {
    let program = "\
from interpolate import CubicSpline, PPoly


def main():
    t = Array([0.0, 0.4, 0.8, 1.2, 1.6, 2.0])
    height = Array([1.0, 3.2, 3.9, 3.0, 0.6, -3.4])
    print(CubicSpline(t, height).solve(3.0, extrapolate=False))
    print(PPoly(Array([[0.0, 1.0], [2.0, 2.0]]), Array([0.0, 1.0, 2.0])).solve(2.0))
";
    prints(
        "scipy-zeros-once",
        program,
        "[0.34913225 1.2       ]\n[ 0. nan  1.]\n",
    )
}

/// Too few knots for `s` give the closest spline on them, which `splrep(x, y, k=1, t=[3.0], task=-1)`
/// of `SciPy` gives too; a first coefficient of next to nothing hides no zero; and a value taken on
/// the last breakpoint is found there once, whatever rounding makes of it (roadmap 3.21.12).
#[test]
fn the_ends_of_fits_and_pieces_are_kept() -> io::Result<()> {
    let program = "\
from interpolate import PPoly, make_splrep
from random import Philox


def main():
    # One knot inside is not enough for `s`: the closest line on it, as `splrep` with that knot.
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
    y = Array([0.0, 0.8, 0.9, 0.1, -0.8, -1.0])
    print(make_splrep(x, y, k=1, s=0.01, nest=5).c)

    # Zeros near 1e200 are beyond what is looked for; the two others are found.
    tiny = PPoly(Array([[1e-200], [1.0], [0.0], [-1.0]]), Array([0.0, 2.0]))
    print(tiny.roots(), tiny.roots(extrapolate=False))

    # A value taken exactly on the last point is found there, once.
    generator = Philox(4)
    wrong = 0
    for _ in range(2000):
        c = Array.zeros((4, 1))
        for i in range(4):
            c[i, 0] = generator.uniform() - 0.5
        end = 1.1 + 3.0 * generator.uniform()
        piece = PPoly(c, Array([1.0, end]))
        near = 0
        for zero in piece.solve(piece(end), extrapolate=False):
            if abs(zero - end) < 1e-7:
                near += 1
        wrong += 0 if near == 1 else 1
    print(wrong)
";
    prints(
        "scipy-spline-ends",
        program,
        "[ 0.42894737  0.37368421 -1.19473684]\n[-1.  1.] [1.]\n0\n",
    )
}

/// Two points in a row at one place stop the program with `SciPy`'s message.
#[test]
fn a_curve_through_equal_points_is_refused() -> io::Result<()> {
    let program = "\
from interpolate import splprep


def main():
    splprep([Array([0.0, 1.0, 1.0, 2.0, 3.0]), Array([0.0, 1.0, 1.0, 0.0, 2.0])], s=0.0)
";
    let directory = package("scipy-equal-points", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert_eq!(run.status.code(), Some(101));
    let report = panic_report(&run);
    let expected = "panic: assertion failed: Error on input data\n";
    assert!(report.starts_with(expected), "{report}");
    Ok(())
}

/// The programs of the page on smooth curves print what the page shows.
#[test]
fn the_curves_page_s_examples_run() -> io::Result<()> {
    page_example_runs(
        "curves-page",
        include_str!("../../../../docs/reference/spline-curves.md"),
    )
}

/// `bisplrep` and `bisplev`, `SmoothBivariateSpline` and `LSQBivariateSpline`: points on a grid
/// and anywhere, with weights, other degrees, given knots and a corner without points.
#[test]
fn smooth_surfaces_match_scipy() -> io::Result<()> {
    matches_scipy(
        "smooth-surfaces",
        include_str!("../fixtures/scipy/smooth_surfaces.byn"),
        include_str!("../fixtures/scipy/smooth_surfaces.txt"),
        1e-11,
    )
}

/// `bisplrep` with whole knot vectors gives what `LSQBivariateSpline` gives with the inner knots,
/// which the fixture compares: `SciPy` 1.18.1 stops on `task=-1`.
#[test]
fn given_knots_are_the_least_squares_surface() -> io::Result<()> {
    let program = "\
from interpolate import LSQBivariateSpline, bisplrep


def main():
    i = Array.linspace(1.0, 100.0, 100)
    x = (i * 0.7548776662466927) % 1.0
    y = (i * 0.5698402909980532) % 1.0
    z = x * x * y
    fit = LSQBivariateSpline(x, y, z, Array([0.5]), Array([0.4]), bbox=[0.0, 1.0, 0.0, 1.0])
    tx, ty = fit.get_knots()
    tck = bisplrep(x, y, z, xb=0.0, xe=1.0, yb=0.0, ye=1.0, task=-1, tx=tx, ty=ty)
    print(len(tck[2]), abs(tck[2] - fit.get_coeffs()).max())
";
    prints("scipy-given-knots", program, "25 0.0\n")
}

/// The programs of the page on smooth surfaces print what the page shows.
#[test]
fn the_surfaces_page_s_examples_run() -> io::Result<()> {
    page_example_runs(
        "surfaces-page",
        include_str!("../../../../docs/reference/smooth-surfaces.md"),
    )
}
