//! The functions of `stats` for stacks of images and values with gaps (roadmap 4.2.19.31), built
//! and run: they print what `NumPy` 2.5.5 prints for the same arrays.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Medians of a stack along each axis, `nansum`, `nanmean`, `nanstd`, `nanmin`, `nanmax`,
/// `nanmedian` and `nanpercentile` of one to three dimensions, lines of nothing but NaN, an
/// infinite element, and several percentiles in one call.
#[test]
fn statistics_without_nans_match_numpy() -> io::Result<()> {
    assert_prints(
        "stats-nan",
        include_str!("../fixtures/stats_nan/nan.byn"),
        include_str!("../fixtures/stats_nan/nan.txt"),
    )
}

/// The same statistics along each axis of arrays large enough to be shared among the cores and to
/// be read in pieces: matrices wide, tall and even, and stacks of images and of short rows
/// (roadmap 4.2.19.41).
#[test]
fn statistics_without_nans_of_large_arrays_match_numpy() -> io::Result<()> {
    assert_prints(
        "stats-nan-large",
        include_str!("../fixtures/stats_nan/large.byn"),
        include_str!("../fixtures/stats_nan/large.txt"),
    )
}

/// `nanmin` and `nanmax`, which read four numbers at a time or whole columns by the shape, give
/// what one loop over each line gives, down to the sign of a 0 (roadmap 4.2.19.42).
#[test]
fn the_extremes_of_every_small_shape_are_those_of_a_plain_loop() -> io::Result<()> {
    assert_prints(
        "stats-nan-extremes",
        include_str!("../fixtures/stats_nan/extremes.byn"),
        "79848 0\n",
    )
}

/// Asserts that `program`, built in a package called `name`, prints `expected`.
fn assert_prints(name: &str, program: &str, expected: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(String::from_utf8_lossy(&run.stdout), expected);
    Ok(())
}

/// An axis the array does not have and an empty array end the program with `NumPy`'s reason.
#[test]
fn a_missing_axis_and_an_empty_array_panic() -> io::Result<()> {
    let calls = [
        (
            "nanmean(Array.zeros((2, 3)), axis=2)",
            "axis 2 is out of bounds for array of dimension 2",
        ),
        (
            "median(Array.zeros((2, 3, 4)), axis=-4)",
            "axis -4 is out of bounds for array of dimension 3",
        ),
        (
            "nanmax(Array.zeros(0))",
            "an empty array has no smallest or largest element",
        ),
        (
            "nanpercentile(Array.zeros(2), 101.0)",
            "percentile needs q from 0 to 100",
        ),
    ];
    for (number, (call, message)) in calls.iter().enumerate() {
        let program = format!(
            "from stats import median, nanmax, nanmean, nanpercentile\n\n\n\
             def main():\n    print({call})\n"
        );
        let directory = package(&format!("stats-nan-{number}"), &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output()?;
        assert_eq!(run.status.code(), Some(101), "{call}");
        let report = panic_report(&run);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
