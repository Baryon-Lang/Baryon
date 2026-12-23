//! `interpolate`'s `RBFInterpolator` (roadmap 3.21.8), built and run against `SciPy` 1.18's:
//! every kernel, five degrees, with and without smoothing, in two and three dimensions.
//! `fixtures/rbf/record.py` records `SciPy`'s values.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// How far a value may be from `SciPy`'s, relative to it or to 1. `SciPy` solves the same system
/// by another factorization, so the two differ by rounding times the system's condition number;
/// the most seen is 2e-12.
const BOUND: f64 = 1e-11;

/// Builds and runs `program` and gives what it prints and what it reports.
fn run(name: &str, program: &str) -> io::Result<(String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (built, binary) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&binary).output()?;
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    Ok((printed, panic_report(&ran)))
}

/// Every value is `SciPy`'s within [`BOUND`].
#[test]
fn surfaces_match_scipy() -> io::Result<()> {
    let program = include_str!("../fixtures/rbf/surfaces.byn");
    let (printed, _) = run("rbf-surfaces", program)?;
    let recorded = include_str!("../fixtures/rbf/surfaces.txt");
    assert_eq!(printed.lines().count(), recorded.lines().count());
    for (line, (ours, theirs)) in printed.lines().zip(recorded.lines()).enumerate() {
        let parse = |text: &str| text.parse::<f64>().unwrap_or(f64::NAN);
        let (value, expected) = (parse(ours), parse(theirs));
        assert!(
            (value - expected).abs() <= BOUND * expected.abs().max(1.0),
            "line {line}: {ours}, and SciPy gives {theirs}"
        );
    }
    Ok(())
}

/// A repeated point and points on one line raise `LinAlgError`, and a single point and none at
/// all work as in `SciPy`; too few points for the degree panic with its message.
#[test]
fn input_that_does_not_fit_is_refused() -> io::Result<()> {
    let program = "\
from interpolate import RBFInterpolator
from linalg import LinAlgError


def fit(y: Array[f64, 2], d: Array[f64, 1], degree: int | None):
    try:
        rbf = RBFInterpolator(y, d, degree=degree)
        for value in rbf(Array([[2.0, 1.0]])):
            print(value)
    except LinAlgError as error:
        print(\"singular\")


def main():
    fit(Array([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.0, 1.0]]), Array([1.0, 2.0, 3.0, 4.0]), None)
    fit(Array([[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]]), Array([1.0, 2.0, 3.0]), None)
    fit(Array([[5.0, 5.0]]), Array([7.0]), 0)
    fit(Array([[0.0, 0.0], [1.0, 0.0]]), Array([1.0, 2.0]), None)
";
    let (printed, panicked) = run("rbf-refused", program)?;
    assert_eq!(printed, "singular\nsingular\n7.0\n");
    let message = "data points are required when `degree` is";
    assert!(panicked.contains(message), "{panicked}");
    Ok(())
}

/// The reference page's example prints what the page says.
#[test]
fn the_reference_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/scattered-interpolation.md");
    let block = |fence: &str| {
        let after = page.split(fence).nth(1).unwrap_or_default();
        after.split("```").next().unwrap_or_default()
    };
    prints("rbf-example", block("```python\n"), block("```text\n"))
}
