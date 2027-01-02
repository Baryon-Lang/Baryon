//! `Polynomial` of the `interpolate` module (roadmap 1.14.84), against `NumPy` 2.5.3:
//! `tests/fixtures/scipy/polynomials.byn` is a Python program too, and `record.py` wrote what it
//! prints there.

use super::scipy::{matches_scipy, page_example_runs};
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Arithmetic, derivatives, integrals, compositions, values at numbers and arrays, fits, roots and
/// the printed form.
#[test]
fn polynomials_match_numpy() -> io::Result<()> {
    matches_scipy(
        "polynomials",
        include_str!("../fixtures/scipy/polynomials.byn"),
        include_str!("../fixtures/scipy/polynomials.txt"),
        1e-13,
    )
}

/// The programs of the reference page print what it shows.
#[test]
fn the_page_of_polynomials_runs() -> io::Result<()> {
    page_example_runs(
        "polynomials-as-objects",
        include_str!("../../../../docs/reference/polynomials.md"),
    )
}

/// Each case of [`PROGRAM`] stops with its message.
#[test]
fn polynomials_that_do_not_fit_stop_the_program() -> io::Result<()> {
    let directory = package("polynomials-refused", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in REFUSED.iter().enumerate() {
        let run = Command::new(&executable).arg(case.to_string()).output()?;
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
    Ok(())
}

/// The message of each case of [`PROGRAM`], counted from 0.
const REFUSED: [&str; 7] = [
    "Domains differ",
    "Windows differ",
    "division of a polynomial by zero",
    "Coefficient array is empty",
    "Power must be a non-negative integer.",
    "The order of derivation must be non-negative",
    "The order of integration must be non-negative",
];

/// Asks for a polynomial that cannot be, chosen by the program's argument.
const PROGRAM: &str = r"import sys

from interpolate import Polynomial


def main() -> Raises[None, ValueError]:
    case = int(sys.argv[1])
    p = Polynomial([1, 2])
    if case == 0:
        print(p + Polynomial([1, 2], domain=(0, 1)))
    elif case == 1:
        print(p * Polynomial([1, 2], window=(0, 1)))
    elif case == 2:
        print(p // Polynomial([0, 0]))
    elif case == 3:
        print(Polynomial(Array.zeros(0)))
    elif case == 4:
        print(p ** -1)
    elif case == 5:
        print(p.deriv(-1))
    else:
        print(p.integ(-1))
";
