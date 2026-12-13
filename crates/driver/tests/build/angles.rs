//! Angles and places on Earth (roadmap 4.2.4.1), built and run: `Angle` text read and written
//! in every style `to_string` takes, angles made from quantities and wrapped, `Longitude`s and
//! `Latitude`s, places converted between geodetic and geocentric coordinates on each ellipsoid,
//! and the built-in observatory sites, each line the same, digit for digit, as `AstroPy` 8.0.2
//! prints it.
//!
//! The programs and their expected output are written by `tests/fixtures/angles/generate.py`.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// Runs the program `program` as the package `name`, with the files `files` beside it, and
/// checks it prints `expected`.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build, does not exit with status 0, or prints anything else.
fn prints(name: &str, program: &str, files: &[(&str, &str)], expected: &str) -> io::Result<()> {
    let mut all = vec![("main.byn", program)];
    all.extend_from_slice(files);
    let directory = package(name, &all)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert!(run.status.success(), "{run:?}");
    assert_eq!(String::from_utf8_lossy(&run.stdout), expected);
    Ok(())
}

#[test]
fn angles_and_places_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/angles/main.byn");
    let expected = include_str!("../fixtures/angles/expected.txt");
    prints("angles", program, &[], expected)
}

/// The engine's array forms, `earth_geocentric_many` and `earth_geodetic_many`, which no
/// program can import until `EarthLocation` holds many places: the test puts the engine's
/// files into the package, where the program imports them as its own modules.
#[test]
fn places_as_arrays_match_astropy() -> io::Result<()> {
    let files = [
        (
            "coordinates_earth.byn",
            include_str!("../../library/coordinates_earth.byn"),
        ),
        (
            "coordinates_angle.byn",
            include_str!("../../library/coordinates_angle.byn"),
        ),
        (
            "coordinates_angles.byn",
            include_str!("../../library/coordinates_angles.byn"),
        ),
        (
            "coordinates_sites.byn",
            include_str!("../../library/coordinates_sites.byn"),
        ),
    ];
    let program = include_str!("../fixtures/angles/many.byn");
    let expected = include_str!("../fixtures/angles/many_expected.txt");
    prints("angles-many", program, &files, expected)
}
