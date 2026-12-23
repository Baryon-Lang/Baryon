//! Frames with columns of sky positions, built and run (roadmap 4.2.6.5 and 4.2.6.12, decision 0100,
//! rules 7 and 8): what each operation on a frame does to such a column, and how `Table.read` and
//! `Table.write` keep its frame, as `AstroPy` 8.0.3 does.
//!
//! The files are those of `tests/fixtures/ecsv_tables`, which `generate.py` there wrote.

use super::time_columns::{fixture, run};
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Every operation that keeps the rows or chooses among them, on stars with and without a distance.
const STARS: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.time import Time


class Star(Struct):
    name: str
    place: SkyCoord
    flux: Quantity[u.Jy]


class Flag(Struct):
    name: str
    good: bool


class Seen(Struct):
    place: SkyCoord


def main() -> Raises[None, ValueError]:
    stars = DataFrame([
        Star("a", SkyCoord(ra=10.5 * u.deg, dec=-5.0 * u.deg), 1.5 * u.Jy),
        Star("b", SkyCoord("00h42m44.3s", "+41d16m09s"), 0.5 * u.Jy),
        Star("a", SkyCoord(ra=20.25 * u.deg, dec=41.2 * u.deg, distance=3.0 * u.pc), 2.5 * u.Jy),
    ])
    print(stars)
    m31 = SkyCoord(ra=10.68 * u.deg, dec=41.27 * u.deg)
    print(stars[stars.place.dec.degree > 41.25])
    print(stars.sort_values("flux").place.ra.degree)
    print(stars[1:].place.galactic.l.degree)
    print(stars.head(1), len(stars.place), stars.place[1].separation(m31).degree)
    for star in stars.itertuples():
        print(star.name, star.place.ra.degree, star.flux)
    for name, group in stars.groupby("name"):
        print(name, group.place.dec.degree)
    print(concat([stars, stars[:1]]).place.distance)
    print(stars.merge(DataFrame([Flag("a", True)]), on="name"))
    print(stars.copy().assign(near=m31)[["name", "near"]])
    moved = stars.copy()
    moved.place = stars.place.galactic
    print(moved)
    print(moved.assign(l=stars.place.galactic.l.degree).drop(columns=["place", "flux"]))
    # A position in degrees beside one a transform left in radians.
    mixed = DataFrame([Seen(stars.place[0]), Seen(moved_back(stars.place[1]))])
    print(mixed, mixed[0:0])
    print(concat([mixed, DataFrame([Seen(stars.place[2])])]).place.ra.degree)
    # Motions and times of observation stay with their rows.
    seen = Time(["2025-01-01", "2025-01-02"], scale="tt")
    fast = SkyCoord(
        ra=Array([1.0, 2.0]) * u.deg, dec=Array([3.0, 4.0]) * u.deg,
        pm_ra_cosdec=Array([5.0, 6.0]) * u.mas / u.yr, pm_dec=Array([7.0, 8.0]) * u.mas / u.yr,
        obstime=seen,
    )
    twice = concat([DataFrame({"place": fast[1:]}), DataFrame({"place": fast[:1]})])
    last = twice.place[0]
    when = last.obstime
    if when is not None:
        print(last.pm_dec, when.iso, len(twice))
    print(DataFrame({"place": stars.place[2:].galactocentric}))


def moved_back(place: SkyCoord) -> SkyCoord:
    """`place`, held as a transform holds it."""
    return place.galactic.icrs
"#;

/// What [`STARS`] prints.
const STARS_PRINTED: &str = r"  name                                    place  flux
                                     deg,deg,pc    Jy
0    a                            10.5,-5.0,nan   1.5
1    b 10.684583333333332,41.26916666666666,nan   0.5
2    a                           20.25,41.2,3.0   2.5
  name                                place  flux
                                    deg,deg    Jy
0    b 10.684583333333332,41.26916666666666   0.5
[10.68458333 10.5        20.25      ]
[121.17424437 128.89576962]
  name     place  flux
         deg,deg    Jy
0    a 10.5,-5.0   1.5 3 0.0035442595790711163
a 10.5 1.5 Jy
b 10.684583333333332 0.5 Jy
a 20.25 2.5 Jy
a [-5.  41.2]
b [41.26916667]
[nan nan  3. nan] pc
  name          place  flux  good
           deg,deg,pc    Jy      
0    a  10.5,-5.0,nan   1.5  True
1    a 20.25,41.2,3.0   2.5  True
  name        near
           deg,deg
0    a 10.68,41.27
1    b 10.68,41.27
2    a 10.68,41.27
  name                                                   place  flux
                                                    deg,deg,pc    Jy
0    a               116.71183085219594,-67.75769346313785,nan   1.5
1    b              121.17424437341866,-21.572888994556944,nan   0.5
2    a 128.8957696200598,-21.329168327899588,2.999999999999998   2.5
  name           l
0    a  116.711831
1    b  121.174244
2    a  128.895770
                                 place
                               deg,deg
0                            10.5,-5.0
1 10.684583333333332,41.26916666666672 Empty DataFrame
Columns: [place]
Index: []
[10.5        10.68458333 20.25      ]
8.0 mas / yr 2025-01-02 00:00:00.000 2
                                                    place
                                                 pc,pc,pc
0 -8123.730845055174,2.1749477082538213,19.71332145191726
";

/// Filtering, sorting by another column, grouping, stacking, joining and replacing keep each
/// position with its row, its distance, its motion and its time, and leave no memory behind.
#[test]
fn a_frame_keeps_its_positions() -> io::Result<()> {
    let (printed, _) = run("position-columns", STARS, &[], &[])?;
    assert_eq!(printed, STARS_PRINTED);
    Ok(())
}

/// Stacks two frames of reference, two equinoxes, or a position with a time of observation and one
/// without, whichever `CASE` says.
const TWO_FRAMES: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import FK5, SkyCoord
from astrobaryon.time import Time


class Star(Struct):
    place: SkyCoord


def main() -> Raises[None, ValueError]:
    one = SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg)
    old = SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg, frame="fk5", equinox="J1975")
    new = SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg, frame="fk5")
    seen = SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg, obstime=Time("2025-01-01"))
    CASE
"#;

/// One column never holds two frames of reference (decision 0100, rule 7): the program stops and
/// says why, where `AstroPy` raises "Input coords are inconsistent."
#[test]
fn two_frames_of_reference_stop_the_program() -> io::Result<()> {
    let stacked = "print(concat([DataFrame([Star(one)]), DataFrame([Star(one.galactic)])]))";
    let cases = [
        (
            stacked,
            "has one frame: use `transform_to` on the others first",
        ),
        (
            "print(DataFrame([Star(new), Star(old)]))",
            "different equinoxes",
        ),
        (
            "print(DataFrame([Star(one), Star(seen)]))",
            "for all of them or for none",
        ),
    ];
    for (number, (case, message)) in cases.into_iter().enumerate() {
        let program = TWO_FRAMES.replace("CASE", case);
        let name = format!("position-columns-frames-{number}");
        let directory = package(&name, &[("main.byn", program.trim_start())])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert!(!ran.status.success());
        assert!(stderr(&ran).contains(message), "{}", stderr(&ran));
    }
    Ok(())
}

/// Reads a column of positions in each frame a `SkyCoord` has by name and writes the table again, then
/// reads and writes what `AstroPy` does not: no rows, and positions a program made.
const FILES: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import FK4, SkyCoord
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
    true_: SkyCoord
    hcrs: SkyCoord
    earth: SkyCoord
    moving: SkyCoord
    seen: SkyCoord
    days: SkyCoord
    extra: SkyCoord
    when: Time
    flux: Quantity[u.Jy]


class Far(Struct):
    place: SkyCoord


def main() -> Raises[None, OSError | ValueError]:
    rows: DataFrame[All] = Table.read("positions.ecsv", columns={"true_": "true"})
    Table.write(rows, "written.ecsv", columns={"true_": "true"})
    far: DataFrame[Far] = Table.read("positions-far.ecsv")
    for distance in far.place.distance.value:
        print(distance)
    for one in far.place:
        print(one.pm_b.value)
    for one in far.place:
        print(one.radial_velocity.value)
    Table.write(rows[0:0], "none.ecsv")
    none: DataFrame[All] = Table.read("none.ecsv", columns={"true_": "true_"})
    assert len(none) == 0 and none.fk4.frame_name == "fk4noeterms"
    turned = far.copy()
    turned.place = far.place.transform_to(FK4())
    Table.write(turned, "turned.ecsv")
    back: DataFrame[Far] = Table.read("turned.ecsv")
    for row in range(3):
        assert back.place[row].ra.degree == turned.place[row].ra.degree
        assert back.place[row].separation(turned.place[row]).degree < 1e-13
    made = DataFrame([Far(SkyCoord(1.0 * u.deg, 2.0 * u.deg, frame="fk4"))])
    Table.write(made, "made.ecsv")
    print(Table.info("positions.ecsv").struct("All"))
"#;

/// The header `AstroPy` writes for a position made in FK4 without a time of observation: the equinox and
/// the time are one object, which the header holds once.
const MADE: &str = r"# %ECSV 1.0
# ---
# datatype:
# - {name: place.ra, unit: deg, datatype: float64}
# - {name: place.dec, unit: deg, datatype: float64}
# meta: !!omap
# - __serialized_columns__:
#     place:
#       __class__: astropy.coordinates.sky_coordinate.SkyCoord
#       dec: !astropy.table.SerializedColumn
#         __class__: astropy.coordinates.angles.core.Latitude
#         unit: &id002 !astropy.units.Unit {unit: deg}
#         value: !astropy.table.SerializedColumn {name: place.dec}
#       equinox: &id001 !astropy.time.Time {format: byear_str, in_subfmt: '*', jd1: 2433282.0, jd2: 0.4234590499982005, out_subfmt: '*',
#         precision: 3, scale: tt}
#       frame: fk4
#       obstime: *id001
#       ra: !astropy.table.SerializedColumn
#         __class__: astropy.coordinates.angles.core.Longitude
#         unit: *id002
#         value: !astropy.table.SerializedColumn {name: place.ra}
#         wrap_angle: !astropy.coordinates.Angle
#           unit: *id002
#           value: 360.0
#       representation_type: spherical
# schema: astropy-2.0
place.ra place.dec
1.0 2.0
";

/// Positions in every frame come back byte for byte, in the units a `SkyCoord` holds, and
/// `Table.info` names the field that reads each.
#[test]
fn positions_in_a_file_keep_their_frame() -> io::Result<()> {
    let files = [
        "ecsv_tables/positions.ecsv",
        "ecsv_tables/positions-far.ecsv",
    ];
    let kept = ["written.ecsv", "made.ecsv"];
    let (printed, written) = run("positions-files", FILES, &files, &kept)?;
    let expected = fs::read_to_string(fixture("ecsv_tables/positions-far-expected.txt"))?;
    let original = fs::read_to_string(fixture("ecsv_tables/positions.ecsv"))?;
    assert_eq!(String::from_utf8_lossy(&written[0]), original);
    assert_eq!(String::from_utf8_lossy(&written[1]), MADE);
    assert_eq!(printed, format!("{expected}{FILES_STRUCT}"));
    Ok(())
}

/// The struct [`FILES`] prints.
const FILES_STRUCT: &str = r#"class All(Struct):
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


table: DataFrame[All] = Table.read("positions.ecsv")
"#;

/// Reads columns that say more than the reader holds, or no positions, and writes what a file does not
/// hold, and prints each error.
const LOST: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, EarthLocation, SkyCoord
from astrobaryon.table import Table
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


class One(Struct):
    place: SkyCoord


class Angle(Struct):
    ra: Quantity[u.deg]


def attempt(name: str) -> None:
    try:
        one: DataFrame[One] = Table.read("positions-lost.ecsv", columns={"place": name})
        print(name, one)
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error.strerror)


def store(place: SkyCoord, path: str) -> None:
    try:
        Table.write(DataFrame([One(place)]), path)
        print("written")
    except ValueError as error:
        print(error.message)
    except OSError as error:
        print(error.strerror)


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    for name in ["horizontal", "centred", "cartesian", "sited", "utc", "gap", "ra", "dec"]:
        attempt(name)
    try:
        angle: DataFrame[Angle] = Table.read("positions-lost.ecsv", columns={"ra": "gap.ra"})
        print(angle)
    except ValueError as error:
        print(error.message)
    print(Table.info("positions-lost.ecsv").struct("Lost"))
    site = EarthLocation.from_geodetic(-155.5 * u.deg, 19.8 * u.deg, 4200.0 * u.m)
    star = SkyCoord(1.0 * u.deg, 2.0 * u.deg)
    seen = star.transform_to(AltAz(obstime=Time("2024-01-01 12:00:00"), location=site))
    store(seen, "seen.ecsv")
    store(seen.icrs, "seen.ecsv")
    store(star, "star.fits")
"#;

/// What [`LOST`] prints.
const LOST_PRINTED: &str = r#"positions-lost.ecsv: the column 'horizontal' is in the frame 'altaz', which `Table` does not read yet
positions-lost.ecsv: the column 'centred' is in the frame 'galactocentric', which `Table` does not read yet
positions-lost.ecsv: the column 'cartesian' is stored with `representation_type` cartesian, which `Table` does not read yet
positions-lost.ecsv: the column 'sited' has an obstime with a location, not read yet
positions-lost.ecsv: the column 'utc' has an equinox in the scale utc, not in TT
column 'gap.ra', row 2: there is no position here, and a `SkyCoord` cannot be missing
positions-lost.ecsv: the column 'ra' holds float64, not positions; read it as that type and make a `SkyCoord` of it
positions-lost.ecsv: the table has no column 'dec'; it has horizontal.az, horizontal.alt, horizontal.distance, centred.x, centred.y, centred.z, cartesian.x, cartesian.y, cartesian.z, sited.ra, sited.dec, utc.ra, utc.dec, gap.ra, gap.dec, ra
positions-lost.ecsv: the column 'gap.ra' is stored as part of 'gap', a SkyCoord, whose frame it would lose; read that as a `SkyCoord`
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


table: DataFrame[Lost] = Table.read("positions-lost.ecsv")
positions in the frame 'altaz' cannot be written to an ECSV file yet; transform them first, with `place.icrs`
these positions carry the place or the air of a frame they came through, which an ECSV file would lose; make them again, `SkyCoord(c.ra, c.dec)`
star.fits: the column 'place' holds positions, which `Table` reads and writes in ECSV files, not yet in FITS files
"#;

/// A frame of a place, x, y and z, a missing position, plain numbers and an angle read without its
/// frame are errors that say so; none is read or written as something it is not.
#[test]
fn what_a_position_does_not_hold_is_named() -> io::Result<()> {
    let files = ["ecsv_tables/positions-lost.ecsv"];
    let (printed, _) = run("positions-lost", LOST, &files, &[])?;
    assert_eq!(printed, LOST_PRINTED);
    Ok(())
}
