//! The t-tests of `stats` with `trim=`, and `fisher_exact` of tables larger than 2 by 2 (roadmap
//! 3.23.13).

use super::scipy::matches_scipy;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// `ttest_ind` with every kind of trimming, for samples of 2 to 1,000 values, with a wild value,
/// with NaNs, of whole numbers and for each column of a matrix.
#[test]
fn trimmed_t_tests_match_scipy() -> io::Result<()> {
    matches_scipy(
        "trimmed-tests",
        include_str!("../fixtures/scipy/trimmed_tests.byn"),
        include_str!("../fixtures/scipy/trimmed_tests.txt"),
        1e-12,
    )
}

/// The p-values of tables of every small shape, as sums in whole numbers over all tables with the
/// same sums give them, where `SciPy` counts random tables. A row or column of zeros changes
/// nothing, and the order of rows and columns does not either.
#[test]
fn larger_tables_give_exact_p_values() -> io::Result<()> {
    matches_scipy(
        "fisher-larger-tables",
        r"
from stats import fisher_exact


def main():
    for table in [
        Array([[2, 1, 1], [3, 1, 2]]),
        Array([[3, 1, 2], [1, 4, 1], [0, 2, 5]]),
        Array([[8, 2, 15, 3], [7, 14, 3, 4]]),
        Array([[4, 3, 14, 7], [3, 15, 2, 8]]),
        Array([[2, 0, 1, 2, 6], [1, 3, 1, 1, 1], [1, 0, 3, 1, 0], [1, 2, 1, 2, 0]]),
        Array([[20, 30, 25], [15, 40, 20], [30, 22, 28]]),
        Array([[3, 1], [2, 6], [0, 5]]),
        Array([[3, 1], [0, 0], [2, 6], [0, 5]]),
        Array([[300, 200, 100], [1, 5, 2], [3, 0, 4]]),
    ]:
        print(fisher_exact(table).pvalue)
    for table in [
        Array([[3, 1, 2]]),
        Array([[3], [0], [2]]),
        Array([[0, 0, 0], [1, 5, 2]]),
        Array([[0, 0, 0], [0, 0, 0]]),
    ]:
        found = fisher_exact(table)
        print(abs(found.statistic - 1.0) < 1e-12, found.pvalue)
    print(fisher_exact(Array([[3, 1, 2], [1, 4, 1], [0, 2, 5]])).statistic)
",
        "1.0\n\
         0.1189821530378806\n\
         0.00031761905423635125\n\
         0.00031761905423635125\n\
         0.09111777202584655\n\
         0.02036703075087049\n\
         0.05526826115061409\n\
         0.05526826115061409\n\
         0.005710882371082619\n\
         True 1.0\n\
         True 1.0\n\
         True 1.0\n\
         True 1.0\n\
         0.001515512351425664\n",
        1e-11,
    )
}

/// Where the exact sum would take too long, random tables give the p-value: near that of the
/// chi-squared test, which is right for so many counts. With a million of them it takes as long:
/// finding out that the sum is too long does not grow with the square of the counts.
#[test]
fn a_very_large_table_is_compared_with_random_ones() -> io::Result<()> {
    super::examples::prints(
        "fisher-random-tables",
        r"
from stats import chi2_contingency, fisher_exact


def main():
    table = Array([[60, 50, 70, 40], [55, 65, 45, 60], [50, 60, 62, 58], [44, 52, 71, 49]])
    found = fisher_exact(table).pvalue
    print(abs(found - chi2_contingency(table.astype(f64)).pvalue) < 0.03)
    n = 1_000_000
    large = Array([[n, n + 1500, n], [n, n, n + 1000]])
    found = fisher_exact(large).pvalue
    print(abs(found - chi2_contingency(large.astype(f64)).pvalue) < 0.03)
",
        "True\nTrue\n",
    )
}

/// The example of each page prints what the page says.
#[test]
fn the_page_examples_run() -> io::Result<()> {
    let tests = include_str!("../../../../docs/reference/statistical-tests.md");
    let own = include_str!("../../../../docs/reference/statistical-resampling.md");
    for (name, page, heading) in [
        ("page-outliers", tests, "## Samples with outliers\n"),
        ("page-tables", tests, "## Shares in more groups\n"),
        ("page-own-tests", own, "## Tests of your own\n"),
    ] {
        let (_, section) = page.split_once(heading).unwrap_or_default();
        let section = section.split("\n## ").next().unwrap_or_default();
        assert!(section.contains("```python\n"), "{name} has no example");
        super::scipy::page_example_runs(name, section)?;
    }
    Ok(())
}

/// A negative count, an `alternative` for a larger table and too much trimming stop the program.
#[test]
fn impossible_arguments_panic() -> io::Result<()> {
    for (name, call, message) in [
        (
            "fisher-negative",
            "fisher_exact(Array([[1, -2, 3], [4, 5, 6]])).pvalue",
            "All values in `table` must be nonnegative.",
        ),
        (
            "fisher-alternative",
            "fisher_exact(Array([[1, 2, 3], [4, 5, 6]]), alternative=\"less\").pvalue",
            "`alternative` needs a table of 2 rows and 2 columns",
        ),
        (
            "trim-half",
            "ttest_ind(Array([1.0, 2.0]), Array([1.0, 3.0]), trim=0.5).pvalue",
            "Trimming percentage should be 0 <= `trim` < .5.",
        ),
    ] {
        let program = format!(
            "from stats import fisher_exact, ttest_ind\n\n\ndef main():\n    print({call})\n"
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
