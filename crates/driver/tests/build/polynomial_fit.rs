//! `Array.polyfit` and `Array.polyval` (roadmap 3.20.8), built and run against the numbers `NumPy`
//! 2.5.5 gives for the same points.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// A cubic, a weighted line, the mean as degree 0, and a parabola through years near 2000, whose
/// powers differ by 10⁶: each coefficient is `NumPy`'s to 1e-12 of its size (1e-9 for the years,
/// where rounding counts 10⁴ times as much). A NaN among the measured values gives NaN.
#[test]
fn polyfit_matches_numpy() {
    let program = "\
from linalg import LinAlgError
from math import isnan, nan, sin


def close(found: Array[f64, 1], known: list[f64], bound: f64 = 1e-12) -> bool:
    return abs(found / Array(known) - 1.0).max() <= bound


def main() -> Raises[None, LinAlgError]:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
    y = Array([0.0, 0.8, 0.9, 0.1, -0.8, -1.0])
    cubic_known = [
        0.0870370370370368, -0.8134920634920608, 1.6931216931216873,
        -0.039682539682537765,
    ]
    print(close(Array.polyfit(x, y, 3), cubic_known))
    w = Array([1.0, 2.0, 1.0, 1.0, 4.0, 1.0])
    print(close(Array.polyfit(x, y, deg=1, w=w), [-0.44269662921348313, 1.0387640449438198]))
    print(abs(Array.polyfit(x, y, 0)[0]) < 1e-15, Array.polyfit(x[:1], y[1:2], 0))
    years = Array.linspace(2000.0, 2020.0, 101)
    years_known = [
        0.0035478404554122648, -14.245072868865394, 14298.881599733037,
    ]
    print(close(Array.polyfit(years, sin(years), 2), years_known, 1e-9))
    y[2] = nan
    print(isnan(Array.polyfit(x, y, 1)))
    try:
        Array.polyfit(y, x, 1)
    except LinAlgError as error:
        print(error.message)
    try:
        Array.polyfit(x * 1e200, w, 2)
    except LinAlgError as error:
        print(error.message)
";
    prints(
        "polyfit",
        program,
        "True\n\
         True\n\
         True [0.8]\n\
         True\n\
         [ True  True]\n\
         SVD did not converge in Linear Least Squares\n\
         SVD did not converge in Linear Least Squares\n",
    )
    .unwrap();
}

/// Three points for a polynomial of degree 4, and a large `rcond`, leave coefficients unsettled:
/// each gives `NumPy`'s coefficients of least size, and the warning with `NumPy`'s text, shown
/// once for one place in the program, as Python shows it.
#[test]
fn polyfit_warns_of_points_that_settle_too_little() {
    let program = "\
from linalg import LinAlgError


def close(found: Array[f64, 1], known: list[f64]) -> bool:
    return abs(found - Array(known)).max() <= 1e-13


def main() -> Raises[None, LinAlgError]:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
    y = Array([0.0, 0.8, 0.9, 0.1, -0.8, -1.0])
    short_known = [
        -0.045841739956843826, -0.042999976630235776, 0.09989210958861428,
        0.7889496069984653, -6.409875621278547e-17,
    ]
    print(close(Array.polyfit(x[:3], y[:3], 4), short_known))
    cut_known = [
        -0.0014627694535669057, -0.005238331525973422, -0.011559165170018862,
        0.03497951614440334, 0.4546771314738948,
    ]
    print(close(Array.polyfit(x, y, 4, rcond=0.1), cut_known))
";
    prints_and_warns(
        "polyfit-poor",
        program,
        "True\nTrue\n",
        "RuntimeWarning: Polyfit may be poorly conditioned\n",
    )
    .unwrap();
}

/// The values of a polynomial at an array, at one number and at a whole number written in the
/// call have `numpy.polyval`'s bits; without coefficients it is 0 everywhere, as in `NumPy`.
#[test]
fn polyval_prints_what_numpy_prints() {
    let program = "\
def main():
    p = Array([0.1, -0.7, 1.3, 0.2])
    for value in Array.polyval(p, Array([-1.5, 0.3, 2.7, 1e200])):
        print(value, end=\" \")
    print(Array.polyval(p, 0.3), Array.polyval(p, 3), Array.polyval(p[:0], 3.0))
";
    prints(
        "polyval",
        program,
        "-3.6625 0.5297000000000001 0.5753000000000006 inf \
         0.5297000000000001 0.5000000000000009 0.0\n",
    )
    .unwrap();
}

/// The worked example in the reference's section builds and prints what the page says.
#[test]
fn the_reference_example_of_polyfit_runs() {
    let page = include_str!("../../../../docs/reference/array-functions.md");
    let section = &page[page.find("## Fitting a polynomial").unwrap()..];
    let block = |fence: &str, index: usize| {
        let opened = section.split(fence).nth(index).unwrap();
        opened.split("```").next().unwrap()
    };
    prints(
        "polyfit-example",
        block("```python\n", 2),
        block("```text\n", 1),
    )
    .unwrap();
}

/// Points, weights and a degree that do not fit each panic with the text of `NumPy`'s error.
#[test]
fn polyfit_panics_on_points_that_do_not_fit() {
    for (name, call, message) in [
        ("degree", "x, x, -1", "expected deg >= 0"),
        ("none", "x[:0], x[:0], 1", "expected non-empty vector for x"),
        (
            "lengths",
            "x, x[1:], 1",
            "expected x and y to have same length",
        ),
        (
            "weights",
            "x, x, 1, w=x[1:]",
            "expected w and y to have the same length",
        ),
    ] {
        let program = format!(
            "from linalg import LinAlgError\n\n\n\
             def main() -> Raises[None, LinAlgError]:\n    \
             x = Array([1.0, 2.0, 3.0])\n    print(Array.polyfit({call}))\n"
        );
        let directory = package(&format!("polyfit-{name}"), &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(ran.status.code(), Some(101));
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}
