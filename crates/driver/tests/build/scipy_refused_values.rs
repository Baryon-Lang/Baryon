//! Values `SciPy` refuses are refused here too, issue #2905: a NaN or an infinity in the numbers of
//! `linprog`, `milp` and `nnls`, and negative counts given to `odeint`. A comparison with NaN is
//! never true, so a program that took one passed over that limit and reported success.

use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Each case of [`PROGRAM`] stops with a panic that names the argument, and the same call with
/// numbers in place of the NaN gives its answer.
#[test]
fn values_that_are_no_numbers_panic() {
    let directory = package("scipy-refused-values", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in REFUSED {
        let run = Command::new(&executable).arg(case).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
    let run = Command::new(&executable).arg("none").output().unwrap();
    assert_eq!(stderr(&run), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "[4.0]\n[4.0]\n[2.0]\n"
    );
}

/// The value of [`PROGRAM`]'s argument that puts the NaN or the infinity in, and the message.
const REFUSED: [(&str, &str); 11] = [
    ("c", "`c` must not contain values inf or nan"),
    ("A_ub", "`A_ub` must not contain values inf or nan"),
    ("b_ub", "`b_ub` must not contain values inf or nan"),
    ("inf", "`b_ub` must not contain values inf or nan"),
    ("A_eq", "`A_eq` must not contain values inf or nan"),
    ("b_eq", "`b_eq` must not contain values inf or nan"),
    ("milp c", "`c` must not contain values inf or nan"),
    ("milp A", "`A` must not contain values inf or nan"),
    ("milp ub", "`ub` must not contain values nan"),
    ("nnls A", "array must not contain infs or NaNs"),
    ("nnls b", "array must not contain infs or NaNs"),
];

/// Solves one small program with each function, with a NaN or an infinity where its argument says.
const PROGRAM: &str = r#"import sys
from math import inf, nan

from optimize import LinearConstraint, linprog, milp, nnls


def put(name: str, value: f64) -> f64:
    """NaN if the program was started with `name`, otherwise `value`."""
    return nan if sys.argv[1] == name else value


def main() -> Raises[None, RuntimeError]:
    most = inf if sys.argv[1] == "inf" else put("b_ub", 4.0)
    line = linprog(
        Array([put("c", -1.0)]), Array([[put("A_ub", 1.0)]]), Array([most]),
        Array([[put("A_eq", 0.0)]]), Array([put("b_eq", 0.0)]), (Array([0.0]), Array([10.0])),
    )
    print(line.x)
    limit = LinearConstraint(
        Array([[put("milp A", 1.0)]]), Array([0.0]), Array([put("milp ub", 4.5)])
    )
    whole = milp(Array([put("milp c", -1.0)]), integrality=Array([1]), constraints=limit)
    print(whole.x)
    x, _ = nnls(Array([[put("nnls A", 1.0)]]), Array([put("nnls b", 2.0)]))
    print(x)
"#;

/// `odeint` raises `ValueError` for a negative count, which it took into its table of orders.
#[test]
fn negative_counts_of_odeint_raise() {
    let directory = package("odeint-refused-counts", &[("main.byn", COUNTS)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&run), "");
    let refused = "`mxstep`, `mxordn` and `mxords` must not be negative.\n";
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        format!("{}0.3679\n", refused.repeat(3))
    );
}

/// The program of [`negative_counts_of_odeint_raise`].
const COUNTS: &str = r#"from integrate import odeint


def decay(y: f64, t: f64) -> f64:
    """Falls at the rate of its size."""
    return -y


def show(mxstep: int, mxordn: int, mxords: int):
    """Prints the solution at 1, or why there is none."""
    try:
        y = odeint(
            decay, 1.0, Array([0.0, 1.0]), mxstep=mxstep, mxordn=mxordn, mxords=mxords
        )
        print(f"{y[1, 0]:.4f}")
    except ValueError as error:
        print(error.message)


def main():
    show(-1, 0, 0)
    show(0, -1, 0)
    show(0, 0, -1)
    show(0, 3, 2)
"#;
