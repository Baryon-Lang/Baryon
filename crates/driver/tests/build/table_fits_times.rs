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

/// Reads each table of `counted.fits` as times, then as plain numbers.
const COUNTED: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Event(Struct):
    time: Time


class Plain(Struct):
    time: Quantity[u.s]


def show(name: str, column: str) -> Raises[None, OSError]:
    try:
        events: DataFrame[Event] = Table.read("counted.fits", hdu=name, columns={"time": column})
        print(events.time.scale, events.time.format)
        for time in events.time:
            print(time.iso, time.jd1, time.jd2)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError | ValueError]:
    for name in ["CHANDRA", "NICER", "BARY", "PARTS", "SCALED", "GPS", "MILLI"]:
        show(name, "TIME")
    show("GTI", "START")
    plain: DataFrame[Plain] = Table.read("counted.fits", hdu="NICER", columns={"time": "TIME"})
    print(plain.time)
    print(Table.info("counted.fits", hdu="NICER"))
"#;

/// What [`COUNTED`] prints.
const COUNTED_PRINTED: &str = r"tt mjd
2000-01-01 00:00:00.500 2451545.0 -0.499994212962963
2013-01-01 00:00:02.123 2456294.0 -0.49997542296294817
2021-10-07 13:20:00.000 2459495.0 0.05555555556659347
tt mjd
2016-01-01 00:01:06.684 2457389.0 -0.4992281944444445
2029-01-01 00:01:08.307 2462138.0 -0.4992094044444296
2037-10-07 13:21:06.184 2465339.0 0.05632157408511196
tdb mjd
2014-12-10 18:00:00.000 2457002.0 0.25
2017-09-04 14:57:46.667 2458001.0 0.12345678899998802
2023-02-25 12:00:00.000 2460001.0 0.0
tt mjd
2000-01-01 00:01:41.000 2451545.0 -0.4988310185185185
2013-01-01 00:01:42.623 2456294.0 -0.49881222851850365
2021-10-07 13:21:40.500 2459495.0 0.05671875001103799
counted.fits: the column 'TIME' holds float64, not times; read it as that type and make a `Time` of it
counted.fits: the column 'TIME' holds float64, not times; read it as that type and make a `Time` of it
counted.fits: the column 'TIME' holds float64, not times; read it as that type and make a `Time` of it
utc fits
2016-12-31 00:00:00.000 2457754.0 -0.5
2016-12-31 23:59:60.500 2457754.0 0.49999421302994174
2017-01-01 00:00:01.000 2457755.0 -0.4999884259259259
[6.30720005e+07 4.73385602e+08 7.50000000e+08] s
counted.fits: 3 rows, 1 columns
name  type     unit
TIME  float64  s
";

/// Times that count from a date in the header have the bits of `AstroPy`'s sum of that date and the
/// intervals, a day with a leap second too, and stay numbers for a field that is no `Time`.
#[test]
fn times_that_count_from_a_date_in_the_header_are_read() -> io::Result<()> {
    let (printed, _) = run("fits-counted", COUNTED, &["fits_units/counted.fits"], &[])?;
    assert_eq!(printed, COUNTED_PRINTED);
    Ok(())
}

/// Reads each table of `far.fits`, whose times leave the calendar.
const FAR: &str = r#"
from astrobaryon.table import Table
from astrobaryon.time import Time


class Event(Struct):
    time: Time


def main() -> Raises[None, OSError]:
    for name in ["UTC", "TT", "EARLY", "START", "ADDED", "MISSING"]:
        try:
            events: DataFrame[Event] = Table.read("far.fits", hdu=name, columns={"time": "TIME"})
            print(events.time.iso)
        except ValueError as error:
            print(name, error.message)
"#;

/// What [`FAR`] prints.
const FAR_PRINTED: &str = r"UTC far.fits: column 'TIME': row 2 counts 1e+17 to a day that no date can name
TT far.fits: column 'TIME': row 2 counts -1e+17 to a day that no date can name
EARLY far.fits: column 'TIME': row 2 counts -217673956800.0 to a day that no date can name
START far.fits: column 'TIME': the header counts times from a day that no date can name
ADDED far.fits: column 'TIME': the header counts times from a day that no date can name
MISSING far.fits: column 'TIME', row 2: there is no time here, and a `Time` cannot be missing; `fits.getdata` reads the column as it is
";

/// A row, the header's date or the seconds added to each row that lead to a day without a date raise
/// `ValueError`, where the arithmetic of a UTC time stopped the program (issue #3363).
#[test]
fn counted_times_past_the_calendar_raise() -> io::Result<()> {
    let (printed, _) = run("fits-far", FAR, &["fits_units/far.fits"], &[])?;
    assert_eq!(printed, FAR_PRINTED);
    Ok(())
}
