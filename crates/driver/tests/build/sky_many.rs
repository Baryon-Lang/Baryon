//! The array forms of the dated-frame transforms, `coordinates_dated_many` for one time
//! (roadmap 4.2.16) and `coordinates_dated_times` for a time each (roadmap 4.2.17), built and
//! run against the scalar forms they wrap: every array element must hold the bits a
//! one-position transform gives, so the arrays agree with `AstroPy` exactly as the scalar
//! transforms do, which `sky_dated.rs`, `sky_altaz.rs` and `sky_itrs.rs` check.
//!
//! The comparison is between two results on the same machine, so it is exact on every platform.
//! The step files are internal modules of the standard library, which no program can import, so
//! the tests of the steps put them into their package; the public `SkyCoord[Array[f64, 1]]` is
//! checked through `astrobaryon.coordinates` like any program.

use super::erfa::INTERNAL;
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
const LIBRARY: [(&str, &str); 44] = library!(
    "astrobaryon_config.byn",
    "astrobaryon_ephemeris.byn",
    "astrobaryon_ephemeris_earth.byn",
    "astrobaryon_frames.byn",
    "astrobaryon_frames_bodies.byn",
    "astrobaryon_frames_dated.byn",
    "astrobaryon_time_arithmetic.byn",
    "astrobaryon_time_deltas.byn",
    "astrobaryon_time_rules.byn",
    "astrobaryon_time_scales.byn",
    "astrobaryon_time_ut1.byn",
    "coordinates_altaz_blocks.byn",
    "coordinates_angle.byn",
    "coordinates_angle_many.byn",
    "coordinates_angle_parts.byn",
    "coordinates_angle_text.byn",
    "coordinates_angle_warnings.byn",
    "coordinates_angles.byn",
    "coordinates_apparent.byn",
    "coordinates_dated.byn",
    "coordinates_dated_frames.byn",
    "coordinates_dated_many.byn",
    "coordinates_dated_more.byn",
    "coordinates_dated_paths.byn",
    "coordinates_dated_rows.byn",
    "coordinates_dated_times.byn",
    "coordinates_earth.byn",
    "coordinates_frame_paths.byn",
    "coordinates_frames.byn",
    "coordinates_frames_lsr.byn",
    "coordinates_frames_more.byn",
    "coordinates_frames_shown.byn",
    "coordinates_galactocentric.byn",
    "coordinates_latitude.byn",
    "coordinates_lengths.byn",
    "coordinates_observed.byn",
    "coordinates_offset.byn",
    "coordinates_sexagesimal.byn",
    "coordinates_sites.byn",
    "coordinates_sky_many.byn",
    "coordinates_sky_parts.byn",
    "coordinates_sky_paths.byn",
    "coordinates_turned_arrays.byn",
    "shown_numbers.byn",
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
    files.extend_from_slice(&INTERNAL);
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

/// Directions into `AltAz` in blocks (roadmap 4.2.17.2) hold the bits each gets alone, whatever
/// runs of rows share a frame.
#[test]
fn altaz_in_blocks_matches_the_scalar_transform_to_the_bit() -> io::Result<()> {
    passes(
        "sky_blocks",
        include_str!("../fixtures/sky_many/blocks.byn"),
    )
}

/// Many positions turned between frames a step at a time (roadmap 4.2.18.74) hold the bits each
/// gets alone.
#[test]
fn many_turned_positions_match_the_scalar_transforms_to_the_bit() -> io::Result<()> {
    passes(
        "sky_turned",
        include_str!("../fixtures/sky_many/turned.byn"),
    )
}

#[test]
fn fixed_rotations_and_degrees_match_the_scalar_ones_to_the_bit() -> io::Result<()> {
    passes("sky_fixed", include_str!("../fixtures/sky_many/fixed.byn"))
}

/// `SkyCoord[Array[f64, 1]]`, the public array form, gives each position the bits the
/// one-position `SkyCoord` gives, and raises `AstroPy`'s messages for arrays it refuses.
#[test]
fn sky_coordinate_arrays_match_single_positions_to_the_bit() -> io::Result<()> {
    passes(
        "sky_coordinates_many",
        include_str!("../fixtures/sky_many/coordinates.byn"),
    )
}

/// `at` and `each` take one position out of an array with its distance, motion, time and frame,
/// in frames of one time and of many, and it goes back to ICRS with the bits the array does.
#[test]
fn elements_of_sky_coordinate_arrays_match_the_arrays() -> io::Result<()> {
    passes(
        "sky_elements",
        include_str!("../fixtures/sky_many/elements.byn"),
    )
}

/// The public frames at many times, `AltAz(obstime=times, ...)` and the others, give each
/// position of a `SkyCoord` array the bits a frame at that position's time gives one position.
#[test]
fn frames_at_many_times_match_single_positions_to_the_bit() -> io::Result<()> {
    passes(
        "sky_times_public",
        include_str!("../fixtures/sky_many/times_public.byn"),
    )
}

#[test]
fn transforms_at_a_time_each_match_the_scalar_ones_to_the_bit() -> io::Result<()> {
    passes("sky_times", include_str!("../fixtures/sky_many/times.byn"))
}

/// Times whose count differs from the positions' raise `ValueError` instead of panicking or
/// moving only some rows.
#[test]
fn bad_row_counts_are_refused() -> io::Result<()> {
    passes(
        "sky_refused",
        include_str!("../fixtures/sky_many/refused.byn"),
    )
}

/// One microarcsecond, in degrees: how far an angle may stray where Baryon and `AstroPy` take
/// other steps.
const ANGLE_BOUND: f64 = 1.0 / 3_600_000_000.0;

/// How far a distance or an airmass may stray there, relative to itself.
const DISTANCE_BOUND: f64 = 1e-13;

/// Checks a printed line against the recorded one where `AstroPy` takes other steps: the same
/// words, NaN for NaN, and each other number within [`ANGLE_BOUND`], an angle in degrees, or, when
/// the word after it is `pc` or `km` or the word before it is `secz`, within [`DISTANCE_BOUND`] of
/// itself or of 1, whichever is larger.
///
/// # Panics
///
/// When the lines differ in a word or a number is further off.
fn close(got: &str, want: &str) {
    let got: Vec<&str> = got.split(' ').collect();
    let want: Vec<&str> = want.split(' ').collect();
    assert_eq!(got.len(), want.len(), "{got:?} {want:?}");
    for at in 0..want.len() {
        if got[at] == want[at] {
            continue;
        }
        match (got[at].parse::<f64>(), want[at].parse::<f64>()) {
            (Ok(value), Ok(recorded)) => {
                let relative = matches!(want.get(at + 1), Some(&("pc" | "km")))
                    || (at > 0 && want.get(at - 1) == Some(&"secz"));
                let bound = if relative {
                    DISTANCE_BOUND * recorded.abs().max(1.0)
                } else {
                    ANGLE_BOUND
                };
                assert!((value - recorded).abs() <= bound, "{got:?} {want:?}");
            }
            _ => assert_eq!(got[at], want[at]),
        }
    }
}

/// Builds and runs the fixture `name`'s `program`, whose positions must be those of `expected`,
/// `AstroPy`'s, within a microarcsecond.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn places_match(name: &str, program: &str, expected: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        close(got, want);
    }
    Ok(())
}

/// Positions of which some lack a proper motion keep their places through two transforms. Where
/// the first lacked one and a later one had it, the later one came out in another part of the
/// sky (roadmap 1.9.2112).
#[test]
fn positions_beside_ones_without_a_motion_keep_their_places() -> io::Result<()> {
    places_match(
        "sky_missing_motions",
        include_str!("../fixtures/sky_missing_motions/main.byn"),
        include_str!("../fixtures/sky_missing_motions/expected.txt"),
    )
}

/// Positions with a time each keep their places through a frame at one time that only some of
/// them share. The first shared it and stayed a vector, so a later one that did not was read as
/// a vector it never had, about 0.8 radians away (roadmap 1.9.2113).
#[test]
fn positions_at_other_times_than_the_first_keep_their_places() -> io::Result<()> {
    places_match(
        "sky_missed_times",
        include_str!("../fixtures/sky_missed_times/main.byn"),
        include_str!("../fixtures/sky_missed_times/expected.txt"),
    )
}
