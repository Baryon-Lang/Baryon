//! `nan_policy=` in the tests of `stats` for ranks and for several samples (roadmap 3.23.14).

use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Seventeen functions with samples that hold NaNs, which give NaN by themselves and are left out
/// with "omit", a whole row of them in the tests of pairs, and `median_abs_deviation` of each
/// column and row of a matrix.
#[test]
fn missing_values_match_scipy() -> io::Result<()> {
    matches_scipy(
        "missing-values",
        include_str!("../fixtures/scipy/missing_values.byn"),
        include_str!("../fixtures/scipy/missing_values.txt"),
        1e-12,
    )
}

/// "raise" stops the program where a value is missing, and so does a policy `SciPy` does not have.
#[test]
fn a_missing_value_can_stop_the_program() -> io::Result<()> {
    for (name, call, message) in [
        (
            "raise-kruskal",
            "kruskal(a, b, nan_policy=\"raise\")",
            "The input contains nan values",
        ),
        (
            "raise-friedman",
            "friedmanchisquare(a, b, b, nan_policy=\"raise\")",
            "The input contains nan values",
        ),
        (
            "raise-ranks",
            "mannwhitneyu(b, a, nan_policy=\"raise\")",
            "The input contains nan values",
        ),
        (
            "unknown-policy",
            "levene(b, b, nan_policy=\"drop\")",
            "nan_policy must be 'propagate', 'raise' or 'omit'",
        ),
    ] {
        let program = format!(
            "from math import nan\n\
             from stats import friedmanchisquare, kruskal, levene, mannwhitneyu\n\n\n\
             def main():\n    \
                 a = Array([1.0, nan, 2.0])\n    \
                 b = Array([3.0, 5.0, 4.0])\n    \
                 print({call}.pvalue)\n"
        );
        let directory = package(name, &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output()?;
        assert!(!run.status.success(), "{name}");
        assert!(panic_report(&run).contains(message), "{}", stderr(&run));
    }
    Ok(())
}
