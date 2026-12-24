//! Checker errors of the methods that take NaN as a missing value (decision 0045, part 3 as
//! amended, roadmap 3.13.43), by the full text a user sees.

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

/// A mistake with `fillna` or `dropna` of columns of floats on each line.
const MISTAKES: &str = r#"
from astrobaryon import units as u


class Star(Struct):
    name: str
    lot: i64
    v: f64
    away: Quantity[u.pc]


def uses(stars: DataFrame[Star], grid: Array[f64, 2], lots: Array[i64, 1]):
    a = stars.v.fillna("none")
    b = stars.v.fillna()
    c = stars.fillna({"lot": 0})
    d = stars.fillna({"v": "none"})
    e = stars.fillna(0.0)
    f = stars.away.fillna(1.0)
    g = stars.fillna({"away": 1.0 * u.s})
    h = grid.isna()
    i = lots.dropna()
"#;

/// What the checker reports for [`MISTAKES`], in source order.
const EXPECTED: &str = r#"error: expected `f64`, found `str`
  --> main.byn:12:24
   |
12 |     a = stars.v.fillna("none")
   |                        ^^^^^^ the array holds `f64`

error: `fillna` takes the value that replaces each `None` and NaN
  --> main.byn:13:9
   |
13 |     b = stars.v.fillna()
   |         ^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `values.fillna(0.0)`

error: the column `lot` cannot hold `None` or NaN
  --> main.byn:14:23
   |
14 |     c = stars.fillna({"lot": 0})
   |                       ^^^^^ has nothing to fill

error: expected `f64`, found `str`
  --> main.byn:15:28
   |
15 |     d = stars.fillna({"v": "none"})
   |                            ^^^^^^ the column holds `f64`

error: expected `Quantity[f64, pc]`, found `f64`
  --> main.byn:16:22
   |
16 |     e = stars.fillna(0.0)
   |                      ^^^ a column holds `Quantity[f64, pc]`
   = note: one value fills every column that may hold `None` or NaN; give each column its own with a dict, `df.fillna({"bid": 0.0, "size": 0})`

error: `fillna` of a quantity in `pc` takes quantities
  --> main.byn:17:27
   |
17 |     f = stars.away.fillna(1.0)
   |                           ^^^ a plain number
   = note: multiply the number by a unit first

error: `s` and `pc` are different kinds of unit
  --> main.byn:18:31
   |
18 |     g = stars.fillna({"away": 1.0 * u.s})
   |                               ^^^^^^^^^ cannot be converted
   = note: `s` reduces to `s` and `pc` to `30856775814913670 m`

error: `Array[f64, 2]` has no method `isna` taking these arguments
  --> main.byn:19:9
   |
19 |     h = grid.isna()
   |         ^^^^^^^^^^^ not defined
   = note: write `a.isna()` for a column of floats or one that may hold `None`; nothing is missing in any other, and `isnan(a)` takes an array of any rank

error: `Array[i64, 1]` has no method `dropna` taking these arguments
  --> main.byn:20:9
   |
20 |     i = lots.dropna()
   |         ^^^^^^^^^^^^^ not defined
   = note: version 0 defines `copy`, `astype`, `sum`, `prod`, `min`, `max`, `mean`, `var`, `std`, `dot`, `round`, `clip`, `reshape`, `transpose`, `flatten`, `fill`, `argmax`, `argmin`, `cumsum`, `cumprod`, `nonzero`, `tofile`, `tobytes` and, for one dimension, `argsort`, `unique`, `nunique`, `sort`, for floats `isna`, `notna`, `dropna` and `fillna`, and for numbers `rolling`, `shift`, `diff`, `pct_change`, `rank`, `median`, `quantile`, `cummax`, `cummin`, `between`, `ffill`, `bfill`, `interpolate`, `abs` and `tolist`"#;

/// A value of the wrong type or unit, a column that has nothing to fill, a grid and a line of
/// whole numbers are each reported, and one number fills every column of floats but one with a
/// unit.
#[test]
fn mistakes_with_missing_floats_are_reported() {
    assert_eq!(check_one(MISTAKES), EXPECTED);
}
