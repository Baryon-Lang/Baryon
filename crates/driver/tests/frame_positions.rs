//! Checking frames with columns of sky positions (roadmap 4.2.6.5, decision 0100), end to end:
//! programs go through the parser, the syntax check, the resolver and the checker, and the rendered
//! diagnostics are compared in full. What such programs print is tested in
//! `build/position_columns.rs`.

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

/// The operations that would lose a position's frame, or that need an order positions do not have.
const FRAMES: &str = r#"
import fits
from astrobaryon.coordinates import SkyCoord
from astrobaryon.timeseries import TimeSeries


class Star(Struct):
    kind: i64
    place: SkyCoord
    flux: f64


class Kind(Struct):
    kind: i64
    limit: f64


class Gap(Struct):
    place: SkyCoord | None


def changes(stars: InOut[DataFrame[Star]], kinds: DataFrame[Kind], gap: DataFrame[Gap]):
    stars.place = Array([1.0, 2.0])
    print(stars.describe())
    print(stars.sort_values("place"))
    print(stars.groupby("place").sum())
    print(stars.groupby("kind").agg(first=("place", "first")))
    print(stars.merge(stars, on="place"))
    print(kinds.merge(stars, on="kind", how="left"))
    print(stars.drop_duplicates())


def files(stars: DataFrame[Star]) -> Raises[None, OSError | ValueError]:
    stars.to_csv("a.csv")
    stars.to_parquet("a.parquet")
    fits.writeto("a.fits", stars)
    curve: DataFrame[Star] = TimeSeries.read("a.fits", format="tess.fits")
    print(curve)
"#;

/// What the checker reports for [`FRAMES`], in source order.
const FRAMES_REPORTED: &str = r#"error: a column of a `DataFrame` cannot hold `SkyCoord[f64] | None` yet
  --> main.byn:21:83
   |
21 | def changes(stars: InOut[DataFrame[Star]], kinds: DataFrame[Kind], gap: DataFrame[Gap]):
   |                                                                                   ^^^ the field `place` would be such a column
   = note: a column holds numbers, `bool` or `str` today, any of which may be `None`, or floats with a unit, `Quantity[u.pc]`, `datetime`s, `timedelta`s, `Time`s or `SkyCoord`s, which may not

error: expected `SkyCoord[Array[f64, 1]]`, found `Array[f64, 1]`
  --> main.byn:22:19
   |
22 |     stars.place = Array([1.0, 2.0])
   |                   ^^^^^^^^^^^^^^^^^ the target holds `SkyCoord[Array[f64, 1]]`

error: `describe` cannot describe the column `place`, which holds `SkyCoord[f64]`
  --> main.byn:23:11
   |
23 |     print(stars.describe())
   |           ^^^^^^^^^^^^^^^^ a column of positions
   = note: make a column of numbers from the positions, `df.assign(ra=df.place.ra.degree)`, and use that

error: the column `place` holds `SkyCoord[f64]`, which has no order to sort by
  --> main.byn:24:29
   |
24 |     print(stars.sort_values("place"))
   |                             ^^^^^^^ positions
   = note: make a column of numbers from the positions, `df.assign(ra=df.place.ra.degree)`, and use that

error: the column `place` holds `SkyCoord[f64]`, which `groupby` cannot group by
  --> main.byn:25:25
   |
25 |     print(stars.groupby("place").sum())
   |                         ^^^^^^^ positions
   = note: make a column of numbers from the positions, `df.assign(ra=df.place.ra.degree)`, and use that

error: the column `place` holds `SkyCoord[f64]`, which `groupby` cannot reduce
  --> main.byn:26:44
   |
26 |     print(stars.groupby("kind").agg(first=("place", "first")))
   |                                            ^^^^^^^ positions
   = note: make a column of numbers from the positions, `df.assign(ra=df.place.ra.degree)`, and use that

error: the column `place` holds `SkyCoord[f64]`, which `merge` cannot join on
  --> main.byn:27:33
   |
27 |     print(stars.merge(stars, on="place"))
   |                                 ^^^^^^^ positions
   = note: make a column of numbers from the positions, `df.assign(ra=df.place.ra.degree)`, and use that

error: this join would leave gaps in the column `place`, which holds `SkyCoord[f64]`
  --> main.byn:28:11
   |
28 |     print(kinds.merge(stars, on="kind", how="left"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a column of positions cannot hold `None` yet
   = note: `how="inner"`, the default, keeps only the rows both frames have, so it leaves none

error: `drop_duplicates` cannot compare the column `place`, which holds `SkyCoord[f64]`, yet
  --> main.byn:29:11
   |
29 |     print(stars.drop_duplicates())
   |           ^^^^^^^^^^^^^^^^^^^^^^^ positions
   = note: name the columns of real numbers to compare with `subset=`

error: `to_csv` cannot write the column `place` of type `SkyCoord[f64]` yet
  --> main.byn:33:5
   |
33 |     stars.to_csv("a.csv")
   |     ^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no positions, whose frame would be lost: write their angles as columns of numbers, `df.assign(ra=df.place.ra.degree)`

error: `to_parquet` cannot write the column `place` of type `SkyCoord[f64]` yet
  --> main.byn:34:5
   |
34 |     stars.to_parquet("a.parquet")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no positions, whose frame would be lost: write their angles as columns of numbers, `df.assign(ra=df.place.ra.degree)`

error: `fits.writeto` cannot write the column `place` of type `SkyCoord[f64]` to a table
  --> main.byn:35:5
   |
35 |     fits.writeto("a.fits", stars)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no positions, whose frame would be lost: write their angles as columns of numbers, `df.assign(ra=df.place.ra.degree)`

error: `TimeSeries.read` does not take the column `place` of type `SkyCoord[f64]` yet
  --> main.byn:36:30
   |
36 |     curve: DataFrame[Star] = TimeSeries.read("a.fits", format="tess.fits")
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column holds floats, with a unit or without, whole numbers, complex numbers, `bool` or `str`, any of which may hold `None` when it has no unit, or `Time`s"#;

/// A plain array never stands for positions, a file that would lose their frame is refused, and
/// sorting, grouping and joining by a position say what to use instead.
#[test]
fn a_frame_of_reference_is_never_lost() {
    assert_eq!(check_one(FRAMES), FRAMES_REPORTED);
}
