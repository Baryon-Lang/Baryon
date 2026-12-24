//! The smooth curves of `SciPy`'s user guide, against `SciPy` 1.18.1, as `scipy.rs` does it.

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
