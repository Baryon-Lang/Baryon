//! `how="cross"` of `merge` (roadmap 3.13.73): every row of one frame with every row of another, with
//! the rows pandas 3.1.2 gives.

use super::time_columns::run;
use std::io;

/// Cross joins of two frames that share a name, one a call makes, one of one row and an empty one.
const PROGRAM: &str = r#"
class Trade(Struct):
    id: int
    price: float
    note: str | None


class Lot(Struct):
    id: int
    lot: int | None
    name: str


def read(count: int) -> DataFrame[Lot]:
    print("read", count)
    return DataFrame([Lot(at, None if at == 1 else at, f"n{at}") for at in range(count)])


def main() -> None:
    a = DataFrame([Trade(7, 1.0, "x"), Trade(3, 2.0, None)])
    b = read(3)
    print(a.merge(b, how="cross"))
    print(b.merge(a, how="cross", suffixes=("", "_other"), indicator=True))
    print(a.merge(read(1), how="cross"))
    print(a[:1].merge(b, how="cross"), len(a.merge(b[:0], how="cross")), len(a[:0].merge(b, how="cross")))
    near = a.merge(b, how="cross")
    print(near[near.id_x - near.id_y > 2].groupby("id_y").price.sum())
"#;

/// What [`PROGRAM`] prints: pandas's rows.
const PRINTED: &str = "
read 3
   id_x  price  note  id_y   lot name
0     7    1.0     x     0     0   n0
1     7    1.0     x     1  <NA>   n1
2     7    1.0     x     2     2   n2
3     3    2.0  <NA>     0     0   n0
4     3    2.0  <NA>     1  <NA>   n1
5     3    2.0  <NA>     2     2   n2
   id   lot name  id_other  price  note _merge
0   0     0   n0         7    1.0     x   both
1   0     0   n0         3    2.0  <NA>   both
2   1  <NA>   n1         7    1.0     x   both
3   1  <NA>   n1         3    2.0  <NA>   both
4   2     2   n2         7    1.0     x   both
5   2     2   n2         3    2.0  <NA>   both
read 1
   id_x  price  note  id_y  lot name
0     7    1.0     x     0    0   n0
1     3    2.0  <NA>     0    0   n0
   id_x  price note  id_y   lot name
0     7    1.0    x     0     0   n0
1     7    1.0    x     1  <NA>   n1
2     7    1.0    x     2     2   n2 0 0
   id_y  price
0     0    3.0
1     1    1.0
2     2    1.0
";

/// Every pair of rows comes once, in the order of the left frame, and a frame that a call makes is
/// made once.
#[test]
fn a_cross_join_pairs_every_row_with_every_row() -> io::Result<()> {
    let (printed, _) = run("frame-join-cross", PROGRAM, &[], &[])?;
    assert_eq!(printed, PRINTED.strip_prefix('\n').unwrap_or(PRINTED));
    Ok(())
}
