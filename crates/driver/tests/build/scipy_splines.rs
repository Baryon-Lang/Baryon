//! The smooth curves and surfaces of `SciPy`'s user guide, against `SciPy` 1.18.1, as `scipy.rs` does it.

use super::examples::prints;
use super::scipy::{matches_scipy, page_example_runs};
use std::io;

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
