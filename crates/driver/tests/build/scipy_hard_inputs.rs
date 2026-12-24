//! NaN, infinities and wrong parameters given to the `SciPy` modules, issues #3100 and #3101,
//! against `SciPy` 1.18.1, as `scipy.rs` does it.

use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Filters, averages, distributions, distances and places far outside give `SciPy`'s answers.
#[test]
fn hard_inputs_match_scipy() -> io::Result<()> {
    matches_scipy(
        "hard-inputs",
        include_str!("../fixtures/scipy/hard_inputs.byn"),
        include_str!("../fixtures/scipy/hard_inputs.txt"),
        1e-11,
    )
}

/// An elliptic filter whose stopband is no lower than its ripple never came to an end, and a
/// division by a polynomial that starts with 0 gave infinities. Both stop with the reason; the
/// calls beside them, which are right, give their answers.
#[test]
fn filters_that_cannot_be_are_refused() -> io::Result<()> {
    let directory = package("signal-refused-values", &[("main.byn", REFUSING)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let order = "stopband attenuation (rs) must be above the passband ripple (rp)";
    for (case, message) in [
        ("below", order),
        ("equal", order),
        ("nothing", order),
        (
            "deconvolve",
            "the first coefficient of divisor must not be 0",
        ),
    ] {
        let run = Command::new(&executable).arg(case).output()?;
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
    let run = Command::new(&executable).arg("none").output()?;
    assert_eq!(stderr(&run), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "[ 0.33551  -0.058898 -0.058898  0.33551 ]\n[] [1. 2.]\n[2.] [0. 1.]\n"
    );
    Ok(())
}

/// Designs one filter or divides two polynomials, by the program's argument.
const REFUSING: &str = r#"import sys

from signal import deconvolve, ellip


def main():
    case = sys.argv[1].copy()
    if case == "below":
        print(ellip(3, 40.0, 1.0, 0.3))
    elif case == "equal":
        print(ellip(3, 1.0, 1.0, 0.3))
    elif case == "nothing":
        print(ellip(2, 1.0, 0.0, 0.3))
    elif case == "deconvolve":
        print(deconvolve(Array([1.0, 2.0]), Array([0.0, 1.0])))
    else:
        b, _ = ellip(3, 3.0, 3.1, 0.3)
        print(b.round(6))
        quotient, remainder = deconvolve(Array([1.0, 2.0]), Array([0.0, 1.0, 1.0]))
        print(quotient, remainder)
        quotient, remainder = deconvolve(Array([2.0, 2.0]), Array([1.0, 0.5]))
        print(quotient, remainder)
"#;
