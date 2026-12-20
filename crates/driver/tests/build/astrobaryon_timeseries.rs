//! The steps of `AstroPy`'s time series that need no table of columns (roadmap 4.2.15.2),
//! against the values `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_timeseries/`: the
//! seconds from an epoch and their fold on a period, the dates of a Kepler or TESS light curve,
//! and the rows and reductions of `aggregate_downsample`'s time bins.
//!
//! The steps are two files of the standard library, `<std>/astrobaryon_timeseries_*.byn`, which
//! no program can import until a public time series wraps them (card 221). So each test puts
//! those same files into its package, where the program imports them as its own modules, as
//! the tests of `Time`'s engine do.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds, one a line, relative to a value's size. The first bounds the seconds, folds and
/// dates: 0, every bit, where the maths library is glibc's, and elsewhere 1e-14, the bound the
/// chief designer approved for the platform's last-bit differences in its maths functions
/// (2026-12-13), since a difference between two time scales passes through `sin` and `cos`.
/// The second bounds the binned columns: 0 everywhere, since they only add, divide, compare and
/// take square roots, which every platform rounds alike.
fn tolerance() -> &'static str {
    if cfg!(target_env = "gnu") {
        "0\n0\n"
    } else {
        "1e-14\n0\n"
    }
}

/// The text of a library file of the steps, by its name.
const STEPS: [(&str, &str); 3] = [
    (
        "astrobaryon_timeseries_steps.byn",
        include_str!("../../library/astrobaryon_timeseries_steps.byn"),
    ),
    (
        "astrobaryon_timeseries_bins.byn",
        include_str!("../../library/astrobaryon_timeseries_bins.byn"),
    ),
    (
        "astrobaryon_time_arithmetic.byn",
        include_str!("../../library/astrobaryon_time_arithmetic.byn"),
    ),
];

/// Builds `program` with the steps beside it and the recorded `data` file, runs it in its
/// package, and asserts that it prints `done`.
fn matches_astropy(name: &str, program: &str, data: &str) -> io::Result<()> {
    let mut files = vec![("main.byn", program)];
    files.extend(STEPS);
    let directory = package(name, &files)?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_timeseries");
    fs::copy(fixtures.join(data), directory.join(data))?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// 120 folds, of times and epochs in every pair of six scales, on short and long periods with
/// epoch phases and wrap phases, and 40 light curves with missing times, give `AstroPy`'s seconds,
/// folds and Julian dates.
#[test]
fn folds_and_light_curve_dates_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_timeseries/steps.byn");
    matches_astropy("astrobaryon-timeseries-steps", program, "steps.txt")
}

/// 197 binnings, by a bin size, a start and a count, starts and one end, and starts and sizes
/// with gaps and overlaps, reduced by each of the twelve functions, give `AstroPy`'s binned
/// values to the last bit, and its `IndexError` where it indexes past the kept rows.
#[test]
fn time_bins_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_timeseries/bins.byn");
    matches_astropy("astrobaryon-timeseries-bins", program, "bins.txt")
}
