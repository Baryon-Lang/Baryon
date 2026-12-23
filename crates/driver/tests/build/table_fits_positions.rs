//! Columns of sky positions in FITS tables, read and written by `Table` of `astrobaryon.table`
//! (roadmap 4.2.6.14, decision 0100, rules 4, 7 and 8), as `AstroPy` 8.0.3 reads and writes them.
//!
//! The files are those of `tests/fixtures/fits_units`, which `generate.py` there wrote.

use super::time_columns::{fixture, run};
use std::{fs, io};

/// Reads a column in each frame, among other columns, and writes the table again; then reads parts
/// in other units and types.
const FILES: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table
from astrobaryon.time import Time


class All(Struct):
    name: str
    icrs: SkyCoord
    far: SkyCoord
    fk5: SkyCoord
    besselian: SkyCoord
    fk4: SkyCoord
    galactic: SkyCoord
    supergalactic: SkyCoord
    ecliptic: SkyCoord
    true: SkyCoord
    hcrs: SkyCoord
    earth: SkyCoord
    moving: SkyCoord
    seen: SkyCoord
    days: SkyCoord
    extra: SkyCoord
    when: Time
    flux: Quantity[u.Jy]


class Few(Struct):
    flux: Quantity[u.mJy]
    seen: SkyCoord
    name: str
    far: SkyCoord


class Place(Struct):
    place: SkyCoord


def main() -> Raises[None, OSError | ValueError]:
    every: DataFrame[All] = Table.read("positions.fits")
    Table.write(every, "written.fits")
    Table.write(every[0:0], "none.fits")
    none: DataFrame[All] = Table.read("none.fits")
    print(len(none), none.fk5.frame_name)
    # The columns in another order, and the parts of a position kept with their rows.
    few: DataFrame[Few] = Table.read("positions.fits")
    print(few[["flux", "name"]])
    print(few.far.distance)
    for star in few.seen:
        date = star.obstime
        if date is not None:
            print(star.pm_dec, date.scale, date.iso)
    far: DataFrame[Place] = Table.read("positions-far.fits")
    for star in far.place:
        print(star.l.degree)
    for star in far.place:
        print(star.pm_l_cosb.value)
    for star in far.place:
        print(star.distance.value)
    for star in far.place:
        print(star.pm_b.value)
    for star in far.place:
        print(star.radial_velocity.value)
    print(Table.info("positions-far.fits"))
    print(Table.info("positions-far.fits").struct("Place"))
"#;

/// What [`FILES`] prints before the numbers of `positions-far.fits`.
const FILES_FIRST: &str = r"0 fk5
     flux name
      mJy     
0  1000.0    x
1  2000.0  y y
2  3000.0    z
[1.50000e+00 1.00025e+03 3.00000e+06] pc
7.0 mas / yr tdb 2024-01-01 00:00:00.000
7.999999999999999 mas / yr tdb 2024-01-02 03:04:05.678
0.001 mas / yr tdb 2015-06-30 00:00:00.000
";

/// What [`FILES`] prints after them.
const FILES_LAST: &str = r#"positions-far.fits: 3 rows, 6 columns
name                   type      unit      missing
place.l                SkyCoord  deg
place.b                SkyCoord  deg
place.distance         SkyCoord  kpc       1
place.pm_l_cosb        SkyCoord  mas yr-1
place.pm_b             SkyCoord  mas yr-1
place.radial_velocity  SkyCoord  km s-1
class Place(Struct):
    place: SkyCoord


table: DataFrame[Place] = Table.read("positions-far.fits")
"#;

/// Positions in every frame come back byte for byte, with their motions, distances and times of
/// observation, and parts in other units and types have `AstroPy`'s values.
#[test]
fn positions_in_a_fits_file_keep_their_frame() -> io::Result<()> {
    let files = ["positions.fits", "positions-far.fits"].map(|name| format!("fits_units/{name}"));
    let files = files.each_ref().map(String::as_str);
    let (printed, written) = run("fits-positions", FILES, &files, &["written.fits"])?;
    let expected = fs::read_to_string(fixture("fits_units/positions-far-expected.txt"))?;
    assert_eq!(printed, format!("{FILES_FIRST}{expected}{FILES_LAST}"));
    assert_eq!(written[0], fs::read(fixture("fits_units/positions.fits"))?);
    Ok(())
}

/// Reads columns that say more than a `SkyCoord` holds, or no positions, and writes what a file
/// does not hold, and prints each error.
const LOST: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, SkyCoord
from astrobaryon.table import Table
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


class One(Struct):
    place: SkyCoord


class Two(Struct):
    place: SkyCoord
    other: f64


class Angle(Struct):
    ra: Quantity[u.deg]


def attempt(name: str) -> None:
    try:
        one: DataFrame[One] = Table.read("positions-lost.fits", columns={"place": name})
        print(name, one)
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error.strerror)


def store(place: SkyCoord, other: str) -> None:
    try:
        Table.write(DataFrame([Two(place, 1.0)]), "seen.fits", columns={"other": other})
        print("written")
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error.strerror)


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    for name in ["horizontal", "centred", "cartesian", "sited", "utc", "gap", "ra", "dec"]:
        attempt(name)
    try:
        angle: DataFrame[Angle] = Table.read("positions-lost.fits", columns={"ra": "gap.ra"})
        print(angle)
    except ValueError as error:
        print(error.message)
    print(Table.info("positions-lost.fits").struct("Lost"))
    site = EarthLocation.from_geodetic(-155.5 * u.deg, 19.8 * u.deg, 4200.0 * u.m)
    star = SkyCoord(1.0 * u.deg, 2.0 * u.deg)
    seen = star.transform_to(AltAz(obstime=Time("2024-01-01 12:00:00"), location=site))
    store(seen, "other")
    store(seen.icrs, "other")
    store(star, "place.dec")
    store(star, "other")
"#;

/// What [`LOST`] prints.
const LOST_PRINTED: &str = r#"positions-lost.fits: the column 'horizontal' is in the frame 'altaz', which `Table` does not read yet
positions-lost.fits: the column 'centred' is in the frame 'galactocentric', which `Table` does not read yet
positions-lost.fits: the column 'cartesian' is stored with `representation_type` cartesian, which `Table` does not read yet
positions-lost.fits: the column 'sited' has an obstime with a location, not read yet
positions-lost.fits: the column 'utc' has an equinox in the scale utc, not in TT
positions-lost.fits: column 'gap.ra', row 2: there is no position here, and a `SkyCoord` cannot be missing
positions-lost.fits: the column 'ra' holds float64, not positions; read it as that type and make a `SkyCoord` of it
positions-lost.fits: the table has no column 'dec'; it has horizontal.az, horizontal.alt, horizontal.distance, centred.x, centred.y, centred.z, cartesian.x, cartesian.y, cartesian.z, sited.ra, sited.dec, utc.ra, utc.dec, gap.ra, gap.dec, ra
positions-lost.fits: the column 'gap.ra' is stored as part of 'gap', a SkyCoord, whose frame it would lose; read that as a `SkyCoord`
class Lost(Struct):
    # "horizontal.az": SkyCoord, which `Table` does not read yet
    # "horizontal.alt": SkyCoord, which `Table` does not read yet
    # "horizontal.distance": SkyCoord, which `Table` does not read yet
    # "centred.x": SkyCoord, which `Table` does not read yet
    # "centred.y": SkyCoord, which `Table` does not read yet
    # "centred.z": SkyCoord, which `Table` does not read yet
    # "cartesian.x": SkyCoord, which `Table` does not read yet
    # "cartesian.y": SkyCoord, which `Table` does not read yet
    # "cartesian.z": SkyCoord, which `Table` does not read yet
    # "sited.ra": SkyCoord, which `Table` does not read yet
    # "sited.dec": SkyCoord, which `Table` does not read yet
    # "utc.ra": SkyCoord, which `Table` does not read yet
    # "utc.dec": SkyCoord, which `Table` does not read yet
    gap: SkyCoord
    ra: Quantity[u.deg]


table: DataFrame[Lost] = Table.read("positions-lost.fits")
positions in the frame 'altaz' cannot be written to a file yet; transform them first, with `place.icrs`
these positions carry the place or the air of a frame they came through, which a file would lose; make them again, `SkyCoord(c.ra, c.dec)`
seen.fits: two columns would be named 'place.dec'
written
"#;

/// A frame of a place, x, y and z, a missing position, plain numbers and an angle read without its
/// frame are errors that say so; none is read or written as something it is not.
#[test]
fn what_a_position_in_a_fits_file_loses_is_named() -> io::Result<()> {
    let files = ["fits_units/positions-lost.fits"];
    let (printed, _) = run("fits-positions-lost", LOST, &files, &[])?;
    assert_eq!(printed, LOST_PRINTED);
    Ok(())
}
