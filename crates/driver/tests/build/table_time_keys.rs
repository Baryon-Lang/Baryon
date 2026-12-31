//! Columns of times as the keys of `groupby`, `merge` and `drop_duplicates` (roadmap 4.2.6.34), with
//! the rows and the sums that `group_by`, `join` and `unique` of `AstroPy` 8.0.3 give.

use super::time_columns::run;
use std::io;

/// Groups, joins and compares rows by a column of times, in one scale and in two.
const KEYS: &str = r#"
from astrobaryon import units as u
from astrobaryon.time import Time


class Obs(Struct):
    when: Time
    star: str
    flux: Quantity[u.Jy]


class Night(Struct):
    when: Time
    night: int


def main() -> Raises[None, ValueError]:
    times = Time([60002.0, 60000.0, 60002.0, 60000.0, 60001.5], format="mjd")
    a: DataFrame[Obs] = DataFrame({
        "when": times, "star": ["a", "b", "a", "a", "b"],
        "flux": Array([1.0, 2.0, 3.0, 4.0, 5.0]) * u.Jy,
    })
    b: DataFrame[Night] = DataFrame({
        "when": Time([60000.0, 60002.0, 60005.0], format="mjd"), "night": [1, 2, 3],
    })
    print(a.groupby("when")["flux"].sum())
    print(a.groupby("when").agg(mid=("flux", "median"), low=("flux", "min"), n=("flux", "count")))
    print(a.groupby(["star", "when"])["flux"].mean())
    print(a.groupby("when", sort=False)["flux"].sum())
    print(a.groupby("star")["when"].nunique())
    print(a.groupby("when").first())
    print(a.groupby("when").size())
    for when, group in a.groupby("when"):
        print(when.iso, len(group))
    print(a.merge(b, on="when"))
    print(a.merge(b, on="when", how="left"))
    print(a[["when", "star"]].merge(b, on="when", how="right"))
    print(a[["when"]].merge(b, on="when", how="outer"))
    print(a.merge(b, on="when", how="left_anti"))
    print(a[["when", "star"]].drop_duplicates())
    print(a.drop_duplicates(subset="when", keep="last"))
    print(a.duplicated(subset="when"))
    print(a[["when", "star"]].value_counts())
    print(a.copy().assign(x=a.flux.to_value(u.Jy)).groupby("when")["x"].transform("sum"))
    print(a.copy().assign(x=a.flux.to_value(u.Jy)).groupby("when")["x"].cumsum())
    print("two scales")
    c: DataFrame[Night] = DataFrame({"when": b.when.tai, "night": b.night.copy()})
    print(a.merge(c, on="when"))
    print(len(a.merge(b.copy().assign(when=b.when.tcb.utc), on="when")))
    print(c.merge(a, on="when", how="outer"))
    none = a[a.star == "z"]
    print(len(none.merge(b, on="when")), len(none.groupby("when").size()))
"#;

/// What [`KEYS`] prints.
const KEYS_PRINTED: &str = r"      when  flux
              Jy
0  60000.0   6.0
1  60001.5   5.0
2  60002.0   4.0
      when  mid  low  n
             Jy   Jy   
0  60000.0  3.0  2.0  2
1  60001.5  5.0  5.0  1
2  60002.0  2.0  1.0  2
  star     when  flux
                   Jy
0    a  60000.0   4.0
1    a  60002.0   2.0
2    b  60000.0   2.0
3    b  60001.5   5.0
      when  flux
              Jy
0  60002.0   4.0
1  60000.0   6.0
2  60001.5   5.0
  star  when
0    a     2
1    b     2
      when star  flux
                   Jy
0  60000.0    b   2.0
1  60001.5    b   5.0
2  60002.0    a   1.0
      when  size
0  60000.0     2
1  60001.5     1
2  60002.0     2
2023-02-25 00:00:00.000 2
2023-02-26 12:00:00.000 1
2023-02-27 00:00:00.000 2
      when star  flux  night
                   Jy       
0  60002.0    a   1.0      2
1  60000.0    b   2.0      1
2  60002.0    a   3.0      2
3  60000.0    a   4.0      1
      when star  flux  night
                   Jy       
0  60002.0    a   1.0      2
1  60000.0    b   2.0      1
2  60002.0    a   3.0      2
3  60000.0    a   4.0      1
4  60001.5    b   5.0   <NA>
      when  star  night
0  60000.0     b      1
1  60000.0     a      1
2  60002.0     a      2
3  60002.0     a      2
4  60005.0  <NA>      3
      when  night
0  60000.0      1
1  60000.0      1
2  60001.5   <NA>
3  60002.0      2
4  60002.0      2
5  60005.0      3
      when star  flux  night
                   Jy       
0  60001.5    b   5.0   <NA>
      when star
0  60002.0    a
1  60000.0    b
2  60000.0    a
3  60001.5    b
      when star  flux
                   Jy
0  60002.0    a   3.0
1  60000.0    a   4.0
2  60001.5    b   5.0
[False False  True  True False]
      when star  count
0  60002.0    a      2
1  60000.0    b      1
2  60000.0    a      1
3  60001.5    b      1
[4. 6. 4. 6. 5.]
[1. 2. 4. 6. 5.]
two scales
      when star  flux  night
                   Jy       
0  60002.0    a   1.0      2
1  60000.0    b   2.0      1
2  60002.0    a   3.0      2
3  60000.0    a   4.0      1
4
           when  night  star  flux
                                Jy
0  60000.000428      1     b   2.0
1  60000.000428      1     a   4.0
2  60001.500428   <NA>     b   5.0
3  60002.000428      2     a   1.0
4  60002.000428      2     a   3.0
5  60005.000428      3  <NA>   NaN
0 0
";

/// A time is a key like any other: groups and the rows of an outer join follow the order of the
/// times, and a time meets the same instant in another scale, also where a change of scale and back
/// has moved it by some picoseconds, as it does each midnight here.
#[test]
fn rows_are_grouped_and_joined_by_times() -> io::Result<()> {
    let (printed, _) = run("time_keys", KEYS, &[], &[])?;
    assert_eq!(printed, KEYS_PRINTED);
    Ok(())
}

/// Joins 200 times that lie 0.1 nanoseconds apart, around the end of a leap second and around a
/// noon, with themselves in another scale.
const CLOSE: &str = r#"
from astrobaryon import units as u
from astrobaryon.time import Time


class Left(Struct):
    when: Time
    row: int


class Right(Struct):
    when: Time
    other: int


def joined(times: Time[Array[f64, 1]], others: Time[Array[f64, 1]]):
    rows = Array([row for row in range(len(times))])
    left: DataFrame[Left] = DataFrame({"when": times.copy(), "row": rows.copy()})
    right: DataFrame[Right] = DataFrame({"when": others.copy(), "other": rows.copy()})
    one = left.merge(right, on="when")
    two = right.merge(left, on="when")
    print(len(one), (one.row != one.other).sum(), len(two), (two.row != two.other).sum())
    print(len(left.groupby("when").size()))


def main() -> Raises[None, ValueError]:
    apart = Array([1e-10 * f64(row - 100) for row in range(200)]) * u.s
    for start in ["2016-12-31T23:59:60.99999999", "2025-06-15T12:00:00"]:
        times = (Time(start, scale="utc") + apart).utc
        joined(times, times.tai)
        joined(times, times.tcb)
        joined(times, times.tdb.utc)
"#;

/// Rounding never pairs two moments: of times 0.1 nanoseconds apart each finds itself in the other
/// scale and no neighbour, and each is a group of its own.
#[test]
fn close_times_are_never_taken_for_each_other() -> io::Result<()> {
    let (printed, _) = run("close_time_keys", CLOSE, &[], &[])?;
    assert_eq!(printed, "200 0 200 0\n200\n".repeat(6));
    Ok(())
}
