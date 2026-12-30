//! Joins on near positions and numbers, `join_skycoord` and `join_distance` of
//! `astrobaryon.table` (roadmap 4.2.6.27), checked against `AstroPy` 8.0.3. The expected output is
//! written by `tests/fixtures/table_near/record.py`, which runs the same program with `AstroPy`.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds and runs `program` as the package `name` and gives what it prints.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Every row's number is `AstroPy`'s: for its own examples, for chains of near rows, for pairs
/// right at the limit, across frames, in space, in a plane, and for hundreds of rows.
#[test]
fn near_rows_have_astropys_numbers() -> io::Result<()> {
    let program = include_str!("../fixtures/table_near/near.byn");
    let expected = include_str!("../fixtures/table_near/near.txt");
    assert_eq!(printed("table_near", program)?, expected);
    Ok(())
}

/// The worked example of `docs/reference/astrobaryon-table.md`: two tables joined on positions.
#[test]
fn tables_join_on_near_positions() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import join_skycoord


class Seen(Struct):
    place: SkyCoord
    flux: Quantity[u.Jy]


class Known(Struct):
    place: SkyCoord
    name: str


def main() -> Raises[None, ValueError]:
    seen = DataFrame([
        Seen(SkyCoord(ra=10.0 * u.deg, dec=5.0 * u.deg), 1.5 * u.Jy),
        Seen(SkyCoord(ra=11.0 * u.deg, dec=5.0 * u.deg), 0.5 * u.Jy),
        Seen(SkyCoord(ra=12.0 * u.deg, dec=5.0 * u.deg), 2.5 * u.Jy),
    ])
    known = DataFrame([
        Known(SkyCoord(ra=12.0002 * u.deg, dec=5.0 * u.deg), \"north\"),
        Known(SkyCoord(ra=10.0001 * u.deg, dec=5.0 * u.deg), \"south\"),
    ])
    first, second = join_skycoord(2.0 * u.arcsec)(seen.place, known.place)
    print(first, second)
    both = seen.assign(source=first).merge(known.assign(source=second), on=\"source\")
    print(both)
";
    let expected = "\
[1 3 2] [2 1]
   place_x  flux  source     place_y   name
   deg,deg    Jy             deg,deg       \n\
0 10.0,5.0   1.5       1 10.0001,5.0  south
1 12.0,5.0   2.5       2 12.0002,5.0  north
";
    assert_eq!(printed("table_near_positions", program)?, expected);
    Ok(())
}

/// A search that does not fit its distance, a position without a distance, a number that is not
/// finite and points of different sizes each raise a `ValueError` that says so.
#[test]
fn near_joins_say_what_they_cannot_take() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import join_distance, join_skycoord


def main() -> Raises[None, ValueError]:
    sky = SkyCoord(ra=Array([1.0, 2.0]) * u.deg, dec=Array([1.0, 2.0]) * u.deg)
    try:
        join_skycoord(1.0 * u.deg, distance_func=\"search_around_3d\")
    except ValueError as e:
        print(e)
    try:
        join_skycoord(1.0 * u.pc, distance_func=\"search_around_sky\")
    except ValueError as e:
        print(e)
    try:
        first, second = join_skycoord(1.0 * u.pc, distance_func=\"search_around_3d\")(sky, sky)
        print(first, second)
    except ValueError as e:
        print(e)
    try:
        first, second = join_distance(0.1)(Array([1.0, float(\"nan\")]), Array([1.0]))
        print(first, second)
    except ValueError as e:
        print(e)
    try:
        first, second = join_distance(0.1)(Array([[1.0, 2.0]]), Array([[1.0]]))
        print(first, second)
    except ValueError as e:
        print(e)
";
    let expected = "\
an angle needs distance_func \"search_around_sky\", not 'search_around_3d'
a length needs distance_func \"search_around_3d\", not 'search_around_sky'
Catalog coordinates cannot contain NaN entries: each position needs a distance
data must be finite, check for nan or inf values
x must consist of vectors of length 1 but has shape (1, 2)
";
    assert_eq!(printed("table_near_errors", program)?, expected);
    Ok(())
}
