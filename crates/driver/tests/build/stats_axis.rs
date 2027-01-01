//! Missing values and samples in a matrix, by the `nan_policy=` and `axis=` of the `stats` module
//! (roadmap 3.23.8), against `SciPy` 1.18.1, as `scipy.rs` does it.

use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Every function with either argument, with and without NaN, by position and by name, and the
/// weighted means and statistics of a table that came with them.
#[test]
fn missing_values_and_matrices_match_scipy() -> io::Result<()> {
    matches_scipy(
        "stats-axis",
        include_str!("../fixtures/scipy/stats_axis.byn"),
        include_str!("../fixtures/scipy/stats_axis.txt"),
        1e-9,
    )
}

/// Percentiles and quantiles along each axis, one and several, with NaN and on every core, the
/// covariances and correlations of rows and of columns, and the tests of whole-number counts.
#[test]
fn statistics_of_matrices_match_numpy() -> io::Result<()> {
    matches_scipy(
        "stats-matrices",
        include_str!("../fixtures/scipy/stats_matrices.byn"),
        include_str!("../fixtures/scipy/stats_matrices.txt"),
        1e-12,
    )
}

/// An axis the matrix does not have, a share out of range, in one call of several too, and lines
/// without an element stop with the reason.
#[test]
fn wrong_percentiles_of_matrices_are_refused() -> io::Result<()> {
    let directory = package("stats-matrices-refused", &[("main.byn", PERCENTILES)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in [
        ("axis", "axis 2 is out of bounds for array of dimension 2"),
        ("share", "percentile needs q from 0 to 100"),
        ("shares", "percentile needs q from 0 to 100"),
        ("quantile", "quantile needs q from 0 to 1"),
        ("empty", "quantile of an empty array"),
    ] {
        let run = Command::new(&executable).arg(case).output()?;
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
    Ok(())
}

/// Calls of `percentile` and `quantile` along an axis that stop, one for each argument.
const PERCENTILES: &str = r#"import sys

from stats import percentile, quantile


def main():
    table = Array([[1.0, 2.0], [3.0, 4.0]])
    case = sys.argv[1].copy()
    if case == "axis":
        print(percentile(table, 50.0, axis=2))
    elif case == "share":
        print(percentile(table, 101.0, axis=0))
    elif case == "shares":
        print(percentile(table, [50.0, -1.0], axis=0))
    elif case == "quantile":
        print(quantile(table, 1.5, axis=1))
    elif case == "empty":
        print(percentile(table[:0, :], 50.0, axis=0))
"#;

/// A NaN under "raise", another policy, an axis the sample does not have, matrices that do not fit
/// each other and a name no statistic has stop with the reason. Whole numbers, which had one
/// definition to go to, still count as floats, a count of 0 adds its limit to the Freeman-Tukey
/// statistic, and a matrix without samples gives no results.
#[test]
fn wrong_policies_and_axes_are_refused() -> io::Result<()> {
    let directory = package("stats-axis-refused", &[("main.byn", REFUSING)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in [
        ("raise", "The input contains nan values"),
        (
            "policy",
            "nan_policy must be 'propagate', 'raise' or 'omit'",
        ),
        ("line", "axis 1 is out of bounds for array of dimension 1"),
        ("axis", "axis 2 is out of bounds for array of dimension 2"),
        ("pairs", "unequal length arrays"),
        (
            "samples",
            "`a` and `b` must have as many samples as each other",
        ),
        ("weights", "`weights` must have as many values as `a`"),
        ("name", "invalid string for lambda_: g-test"),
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
        "1.5275252316519468 [-1.  1.]\n2.0\n1.0\n2.0\n5.377561\n[] []\n"
    );
    Ok(())
}

/// Makes one wrong call, by the program's argument, or the ones that are right.
const REFUSING: &str = r#"import sys
from math import nan
from stats import chi2_contingency, gmean, sem, ttest_1samp, ttest_ind, ttest_rel, zscore


def main():
    case = sys.argv[1].copy()
    x = Array([1.0, nan, 3.0])
    z = Array.ones((4, 3))
    if case == "raise":
        print(sem(x, nan_policy="raise"))
    elif case == "policy":
        print(sem(x, nan_policy="drop"))
    elif case == "line":
        print(ttest_1samp(x, 0.0, axis=1))
    elif case == "axis":
        print(zscore(z, axis=2))
    elif case == "pairs":
        print(ttest_rel(z, z[:3, :]).statistic)
    elif case == "samples":
        print(ttest_ind(z, z[:, :2]).statistic)
    elif case == "weights":
        print(gmean(x, weights=x[:2]))
    elif case == "name":
        print(chi2_contingency(z, lambda_="g-test").statistic)
    else:
        print(sem(Array([1, 2, 6])), zscore(Array([1, 3])))
        print(ttest_1samp(Array([1, 2, 6]), 2.0).df)
        print(ttest_ind(Array([1, 2, 6]), Array([1, 2, 6])).pvalue)
        print(ttest_rel(Array([1, 2, 6]), Array([2, 3, 9])).df)
        counts = Array([[4.0, 0.0], [2.0, 2.0]])
        found = chi2_contingency(counts, correction=False, lambda_="freeman-tukey")
        print(round(found.statistic, 6))
        print(sem(Array.zeros((5, 0))), ttest_1samp(Array.zeros((5, 0)), 0.0).df)
"#;
