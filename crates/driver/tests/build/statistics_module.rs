//! The `statistics` module built and run (roadmap 1.7.113), against what Python 3.13 prints for the
//! same program, digit for digit.

use super::examples::prints;

/// The examples of Python's own page, then 60 lists of 2 to 10 values of very different sizes
/// from a fixed sequence: means, medians, spreads, quantiles, correlations and lines.
#[test]
fn every_name_gives_pythons_digits() {
    prints(
        "statistics-module",
        include_str!("../fixtures/statistics_module/names.byn"),
        include_str!("../fixtures/statistics_module/names.txt"),
    )
    .unwrap();
}
