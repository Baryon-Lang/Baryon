//! `indicator=` of `merge` (roadmap 3.13.66): a last column that says which frame each row came
//! from, with the texts pandas 3.1.2 gives.

use super::time_columns::run;
use std::io;

/// Every join with the column, under its own name and another, and with it left out.
const PROGRAM: &str = r#"
from astrobaryon import units as u


class Trade(Struct):
    id: int
    price: float


class Lot(Struct):
    id: int
    lot: int


class Code(Struct):
    code: str
    size: int


def main() -> None:
    a = DataFrame([Trade(7, 1.0), Trade(3, 2.0), Trade(7, 3.0), Trade(5, 4.0), Trade(9, 5.0)])
    b = DataFrame([Lot(3, 1), Lot(8, 2), Lot(5, 3), Lot(8, 4)])
    print(a.merge(b, on="id", how="outer", indicator=True))
    left = a.merge(b, on="id", how="left", indicator="from")
    print(left, left["from"].value_counts())
    print(a.merge(b, on="id", how="right", indicator=True))
    print(a.merge(b, on="id", indicator=True), a.merge(b, on="id", indicator=False).columns)
    print(a.merge(b, on="id", how="left_anti", indicator=True))
    print(b.merge(a, on="id", how="right_anti", indicator=True))
    # The library lists no rows for a frame whose rows each have one partner.
    print(a[1:2].merge(b, on="id", how="left", indicator=True), len(a[:0].merge(b, on="id", indicator=True)))
    both = a.merge(b, on="id", how="outer", indicator=True)
    print(both[both._merge == "both"], both["_merge"][0])
    s = DataFrame([Code("x", 1), Code("y", 2)])
    print(s.merge(DataFrame([Code("y", 3), Code("z", 4)]), on="code", how="outer", indicator=True))
"#;

/// What [`PROGRAM`] prints: pandas's rows and marks.
const PRINTED: &str = "
   id  price   lot      _merge
0   3    2.0     1        both
1   5    4.0     3        both
2   7    1.0  <NA>   left_only
3   7    3.0  <NA>   left_only
4   8   <NA>     2  right_only
5   8   <NA>     4  right_only
6   9    5.0  <NA>   left_only
   id  price   lot       from
0   7    1.0  <NA>  left_only
1   3    2.0     1       both
2   7    3.0  <NA>  left_only
3   5    4.0     3       both
4   9    5.0  <NA>  left_only         from  count
0  left_only      3
1       both      2
   id  price  lot      _merge
0   3    2.0    1        both
1   8   <NA>    2  right_only
2   5    4.0    3        both
3   8   <NA>    4  right_only
   id  price  lot _merge
0   3    2.0    1   both
1   5    4.0    3   both ['id', 'price', 'lot']
   id  price   lot     _merge
0   7    1.0  <NA>  left_only
1   7    3.0  <NA>  left_only
2   9    5.0  <NA>  left_only
   id   lot  price      _merge
0   7  <NA>    1.0  right_only
1   7  <NA>    3.0  right_only
2   9  <NA>    5.0  right_only
   id  price  lot _merge
0   3    2.0    1   both 0
   id  price  lot _merge
0   3    2.0    1   both
1   5    4.0    3   both both
  code  size_x  size_y      _merge
0    x       1    <NA>   left_only
1    y       2       3        both
2    z    <NA>       4  right_only
";

/// The marks agree with the rows in each of the six joins, one whose rows the library does not
/// list included.
#[test]
fn each_row_of_a_join_says_where_it_came_from() -> io::Result<()> {
    let (printed, _) = run("frame-join-marks", PROGRAM, &[], &[])?;
    assert_eq!(printed, PRINTED.strip_prefix('\n').unwrap_or(PRINTED));
    Ok(())
}
