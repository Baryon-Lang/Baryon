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
