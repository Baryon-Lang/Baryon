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
    let printed = String::from_utf8_lossy(&run.stdout);
    if cfg!(target_env = "gnu") {
        assert_eq!(printed, EXPECTED);
    } else {
        assert_same_within_libm(&printed, EXPECTED);
    }
    Ok(())
}

/// Checks that `printed` matches `expected` where the maths library is not glibc's, as on
/// macOS: Apple's `sin`, `cos` and `atan2` can round a last bit differently. Each number may
/// differ from `AstroPy`'s by 1e-14 of itself or of 1, whichever is larger, the bound the ERFA
/// and sky tests use, and every other word must match exactly. A height is the one exception:
/// it comes out of geocentric coordinates near 6,000 km, so it carries their last-bit error,
/// and its bound is 1e-14 of the Earth's equatorial radius, 64 nanometres.
fn assert_same_within_libm(printed: &str, expected: &str) {
    let printed: Vec<&str> = printed.lines().collect();
    let expected: Vec<&str> = expected.lines().collect();
    assert_eq!(printed.len(), expected.len(), "line counts differ");
    for (number, (got, want)) in printed.iter().zip(&expected).enumerate() {
        let got_words: Vec<&str> = got.split(' ').collect();
        let want_words: Vec<&str> = want.split(' ').collect();
        let height = height_position(&want_words);
        let same = got_words.len() == want_words.len()
            && got_words
                .iter()
                .zip(&want_words)
                .enumerate()
                .all(
                    |(position, (g, w))| match (g.parse::<f64>(), w.parse::<f64>()) {
                        (Ok(g), Ok(w)) => {
                            let scale = if Some(position) == height {
                                EQUATORIAL_RADIUS
                            } else {
                                w.abs().max(1.0)
                            };
                            (g - w).abs() <= 1e-14 * scale
                        }
                        _ => g == w,
                    },
                );
        assert!(
            same,
            "line {}: printed {got:?}, AstroPy {want:?}",
            number + 1
        );
    }
}

/// The WGS84 equatorial radius in metres.
const EQUATORIAL_RADIUS: f64 = 6_378_137.0;

/// Where a line of the fixture holds a height, the position of that word: the third of a
/// line of three plain numbers (longitude, latitude, height), the third of a place's
/// `lon lat height m`, and the last of a line of six (x, y, z, longitude, latitude, height).
fn height_position(words: &[&str]) -> Option<usize> {
    let numbers = words
        .iter()
        .filter(|word| word.parse::<f64>().is_ok())
        .count();
    match (words.len(), numbers) {
        (3, 3) => Some(2),
        (4, 3) if words[3] == "m" => Some(2),
        (6, 6) => Some(5),
        _ => None,
    }
}

/// `Angle` reads 200 texts, by hand and at random from the tokens of `AstroPy`'s grammar, as
/// `AstroPy` does, and refuses the rest with its messages (roadmap 1.9.1271). The fixture is
/// written by `tests/fixtures/angle_text/generate.py`.
#[test]
fn angle_text_matches_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/angle_text/main.byn");
    let directory = package("angle-text", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert!(run.status.success(), "{run:?}");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        include_str!("../fixtures/angle_text/expected.txt")
    );
    Ok(())
}

/// Text that ends in a side of the sky the angle does not have, `N` or `S` for a longitude and
/// `E` or `W` for a latitude, is refused with `AstroPy`'s message before it is read, in a
/// `SkyCoord` too (issue #2086, roadmap 1.9.2093).
#[test]
fn a_side_of_the_other_kind_of_angle_is_refused() -> io::Result<()> {
    let program = r#"
from astrobaryon.coordinates import Latitude, Longitude, SkyCoord


def main():
    for text in ["10N", "10dS", "10dW", "xN"]:
        try:
            print(Longitude(text, "deg").degree)
        except ValueError as error:
            print(error.message)
    for text in ["10E", "10dW", "10dS"]:
        try:
            print(Latitude(text, "deg").degree)
        except ValueError as error:
            print(error.message)
    for lon, lat in [("10dE", "20dS"), ("10dN", "20dN"), ("10dE", "20dE")]:
        try:
            place = SkyCoord(lon, lat)
            print(place.ra.degree, place.dec.degree)
        except ValueError as error:
            print(error.message)
"#;
    let directory = package("angle-sides", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{run:?}");
    let longitude = "A Longitude angle cannot be created from a Latitude angle.";
    let latitude = "A Latitude angle cannot be created from a Longitude angle";
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        format!(
            "{longitude}\n{longitude}\n350.0\n{longitude}\n{latitude}\n{latitude}\n-10.0\n\
             10.0 -20.0\n{longitude}\n{latitude}\n"
        )
    );
    Ok(())
}

/// An array of latitudes out of range, some NaN, is refused with `AstroPy`'s message, whose
/// smallest and largest are NaN too, and an array wrapped at NaN or holding -0.0 comes out as
/// `AstroPy` 8.0.3's does (roadmap 1.9.1270).
#[test]
fn nan_and_negative_zero_in_angle_arrays_match_astropy() -> io::Result<()> {
    let program = r#"
from astrobaryon.coordinates import Angle, Latitude, Longitude
from math import nan


def main() -> Raises[None, ValueError]:
    try:
        Latitude(Array([nan, nan, nan, nan, 91.0]), "deg")
    except ValueError as error:
        print(error.message)
    print(Longitude(Array([-10.0, 10.0, 350.0]), "deg", wrap_angle=Angle(nan, "deg")).degree)
    print(Longitude(Array([-0.0, 370.0]), "deg").degree)
"#;
    let directory = package("angle-arrays-nan", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{run:?}");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "Latitude angle(s) must be within -90 deg <= angle <= 90 deg, got nan deg <= angle <= \
         nan deg\n[-10.  10. 350.]\n[ 0. 10.]\n"
    );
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

/// Angles no `int` can hold, infinite angles and NaN wrap angles are wrapped and written as
/// `AstroPy` 8.0.2 wraps and writes them, where they used to stop the program (roadmap
/// 1.9.1027 and 1.9.1028), and a negative `precision` raises Python's error where `AstroPy`
/// writes the seconds or a decimal angle (roadmap 1.9.1030). The expected lines are
/// `AstroPy`'s.
#[test]
fn angles_past_every_whole_number_wrap_and_print_as_astropy_does() -> io::Result<()> {
    let program = r#"
from astrobaryon.coordinates import Angle, Longitude


def main() -> Raises[None, ValueError]:
    nan = 0.0 / 0.0
    inf = 1.0 / 0.0
    full = Angle(360.0, "deg")
    for v in [1e30, -1e30, inf, -inf, 1e20, 7e18]:
        print(v, Angle(v, "deg").wrap_at(full).degree, Longitude(v, "deg").degree)
    print(Angle(45.0, "deg").wrap_at(Angle(nan, "deg")).degree)
    print(Angle(45.0, "deg").wrap_at(Angle(inf, "deg")).degree)
    for v in [1e20, inf, -inf]:
        print(Angle(v, "deg").to_string(), Angle(v, "deg").to_string(unit="hourangle"))
    print(Angle(inf, "deg").to_string(pad=True), Angle(-inf, "deg").to_string(alwayssign=True))
    print(Angle(inf, "deg").to_string(decimal=True), Angle(inf, "deg").to_string(fields=1))
    a = Angle(12.3456789, "deg")
    print(a.to_string(precision=-2, fields=2), a.to_string(precision=-2, fields=1))
    print(Angle(nan, "deg").to_string(precision=-2))
    for decimal in [False, True]:
        try:
            print(a.to_string(precision=-1, decimal=decimal))
        except ValueError as error:
            print(error.message)
"#;
    let directory = package("angle-limits", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{run:?}");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "1e+30 0.0 0.0\n-1e+30 0.0 0.0\ninf nan nan\n-inf nan nan\n\
         1e+20 0.0 0.0\n7e+18 0.0 0.0\n45.0\nnan\n\
         100000000000000000000d00m00s 6666666666666668032h00m00s\n\
         infd00m00s infh00m00s\n-infd00m00s -infh00m00s\n\
         infd00m00s -infd00m00s\ninf infd\n12d21m 12d\nnan\n\
         Format specifier missing precision\nFormat specifier missing precision\n"
    );
    Ok(())
}

/// `Angle`, `Longitude` and `Latitude` holding many angles at once (roadmap 4.2.16), read back
/// in degrees, hours and radians: every element is what `AstroPy` 8.0.3 gives, to the bit,
/// including a `Longitude` array that turns an in-range -0.0 into 0.0 once another element
/// needs wrapping. The conversions are multiplications only, so the bits hold on every
/// platform. The program and its expected output are written by
/// `tests/fixtures/angles/many.py`.
#[test]
fn many_angles_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/angles/many.byn");
    let directory = package("angles-many", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert!(run.status.success(), "{run:?}");
    let printed = String::from_utf8_lossy(&run.stdout);
    assert_eq!(printed, include_str!("../fixtures/angles/many.txt"));
    Ok(())
}
