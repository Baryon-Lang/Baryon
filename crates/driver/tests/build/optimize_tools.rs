//! TOMS 748, fixed points, forward differences and isotonic regression, of the `optimize` module
//! (roadmap 3.20.21), against `SciPy` 1.18.1: `tests/fixtures/scipy/roots_and_slopes.byn` is a
//! Python program too, and `record.py` wrote what it prints there.

use super::scipy::{matches_scipy, page_example_runs};
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Roots of every order, jumps and roots next to an end with the counts of steps and calls, fixed
/// points of numbers and arrays, gradients and Jacobians, and fits up and down with weights: every
/// bit is `SciPy`'s.
#[test]
fn roots_and_slopes_match_scipy() -> io::Result<()> {
    matches_scipy(
        "roots-and-slopes",
        include_str!("../fixtures/scipy/roots_and_slopes.byn"),
        include_str!("../fixtures/scipy/roots_and_slopes.txt"),
        1e-12,
    )
}

/// The program of the page prints what the page shows.
#[test]
fn the_tools_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "optimize-tools-page",
        include_str!("../../../../docs/reference/optimize-tools.md"),
    )
}

/// Each case of [`PROGRAM`] stops with its message.
#[test]
fn arguments_no_search_can_use_stop_the_program() {
    let directory = package("optimize-tools-refused", &[("main.byn", PROGRAM)]).unwrap();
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
const REFUSED: [&str; 6] = [
    "a and b are not an interval [2.0, 1.0]",
    "k too small (0 < 1)",
    "`method` must be \"del2\" or \"iteration\", not \"newton\"",
    "`epsilon` must be one number or as long as `xk`",
    "Weights w must be strictly positive.",
    "Input arrays y and w must have one dimension of equal length.",
];

/// Calls a function with arguments it cannot use, chosen by the program's argument.
const PROGRAM: &str = r#"import sys

from optimize import approx_fprime, fixed_point, isotonic_regression, toms748


def line(x: f64) -> f64:
    return x - 1.5


def total(x: Array[f64, 1]) -> f64:
    return x.sum()


def main() -> Raises[None, ValueError | RuntimeError]:
    case = int(sys.argv[1])
    y = Array([1.0, 2.0])
    if case == 0:
        print(toms748(line, 2.0, 1.0))
    elif case == 1:
        print(toms748(line, 1.0, 2.0, k=0))
    elif case == 2:
        print(fixed_point(line, 1.0, method="newton"))
    elif case == 3:
        print(approx_fprime(y, total, Array([1e-8])))
    elif case == 4:
        print(isotonic_regression(y, weights=Array([1.0, 0.0])).x)
    else:
        print(isotonic_regression(y, weights=Array([1.0])).x)
"#;
