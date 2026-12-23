//! `AstroBaryon`'s public `SkyCoord` (roadmap 4.2.4.2), built and run: positions made from
//! quantities, angles and sexagesimal text in ICRS, FK5 at three equinoxes, Galactic and the
//! barycentric mean ecliptic at two, each transformed to every frame with and without a
//! distance, separations and position angles within and across frames, space motion with and
//! without a distance and a radial velocity, and the errors, each line the same, digit for
//! digit, as `AstroPy` 8.0.2 prints it.
//!
//! The program and its expected output are written by `tests/fixtures/sky_coord/generate.py`. The
//! values agree to the bit on every platform.

use super::{baryon_build, package, program_command, stderr};
use std::io;

#[test]
fn sky_coordinates_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_coord/main.byn");
    let directory = package("sky-coord", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_coord/expected.txt");
    assert_eq!(printed, expected);
    Ok(())
}

/// A NaN given by keyword is kept, as `AstroPy` keeps it, rather than read as a missing
/// coordinate (roadmap 1.9.1031); and `AltAz` reaches UTC from a time in UT1 through the
/// table it is given, raising `IERSRangeError` for a time outside it where it used to stop the
/// program (roadmap 1.9.1029).
#[test]
fn a_nan_coordinate_and_a_ut1_time_outside_the_table_are_handled() -> io::Result<()> {
    let program = r#"
import astrobaryon.units as u
from astrobaryon.coordinates import AltAz, EarthLocation, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, ValueError | IERSRangeError | OSError]:
    nan = 0.0 / 0.0
    c = SkyCoord(ra=nan * u.deg, dec=0.0 * u.deg)
    print(c.ra.degree, c.dec.degree)
    d = SkyCoord(ra=1.0 * u.deg, dec=0.0 * u.deg, pm_ra_cosdec=nan * (u.mas / u.yr),
                 pm_dec=1.0 * (u.mas / u.yr))
    print(d.pm_ra_cosdec.value, d.pm_dec.value)
    site = EarthLocation.from_geodetic(-70.4 * u.deg, -24.6 * u.deg, 2600.0 * u.m)
    try:
        AltAz(obstime=Time("1960-01-01 00:00:00", scale="ut1"), location=site,
              table=IERS_A.open())
    except IERSRangeError:
        print("IERSRangeError")
"#;
    let directory = package("sky-coord-nan", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "nan 0.0\nnan 1.0\nIERSRangeError\n"
    );
    Ok(())
}

/// The angles of another position, a `Longitude` and a `Latitude`, make one, in order or by name,
/// in every family of frames, and so do arrays of them and of `Angle`s, 24 positions each, with
/// `AstroPy` 8.0.3's messages for bad ones (roadmap 4.2.4.14).
#[test]
fn angles_of_positions_make_positions() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_angles/main.byn");
    let directory = package("sky-angles", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/sky_angles/expected.txt"),
    );
    Ok(())
}

/// Positions with a distance and a proper motion, a radial velocity or both, one by one and as an
/// array, have `AstroPy` 8.0.3's bits after two transforms, by way of FK4 too (issue #2110).
#[test]
fn positions_with_a_velocity_turn_as_astropy_s_do() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_velocities/main.byn");
    let directory = package("sky-velocities", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/sky_velocities/expected.txt"),
    );
    Ok(())
}

/// A latitude where a longitude belongs does not build, where `AstroPy` raises `TypeError`.
#[test]
fn a_latitude_is_not_taken_for_a_longitude() -> io::Result<()> {
    let program = "\
import astrobaryon.units as u
from astrobaryon.coordinates import Latitude, Longitude, SkyCoord


def main() -> Raises[None, ValueError]:
    SkyCoord(Latitude(5.0 * u.deg), Longitude(10.0 * u.deg))
";
    let directory = package("sky-angles-swapped", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("no overload of `SkyCoord` takes these arguments"),
        "{}",
        stderr(&output)
    );
    Ok(())
}

/// Two quantities given in order are the longitude and the latitude of every frame, whichever
/// names it gives them, one position or many, in any unit of angle, with the distance third and a
/// proper motion under the frame's own names; a motion under another frame's names is refused
/// still (issue #2085, roadmap 1.9.2092). The positions are `AstroPy` 8.0.3's, to the bit .
#[test]
fn angles_in_order_are_taken_in_every_frame() -> io::Result<()> {
    let program = r#"
import astrobaryon.units as u
from astrobaryon.coordinates import SkyCoord


def main() -> Raises[None, ValueError]:
    for frame in ["icrs", "fk5", "fk4", "fk4noeterms", "galactic", "supergalactic",
                  "barycentricmeanecliptic", "barycentrictrueecliptic",
                  "geocentrictrueecliptic"]:
        one = SkyCoord(120.0 * u.deg, 10.0 * u.deg, frame=frame).icrs
        print(frame, one.ra.degree, one.dec.degree)
        lons = Array([120.0, 1.0])
        lats = Array([10.0, 0.0])
        many = SkyCoord(lons * u.deg, lats * u.deg, frame=frame).icrs
        assert many.ra.degree[0] == one.ra.degree, "the longitudes differ"
        assert many.dec.degree[0] == one.dec.degree, "the latitudes differ"
    minutes = SkyCoord(7200.0 * u.arcmin, 600.0 * u.arcmin, frame="galactic")
    print(minutes.l.degree, minutes.b.degree)
    rate = 2.0 * u.mas / u.yr
    moving = SkyCoord(120.0 * u.deg, 10.0 * u.deg, 3.0 * u.pc, frame="galactic", pm_l_cosb=rate,
                      pm_b=rate)
    print(moving.l.degree, moving.b.degree, moving.distance, moving.pm_l_cosb, moving.pm_b)
    try:
        SkyCoord(120.0 * u.deg, 10.0 * u.deg, frame="galactic", pm_ra_cosdec=rate, pm_dec=rate)
    except ValueError as error:
        print(error.message)
"#;
    let directory = package("sky-coord-in-order", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = "icrs 120.0 10.0\n\
        fk5 119.99999374023608 10.00000605108487\n\
        fk4 120.68263426041696 9.859382215555152\n\
        fk4noeterms 120.68272535346287 9.85936868604404\n\
        galactic 3.13466202372072 72.6499414619154\n\
        supergalactic 204.33846688557605 -0.6692553332723322\n\
        barycentricmeanecliptic 124.61357242619671 29.905473047250496\n\
        barycentrictrueecliptic 124.61785172726333 29.90459856234436\n\
        geocentrictrueecliptic 124.6118176219872 29.906177641207865\n\
        120.0 10.0\n\
        120.0 10.0 3.0 pc 2.0 mas / yr 2.0 mas / yr\n\
        Unrecognized keyword argument(s) 'pm_ra_cosdec', 'pm_dec'\n";
    assert_eq!(printed, expected);
    Ok(())
}
