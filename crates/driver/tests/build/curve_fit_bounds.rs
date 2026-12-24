//! `optimize.curve_fit` with `bounds=` (roadmap 3.20.17), against `SciPy` 1.18.1: the parameters and
//! covariances of `tests/fixtures/scipy/bounded_fits.byn`, the errors and the panics.

use super::examples::prints;
use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Fits that end on a bound and between them, with one bound for every parameter, without a
/// first guess, with `sigma` and with a loss; three points for three parameters leave the
/// covariance unknown.
#[test]
fn bounded_fits_match_scipy() -> io::Result<()> {
    matches_scipy(
        "bounded-fits",
        include_str!("../fixtures/scipy/bounded_fits.byn"),
        include_str!("../fixtures/scipy/bounded_fits.txt"),
        1e-6,
    )
}

/// `bounds=` with models written as `f(x, a, b)`, of one to six parameters, with and without a first
/// guess and `sigma`. `exp` and `sin` differ from `NumPy`'s in the last bit.
#[test]
fn bounded_models_of_separate_parameters_match_scipy() -> io::Result<()> {
    matches_scipy(
        "bounded-models",
        include_str!("../fixtures/scipy/bounded_models.byn"),
        include_str!("../fixtures/scipy/bounded_models.txt"),
        1e-4,
    )
}

/// Too few calls and a model that is not finite at the start raise, with `SciPy`'s messages.
#[test]
fn a_bounded_fit_that_fails_raises() -> io::Result<()> {
    let program = "\
from math import log
from optimize import curve_fit


def curve(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return log(p[0]) * x


def main():
    x = Array([1.0, 2.0, 3.0])
    try:
        curve_fit(curve, x, 2.0 * x, bounds=(Array([1.0]), Array([90.0])), max_nfev=1)
    except RuntimeError as error:
        print(error.message)
    except ValueError:
        print(\"wrong\")
    try:
        curve_fit(curve, x, x, Array([-1.0]), bounds=(Array([-2.0]), Array([2.0])))
    except RuntimeError:
        print(\"wrong\")
    except ValueError as error:
        print(error.message)
";
    let expected = "Optimal parameters not found: The maximum number of function evaluations is \
                    exceeded.\nResiduals are not finite in the initial point.\n";
    prints("curve-fit-bounds-raises", program, expected)
}

/// Arguments no fit can use, and the message each stops with.
const REFUSED: [(&str, &str); 6] = [
    (
        "x, y, Array([5.0]), bounds=(low, high)",
        "Initial guess is outside of provided bounds",
    ),
    (
        "x, y, bounds=(high, low)",
        "Each lower bound must be strictly less than each upper bound.",
    ),
    (
        "x, y / 0.0, bounds=(low, high)",
        "array must not contain infs or NaNs",
    ),
    (
        "x, y, None, low, bounds=(low, high)",
        "`sigma` has incorrect shape.",
    ),
    (
        "x, y, bounds=(low, high), max_nfev=0",
        "`max_nfev` must be None or positive integer.",
    ),
    (
        "x, y[:2].copy(), bounds=(low, high)",
        "array lengths differ in dimension 0: 2 and 3",
    ),
];

/// Each call of [`REFUSED`] stops its program with its message.
#[test]
fn unusable_bounds_and_data_panic() -> io::Result<()> {
    let mut wrong = Vec::new();
    for (index, (arguments, message)) in REFUSED.iter().enumerate() {
        let program = format!(
            "from optimize import curve_fit\n\n\n\
             def line(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:\n    \
             return p[0] * x\n\n\n\
             def main() -> Raises[None, RuntimeError | ValueError]:\n    \
             x, y = Array([1.0, 2.0, 3.0]), Array([2.0, 4.0, 6.0])\n    \
             low, high = Array([0.0]), Array([3.0])\n    \
             curve_fit(line, {arguments})\n"
        );
        let name = format!("curve-fit-bounds-refused-{index}");
        let directory = package(&name, &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output()?;
        let report = panic_report(&run);
        if !report.contains(message) {
            wrong.push(format!("{arguments}: {report}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// The example of the reference page prints what its comment says.
#[test]
fn the_page_s_bounded_fit_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/optimize.md");
    let (_, section) = page.split_once("### With bounds").unwrap();
    let (_, program) = section.split_once("```python\n").unwrap();
    let (program, _) = program.split_once("```").unwrap();
    prints("curve-fit-bounds-page", program, "[2.5523 2.1444 0.5   ]\n")
}
