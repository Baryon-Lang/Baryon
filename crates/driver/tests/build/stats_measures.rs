//! Measures of samples with outliers, bins, directions, shares and many p-values, of the `stats`
//! module (roadmap 3.23.9), against `SciPy` 1.18.1: `tests/fixtures/scipy/sample_measures.byn` is a
//! Python program too, and `record.py` wrote what it prints there.

use super::scipy::{matches_scipy, page_example_runs};
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Every function with samples of 1 to 200 values, equal values, outliers, NaNs and empty bins.
#[test]
fn measures_of_samples_match_scipy() -> io::Result<()> {
    matches_scipy(
        "sample-measures",
        include_str!("../fixtures/scipy/sample_measures.byn"),
        include_str!("../fixtures/scipy/sample_measures.txt"),
        1e-12,
    )
}

/// The program of the page prints what the page shows.
#[test]
fn the_measures_page_s_example_runs() -> io::Result<()> {
    page_example_runs(
        "measures-page",
        include_str!("../../../../docs/reference/sample-measures.md"),
    )
}

/// An empty sample gives NaN, or an empty array, and does not stop the program.
#[test]
fn empty_samples_give_nan() -> io::Result<()> {
    matches_scipy(
        "empty-samples",
        r#"from stats import circmean, circstd, circvar, combine_pvalues, false_discovery_control
from stats import gstd, median_abs_deviation, percentileofscore, ranksums, sigmaclip, variation


def main():
    a = Array.zeros(0)
    print(median_abs_deviation(a), variation(a), gstd(a), percentileofscore(a, 1.0))
    print(circmean(a), circstd(a), circvar(a), ranksums(a, Array([1.0])).pvalue)
    for method in ["fisher", "pearson", "mudholkar_george", "tippett", "stouffer"]:
        print(combine_pvalues(a, method).pvalue)
    print(len(false_discovery_control(a)), len(sigmaclip(a).clipped), sigmaclip(a).lower)
"#,
        "nan nan nan nan\nnan nan nan nan\nnan\nnan\nnan\nnan\nnan\n0 0 nan\n",
        0.0,
    )
}

/// Each case of [`PROGRAM`] stops with its message.
#[test]
fn bad_arguments_stop_the_program() {
    let directory = package("stats-measures-refused", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, message) in REFUSED.iter().enumerate() {
        let run = Command::new(&executable)
            .arg(case.to_string())
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(101), "{case}");
        let report = panic_report(&run);
        let expected = format!("panic: assertion failed: {message}\n");
        assert!(report.starts_with(&expected), "{case}: {report}");
    }
}

/// The message of each case of [`PROGRAM`], counted from 0.
const REFUSED: [&str; 12] = [
    "robust is not a valid scale value.",
    "`base` must be a positive number or `None`.",
    "kind can only be 'rank', 'strict', 'weak' or 'mean'",
    "Distribution can't be empty.",
    "All weights must be non-negative.",
    "All values in `ps` must lie between 0. and 1.",
    "k must be from 0 to n",
    "method must be one of 'exact', 'wilson' or 'wilsoncc'.",
    "method must be either 'joint' or 'separate'. 'both' is invalid.",
    "invalid statistic 'range'",
    "x must not hold a NaN",
    "the edges of the bins must rise",
];

/// Calls a function with an argument it refuses, chosen by the program's argument.
const PROGRAM: &str = r#"import sys
from math import nan

from stats import binned_statistic, binomtest, entropy, false_discovery_control
from stats import median_abs_deviation, percentileofscore, theilslopes, wasserstein_distance


def main() -> Raises[None, ValueError]:
    a = Array([1.0, 2.0, 4.0])
    case = int(sys.argv[1])
    if case == 0:
        print(median_abs_deviation(a, scale="robust"))
    elif case == 1:
        print(entropy(a, base=0.0))
    elif case == 2:
        print(percentileofscore(a, 1.0, "most"))
    elif case == 3:
        print(wasserstein_distance(a, Array.zeros(0)))
    elif case == 4:
        print(wasserstein_distance(a, a, a, -a))
    elif case == 5:
        print(false_discovery_control(a))
    elif case == 6:
        print(binomtest(4, 3))
    elif case == 7:
        print(binomtest(1, 3).proportion_ci(0.9, "exakt"))
    elif case == 8:
        print(theilslopes(a, a, 0.9, "both"))
    elif case == 9:
        print(binned_statistic(a, a, "range").statistic)
    elif case == 10:
        print(binned_statistic(Array([nan, 1.0, 2.0]), a, "mean", a).statistic)
    else:
        print(binned_statistic(a, a, "mean", Array([1.0, 1.0, 3.0])).statistic)
"#;
