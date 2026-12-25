//! The functions of `linalg` with `SciPy`'s names (roadmap 3.10.26), against `SciPy` 1.18.1:
//! `tests/fixtures/scipy/more_matrices.byn` is a Python program too, and `record.py` wrote what it
//! prints there.

use super::scipy::{matches_scipy, page_example_runs};
use super::{baryon_build, error_report, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Every function, on small and large, square, tall, wide and singular matrices. What depends on
/// the choice of singular vectors is compared by the space they span.
#[test]
fn matrices_match_scipy() -> io::Result<()> {
    matches_scipy(
        "more-matrices",
        include_str!("../fixtures/scipy/more_matrices.byn"),
        include_str!("../fixtures/scipy/more_matrices.txt"),
        1e-12,
    )
}

/// The program of the page prints what the page shows.
#[test]
fn the_factors_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "matrix-factors-page",
        include_str!("../../../../docs/reference/matrix-factors.md"),
    )
}

/// Each case of [`PROGRAM`] stops with its message, and the last two raise `LinAlgError`.
#[test]
fn matrices_that_do_not_fit_stop_the_program() {
    let directory = package("matrix-factors-refused", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = |case: usize| {
        Command::new(&executable)
            .arg(case.to_string())
            .output()
            .unwrap()
    };
    for (case, message) in REFUSED.iter().enumerate() {
        let run = run(case);
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
    for (index, message) in RAISED.iter().enumerate() {
        let case = REFUSED.len() + index;
        let run = run(case);
        assert_eq!(run.status.code(), Some(1), "{case}");
        let report = error_report(&run);
        assert!(report.contains(message), "{case}: {report}");
    }
}

/// The message of each case of [`PROGRAM`] that panics, counted from 0.
const REFUSED: [&str; 9] = [
    "shapes of a and b are incompatible",
    "expected square matrix",
    "trans must be 'N', 'T', 'C', 0, 1 or 2",
    "trans must be 'N', 'T', 'C', 0, 1 or 2",
    "incompatible dimensions of the factor and b",
    "The length of `a` along the last axis must be at least 2.",
    "The first coefficient of `a` must not be zero.",
    "n must be a positive integer, and n must be a power of 2",
    "`side` must be either 'right' or 'left'",
];

/// What the error of each case after those says.
const RAISED: [&str; 2] = [
    "LinAlgError: singular matrix: resolution failed at diagonal 1",
    "LinAlgError",
];

/// Calls a function with a matrix it cannot use, chosen by the program's argument.
const PROGRAM: &str = r#"import sys

from linalg import LinAlgError, cho_factor, cho_solve, companion, hadamard, polar
from linalg import solve_triangular


def main() -> Raises[None, LinAlgError | ValueError]:
    case = int(sys.argv[1])
    a = Array([[1.0, 2.0], [2.0, 9.0]])
    b = Array([1.0, 2.0, 3.0])
    if case == 0:
        print(solve_triangular(a, b))
    elif case == 1:
        print(solve_triangular(Array([[1.0, 2.0]]), Array([1.0])))
    elif case == 2:
        print(solve_triangular(a, Array([1.0, 2.0]), 3))
    elif case == 3:
        print(solve_triangular(a, Array([1.0, 2.0]), "X"))
    elif case == 4:
        print(cho_solve(cho_factor(a), b))
    elif case == 5:
        print(companion(Array([1.0])))
    elif case == 6:
        print(companion(Array([0.0, 1.0])))
    elif case == 7:
        print(hadamard(6))
    elif case == 8:
        print(polar(a, "up")[0])
    elif case == 9:
        print(solve_triangular(Array([[1.0, 2.0], [0.0, 0.0]]), Array([1.0, 2.0])))
    else:
        print(cho_factor(Array([[1.0, 2.0], [2.0, 1.0]]))[0])
"#;
