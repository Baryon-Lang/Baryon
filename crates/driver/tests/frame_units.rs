//! Checking frames whose columns have units, and `Table.read` and `Table.write` of
//! `astrobaryon.table` (roadmap 4.2.6.3, decision 0100), end to end: programs go through the
//! parser, the syntax check, the resolver and the checker, and the rendered diagnostics are
//! compared in full. What such programs print is tested in `build/frame_units.rs`.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The operations that would lose a unit or have no unit for their result.
const FRAMES: &str = r#"
import fits
from astrobaryon import units as u


class Star(Struct):
    kind: i64
    d: Quantity[u.pc]


class Kind(Struct):
    kind: i64
    limit: f64


class Gap(Struct):
    d: Quantity[u.pc] | None


def changes(stars: InOut[DataFrame[Star]], kinds: DataFrame[Kind], gap: DataFrame[Gap]):
    stars.d = Array([1.0, 2.0])
    stars.d = Array([1.0, 2.0]) * u.s
    print(stars.describe())
    print(kinds.merge(stars, on="kind", how="left"))
    near = stars[stars.d > 1.0]


def files(stars: DataFrame[Star]) -> Raises[None, OSError | ValueError]:
    stars.to_csv("a.csv")
    stars.to_parquet("a.parquet")
    fits.writeto("a.fits", stars)
    a: DataFrame[Star] = DataFrame.read_csv("a.csv")
    b: DataFrame[Star] = DataFrame.read_parquet("a.parquet")
    c: DataFrame[Star] = fits.getdata("a.fits", 1)
"#;

/// What the checker reports for [`FRAMES`], in source order.
const FRAMES_REPORTED: &str = r#"error: a column of a `DataFrame` cannot hold `Quantity[f64, pc] | None` yet
  --> main.byn:19:83
   |
19 | def changes(stars: InOut[DataFrame[Star]], kinds: DataFrame[Kind], gap: DataFrame[Gap]):
   |                                                                                   ^^^ the field `d` would be such a column
   = note: a column holds numbers, `bool` or `str` today, any of which may be `None`, or floats with a unit, `Quantity[u.pc]`, `datetime`s, `timedelta`s, `Time`s or `SkyCoord`s, which may not

error: expected `Quantity[Array[f64, 1], pc]`, found `Array[f64, 1]`
  --> main.byn:20:15
   |
20 |     stars.d = Array([1.0, 2.0])
   |               ^^^^^^^^^^^^^^^^^ the target holds `Quantity[Array[f64, 1], pc]`

error: `s` and `pc` are different kinds of unit
  --> main.byn:21:15
   |
21 |     stars.d = Array([1.0, 2.0]) * u.s
   |               ^^^^^^^^^^^^^^^^^^^^^^^ cannot be converted
   = note: `s` reduces to `s` and `pc` to `30856775814913670 m`

error: `describe` cannot describe the column `d`, which holds `Quantity[f64, pc]`
  --> main.byn:22:11
   |
22 |     print(stars.describe())
   |           ^^^^^^^^^^^^^^^^ a column with a unit
   = note: its result puts a count and a mean in one column, and a count has no unit; describe the numbers alone, `df.assign(d=df.d.value).describe()`

error: `>` cannot compare `Quantity[Array[f64, 1], pc]` and `f64`
  --> main.byn:24:25
   |
24 |     near = stars[stars.d > 1.0]
   |                         ^^^^^^ not two quantities
   = note: two quantities of one kind compare, and two units with `==` or `!=`

error: a `DataFrame` is indexed by a column's name, a row's number, a mask or a slice, found `bool`
  --> main.byn:24:18
   |
24 |     near = stars[stars.d > 1.0]
   |                  ^^^^^^^^^^^^^ does not choose a column or rows
   = note: write a column's name as a string literal, `df["price"]`, a row's number, `df[0]`, a mask, an `Array[bool, 1]` such as `df[df.price > 100.0]`, or a slice, `df[1:3]`

error: `to_csv` cannot write the column `d` of type `Quantity[f64, pc]` yet
  --> main.byn:28:5
   |
28 |     stars.to_csv("a.csv")
   |     ^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here has no unit: `Table.read` and `Table.write` of `astrobaryon.table` keep units, in an ECSV file

error: `to_parquet` cannot write the column `d` of type `Quantity[f64, pc]` yet
  --> main.byn:29:5
   |
29 |     stars.to_parquet("a.parquet")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here has no unit: `Table.read` and `Table.write` of `astrobaryon.table` keep units, in an ECSV file

error: `fits.writeto` cannot write the column `d` of type `Quantity[f64, pc]` to a table
  --> main.byn:30:5
   |
30 |     fits.writeto("a.fits", stars)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here has no unit: `Table.read` and `Table.write` of `astrobaryon.table` keep units, in an ECSV file

error: `DataFrame.read_csv` cannot read the column `d` of type `Quantity[f64, pc]` yet
  --> main.byn:31:26
   |
31 |     a: DataFrame[Star] = DataFrame.read_csv("a.csv")
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here has no unit: `Table.read` and `Table.write` of `astrobaryon.table` keep units, in an ECSV file

error: `DataFrame.read_parquet` cannot read the column `d` of type `Quantity[f64, pc]` yet
  --> main.byn:32:26
   |
32 |     b: DataFrame[Star] = DataFrame.read_parquet("a.parquet")
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here has no unit: `Table.read` and `Table.write` of `astrobaryon.table` keep units, in an ECSV file

error: `fits.getdata` cannot read the column `d` of type `Quantity[f64, pc]` from a table
  --> main.byn:33:26
   |
33 |     c: DataFrame[Star] = fits.getdata("a.fits", 1)
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here has no unit: `Table.read` and `Table.write` of `astrobaryon.table` keep units, in an ECSV file"#;

/// A plain array, a quantity of another kind, `describe`, a join that leaves gaps, a comparison
/// with a plain number and a field that may be `None` are each refused, and so is each file that
/// holds plain numbers, with a note that names `Table`.
#[test]
fn a_unit_is_never_lost() {
    assert_eq!(check_one(FRAMES), FRAMES_REPORTED);
}

/// Mistakes in the calls of `Table.read` and `Table.write`.
const TABLES: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table
from datetime import timedelta

class Star(Struct):
    color: Quantity[u.mag]
    d: Quantity[u.pc]


class Wave(Struct):
    z: timedelta


def reads(names: dict[str, str]) -> Raises[None, OSError | ValueError]:
    a = Table.read("a.ecsv")
    b: DataFrame[Star] = Table.read()
    c: DataFrame[Star] = Table.read("a.ecsv", memmap=True)
    d: DataFrame[Star] = Table.read("a.ecsv", columns={"colour": "B-V"})
    e: DataFrame[Star] = Table.read("a.ecsv", columns=names)
    f: DataFrame[Star] = Table.read("a.ecsv", columns={"d": "x", "d": "y"})
    g: DataFrame[Wave] = Table.read("a.ecsv")
    h: DataFrame[Star] = Table.read(3, format=1)
    i: DataFrame[Star] = Table.read("a.fits", hdu=2.5)
    j: DataFrame[Star] = Table.read("a.vot", table_id="far", hdu=1)


def writes(stars: DataFrame[Star]) -> Raises[None, OSError | ValueError]:
    Table.write(stars)
    Table.write([1.0], "a.ecsv")
    Table.write(stars, "a.ecsv", overwrite="yes", delimiter=",")


def forgets(stars: DataFrame[Star]):
    Table.write(stars, "a.ecsv")
"#;

/// What the checker reports for [`TABLES`], in source order.
const TABLES_REPORTED: &str = r#"error: `Table.read` needs the frame's type from the context
  --> main.byn:15:9
   |
15 |     a = Table.read("a.ecsv")
   |         ^^^^^^^^^^^^^^^^^^^^ which columns, of which types?
   = note: a compiled program must know the columns before it reads the file: write them as the fields of a struct and annotate the variable, `stars: DataFrame[Star] = Table.read(path)`

error: `Table.read` takes the path of the file
  --> main.byn:16:26
   |
16 |     b: DataFrame[Star] = Table.read()
   |                          ^^^^^^^^^^^^ wrong arguments
   = note: for example `stars: DataFrame[Star] = Table.read("stars.ecsv")`

error: `Table.read` does not take `memmap`
  --> main.byn:17:47
   |
17 |     c: DataFrame[Star] = Table.read("a.ecsv", memmap=True)
   |                                               ^^^^^^ not a keyword it has
   = note: it takes the path, `format=`, `columns=`, `readme=`, `hdu=` and `table_id=`

error: `DataFrame[Star]` has no column `colour`
  --> main.byn:18:56
   |
18 |     d: DataFrame[Star] = Table.read("a.ecsv", columns={"colour": "B-V"})
   |                                                        ^^^^^^^^ not a column
   = note: its columns are `color`, `d`

error: `columns` of `Table.read` is a dict, written out
  --> main.byn:19:55
   |
19 |     e: DataFrame[Star] = Table.read("a.ecsv", columns=names)
   |                                                       ^^^^^ not a dict of names
   = note: for example `columns={"b_v": "B-V"}`, for a field `b_v`

error: `columns` names the field `d` twice
  --> main.byn:20:66
   |
20 |     f: DataFrame[Star] = Table.read("a.ecsv", columns={"d": "x", "d": "y"})
   |                                                                  ^^^ a second time

error: `Table.read` does not take the column `z` of type `timedelta` yet
  --> main.byn:21:26
   |
21 |     g: DataFrame[Wave] = Table.read("a.ecsv")
   |                          ^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column holds floats, with a unit or without, whole numbers, complex numbers, `bool` or `str`, any of which may hold `None` when it has no unit, `Time`s or `SkyCoord`s

error: expected `str`, found `i64`
  --> main.byn:22:37
   |
22 |     h: DataFrame[Star] = Table.read(3, format=1)
   |                                     ^ a path is `str`

error: expected `str`, found `i64`
  --> main.byn:22:47
   |
22 |     h: DataFrame[Star] = Table.read(3, format=1)
   |                                               ^ `format` is `str`

error: `hdu` is a number or a name, found `f64`
  --> main.byn:23:51
   |
23 |     i: DataFrame[Star] = Table.read("a.fits", hdu=2.5)
   |                                                   ^^^ not an `int` or a `str`
   = note: for example `hdu=2`, the first HDU being 0, or `hdu="STARS"`

error: `hdu` and `table_id` are not given together
  --> main.byn:24:62
   |
24 |     j: DataFrame[Star] = Table.read("a.vot", table_id="far", hdu=1)
   |                                                              ^^^ a second choice of the table
   = note: `hdu=` chooses a table of a FITS file, and `table_id=` one of a VOTable

error: `Table.write` takes the frame, then the path of the file
  --> main.byn:28:5
   |
28 |     Table.write(stars)
   |     ^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `Table.write(stars, "stars.ecsv", overwrite=True)`

error: `Table.write` writes a `DataFrame`, found `list[f64]`
  --> main.byn:29:17
   |
29 |     Table.write([1.0], "a.ecsv")
   |                 ^^^^^ not a `DataFrame`

error: expected `bool`, found `str`
  --> main.byn:30:44
   |
30 |     Table.write(stars, "a.ecsv", overwrite="yes", delimiter=",")
   |                                            ^^^^^ `overwrite` is `bool`

error: `Table.write` does not take `delimiter`
  --> main.byn:30:51
   |
30 |     Table.write(stars, "a.ecsv", overwrite="yes", delimiter=",")
   |                                                   ^^^^^^^^^ not a keyword it has
   = note: it takes the frame, the path, `format=`, `overwrite=` and `columns=`

error: `Table.write` can fail with `OSError`, which is not handled here
  --> main.byn:34:5
   |
34 |     Table.write(stars, "a.ecsv")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`

error: `Table.write` can fail with `ValueError`, which is not handled here
  --> main.byn:34:5
   |
34 |     Table.write(stars, "a.ecsv")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`"#;

/// Each mistake is named: no type from the context, missing arguments, keywords and names that do
/// not exist, a column's type, and errors that are not handled.
#[test]
fn mistakes_in_table_calls_are_named() {
    assert_eq!(check_one(TABLES), TABLES_REPORTED);
}

/// Mistakes in the calls of `TimeSeries.read`.
const SERIES: &str = r#"
from astrobaryon.time import Time
from astrobaryon.timeseries import TimeSeries


class Light(Struct):
    time: Time


def reads() -> Raises[None, OSError | ValueError]:
    a = TimeSeries.read("a.fits", format="tess.fits")
    b: DataFrame[Light] = TimeSeries.read(format="tess.fits")
    c: DataFrame[Light] = TimeSeries.read("a.fits")
    d: DataFrame[Light] = TimeSeries.read("a.fits", format="tess.fits", time_column="t")


def forgets():
    curve: DataFrame[Light] = TimeSeries.read("a.fits", format="tess.fits")
"#;

/// What the checker reports for [`SERIES`], in source order.
const SERIES_REPORTED: &str = r#"error: `TimeSeries.read` needs the frame's type from the context
  --> main.byn:10:9
   |
10 |     a = TimeSeries.read("a.fits", format="tess.fits")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ which columns, of which types?
   = note: a compiled program must know the columns before it reads the file: write them as the fields of a struct and annotate the variable, `curve: DataFrame[Light] = TimeSeries.read(path, format="tess.fits")`

error: `TimeSeries.read` takes the path of the file
  --> main.byn:11:27
   |
11 |     b: DataFrame[Light] = TimeSeries.read(format="tess.fits")
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `curve: DataFrame[Light] = TimeSeries.read(path, format="tess.fits")`

error: `TimeSeries.read` needs `format=`
  --> main.byn:12:27
   |
12 |     c: DataFrame[Light] = TimeSeries.read("a.fits")
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^ which telescope's file?
   = note: write `format="tess.fits"` or `format="kepler.fits"`, as in AstroPy

error: `TimeSeries.read` does not take `time_column`
  --> main.byn:13:73
   |
13 |     d: DataFrame[Light] = TimeSeries.read("a.fits", format="tess.fits", time_column="t")
   |                                                                         ^^^^^^^^^^^ not a keyword it has
   = note: it takes the path, `format=` and `columns=`

error: `TimeSeries.read` can fail with `OSError`, which is not handled here
  --> main.byn:17:31
   |
17 |     curve: DataFrame[Light] = TimeSeries.read("a.fits", format="tess.fits")
   |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`

error: `TimeSeries.read` can fail with `ValueError`, which is not handled here
  --> main.byn:17:31
   |
17 |     curve: DataFrame[Light] = TimeSeries.read("a.fits", format="tess.fits")
   |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`"#;

/// `TimeSeries.read` is checked as `Table.read` is, and needs its `format=` too (roadmap
/// 4.2.6.10).
#[test]
fn mistakes_in_reading_a_light_curve_are_named() {
    assert_eq!(check_one(SERIES), SERIES_REPORTED);
}
