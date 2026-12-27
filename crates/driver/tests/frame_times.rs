//! Checking frames with columns of times (roadmap 4.2.6.4, decision 0100), end to end: programs go
//! through the parser, the syntax check, the resolver and the checker, and the rendered diagnostics
//! are compared in full. What such programs print is tested in `build/time_columns.rs`.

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

/// The operations that would lose a time's scale, or that a column of times does not have yet.
const FRAMES: &str = r#"
import fits
from astrobaryon.time import Time


class Shot(Struct):
    kind: i64
    when: Time
    flux: f64


class Kind(Struct):
    kind: i64
    limit: f64


class Gap(Struct):
    when: Time | None


def changes(shots: InOut[DataFrame[Shot]], kinds: DataFrame[Kind], gap: DataFrame[Gap]):
    shots.when = Array([1.0, 2.0])
    print(shots.describe())
    print(shots.groupby("when").sum())
    print(shots.groupby("kind").agg(middle=("when", "mean")))
    print(shots.merge(shots, on="when"))
    print(kinds.merge(shots, on="kind", how="left"))
    print(shots.drop_duplicates())
    print(shots[shots.when > 2460000.5])


def files(shots: DataFrame[Shot]) -> Raises[None, OSError | ValueError]:
    shots.to_csv("a.csv")
    shots.to_parquet("a.parquet")
    fits.writeto("a.fits", shots)
    a: DataFrame[Shot] = DataFrame.read_csv("a.csv")
"#;

/// What the checker reports for [`FRAMES`], in source order.
const FRAMES_REPORTED: &str = r#"error: a column of a `DataFrame` cannot hold `Time[f64] | None` yet
  --> main.byn:20:83
   |
20 | def changes(shots: InOut[DataFrame[Shot]], kinds: DataFrame[Kind], gap: DataFrame[Gap]):
   |                                                                                   ^^^ the field `when` would be such a column
   = note: a column holds numbers, `bool` or `str` today, any of which may be `None`, or floats with a unit, `Quantity[u.pc]`, `datetime`s, `timedelta`s, `Time`s or `SkyCoord`s, which may not

error: expected `Time[Array[f64, 1]]`, found `Array[f64, 1]`
  --> main.byn:21:18
   |
21 |     shots.when = Array([1.0, 2.0])
   |                  ^^^^^^^^^^^^^^^^^ the target holds `Time[Array[f64, 1]]`

error: `describe` cannot describe the column `when`, which holds `Time[f64]`
  --> main.byn:22:11
   |
22 |     print(shots.describe())
   |           ^^^^^^^^^^^^^^^^ a column of times
   = note: make a column of numbers from the times, `df.assign(day=df.when.mjd)`, and use that

error: the column `when` holds `Time[f64]`, which `groupby` cannot group by
  --> main.byn:23:25
   |
23 |     print(shots.groupby("when").sum())
   |                         ^^^^^^ times
   = note: make a column of numbers from the times, `df.assign(day=df.when.mjd)`, and use that

error: `agg` cannot reduce `when`, a column of times, with `mean`
  --> main.byn:24:45
   |
24 |     print(shots.groupby("kind").agg(middle=("when", "mean")))
   |                                             ^^^^^^ a column of times
   = note: a column of times has `count`, `size`, `first`, `last`, `min` and `max`; for the rest make a column of numbers from the times, `df.assign(day=df.when.mjd)`

error: the column `when` holds `Time[f64]`, which `merge` cannot join on
  --> main.byn:25:33
   |
25 |     print(shots.merge(shots, on="when"))
   |                                 ^^^^^^ times
   = note: make a column of numbers from the times, `df.assign(day=df.when.mjd)`, and use that

error: this join would leave gaps in the column `when`, which holds `Time[f64]`
  --> main.byn:26:11
   |
26 |     print(kinds.merge(shots, on="kind", how="left"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a column of times cannot hold `None` yet
   = note: `how="inner"`, the default, keeps only the rows both frames have, so it leaves none

error: `drop_duplicates` cannot compare the column `when`, which holds `Time[f64]`, yet
  --> main.byn:27:11
   |
27 |     print(shots.drop_duplicates())
   |           ^^^^^^^^^^^^^^^^^^^^^^^ times
   = note: name the columns of real numbers to compare with `subset=`

error: `>` cannot compare `Time[Array[f64, 1]]` and `f64`
  --> main.byn:28:27
   |
28 |     print(shots[shots.when > 2460000.5])
   |                           ^^^^^^^^^^^^ no such operation
   = note: a time compares with another time, such as `Time("2026-01-01")` or `Time(2461041.5, format="jd")`

error: a `DataFrame` is indexed by a column's name, a row's number, a mask or a slice, found `bool`
  --> main.byn:28:17
   |
28 |     print(shots[shots.when > 2460000.5])
   |                 ^^^^^^^^^^^^^^^^^^^^^^ does not choose a column or rows
   = note: write a column's name as a string literal, `df["price"]`, a row's number, `df[0]`, a mask, an `Array[bool, 1]` such as `df[df.price > 100.0]`, or a slice, `df[1:3]`

error: `to_csv` cannot write the column `when` of type `Time[f64]` yet
  --> main.byn:32:5
   |
32 |     shots.to_csv("a.csv")
   |     ^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no times, whose scale would be lost: `Table.read` and `Table.write` of `astrobaryon.table` keep it, in an ECSV file

error: `to_parquet` cannot write the column `when` of type `Time[f64]` yet
  --> main.byn:33:5
   |
33 |     shots.to_parquet("a.parquet")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no times, whose scale would be lost: `Table.read` and `Table.write` of `astrobaryon.table` keep it, in an ECSV file

error: `fits.writeto` cannot write the column `when` of type `Time[f64]` to a table
  --> main.byn:34:5
   |
34 |     fits.writeto("a.fits", shots)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no times, whose scale would be lost: `Table.read` and `Table.write` of `astrobaryon.table` keep it, in an ECSV file

error: `DataFrame.read_csv` cannot read the column `when` of type `Time[f64]` yet
  --> main.byn:35:26
   |
35 |     a: DataFrame[Shot] = DataFrame.read_csv("a.csv")
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no times, whose scale would be lost: `Table.read` and `Table.write` of `astrobaryon.table` keep it, in an ECSV file"#;

/// A plain array or number never stands for times, a file that would lose their scale is refused,
/// and what is not built says what to write instead.
#[test]
fn a_scale_is_never_lost() {
    assert_eq!(check_one(FRAMES), FRAMES_REPORTED);
}
