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

/// `NormalDist` (roadmap 1.7.153): its numbers to 13 digits, for five distributions, 25 pairs of
/// them, the arithmetic and a sample.
#[test]
fn the_normal_distribution_is_pythons() {
    prints(
        "statistics-normal-dist",
        include_str!("../fixtures/statistics_module/normal_dist.byn"),
        include_str!("../fixtures/statistics_module/normal_dist.txt"),
    )
    .unwrap();
}
