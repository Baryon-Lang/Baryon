//! Integrals in many dimensions, `integrate.qmc_quad` (roadmap 3.19.17): `SciPy` 1.18.1's from a
//! seed, and what differs from it.

use super::examples::prints;
use super::scipy::{matches_scipy, page_example_runs};
use std::io;

/// Integrals over the points of each class, with mixing and without, after a skip, with bounds the
/// wrong way around and as logarithms.
#[test]
fn integrals_match_scipy() -> io::Result<()> {
    matches_scipy(
        "qmc-quad",
        include_str!("../fixtures/scipy/qmc_quad.byn"),
        include_str!("../fixtures/scipy/qmc_quad.txt"),
        1e-13,
    )
}

/// A function of one point gives the integral of the same function of many points. The points
/// handed in stay where they are, a single estimate has no error, and points from no seed are good
/// ones too.
#[test]
fn a_function_of_one_point_and_points_that_stay() -> io::Result<()> {
    prints(
        "qmc-quad-one-point",
        r"
from integrate import qmc_quad
from math import isnan
from stats.qmc import Sobol


def one(x: Array[f64, 1]) -> f64:
    return x[0] * x[1]


def many(x: Array[f64, 2]) -> Array[f64, 1]:
    return x[0] * x[1]


def main() -> Raises[None, ValueError]:
    a, b = Array.zeros(2), Array.fill(2, 2.0)
    points = Sobol(2, rng=4)
    first = qmc_quad(one, a, b, qrng=points, n_points=64)
    again = qmc_quad(many, a, b, qrng=points, n_points=64)
    print(first.integral == again.integral, first.standard_error == again.standard_error)
    print(points.num_generated)
    single = qmc_quad(one, a, b, n_estimates=1)
    print(isnan(single.standard_error), abs(single.integral - 4.0) < 0.1)
",
        "True True\n0\nTrue True\n",
    )
}

/// Arguments that give no integral raise `ValueError`, and so does the logarithm of a negative one.
#[test]
fn wrong_arguments_raise() -> io::Result<()> {
    prints(
        "qmc-quad-refusals",
        r#"
from integrate import qmc_quad
from stats.qmc import Halton


def level(x: Array[f64, 1]) -> f64:
    return 1.0


def main():
    low, high = Array.zeros(2), Array.ones(2)
    for case in range(5):
        try:
            if case == 0:
                qmc_quad(level, low, Array.ones(3))
            elif case == 1:
                qmc_quad(level, low, high, qrng=Halton(3))
            elif case == 2:
                qmc_quad(level, low, high, n_points=0)
            elif case == 3:
                qmc_quad(level, low, high, n_estimates=0)
            else:
                qmc_quad(level, low, Array([1.0, -1.0]), log=True)
            print("no error")
        except ValueError as error:
            print(error)
"#,
        "`a` and `b` must have a bound for each dimension\n\
         `qrng` must have as many dimensions as `a`\n\
         `n_estimates` and `n_points` must be positive\n\
         `n_estimates` and `n_points` must be positive\n\
         the integral is negative, and has no logarithm: swap `a` and `b`\n",
    )
}

/// The example of the reference prints what the page says.
#[test]
fn the_reference_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/integration.md");
    let (_, section) = page.split_once("## `qmc_quad`").unwrap_or_default();
    let (section, _) = section.split_once("\n## ").unwrap_or_default();
    assert!(
        section.contains("```python\n"),
        "the section has no example"
    );
    page_example_runs("qmc-quad-page", section)
}
