//! Angles between many positions (roadmap 4.2.6.13): `separation` and `position_angle` of one
//! position with many, many with one, and two sets pair by pair, checked against `AstroPy` 8.0.3
//! to the bit on Linux, and the search of a cone they make of a column of a frame. The compared
//! program and its expected output are written by `tests/fixtures/sky_separation/generate.py`.

use super::sky_coord::close;
use super::time_columns::run;
use std::io;

/// Within this many degrees of 0 or 180 the direction from one position to the other is not
/// compared off Linux: there a rounding of the last digit turns it by any angle.
const NO_DIRECTION: f64 = 0.1;

/// Many positions compared with one, one with many and many with as many, in frames with and
/// without a time and in frames with a time for each position, print what `AstroPy` prints.
///
/// Off Linux each number is checked as `sky_coord.rs` checks its own, by the bound the chief
/// designer set (card 169).
#[test]
fn separations_of_many_positions_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_separation/main.byn");
    let expected = include_str!("../fixtures/sky_separation/expected.txt");
    let (printed, _) = run("sky-separation", program, &[], &[])?;
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
        return Ok(());
    }
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        let (got_apart, got_toward) = got.split_once(' ').unwrap_or((got, ""));
        let (apart, toward) = want.split_once(' ').unwrap_or((want, ""));
        close(got_apart, apart);
        let from_pole = apart.parse::<f64>().map_or(90.0, |x| x.min(180.0 - x));
        if from_pole > NO_DIRECTION {
            close(got_toward, toward);
        }
    }
    Ok(())
}

/// A search of a cone in a frame, what a separation gives an empty frame, and the counts that do
/// not pair. Positions seen at different times are compared in ICRS, which has no time.
const CONE: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.time import Time


class Star(Struct):
    name: str
    place: SkyCoord


def main() -> Raises[None, ValueError | IndexError]:
    center = SkyCoord(ra=10.0 * u.deg, dec=41.0 * u.deg)
    stars = DataFrame([
        Star("near", SkyCoord(ra=10.5 * u.deg, dec=41.0 * u.deg)),
        Star("far", SkyCoord(ra=12.0 * u.deg, dec=41.0 * u.deg)),
        Star("south", SkyCoord(ra=10.0 * u.deg, dec=40.25 * u.deg)),
    ])
    found = stars[stars.place.separation(center).degree < 1.0]
    print(found)
    print(found.copy().assign(apart=found.place.separation(center).degree * 3600.0)[["name", "apart"]])
    print(center.position_angle(stars.place).degree)
    print(found[0:0].place.separation(center).degree, center.separation(found[0:0].place).degree)
    dates = Time(Array([2460000.5, 2461000.5]), format="jd")
    dated = SkyCoord(ra=Array([10.0, 11.0]) * u.deg, dec=Array([41.0, 41.0]) * u.deg, obstime=dates)
    print(dated.separation(center).degree)
    print(center.match_to_catalog_sky(dated)[0])
    print(dated.separation(found.place).degree)
    try:
        print(dated.separation(stars.place).degree)
    except ValueError as error:
        print(error.message)
    try:
        print(stars.place.position_angle(dated).degree)
    except ValueError as error:
        print(error.message)
"#;

/// What [`CONE`] prints.
const CONE_PRINTED: &str = r"    name      place
            deg,deg
0   near  10.5,41.0
1  south 10.0,40.25
    name        apart
0   near  1358.475389
1  south  2700.000000
[ 89.83598465  89.34390303 180.        ]
[] []
[0.         0.75470546]
0
[0.37735427 1.06701879]
2 positions cannot be compared with 3, pair by pair
3 positions cannot be compared with 2, pair by pair
";

/// A cone search reads as it does with an `AstroPy` table.
#[test]
fn a_cone_is_searched_in_a_column_of_positions() -> io::Result<()> {
    let (printed, _) = run("sky-cone", CONE, &[], &[])?;
    assert_eq!(printed, CONE_PRINTED);
    Ok(())
}
