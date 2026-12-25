//! `how="left_anti"` and `"right_anti"` of `merge` (roadmap 3.13.64): the rows of one frame that
//! have no partner in the other, as pandas 3.1.2 gives them.

use super::time_columns::run;
use std::io;

/// Joins on whole numbers, texts, two keys and keys that may be `None`, where all rows, some or
/// none have a partner, and frames with a unit and with times.
const PROGRAM: &str = r#"
from astrobaryon import units as u
from astrobaryon.time import Time


class Trade(Struct):
    id: int
    price: float


class Lot(Struct):
    id: int
    price: float
    lot: int


class Named(Struct):
    key: int
    size: int


class Note(Struct):
    day: i64 | None
    code: str
    text: str | None


class Shot(Struct):
    name: str
    flux: Quantity[u.Jy]
    seen: Time


def main() -> Raises[None, ValueError]:
    a = DataFrame([Trade(7, 1.0), Trade(3, 2.0), Trade(7, 3.0), Trade(5, 4.0), Trade(9, 5.0)])
    b = DataFrame([Lot(3, 10.0, 1), Lot(8, 20.0, 2), Lot(5, 30.0, 3), Lot(8, 40.0, 4)])
    print(a.merge(b, on="id", how="left_anti"))
    print(a.merge(b, on="id", how="right_anti"))
    print(a.merge(b[["id"]], on="id", how="left_anti"))
    # Every row has a partner, no row has one, and a frame without rows.
    print(len(a.merge(a, on="id", how="left_anti")), len(a.merge(a, on="id", how="right_anti")))
    apart = a.merge(DataFrame([Named(1, 2)]), left_on="id", right_on="key", how="left_anti")
    print(apart)
    print(len(a.merge(b[:0], on="id", how="left_anti")), len(a[:0].merge(b, on="id", how="left_anti")))
    # A key of text, and two keys of which one may be `None`.
    n = DataFrame([Note(1, "x", "one"), Note(None, "x", None), Note(1, "y", "two"), Note(2, "x", "é")])
    m = DataFrame([Note(1, "x", "ok"), Note(None, "x", "late"), Note(3, "z", None)])
    print(n.merge(m, on=["day", "code"], how="left_anti"))
    print(n.merge(m, on=["day", "code"], how="right_anti", suffixes=("", "_new")))
    print(n.merge(m[["code"]], on="code", how="left_anti"), n.merge(m[["day"]], on="day", how="right_anti"))
    # Units and times stay when the other frame gives its key alone.
    seen = Time(["2020-01-01", "2020-01-02", "2020-01-03"])
    flux = Array([1.0, 2.0, 3.0]) * u.Jy
    shots: DataFrame[Shot] = DataFrame({"name": Array(["M1", "M2", "M3"]), "flux": flux, "seen": seen})
    done = shots[shots.name == "M2"]
    print(shots.merge(done[["name"]], on="name", how="left_anti"))
    print(shots[["name", "flux"]].merge(done[["name", "flux"]], on="name", how="left_anti"))
"#;

/// What [`PROGRAM`] prints: pandas's rows, in pandas's order.
const PRINTED: &str = "
   id  price_x  price_y   lot
0   7      1.0     <NA>  <NA>
1   7      3.0     <NA>  <NA>
2   9      5.0     <NA>  <NA>
   id  price_x  price_y  lot
0   8     <NA>     20.0    2
1   8     <NA>     40.0    4
   id  price
0   7    1.0
1   7    3.0
2   9    5.0
0 0
   id  price   key  size
0   7    1.0  <NA>  <NA>
1   3    2.0  <NA>  <NA>
2   7    3.0  <NA>  <NA>
3   5    4.0  <NA>  <NA>
4   9    5.0  <NA>  <NA>
5 0
   day code text_x text_y
0    1    y    two   <NA>
1    2    x      é   <NA>
   day code  text text_new
0    3    z  <NA>     <NA>
   day code text
0    1    y  two    day  code  text
0    3  <NA>  <NA>
  name  flux                    seen
          Jy                        
0   M1   1.0 2020-01-01 00:00:00.000
1   M3   3.0 2020-01-03 00:00:00.000
  name  flux_x  flux_y
            Jy      Jy
0   M1     1.0     NaN
1   M3     3.0     NaN
";

/// Every column of the frame that has no row holds `None`, or NaN with a unit, and a frame that
/// gives its key alone adds no column.
#[test]
fn rows_without_a_partner_are_kept_alone() -> io::Result<()> {
    let (printed, _) = run("frame-anti-joins", PROGRAM, &[], &[])?;
    assert_eq!(printed, PRINTED.strip_prefix('\n').unwrap_or(PRINTED));
    Ok(())
}
