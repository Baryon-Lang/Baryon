//! What whole `AstroPy` programs need of coordinates and times (roadmap 4.2.18.16 to 4.2.18.19),
//! against `AstroPy` 8.0.3: each `tests/fixtures/sky_programs/<name>.py` wrote `<name>.txt`, the
//! output `<name>.byn` must have.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Asserts that the line `got` has the words of `want`, and each number within `bound` of
/// `AstroPy`'s, as a part of it when it is over 1.
fn agrees(got: &str, want: &str, bound: f64) {
    let (mine, theirs) = (got.split(' '), want.split(' '));
    assert_eq!(
        mine.clone().count(),
        theirs.clone().count(),
        "{got}\nAstroPy: {want}"
    );
    for (word, wanted) in mine.zip(theirs) {
        let close = match (word.parse::<f64>(), wanted.parse::<f64>()) {
            (Ok(one), Ok(other)) => (one - other).abs() <= bound * other.abs().max(1.0),
            _ => false,
        };
        assert!(word == wanted || close, "{got}\nAstroPy: {want}");
    }
}

/// Builds and runs `program` and compares its lines with `expected`.
fn compares(name: &str, program: &str, expected: &str, bound: f64) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        agrees(got, want, bound);
    }
    Ok(())
}

/// The Sun, the Moon and a planet at many times, and one star in the frames of many times, are
/// `AstroPy`'s, and each has the bits one time gives.
#[test]
fn one_star_and_the_bodies_at_many_times_match_astropy() -> io::Result<()> {
    compares(
        "sky-programs-many-times",
        include_str!("../fixtures/sky_programs/many_times.byn"),
        include_str!("../fixtures/sky_programs/many_times.txt"),
        1e-13,
    )
}

/// Velocities into and out of FK4 and the Galactocentric frame are `AstroPy`'s. The bound is
/// `AstroPy`'s own error: it takes FK4's velocities from two positions a finite time apart, which
/// the generator sets to where the difference is best.
#[test]
fn velocities_through_fk4_and_the_galaxy_s_centre_match_astropy() -> io::Result<()> {
    compares(
        "sky-programs-velocities",
        include_str!("../fixtures/sky_programs/velocities.byn"),
        include_str!("../fixtures/sky_programs/velocities.txt"),
        1e-7,
    )
}

/// Many times and intervals added, taken apart and compared, light travel times and radial
/// velocity corrections are `AstroPy`'s.
#[test]
fn light_curves_and_radial_velocities_match_astropy() -> io::Result<()> {
    compares(
        "sky-programs-light-curve",
        include_str!("../fixtures/sky_programs/light_curve.byn"),
        include_str!("../fixtures/sky_programs/light_curve.txt"),
        1e-13,
    )
}

/// Arrays of angles chosen and compared, positions in and out of text, equinoxes from times,
/// parallaxes and the positions of pixels are `AstroPy`'s.
#[test]
fn angles_text_equinoxes_and_pixels_match_astropy() -> io::Result<()> {
    compares(
        "sky-programs-catalogs",
        include_str!("../fixtures/sky_programs/catalogs.byn"),
        include_str!("../fixtures/sky_programs/catalogs.txt"),
        1e-13,
    )
}

/// The radial velocity corrections of many stars are each star's own, and a correction that
/// cannot be made says why as `AstroPy` does.
#[test]
fn radial_velocity_corrections_of_many_stars_and_their_errors() -> io::Result<()> {
    prints(
        "sky-programs-radial-velocity",
        include_str!("../fixtures/sky_programs/radial_velocity.byn"),
        include_str!("../fixtures/sky_programs/radial_velocity.expected"),
    )
}

/// In an array a star that lacks a part of its velocity keeps the rest through a transform, as it
/// does alone, where `AstroPy` loses all of it.
#[test]
fn stars_with_part_of_a_velocity_keep_that_part() -> io::Result<()> {
    prints(
        "sky-programs-partly",
        include_str!("../fixtures/sky_programs/partly.byn"),
        include_str!("../fixtures/sky_programs/partly.expected"),
    )
}

/// The example of the reference page on velocities prints what the page shows.
#[test]
fn the_reference_s_velocity_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-velocities.md");
    let block = |start: &str| {
        let after = page.split(start).nth(1).unwrap_or_default();
        after.split("```").next().unwrap_or_default().to_owned()
    };
    prints(
        "sky-programs-velocity-page",
        &block("```python\n"),
        &block("```text\n"),
    )
}
