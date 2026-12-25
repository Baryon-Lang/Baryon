//! NaN, infinities and wrong parameters given to the `SciPy` modules, issues #3100 and #3101,
//! against `SciPy` 1.18.1, as `scipy.rs` does it, and tables of large counts.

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

/// `fisher_exact` of counts up to 4,000 million, where adding every table with the same sums would
/// take minutes. The p-values are from sums at 40 digits (mpmath 1.4). The fourth table is too
/// unlikely for an `f64`.
#[test]
fn fisher_exact_takes_large_counts() -> io::Result<()> {
    let directory = package("fisher-large-counts", &[("main.byn", LARGE_COUNTS)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert_eq!(stderr(&run), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "0.1709873155 0.0854966295 0.9145604215\n\
         0.0094647229 0.0047353211 0.9952805558\n\
         0.4966727590 0.4080437855 0.8072688429\n\
         0.0000000000 1.0000000000 0.0000000000\n\
         1.0000000000 0.5001261566 0.5001261566\n\
         1.0000000000 0.7500001250 0.7500001250\n"
    );
    Ok(())
}

/// Prints the three p-values of six tables.
const LARGE_COUNTS: &str = r#"from stats import fisher_exact


def main():
    tables = [
        [30000000, 30010000, 30005000, 30000000],
        [3000000, 3009000, 3000000, 3000000],
        [20, 3, 9000000, 1000000],
        [3000000000, 5, 7, 4000000000],
        [10000000, 10000000, 10000000, 10000000],
        [1, 1, 1000000, 1000000],
    ]
    for counts in tables:
        table = Array([[counts[0], counts[1]], [counts[2], counts[3]]])
        both = fisher_exact(table).pvalue
        less = fisher_exact(table, alternative="less").pvalue
        greater = fisher_exact(table, alternative="greater").pvalue
        print(f"{both:.10f} {less:.10f} {greater:.10f}")
"#;
