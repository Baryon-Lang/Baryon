//! What `SciPy`'s user guide uses, against `SciPy` 1.18.1. Each `tests/fixtures/scipy/<name>.byn`
//! is a Python program too: `record.py` ran it with `SciPy` and wrote `<name>.txt`, the output it
//! must have here.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The words of a printed line, with the brackets and commas of tuples and arrays dropped.
fn words(line: &str) -> Vec<&str> {
    line.split(|letter: char| letter.is_whitespace() || "[](),".contains(letter))
        .filter(|word| !word.is_empty())
        .collect()
}

/// Builds and runs `program` and compares its lines with `expected`: the same words, and each
/// number within `bound` of `SciPy`'s as a part of it.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
///
/// # Panics
///
/// When a line differs by more than that.
fn matches_scipy(name: &str, program: &str, expected: &str, bound: f64) -> io::Result<()> {
    let directory = package(&format!("scipy-{name}"), &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        let (mine, theirs) = (words(got), words(want));
        assert_eq!(mine.len(), theirs.len(), "{got}\nSciPy: {want}");
        for (word, wanted) in mine.iter().zip(theirs) {
            let close = match (word.parse::<f64>(), wanted.parse::<f64>()) {
                (Ok(one), Ok(other)) => (one - other).abs() <= bound * other.abs(),
                _ => false,
            };
            assert!(*word == wanted || close, "{got}\nSciPy: {want}");
        }
    }
    Ok(())
}

/// Every method of the twelve distributions of `stats`, called on the class and on fixed
/// parameters, with numbers and arrays, far out in the tails and with parameters out of range.
#[test]
fn distributions_match_scipy() -> io::Result<()> {
    matches_scipy(
        "distributions",
        include_str!("../fixtures/scipy/distributions.byn"),
        include_str!("../fixtures/scipy/distributions.txt"),
        1e-12,
    )
}

/// `ppf` and `isf` of the two discrete distributions end past 2**53, where whole numbers are more
/// than 1 apart, and give NaN for an infinite mean. `SciPy` gives NaN for the first line's first
/// two numbers and the second line's; Baryon finds them.
#[test]
fn discrete_inverses_end_for_huge_parameters() -> io::Result<()> {
    matches_scipy(
        "huge-discrete",
        r"
from math import inf

from stats import binom, poisson


def main():
    print(poisson.ppf(0.5, 1.0e17), poisson.isf(0.5, 1.0e17), poisson.ppf(0.999, 1.0e19))
    print(binom.ppf(0.5, 10 ** 18, 0.5), binom.isf(0.5, 10 ** 18, 0.5))
    print(poisson.ppf(0.5, inf), poisson.isf(0.5, inf), poisson.ppf(0.0, inf))
    print(poisson.ppf(1.0, inf), poisson.isf(0.999, 1.0e12), binom.ppf(0.25, 2 ** 60, 0.5))
",
        "1e+17 1e+17 1.0000000009772171e+19\n\
         5e+17 5e+17\n\
         nan nan -1.0\n\
         inf 999996909769.0 5.764607519413095e+17\n",
        1e-12,
    )
}
