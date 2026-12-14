//! The array forms of the dated-frame transforms, `coordinates_dated_many` for one time
//! (roadmap 4.2.16) and `coordinates_dated_times` for a time each (roadmap 4.2.17), built and
//! run against the scalar forms they wrap: every array element must hold the bits a
//! one-position transform gives, so the arrays agree with `AstroPy` exactly as the scalar
//! transforms do, which `sky_dated.rs`, `sky_altaz.rs` and `sky_itrs.rs` check.
//!
//! The comparison is between two results on the same machine, so it is exact on every platform.
//! The files are internal modules of the standard library, which no program can import until
//! the public `SkyCoord` holds arrays, so the test puts them into its package.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Declares the library files the program imports as its own modules, each the name it is
/// imported by and the text the library holds.
macro_rules! library {
    ($($name:literal),* $(,)?) => {
        [$(($name, include_str!(concat!("../../library/", $name)))),*]
    };
}

/// The array forms, the scalar transforms and everything they import from the library.
const LIBRARY: [(&str, &str); 16] = library!(
    "astrobaryon_frames.byn",
    "astrobaryon_frames_bodies.byn",
    "astrobaryon_frames_dated.byn",
    "astrobaryon_time_arithmetic.byn",
    "astrobaryon_time_deltas.byn",
    "astrobaryon_time_scales.byn",
    "coordinates_angle.byn",
    "coordinates_angles.byn",
    "coordinates_dated.byn",
    "coordinates_dated_many.byn",
    "coordinates_dated_paths.byn",
    "coordinates_dated_times.byn",
    "coordinates_earth.byn",
    "coordinates_frames.byn",
    "coordinates_sites.byn",
    "coordinates_sky_parts.byn",
);

/// Builds `program` as the package `name` with [`LIBRARY`], runs it and checks it printed `done`.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build, does not exit with status 0, or prints anything but `done`.
fn passes(name: &str, program: &str) -> io::Result<()> {
    let mut files = vec![("main.byn", program)];
    files.extend_from_slice(&LIBRARY);
    let directory = package(name, &files)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

#[test]
fn array_transforms_match_the_scalar_ones_to_the_bit() -> io::Result<()> {
    passes("sky_many", include_str!("../fixtures/sky_many/many.byn"))
}

#[test]
fn transforms_at_a_time_each_match_the_scalar_ones_to_the_bit() -> io::Result<()> {
    passes("sky_times", include_str!("../fixtures/sky_many/times.byn"))
}
