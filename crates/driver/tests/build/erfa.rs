//! The `erfa` module (roadmap 3.31.1), built and run against ERFA's own test program, `t_erfa_c.c`
//! of ERFA 2.0.1: each fixture program in `tests/fixtures/erfa` holds the tests of one family of
//! routines, translated from C with their inputs, expected values and tolerances, and prints a
//! line for each check that fails, then `done`. Two more programs check the main chains against
//! `pyerfa` on random inputs, to the last bit. The fixtures' `README.md` holds the scripts that
//! wrote them.

use super::examples::prints;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// The checks `t_erfa_c.c` makes, `vvd`, `viv` and a `vvs` for text, which every fixture
/// program imports.
const CHECK: &str = include_str!("../fixtures/erfa/check.byn");

/// Stand-ins for the three internal files of `erfa` that the engine files of `astrobaryon` use, for
/// a test that puts those engine files into its package: only the library may import the files
/// themselves.
pub(super) const INTERNAL: [(&str, &str); 3] = [
    (
        "erfa_common.byn",
        include_str!("../fixtures/erfa/internal/erfa_common.byn"),
    ),
    (
        "erfa_observed.byn",
        include_str!("../fixtures/erfa/internal/erfa_observed.byn"),
    ),
    (
        "erfa_time.byn",
        include_str!("../fixtures/erfa/internal/erfa_time.byn"),
    ),
];

/// Builds and runs the fixture program `program` with the checks beside it, and asserts that
/// every check passes: the program prints `done` and nothing else.
pub(super) fn passes(name: &str, program: &str) -> io::Result<()> {
    passes_with(name, program, &[("check.byn", CHECK)])
}

/// Builds and runs `program` with the files `others` beside it, each a name and its text, and
/// asserts that it prints `done` and nothing else.
///
/// The programs check values, on random dates past ERFA's leap seconds too, so their
/// `ErfaWarning`s, and `Time`'s of a leap second, are turned off; [`warnings_match_pyerfa`] and
/// the `Time` warnings program, which record what they check with filters of their own, test the
/// warnings.
pub(super) fn passes_with(name: &str, program: &str, others: &[(&str, &str)]) -> io::Result<()> {
    let mut files = vec![("main.byn", program)];
    files.extend_from_slice(others);
    let directory = package(name, &files)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .env(
            "BARYON_WARNINGS",
            "ignore::ErfaWarning,ignore::AstropyDatetimeLeapSecondWarning",
        )
        .output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    assert_eq!(ran.status.code(), Some(0));
    Ok(())
}

/// Builds and runs `program`, and asserts that it prints `expected` and shows one `ErfaWarning`
/// on standard error for each of `warnings`, a routine's name and `pyerfa`'s text for its status.
pub(super) fn prints_and_warns(
    name: &str,
    program: &str,
    expected: &str,
    warnings: &[(&str, &str)],
) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable).output()?;
    assert_eq!(erfa_warnings(&stderr(&ran)), erfa_warning_texts(warnings));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    assert_eq!(ran.status.code(), Some(0));
    Ok(())
}

/// The warnings in the standard error `shown`, each line without the place it names, a line of
/// `<std>/erfa_common.byn`, so that editing that file changes no test.
fn erfa_warnings(shown: &str) -> Vec<String> {
    shown
        .lines()
        .map(|line| match line.split_once(": ") {
            Some((place, warning)) if place.starts_with("<std>/erfa_common.byn:") => {
                warning.to_owned()
            }
            _ => line.to_owned(),
        })
        .collect()
}

/// The text of the `ErfaWarning` for each of `warnings`, a routine's name and its status's text.
fn erfa_warning_texts(warnings: &[(&str, &str)]) -> Vec<String> {
    warnings
        .iter()
        .map(|(routine, text)| {
            format!("ErfaWarning: ERFA function \"{routine}\" yielded 1 of \"{text}\"")
        })
        .collect()
}

/// The vector and matrix routines: angles into range, spherical and Cartesian coordinates,
/// p-vectors, r-matrices and pv-vectors.
#[test]
fn vector_routines_pass_erfa_tests() {
    passes("erfa-vectors", include_str!("../fixtures/erfa/vectors.byn")).unwrap();
}

/// The calendar routines, the leap-second table and the conversions between time scales,
/// with `dtdb`'s 787-term series.
#[test]
fn calendar_and_time_routines_pass_erfa_tests() {
    passes("erfa-times", include_str!("../fixtures/erfa/times.byn")).unwrap();
}

/// Every entry of the leap-second table: TAI − UTC at the start of each month from 1960 to 2028,
/// each times its month's number and added up, is the sum `pyerfa.dat` gives (roadmap 4.2.14.17).
#[test]
fn leap_seconds_match_pyerfa_in_every_month() {
    let program = r"
from erfa import ErfaError, dat

def main() -> Raises[None, ErfaError]:
    total = 0.0
    for year in range(1960, 2029):
        for month in range(1, 13):
            total += (12 * year + month) * dat(year, month, 1, 0.0)
    print(total)
";
    prints("erfa-leap-seconds", program, "487613746.6418048\n").unwrap();
}

/// A negative status raises `ErfaError` with `pyerfa`'s message, and a positive one, which
/// `pyerfa` turns into a warning, returns ERFA's result: each line is what `pyerfa` 2.0.1.5
/// prints for the same call.
#[test]
fn statuses_match_pyerfa() {
    prints_and_warns(
        "erfa-errors",
        include_str!("../fixtures/erfa/errors.byn"),
        "ERFA function \"cal2jd\" yielded 1 of \"bad month  (JD not computed)\"\n\
         ERFA function \"cal2jd\" yielded 1 of \"bad year   (Note 3: JD not computed)\"\n\
         (2400000.5, 52699.0)\n\
         ERFA function \"jd2cal\" yielded 1 of \"unacceptable date (Note 1)\"\n\
         ERFA function \"dat\" yielded 1 of \"bad fraction (Note 4)\"\n\
         ERFA function \"dtf2d\" yielded 1 of \"bad hour\"\n\
         ERFA function \"dtf2d\" yielded 1 of \"bad second (<0)\"\n\
         ERFA function \"utctai\" yielded 1 of \"unacceptable date\"\n\
         0.0\n\
         37.0\n\
         (2457755.5, 1.0000057870370371)\n",
        &[
            ("cal2jd", "bad day    (JD computed)"),
            ("dat", "dubious year (Note 1)"),
            ("dtf2d", "time is after end of day (Note 5)"),
        ],
    )
    .unwrap();
}

/// Precession, nutation and Earth rotation: the fundamental arguments, the IAU 2000A nutation
/// series, the IAU 2006 precession angles and matrices, the CIO locator, sidereal times and the
/// celestial-to-terrestrial matrices.
#[test]
fn rotation_routines_pass_erfa_tests() {
    passes(
        "erfa-rotation",
        include_str!("../fixtures/erfa/rotation.byn"),
    )
    .unwrap();
}

/// Every routine that `pyerfa` warns for warns with its text, as an `ErfaWarning`, and the ones
/// that drop the status of a routine they call stay quiet (roadmap 1.7.26).
#[test]
fn warnings_match_pyerfa() {
    passes(
        "erfa-warnings",
        include_str!("../fixtures/erfa/warnings.byn"),
    )
    .unwrap();
}

/// In a `prange` loop a routine's warnings are added up into one with their number, `pyerfa`'s
/// text for an array of the loop's values, whatever the number of threads; and a filter for the
/// module `erfa` reaches them (decision 0082, rule 8).
#[test]
fn a_loop_counts_its_warnings_as_pyerfa_counts_an_array_s() {
    let program = "\
import warnings
from erfa import ErfaError, dat


def dubious(n: int) -> int:
    failed = 0
    for i in prange(n):
        try:
            dat(2016 + (i % 2) * 100, 6, 1, 0.0)
            dat(1950, 6, 1, 0.0)
        except ErfaError:
            failed += 1
    return failed


def main():
    with warnings.catch_warnings(record=True) as log:
        warnings.simplefilter(\"always\")
        print(dubious(1000))
        for warning in log.records():
            print(warning.message)
    with warnings.catch_warnings():
        warnings.filterwarnings(\"ignore\", module=\"erfa\")
        print(dubious(1000))
";
    prints(
        "erfa-loop-warnings",
        program,
        "0\nERFA function \"dat\" yielded 1500 of \"dubious year (Note 1)\"\n0\n",
    )
    .unwrap();
}

/// Astrometry: aberration, light deflection, refraction, the `Astrom` context builders and the
/// ICRS to observed and back transformations.
#[test]
fn astrometry_routines_pass_erfa_tests() {
    passes(
        "erfa-astrometry",
        include_str!("../fixtures/erfa/astrometry.byn"),
    )
    .unwrap();
}

/// Star catalog motion, the Earth and Moon ephemerides and the geodetic conversions.
#[test]
fn star_ephemeris_and_geodetic_routines_pass_erfa_tests() {
    passes("erfa-stars", include_str!("../fixtures/erfa/stars.byn")).unwrap();
}

/// The worked example of the reference's Fundamental astronomy chapter, read from the chapter
/// itself, prints what the chapter says it prints, which is what `pyerfa.atco13` gives.
#[test]
fn the_reference_example_runs() {
    let chapter = include_str!("../../../../docs/reference/erfa.md");
    let section = &chapter[chapter.find("## A worked example").unwrap()..];
    let program = section
        .split("```python\n")
        .nth(1)
        .and_then(|block| block.split("```").next())
        .unwrap();
    let printed = section
        .split("```text\n")
        .nth(1)
        .and_then(|block| block.split("```").next())
        .unwrap();
    prints("erfa-reference", program, printed).unwrap();
}

/// Time scales, precession-nutation, Earth rotation, the ephemerides and `jd2cal` on random
/// inputs, each result `pyerfa`'s to the last bit.
#[test]
fn times_match_pyerfa_on_random_inputs() {
    passes(
        "erfa-pyerfa-times",
        include_str!("../fixtures/erfa/pyerfa_times.byn"),
    )
    .unwrap();
}

/// The changes between UTC, TAI and UT1 on the days around every leap second since 1972, and around
/// the end of the table, which take the quick way far from one and the calendar's near it: each
/// result is `pyerfa`'s to the last bit (roadmap 4.2.18.77).
#[test]
fn days_around_leap_seconds_match_pyerfa() {
    prints_and_warns(
        "erfa-steady-days",
        include_str!("../fixtures/erfa/steady_days.byn"),
        include_str!("../fixtures/erfa/steady_days.txt"),
        &[
            ("ut1utc", "dubious year (Note 5)"),
            ("utctai", "dubious year (Note 3)"),
            ("taiutc", "dubious year (Note 4)"),
            ("utcut1", "dubious year (Note 3)"),
        ],
    )
    .unwrap();
}

/// ICRS to observed and back, star motion and the geodetic conversions on random inputs, each
/// result `pyerfa`'s to the last bit.
#[test]
fn places_match_pyerfa_on_random_inputs() {
    passes(
        "erfa-pyerfa-places",
        include_str!("../fixtures/erfa/pyerfa_places.byn"),
    )
    .unwrap();
}
