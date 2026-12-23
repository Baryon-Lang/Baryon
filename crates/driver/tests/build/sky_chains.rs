//! `SkyCoord` positions through chains of transforms, against the values `AstroPy` 8.0.3
//! printed for the same chains: what a coordinate carries on to a later frame, its time of
//! observation, its equinox and its observer's place, for one position, for an array and for an
//! array in a frame at a time for each position (roadmaps 1.9.1272 to 1.9.1275). And what an
//! array of positions refuses where it once stopped the program or went on with no meaning.
//!
//! On Linux every digit must match. Elsewhere the platform's maths library can differ from
//! glibc's in the last bit, so each number must be within the bound `sky_coord.rs` sets.

use super::examples::prints;
use super::sky_coord::close;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// Every line of 24 chains of two or three frames matches `AstroPy`'s.
#[test]
fn chains_of_transforms_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_chains/main.byn");
    let directory = package("sky-chains", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_chains/expected.txt");
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
    } else {
        assert_eq!(printed.lines().count(), expected.lines().count());
        for (got, want) in printed.lines().zip(expected.lines()) {
            close(got, want);
        }
    }
    Ok(())
}

/// An array of positions takes only the keywords of its frame, distances of zero or more and a
/// time of observation for each position or one for all, as one position does and as `AstroPy`
/// does (roadmaps 1.9.1276 and 1.9.1277); each message is `AstroPy`'s.
#[test]
fn an_array_refuses_what_one_position_does() -> io::Result<()> {
    let program = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import FK4, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    first = Array([10.0, 20.0, 30.0]) * u.deg
    second = Array([30.0, 40.0, 50.0]) * u.deg
    try:
        SkyCoord(ra=first, dec=second, frame="galactic")
    except ValueError as error:
        print(error.message)
    try:
        SkyCoord(ra=first, dec=second, l=first, b=second)
    except ValueError as error:
        print(error.message)
    try:
        SkyCoord(ra=first, dec=second, distance=Array([-5.0, 10.0, 1.0]) * u.pc)
    except ValueError as error:
        print(error.message)
    try:
        two = Time(Array([2451545.0, 2455000.0]), format="jd", scale="tt")
        SkyCoord(ra=first, dec=second, obstime=two)
    except ValueError as error:
        print(error.message)
    one = Time(Array([2451545.0]), format="jd", scale="tt")
    old = SkyCoord(ra=first, dec=second, obstime=one).transform_to(FK4())
    each = SkyCoord(ra=30.0 * u.deg, dec=50.0 * u.deg, obstime=one.at(0)).transform_to(FK4())
    print(old.ra.degree[2] == each.ra.degree)
"#;
    prints(
        "sky-array-refusals",
        program,
        "Unrecognized keyword argument(s) 'ra', 'dec'\n\
         Unrecognized keyword argument(s) 'l', 'b'\n\
         Distance must be >= 0. To allow negative distance values, you must explicitly pass in a \
         `Distance` object with the argument 'allow_negative=True'.\n\
         shape mismatch: objects cannot be broadcast to a single shape.  Mismatch is between arg \
         0 with shape (2,) and arg 1 with shape (3,).\n\
         True\n",
    )
}

/// Positions seen at different times go into a frame that is given its own time, which once
/// stopped the program; an equinox that is no date is refused where the frame is made
/// (roadmap 1.9.1278); and a Galactic centre at no distance gives `AstroPy`'s NaN x and z
/// (roadmap 1.9.1279).
#[test]
fn frames_with_no_place_or_date_do_not_stop_the_program() -> io::Result<()> {
    let program = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import FK4, FK5, GCRS, Galactocentric, HCRS, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    many = Time(Array([2460700.5, 2460701.5]), format="jd", scale="utc")
    pair = SkyCoord(
        ra=Array([10.0, 20.0]) * u.deg, dec=Array([20.0, 30.0]) * u.deg,
        distance=Array([1.5, 2.5]) * u.pc,
    )
    seen = pair.transform_to(GCRS(obstime=many)).transform_to(HCRS(obstime=many.at(0)))
    alone = SkyCoord(ra=20.0 * u.deg, dec=30.0 * u.deg, distance=2.5 * u.pc)
    alone = alone.transform_to(GCRS(obstime=many.at(1))).transform_to(HCRS(obstime=many.at(0)))
    print(seen.ra.degree[1] == alone.ra.degree)
    for epoch in ["Jnan", "Binf", "J1e307"]:
        try:
            FK4(equinox=epoch)
        except ValueError as error:
            print(error.message)
    try:
        FK5(equinox="Jnan")
    except ValueError as error:
        print(error.message)
    near = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, distance=100.0 * u.pc)
    centred = near.transform_to(Galactocentric(galcen_distance=0.0 * u.kpc))
    print(f"{centred.x.value} {centred.y.value:.10f} {centred.z.value}")
    print(centred.icrs.ra.degree, centred.icrs.distance.value)
"#;
    prints(
        "sky-degenerate-frames",
        program,
        "True\n\
         Equinox 'Jnan' is not a finite date\n\
         Equinox 'Binf' is not a finite date\n\
         Equinox 'J1e307' is not a finite date\n\
         Equinox 'Jnan' is not a finite date\n\
         nan 64.0155854834 nan\n\
         nan nan\n",
    )
}
