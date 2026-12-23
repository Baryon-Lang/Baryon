//! The steps of `AstroPy`'s time series that need no table of columns (roadmap 4.2.15.2),
//! against the values `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_timeseries/`: the
//! seconds from an epoch and their fold on a period, the dates of a Kepler or TESS light curve,
//! and the rows and reductions of `aggregate_downsample`'s time bins.
//!
//! The steps are files of the standard library, `<std>/astrobaryon_timeseries_*.byn`, which no
//! program can import. So the tests of the steps put those same files into their package,
//! where the program imports them as its own modules, as the tests of `Time`'s engine do. The
//! public functions of `astrobaryon.timeseries` (card 221) are tested as a program calls them.

use super::examples::prints;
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

/// Builds `program`, with the steps beside it when `steps` is set, and the recorded `data`
/// file, runs it in its package, and asserts that it prints `done`.
fn matches_astropy(name: &str, program: &str, data: &str, steps: bool) -> io::Result<()> {
    let mut files = vec![("main.byn", program)];
    if steps {
        files.extend(STEPS);
    }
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
    matches_astropy("astrobaryon-timeseries-steps", program, "steps.txt", true)
}

/// 197 binnings, by a bin size, a start and a count, starts and one end, and starts and sizes
/// with gaps and overlaps, reduced by each of the twelve functions, give `AstroPy`'s binned
/// values to the last bit, and its `IndexError` where it indexes past the kept rows.
#[test]
fn time_bins_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_timeseries/bins.byn");
    matches_astropy("astrobaryon-timeseries-bins", program, "bins.txt", true)
}

/// 40 folds into seconds, 20 into phases, 40 binnings by a size and 30 by starts, and as many
/// binnings of times out of order (issue #1826), through the public `fold` and
/// `aggregate_downsample`, give `AstroPy`'s values, and its `IndexError` where
/// it indexes past the kept rows.
#[test]
fn public_functions_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_timeseries/public.byn");
    matches_astropy(
        "astrobaryon-timeseries-public",
        program,
        "public.txt",
        false,
    )
}

/// A TESS light curve with a missing time gives the times `AstroPy`'s reader gives its rows.
const LIGHT_CURVE: &str = r#"from astrobaryon.timeseries import light_curve_times


def main() -> Raises[None, OSError | KeyError | RuntimeError | ValueError]:
    curve = light_curve_times("light_curve.fits")
    print(curve.time.jd1, curve.time.jd2, curve.timed, curve.time.scale)
"#;

/// `light_curve_times` reads the recorded light curve as `AstroPy`'s reader does: the rows
/// with a time, at `BJDREFI + BJDREFF` plus `TIME`, in TDB.
#[test]
fn light_curve_times_match_astropy() -> io::Result<()> {
    let directory = package(
        "astrobaryon-timeseries-light-curve",
        &[("main.byn", LIGHT_CURVE)],
    )?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_timeseries");
    fs::copy(
        fixtures.join("light_curve.fits"),
        directory.join("light_curve.fits"),
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[2457002. 2457002. 2457002.] [-0.5  -0.49 -0.47] [ True  True False  True] tdb\n"
    );
    Ok(())
}

/// `AstroPy`'s messages for a wrap phase out of range, a phase fold without
/// `normalize_phase=True`, an unknown reduction, values of another length, no bin size or count,
/// and a light curve from another telescope.
const ERRORS: &str = r#"from astrobaryon import units as u
from astrobaryon.time import Time
from astrobaryon.timeseries import aggregate_downsample, fold, light_curve_times


def main() -> Raises[None, ValueError]:
    t = Time(Array([2459000.5, 2459000.6, 2459000.7]), format="jd", scale="tdb")
    values = Array([1.0, 2.0, 3.0])
    try:
        fold(t, 1.0 * u.day, wrap_phase=2.0 * u.day)
    except ValueError as error:
        print(error.message)
    try:
        fold(t, 1.0 * u.day, wrap_phase=1.5, normalize_phase=True)
    except ValueError as error:
        print(error.message)
    try:
        fold(t, 1.0 * u.day, epoch_phase=0.25, normalize_phase=False)
    except ValueError as error:
        print(error.message)
    try:
        aggregate_downsample(t, values, time_bin_size=60.0 * u.s, aggregate_func="mode")
    except ValueError as error:
        print(error.message)
    except IndexError as error:
        print(error.message)
    try:
        aggregate_downsample(t, Array([1.0]), time_bin_size=60.0 * u.s)
    except ValueError as error:
        print(error.message)
    except IndexError as error:
        print(error.message)
    try:
        aggregate_downsample(t, values)
    except ValueError as error:
        print(error.message)
    except IndexError as error:
        print(error.message)
    try:
        light_curve_times("other.fits")
    except RuntimeError as error:
        print(error.message)
    except OSError:
        print("unreadable")
    except KeyError as error:
        print(error.message)
    except ValueError as error:
        print(error.message)
"#;

/// The errors of [`ERRORS`], each `AstroPy`'s message where it has one.
#[test]
fn errors_are_astropys() -> io::Result<()> {
    let directory = package("astrobaryon-timeseries-errors", &[("main.byn", ERRORS)])?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_timeseries");
    fs::copy(fixtures.join("other.fits"), directory.join("other.fits"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "wrap_phase should be between 0 and the period\n\
         wrap_phase should be between 0 and 1\n\
         fold with phases as fractions of the period needs normalize_phase=True\n\
         aggregate_func should be one of nanmean, mean, median, nanmedian, sum, nansum, min, \
         max, nanmin, nanmax, std, nanstd; got 'mode'\n\
         values has 1 elements, but time has 3; give one value per time\n\
         With single 'time_bin_start' either 'n_bins', 'time_bin_size' or time_bin_end' must \
         be provided\n\
         HST is not implemented, only KEPLER or TESS are supported through this reader\n"
    );
    Ok(())
}

/// Bin sizes that make no bins `AstroPy` can hold, each case of roadmap 1.9.1231 to 1.9.1233: a
/// size that is not finite or that rounds to no count raises Python's `ValueError` where
/// `AstroPy`'s `int` of the count fails, or `IndexError` where it indexes no bins, and a count
/// past any memory raises where `AstroPy` raises `MemoryError`. A size of 0 with a count of
/// bins gives `AstroPy`'s three empty-width bins.
const BIN_SIZES: &str = r#"
from math import inf, nan

from astrobaryon import units as u
from astrobaryon.time import Time
from astrobaryon.timeseries import aggregate_downsample


def tried(t: Time[Array[f64, 1]], size: f64, n_bins: int | None) -> None:
    values = Array([1.0, 2.0])
    try:
        binned = aggregate_downsample(t, values, time_bin_size=size * u.s, n_bins=n_bins)
        print(binned.values)
    except ValueError as error:
        print(error.message)
    except IndexError as error:
        print(error.message)


def main() -> Raises[None, ValueError]:
    t = Time(Array([2459000.5, 2459001.5]), format="jd", scale="tdb")
    tried(t, nan, 3)
    tried(t, inf, 3)
    tried(t, 0.0, None)
    tried(t, nan, None)
    tried(t, inf, None)
    tried(t, -1.0, None)
    tried(t, 1e-10, None)
    tried(t, 0.0, 3)
    try:
        starts = Time(Array([2459000.5, 2459001.0]), format="jd", scale="tdb")
        sizes = Array([nan, 1000.0]) * u.s
        aggregate_downsample(t, Array([1.0, 2.0]), time_bin_start=starts, time_bin_size=sizes)
    except ValueError as error:
        print(error.message)
    except IndexError as error:
        print(error.message)
"#;

/// The bin sizes of [`BIN_SIZES`] raise where `AstroPy` fails and never stop the program.
#[test]
fn bin_sizes_no_bins_hold_raise() -> io::Result<()> {
    let directory = package(
        "astrobaryon-timeseries-bin-sizes",
        &[("main.byn", BIN_SIZES)],
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let not_finite = |size: &str| {
        format!(
            "time_bin_size must be finite, not {size} s: AstroPy makes bins that start at no \
             time, and a Baryon Time holds no NaN\n"
        )
    };
    let expected = [
        not_finite("nan"),
        not_finite("inf"),
        "cannot convert float infinity to integer\n".to_owned(),
        "cannot convert float NaN to integer\n".to_owned(),
        "index 0 is out of bounds for axis 0 with size 0\n".to_owned(),
        "negative dimensions are not allowed\n".to_owned(),
        "time_bin_size gives 864000000000000 bins, more than the 4294967296 a program can hold; \
         AstroPy raises MemoryError\n"
            .to_owned(),
        "[nan nan  1.]\n".to_owned(),
        not_finite("nan"),
    ]
    .concat();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}

/// The time series page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_time_series_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-timeseries.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-timeseries-page", program, shown)
}

/// An infinite `TIME`, where `AstroPy` makes a time that is NaN, raises `ValueError` naming its
/// row (roadmap 1.9.1336, issue #1898): it stopped the program.
#[test]
fn an_infinite_time_in_a_light_curve_raises() -> io::Result<()> {
    let program = LIGHT_CURVE.replace(
        "    curve = light_curve_times(\"light_curve.fits\")\n    print(",
        "    try:\n        light_curve_times(\"infinite.fits\")\n    except ValueError as error:\n        \
         print(error.message)\n    curve = light_curve_times(\"light_curve.fits\")\n    print(",
    );
    let directory = package("astrobaryon-timeseries-infinite", &[("main.byn", &program)])?;
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/astrobaryon_timeseries");
    let mut curve = fs::read(fixtures.join("light_curve.fits"))?;
    fs::write(directory.join("light_curve.fits"), &curve)?;
    // The table is the last block, and its rows of 12 bytes start with TIME.
    let second = curve.len() - 2880 + 12;
    curve[second..second + 8].copy_from_slice(&f64::INFINITY.to_be_bytes());
    fs::write(directory.join("infinite.fits"), &curve)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(
        printed.lines().next(),
        Some(
            "TIME must be a number of days, not inf in row 1: AstroPy makes a time that is NaN, \
             and a Baryon Time holds no NaN"
        )
    );
    Ok(())
}

/// A negative count of bins raises `NumPy`'s message, as in `AstroPy`, with a size or without one
/// (roadmap 1.9.1337, issue #1899): it counted as no count at all.
#[test]
fn a_negative_count_of_bins_raises() {
    prints(
        "astrobaryon-timeseries-negative-count",
        r#"from astrobaryon import units as u
from astrobaryon.time import Time
from astrobaryon.timeseries import aggregate_downsample


def tried(days: Array[f64, 1], size: Quantity[u.s] | None, n_bins: int) -> Raises[None, IndexError]:
    try:
        t = Time(days, format="jd", scale="tdb")
        binned = aggregate_downsample(t, days, time_bin_size=size, n_bins=n_bins)
        print(binned.values)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, IndexError]:
    several = Array([2458000.0, 2458000.5, 2458003.5])
    tried(several, 86400.0 * u.s, -1)
    tried(several, 86400.0 * u.s, -2)
    tried(several, None, -1)
    tried(Array([2458000.0]), None, -1)
"#,
        &"negative dimensions are not allowed\n".repeat(4),
    )
    .unwrap();
}

/// Two rows of one time, on the edge of two touching bins of a series out of order, go to the
/// bins `AstroPy` 8.0.3 gives them (roadmap 1.9.2066, issue #2008): the bins of the rows were
/// read as rising, and the first two values changed places.
#[test]
fn tied_times_on_the_edge_of_two_bins_match_astropy() {
    let program = "\
from astrobaryon.time import Time
from astrobaryon.timeseries import aggregate_downsample


def main() -> Raises[None, ValueError | IndexError]:
    values = Array([5.0, 41.0, 3.0, 42.0, 45.0])
    days = Array([4.5, 3.5, 2.5, 3.5, 4.0])
    t = Time(Array.fill(5, 2459000.5), days, format=\"jd\", scale=\"tdb\")
    bins = Array([3.1, 3.5, 3.7])
    starts = Time(Array.fill(3, 2459000.5), bins, format=\"jd\", scale=\"tdb\")
    for name in [\"sum\", \"min\", \"max\", \"mean\"]:
        r = aggregate_downsample(t, values, time_bin_start=starts, aggregate_func=name)
        print(name, r.values)
";
    prints(
        "astrobaryon-timeseries-tied-times",
        program,
        "sum [41. 42. 50.]\nmin [41. 42.  5.]\nmax [41. 42. 45.]\nmean [41. 42. 25.]\n",
    )
    .unwrap();
}
