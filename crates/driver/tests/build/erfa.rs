//! The `erfa` module (roadmap 3.31.1), built and run against ERFA's own test program,
//! `t_erfa_c.c` of ERFA 2.0.1: each fixture program in `tests/fixtures/erfa` holds the tests of
//! one family of routines, translated from C with their inputs, expected values and tolerances,
//! and prints a line for each check that fails, then `done`. Two more programs check the main
//! chains against `pyerfa` on random inputs, to the last bit where the maths library is glibc's,
//! as where the values were recorded. The fixtures' `README.md` holds the scripts that wrote them.

use super::examples::prints;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// The checks `t_erfa_c.c` makes, `vvd`, `viv` and a `vvs` for text, which every fixture
/// program imports.
const CHECK: &str = include_str!("../fixtures/erfa/check.byn");

/// Builds and runs the fixture program `program` with the checks beside it, and asserts that
/// every check passes: the program prints `done` and nothing else.
pub(super) fn passes(name: &str, program: &str) -> io::Result<()> {
    passes_with(name, program, &[("check.byn", CHECK)])
}

/// Builds and runs `program` with the files `others` beside it, each a name and its text, and
/// asserts that it prints `done` and nothing else.
///
/// Values recorded from `pyerfa` and `AstroPy` on Linux are checked to the last bit where the
/// maths library is glibc's too. On any other system, macOS among them, `sin`, `cos` and
/// `atan2` may round the last bit differently, so each file's `SAME_LIBM` is set to 0 and its
/// checks allow the `SLACK` the file states.
pub(super) fn passes_with(name: &str, program: &str, others: &[(&str, &str)]) -> io::Result<()> {
    let texts: Vec<(&str, String)> = std::iter::once(("main.byn", program))
        .chain(others.iter().copied())
        .map(|(file, text)| (file, for_this_libm(text)))
        .collect();
    let files: Vec<(&str, &str)> = texts
        .iter()
        .map(|(file, text)| (*file, text.as_str()))
        .collect();
    let directory = package(name, &files)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    assert_eq!(ran.status.code(), Some(0));
    Ok(())
}

/// `text` with `SAME_LIBM` set to 0 where the maths library is not glibc's, and unchanged where
/// it is.
fn for_this_libm(text: &str) -> String {
    if cfg!(target_env = "gnu") {
        text.to_owned()
    } else {
        text.replace("SAME_LIBM: Final = 1", "SAME_LIBM: Final = 0")
    }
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

/// A negative status raises `ErfaError` with `pyerfa`'s message, and a positive one, which
/// `pyerfa` turns into a warning, returns ERFA's result: each line is what `pyerfa` 2.0.1.5
/// prints for the same call.
#[test]
fn statuses_match_pyerfa() {
    prints(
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
/// inputs, each result `pyerfa`'s to the last bit where the maths library is glibc's.
#[test]
fn times_match_pyerfa_on_random_inputs() {
    passes(
        "erfa-pyerfa-times",
        include_str!("../fixtures/erfa/pyerfa_times.byn"),
    )
    .unwrap();
}

/// ICRS to observed and back, star motion and the geodetic conversions on random inputs, each
/// result `pyerfa`'s to the last bit where the maths library is glibc's.
#[test]
fn places_match_pyerfa_on_random_inputs() {
    passes(
        "erfa-pyerfa-places",
        include_str!("../fixtures/erfa/pyerfa_places.byn"),
    )
    .unwrap();
}
