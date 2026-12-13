//! Angles and places on Earth (roadmap 4.2.4.1), built and run: `Angle` from text and from
//! quantities, read and written in every style `to_string` takes, angles wrapped, `Longitude`s
//! and `Latitude`s, latitudes past the poles refused, places made every way `AstroPy` takes and
//! converted between geodetic and geocentric coordinates on each ellipsoid, and the built-in
//! observatory sites, each line the same, digit for digit, as `AstroPy` 8.0.2 prints it.
//!
//! The program and its expected output are written by `tests/fixtures/angles/generate.py`.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// The program `generate.py` wrote.
const PROGRAM: &str = include_str!("../fixtures/angles/main.byn");

/// What `AstroPy` prints for the same calls.
const EXPECTED: &str = include_str!("../fixtures/angles/expected.txt");

#[test]
fn angles_and_places_match_astropy() -> io::Result<()> {
    let directory = package("angles", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert!(run.status.success(), "{run:?}");
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED);
    Ok(())
}

/// A unit that is not an angle unit is refused when the angle is made. `AstroPy` raises a
/// `UnitsError` for a unit it cannot parse and a `UnitTypeError` for a length; Baryon raises
/// `ValueError` with one message for both.
#[test]
fn a_unit_that_is_not_an_angle_unit_is_refused() -> io::Result<()> {
    let program = r#"
from astrobaryon.coordinates import Angle, Latitude, Longitude


def main():
    for unit in ["deg", "degree", "radian", "foo", "m"]:
        try:
            print(Angle(1.0, unit).unit)
        except ValueError as error:
            print(error.message)
    try:
        Longitude("1:00:00", "arcmin")
    except ValueError as error:
        print(error.message)
    try:
        Latitude(1.0, "")
    except ValueError as error:
        print(error.message)
"#;
    let directory = package("angle-units", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{run:?}");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "deg\ndeg\nrad\n\
         'foo' is not an angle unit; the units are deg, hourangle, rad\n\
         'm' is not an angle unit; the units are deg, hourangle, rad\n\
         'arcmin' is not an angle unit; the units are deg, hourangle, rad\n\
         '' is not an angle unit; the units are deg, hourangle, rad\n"
    );
    Ok(())
}

/// The observing-sites example prints what `AstroPy` 8.0.2 prints for the same target and the
/// same published site coordinates: angles from text, places and heights, altitudes at
/// transit and a distance in kilometres (roadmap 4.2.4.1).
#[test]
fn observing_sites_builds_and_runs() {
    super::examples::prints(
        "example-observing-sites",
        include_str!("../../../../docs/examples/observing_sites.byn"),
        "target: 5:35:17.3 -5:23:28\n\
         Cerro Tololo -70:48:23 -30d10m10.8s 2241.399999999809 m\n\
         \x20 altitude at transit: 65.22144999999999\n\
         gemini_south -70:44:12 -30d14m26.7s 2722.0000000001255 m\n\
         \x20 altitude at transit: 65.15036111111111\n\
         subaru -155:28:34 19d49m32.0s 4139.000000000389 m\n\
         \x20 altitude at transit: 64.78333333333333\n\
         Tololo to Pachón: 10.374468244349584 km\n",
    )
    .unwrap();
}
