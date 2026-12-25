//! Columns of times in FITS tables, read and written by `Table` of `astrobaryon.table` (roadmap
//! 4.2.6.11, decision 0100, rules 4 and 6), as `AstroPy` 8.0.3 reads and writes them.
//!
//! The files are those of `tests/fixtures/fits_units`, which `generate.py` there wrote; it also
//! prints the times `AstroPy` reads from `dates.fits`.

use super::time_columns::{fixture, run};
use std::{fs, io};

/// Reads a column in each scale and writes the table again, then reads times in every other form a
/// FITS file may have, as times and as plain numbers.
const TIMES: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Row(Struct):
    id: i64
    tai: Time
    tcb: Time
    tcg: Time
    tdb: Time
    tt: Time
    ut1: Time
    utc: Time
    flux: Quantity[f32, u.Jy]
    leap: Time


class One(Struct):
    x: Time


class Number(Struct):
    x: f64


def attempt(path: str, name: str) -> Raises[None, OSError]:
    try:
        one: DataFrame[One] = Table.read(path, columns={"x": name})
        print(name, one.x.scale, one.x.format, one.x.precision)
        for time in one.x:
            print(time.jd1, time.jd2)
    except ValueError as error:
        print(error.message)
    try:
        plain: DataFrame[Number] = Table.read(path, columns={"x": name})
        print(name, plain.x)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    rows: DataFrame[Row] = Table.read("times.fits")
    Table.write(rows, "written.fits")
    Table.write(rows[0:0], "none.fits")
    none: DataFrame[Row] = Table.read("none.fits")
    print(len(none), none.ut1.scale, rows.leap.isot[0], rows.ut1.format)
    print(Table.info("dates.fits"))
    print(Table.info("dates.fits").struct("Row"))
    print(Table.info("elapsed.fits").struct("Row"))
    info = Table.info("elapsed.fits")
    for note in info.meta:
        print(note, info.meta[note])
    names = ["mjd", "own", "unit", "old", "iso", "gap", "empty", "site", "gps", "seconds", "sky"]
    for name in names:
        attempt("dates.fits", name)
    attempt("elapsed.fits", "mjd")
    attempt("elapsed.fits", "iso")
"#;

/// What [`TIMES`] prints.
const TIMES_PRINTED: &str = r#"0 ut1 2016-12-31T23:59:60.500 jd
dates.fits: 3 rows, 11 columns
name     type     unit  missing
mjd      Time
own      Time     d
unit     Time
old      Time
iso      Time
gap      Time           1
empty    Time           1
site     float64
gps      float64
seconds  float64  s
sky      float64
class Row(Struct):
    mjd: Time
    own: Time
    unit: Time
    old: Time
    iso: Time
    # "gap": Time, which `Table` does not read yet
    # "empty": Time, which `Table` does not read yet
    site: f64
    gps: f64
    seconds: Quantity[u.s]
    sky: f64


table: DataFrame[Row] = Table.read("dates.fits")
class Row(Struct):
    mjd: f64
    own: Quantity[u.d]
    unit: f64
    old: f64
    iso: Time
    gap: f64 | None
    # "empty": Time, which `Table` does not read yet
    site: f64
    gps: f64
    seconds: Quantity[u.s]
    sky: f64


table: DataFrame[Row] = Table.read("elapsed.fits")
TCTYP1 TDB
TRPOS1 BARYCENTER
TCTYP2 TIME
TCTYP4 IAT
TCTYP6 TT
TCTYP8 TT
TRPOS8 TOPOCENTER
TCTYP9 GPS
TCTYP10 TT
TCTYP11 RA---TAN
TIMESYS TCG
OBSGEO-X 1.0
OBSGEO-Y 2.0
OBSGEO-Z 6371000.0
MJDREF 50814.0
mjd tdb mjd 3
2451545.0 0.0
2458850.0 -0.37654321100126253
2460000.0 0.5
dates.fits: the column 'mjd' holds times; declare the field as a `Time`
own tcg mjd 3
2451545.0 0.0
2458850.0 -0.37654321100126253
2460000.0 0.5
dates.fits: the column 'own' holds times; declare the field as a `Time`
unit tcg mjd 3
2451545.0 0.0
2458850.0 -0.37654321100126253
2460000.0 0.5
dates.fits: the column 'unit' holds times; declare the field as a `Time`
old tai mjd 3
2451545.0 0.0
2458850.0 -0.37654321100126253
2460000.0 0.5
dates.fits: the column 'old' holds times; declare the field as a `Time`
iso utc fits 4
2458850.0 -0.4569044363425926
2451544.0 -0.5
2460370.0 0.0
dates.fits: the column 'iso' holds times; declare the field as a `Time`
dates.fits: column 'gap', row 2: there is no time here, and a `Time` cannot be missing; `fits.getdata` reads the column as it is
dates.fits: the column 'gap' holds times; declare the field as a `Time`
dates.fits: column 'empty', row 2: there is no time here, and a `Time` cannot be missing; `fits.getdata` reads the column as it is
dates.fits: the column 'empty' holds times; declare the field as a `Time`
dates.fits: the column 'site' holds float64, not times; read it as that type and make a `Time` of it
site [51544.5        58849.12345679 60000.        ]
dates.fits: the column 'gps' holds float64, not times; read it as that type and make a `Time` of it
gps [51544.5        58849.12345679 60000.        ]
dates.fits: the column 'seconds' holds float64, not times; read it as that type and make a `Time` of it
dates.fits: the column 'seconds' has the unit 's', which its field would lose; declare the field as a `Quantity`
dates.fits: the column 'sky' holds float64, not times; read it as that type and make a `Time` of it
sky [51544.5        58849.12345679 60000.        ]
elapsed.fits: the column 'mjd' holds float64, not times; read it as that type and make a `Time` of it
mjd [51544.5        58849.12345679 60000.        ]
iso utc fits 4
2458850.0 -0.4569044363425926
2451544.0 -0.5
2460370.0 0.0
elapsed.fits: the column 'iso' holds times; declare the field as a `Time`
"#;

/// Every bit of a time comes back, in each scale, and the file is written as `AstroPy` writes it.
/// Times in one number or as text have `AstroPy`'s bits, and those that say more than a `Time`
/// holds are numbers.
#[test]
fn times_in_a_fits_file_keep_their_bits_and_scale() -> io::Result<()> {
    let files = ["times.fits", "dates.fits", "elapsed.fits"];
    let files = files.map(|name| format!("fits_units/{name}"));
    let files = files.each_ref().map(String::as_str);
    let (printed, written) = run("fits-times", TIMES, &files, &["written.fits"])?;
    assert_eq!(printed, TIMES_PRINTED);
    assert_eq!(written[0], fs::read(fixture("fits_units/times.fits"))?);
    Ok(())
}
