//! Values `SciPy` refuses are refused here too, issue #2905: a NaN or an infinity in the numbers of
//! `linprog`, `milp` and `nnls`, and negative limits and rates of the wrong length given to
//! `odeint`. A comparison with NaN is never true, so a program that took one passed over that limit
//! and reported success. A sampling rate that is not above 0, second-order sections without six
//! columns, a negative tolerance and an unknown name are refused too, issue #3217.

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
    assert_eq!(String::from_utf8_lossy(&run.stdout), "[4.]\n[4.]\n[2.]\n");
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

/// `odeint` raises `ValueError` for a negative count, which it took into its table of orders, and
/// for a negative tolerance or step, which it ignored.
#[test]
fn negative_limits_of_odeint_raise() {
    let directory = package("odeint-refused-limits", &[("main.byn", LIMITS)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&run), "");
    let counts = "`mxstep`, `mxordn` and `mxords` must not be negative.\n".repeat(3);
    let tolerances = "`rtol` and `atol` must not be negative.\n".repeat(2);
    let steps = "`hmax` and `hmin` must not be negative.\n".repeat(2);
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        format!("{counts}{tolerances}{steps}0.3679\n")
    );
}

/// The program of [`negative_limits_of_odeint_raise`].
const LIMITS: &str = r#"from integrate import odeint


def decay(y: f64, t: f64) -> f64:
    """Falls at the rate of its size."""
    return -y


def show(counts: tuple[int, int, int], sizes: tuple[f64, f64, f64, f64]):
    """Prints the solution at 1, or why there is none."""
    mxstep, mxordn, mxords = counts
    rtol, atol, hmax, hmin = sizes
    try:
        y = odeint(
            decay, 1.0, Array([0.0, 1.0]), mxstep=mxstep, mxordn=mxordn, mxords=mxords, rtol=rtol,
            atol=atol, hmax=hmax, hmin=hmin,
        )
        print(f"{y[1, 0]:.4f}")
    except ValueError as error:
        print(error.message)


def main():
    show((-1, 0, 0), (1e-8, 1e-8, 0.0, 0.0))
    show((0, -1, 0), (1e-8, 1e-8, 0.0, 0.0))
    show((0, 0, -1), (1e-8, 1e-8, 0.0, 0.0))
    show((0, 0, 0), (-1e-8, 1e-8, 0.0, 0.0))
    show((0, 0, 0), (1e-8, -1e-8, 0.0, 0.0))
    show((0, 0, 0), (1e-8, 1e-8, -1.0, 0.0))
    show((0, 0, 0), (1e-8, 1e-8, 0.0, -1.0))
    show((0, 3, 2), (1e-8, 1e-8, 0.5, 1e-9))
"#;

/// A `func` that gives one rate too few or too many for `odeint` stops the program with `SciPy`'s
/// words. Too few left the last value at its start for ever.
#[test]
fn rates_of_the_wrong_length_panic() {
    let directory = package("odeint-refused-rates", &[("main.byn", RATES)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for count in ["1", "3"] {
        let run = Command::new(&executable).arg(count).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{count}");
        let report = panic_report(&run);
        let expected = format!(
            "panic: assertion failed: The size of the array returned by func ({count}) does not \
             match the size of y0 (2).\n"
        );
        assert!(report.starts_with(&expected), "{count}: {report}");
    }
    let run = Command::new(&executable).arg("2").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "[0. 0.]\n");
}

/// The program of [`rates_of_the_wrong_length_panic`]: as many rates as its argument says.
const RATES: &str = r#"import sys

from integrate import odeint


def still(y: Array[f64, 1], t: f64, count: int) -> Array[f64, 1]:
    """No change, in `count` numbers."""
    return Array.zeros(count)


def main() -> Raises[None, ValueError]:
    count = int(sys.argv[1])
    print(odeint(still, Array.zeros(2), Array([0.0, 1.0]), args=(count,))[1, :])
"#;

/// Each case of [`ARGUMENTS`] stops with a panic that says what the argument must be, and the
/// right calls give their answers.
#[test]
fn arguments_scipy_refuses_panic() {
    let directory = package("refused-arguments", &[("main.byn", ARGUMENTS)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let sections = "sos array must be shape (n_sections, 6)";
    for (case, message) in [
        ("csd", "Sampling frequency fs=0.0 must be positive!"),
        ("welch", "Sampling frequency fs=-2.0 must be positive!"),
        ("freqz_sos", sections),
        ("freqz_sos at", sections),
        ("sosfilt_zi", sections),
        ("sos2tf", sections),
        ("sos2zpk", sections),
        ("pinv", "atol and rtol values must be positive."),
        (
            "wilcoxon",
            "zero_method must be 'wilcox', 'pratt' or 'zsplit'",
        ),
    ] {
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
        "[0. 1. 2.]\n[0. 1. 2.]\n512\n1\n[[0. 0.]]\n[1. 0. 0.]\n1.0\n[[0.5]]\n0.25\n"
    );
}

/// Calls each function with one wrong argument where the program's argument names it.
const ARGUMENTS: &str = r#"import sys

from linalg import LinAlgError, pinv
from signal import csd, freqz_sos, sos2tf, sos2zpk, sosfilt_zi, welch
from stats import wilcoxon


def sections(name: str) -> Array[f64, 2]:
    """A section that changes nothing, with a seventh column if the program was started with
    `name`."""
    sos = Array.zeros((1, 7 if sys.argv[1] == name else 6))
    sos[0, 0] = 1.0
    sos[0, 3] = 1.0
    return sos


def main() -> Raises[None, LinAlgError]:
    asked = sys.argv[1].copy()
    x = Array([1.0, 2.0, 4.0, 3.0])
    print(csd(x, x, 0.0 if asked == "csd" else 4.0, nperseg=4)[0])
    print(welch(x, -2.0 if asked == "welch" else 4.0, nperseg=4)[0])
    print(len(freqz_sos(sections("freqz_sos"))[0]))
    print(len(freqz_sos(sections("freqz_sos at"), Array([1.0]))[0]))
    print(sosfilt_zi(sections("sosfilt_zi")))
    print(sos2tf(sections("sos2tf"))[0])
    print(sos2zpk(sections("sos2zpk"))[2])
    print(pinv(Array([[2.0]]), rtol=-1.0 if asked == "pinv" else 0.0))
    way = "no" if asked == "wilcoxon" else "pratt"
    print(wilcoxon(Array([1.0, 2.0, 3.0]), zero_method=way).pvalue)
"#;
