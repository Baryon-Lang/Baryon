//! pandas's methods that walk down a column (roadmap 3.13.46), built and run: running windows,
//! `shift`, `diff`, `rank`, `quantile` and the rest on arrays of numbers with and without missing
//! values, and the same inside the groups of a frame, with `transform` and `cumcount`. pandas 3.1.2
//! gives the same numbers for the same lines.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// The program of `the_walks_of_a_column_are_those_of_pandas`.
const WALKS: &str = r#"
from math import inf, nan


def main() -> None:
    maybe: list[int | None] = [2, None, -7, 4, None]
    df = DataFrame(
        {
            "k": Array(["x", "y", "x", "y", "x"]),
            "n": Array([3, 1, 2, 5, 4]),
            "a": Array([1.0, nan, 3.0, 4.0, 2.5]),
            "o": Array(maybe),
        }
    )
    a = df["a"].copy()
    n = df["n"].copy()
    print(a.shift(), n.shift(-2), a.diff(), n.diff(periods=2), n.pct_change())
    print(a.rank(), n.rank(ascending=False), a.rank(method="dense", pct=True))
    print(df["o"].rank(), df["o"].ffill(), df["o"].median())
    print(a.quantile(0.25), a.median(), n.median(), n.quantile(q=0.9))
    print(a.ffill(), a.bfill(), a.interpolate(), n.cummax(), a.cummin())
    print(n.between(2, 4), n.between(1.5, 3), a.between(1, 3, inclusive="left"))
    print(df["k"].between("a", "x"), df["o"].between(-7, 2, inclusive="neither"))
    print((-n).abs(), n.tolist(), df["k"].tolist(), (n > 2).to_list())
    print(n.shift(9), n[:0].rank(), n[:0].median(), Array([1.0, nan, inf, nan, 2.0]).interpolate())
    ties = Array([2, 1, 2, 2])
    print(ties.rank(), ties.rank(method="min"), ties.rank(method="max"), ties.rank(method="first"))
"#;

/// What [`WALKS`] prints.
const WALKED: &str = r"[nan  1. nan  3.  4.] [ 2.  5.  4. nan nan] [ nan  nan  nan  1.  -1.5] [nan nan -1.  4.  2.] [        nan -0.66666667  1.          1.5        -0.2       ]
[ 1. nan  3.  4.  2.] [3. 5. 4. 1. 2.] [0.25  nan 0.75 1.   0.5 ]
[ 2. nan  1.  3. nan] [ 2.  2. -7.  4.  4.] 2.0
2.125 2.75 3.0 4.6
[1.  1.  3.  4.  2.5] [1.  3.  3.  4.  2.5] [1.  2.  3.  4.  2.5] [3 3 3 5 5] [ 1. nan  1.  1.  1.]
[ True False  True False  True] [ True False  True False False] [ True False False False  True]
[ True False  True False  True] [False False False False False]
[3 1 2 5 4] [3, 1, 2, 5, 4] ['x', 'y', 'x', 'y', 'x'] [True, False, False, True, True]
[nan nan nan nan nan] [] nan [ 1. inf inf inf  2.]
[3. 1. 3. 3.] [2. 1. 2. 2.] [4. 1. 4. 4.] [2. 1. 3. 4.]
";

/// Each method of a column, with its keywords, on whole numbers, floats with NaN, a column that may
/// hold `None`, text, and a column of no rows.
#[test]
fn the_walks_of_a_column_are_those_of_pandas() {
    let (printed, _) = run("column_walks", WALKS, &[], &[]).unwrap();
    assert_eq!(printed, WALKED);
}

/// The program of `windows_reduce_the_rows_that_end_with_each`.
const WINDOWS: &str = r"
from math import inf, nan


def main() -> None:
    n = Array([3, 1, 2, 5, 4, 9])
    a = Array([1.0, nan, 3.0, inf, 2.5, 4.0])
    print(n.rolling(2).mean(), n.rolling(3, min_periods=1).sum())
    print(a.rolling(2).max(), a.rolling(3, min_periods=2).min(), a.rolling(window=2).count())
    print(n.rolling(3, center=True).std(), n.rolling(2).var(ddof=0), n.rolling(4).median())
    print(n[:0].rolling(3).mean(), n[:2].rolling(5, min_periods=0).sum())
    # A running total without a correction would lose the ones beside 1e16.
    print(Array([1e16, 1.0, 1.0, 1.0]).rolling(2).sum())
    # Windows longer than a block, and a mean of equal values is that value.
    print(Array.arange(1000).rolling(300).sum()[997:], Array.fill((9,), 0.1).rolling(7).mean()[6:])
";

/// What [`WINDOWS`] prints.
const REDUCED: &str = r"[nan 2.  1.5 3.5 4.5 6.5] [ 3.  4.  6.  8. 11. 18.]
[nan nan nan nan nan  4.] [nan nan 1.  nan 2.5 2.5] [nan  1.  1.  2.  2.  2.]
[       nan 1.         2.081666   1.52752523 2.64575131        nan] [ nan 1.   0.25 2.25 0.25 6.25] [nan nan nan 2.5 3.  4.5]
[] [3. 4.]
[   nan 1.e+16 2.e+00 2.e+00]
[254250. 254550. 254850.] [0.1 0.1 0.1]
";

/// Each reduction of a window, with `min_periods`, `center` and `ddof`, with missing values and an
/// infinity, windows longer than the column, and sums that lose nothing to a value that has left.
#[test]
fn windows_reduce_the_rows_that_end_with_each() {
    let (printed, _) = run("column_windows", WINDOWS, &[], &[]).unwrap();
    assert_eq!(printed, REDUCED);
}

/// The program of `groups_give_a_column_as_long_as_the_frame`.
const GROUPS: &str = r#"
from math import nan


def main() -> None:
    maybe: list[int | None] = [2, None, -7, 4, None, 6]
    df = DataFrame(
        {
            "k": Array(["x", "y", "x", "y", "x", "z"]),
            "f": Array([1.5, nan, 1.5, 0.0, -0.0, 0.0]),
            "n": Array([3, 1, 2, 5, 4, 9]),
            "a": Array([1.0, nan, 3.0, 4.0, 2.5, nan]),
            "o": Array(maybe),
        }
    )
    print(
        df[["k", "n"]].assign(
            sum=df.groupby("k")["n"].transform("sum"),
            mean=df.groupby("k").n.transform("mean"),
            size=df.groupby(["k", "f"])["n"].transform("size"),
            most=df.groupby("k")["o"].transform("max"),
            kinds=df.groupby("k")["o"].transform("nunique"),
            row=df.groupby("k").cumcount(),
        )
    )
    print(
        df[["k", "n", "a"]].assign(
            cumsum=df.groupby("k")["n"].cumsum(),
            above=df.groupby("k")["a"].cumsum(),
            most=df.groupby("k")["n"].cummax(),
            least=df.groupby("k")["o"].cummin(),
            shift=df.groupby("k")["n"].shift(),
            next=df.groupby("k")["a"].shift(-1),
        )
    )
    print(
        df[["f", "n", "a"]].assign(
            diff=df.groupby("f")["n"].diff(),
            change=df.groupby("f")["n"].pct_change(),
            rank=df.groupby("f")["n"].rank(ascending=False),
            place=df.groupby("k")["a"].rank(method="first", pct=True),
            down=df.groupby("k")["a"].ffill(),
            up=df.groupby("k")["a"].bfill(),
            total=df.groupby("f")["n"].transform("sum"),
            row=df.groupby("f").cumcount(),
        )
    )
    print(df.head(0).groupby("k")["n"].cumsum(), df.head(0).groupby("k")["n"].transform("sum"))
"#;

/// What [`GROUPS`] prints.
const GROUPED: &str = r"   k  n  sum  mean  size  most  kinds  row
0  x  3    9   3.0   2.0   2.0      2    0
1  y  1    6   3.0   NaN   4.0      1    0
2  x  2    9   3.0   2.0   2.0      2    1
3  y  5    6   3.0   1.0   4.0      1    1
4  x  4    9   3.0   1.0   2.0      2    2
5  z  9    9   9.0   1.0   6.0      1    0
   k  n    a  cumsum  above  most  least  shift  next
0  x  3  1.0       3    1.0     3    2.0    NaN   3.0
1  y  1  NaN       1    NaN     1    NaN    NaN   4.0
2  x  2  3.0       5    4.0     3   -7.0    3.0   2.5
3  y  5  4.0       6    4.0     5    4.0    1.0   NaN
4  x  4  2.5       9    6.5     4    NaN    2.0   NaN
5  z  9  NaN       9    NaN     9    6.0    NaN   NaN
     f  n    a  diff    change  rank     place  down   up  total  row
0  1.5  3  1.0   NaN       NaN   1.0  0.333333   1.0  1.0    5.0  0.0
1  NaN  1  NaN   NaN       NaN   NaN       NaN   NaN  4.0    NaN  NaN
2  1.5  2  3.0  -1.0 -0.333333   2.0  1.000000   3.0  3.0    5.0  1.0
3  0.0  5  4.0   NaN       NaN   2.0  1.000000   4.0  4.0   18.0  0.0
4 -0.0  4  2.5  -1.0 -0.200000   3.0  0.666667   2.5  2.5   18.0  1.0
5  0.0  9  NaN   5.0  1.250000   1.0       NaN   NaN  NaN   18.0  2.0
[] []
";

/// `transform`, `cumcount` and each walk inside groups, by a text key, two keys and a float key with
/// a missing one, whose rows get NaN, and on a frame of no rows.
#[test]
fn groups_give_a_column_as_long_as_the_frame() {
    let (printed, _) = run("group_walks", GROUPS, &[], &[]).unwrap();
    assert_eq!(printed, GROUPED);
}

/// A window that asks for more values than it has rows panics with pandas's message.
#[test]
fn a_window_too_short_for_its_values_panics() {
    let program = r"def main() -> None:
    print(Array([1.0, 2.0]).rolling(2, min_periods=3).mean())
";
    let directory = package("column_window_short", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert!(!ran.status.success());
    let message = "min_periods 3 must be <= window 2";
    assert!(stderr(&ran).contains(message), "{}", stderr(&ran));
}

/// Classes of the program's own with methods of the names that a frame's or a column's chains
/// have. What stands before the first dot takes its argument, so checking it twice would report
/// `names` as moved.
const OWN_METHODS: &str = r#"
class Runs(Struct):
    size: int

    def sum(self) -> int:
        return self.size

    def rank(self) -> int:
        return -self.size

    def agg(self, how: str) -> str:
        return f"{how} of {self.size}"

    def head(self, n: int) -> int:
        return self.size + n


class Track(Struct):
    names: list[str]

    def rolling(self, n: int) -> Array[f64, 1]:
        return Array([f64(len(name) * n) for name in self.names])

    def groupby(self, n: int) -> Runs:
        return Runs(len(self.names) * n)


def make(names: Owned[list[str]]) -> Track:
    return Track(names)


def main():
    a = ["one", "three"]
    print(make(a).rolling(3).mean())
    b = ["one", "three"]
    print(make(b).groupby(3).sum())
    c = ["one", "three"]
    print(make(c).groupby(3).rank())
    d = ["one", "three"]
    print(make(d).groupby(3).agg("sum"))
    e = ["one", "three"]
    print(make(e).groupby(3).head(2))
    most = u64(9223372036854775807) * u64(2)
    large = Array([u64(5), most])
    print(large.between(1, 9), large.between(u64(6), most))
"#;

#[test]
fn a_class_may_have_methods_of_the_same_names() {
    let (printed, _) = run("column_own_methods", OWN_METHODS, &[], &[]).unwrap();
    assert_eq!(
        printed,
        "12.0\n6\n-6\nsum of 6\n8\n[ True False] [False  True]\n"
    );
}

/// `transform` by keys of every kind, close together, far apart and missing, of a few rows and of
/// enough for several cores, against a dictionary filled row by row. The floats are halves, so that
/// a loop adds them exactly.
const TRANSFORMED: &str = r#"
from math import nan


class Row(Struct):
    near: i32
    far: i64
    level: f64
    gap: i64 | None
    name: str
    own: i64
    value: f64
    count: i64 | None


def table(rows: int) -> DataFrame[Row]:
    made: list[Row] = []
    for row in range(rows):
        group = row * 7919 % 13
        level = nan if group == 4 else f64(group - 5) / 4.0
        if group == 5 and row % 2 == 0:
            level = -0.0
        made.append(Row(
            i32(group - 6), group * 77_000_000_003, level, None if group == 2 else group,
            f"g{group}", row * 7919 % 1_000_003 * 9_000_000_019, f64(row % 101) / 2.0,
            None if row % 3 == 0 else row % 7,
        ))
    return DataFrame(made)


def check(name: str, keys: list[str], values: Array[f64, 1], found: Array[f64, 1]):
    """Whether `found` is, in each row, the sum of `values` over the rows with its key; an empty key
    is a missing one, whose rows get NaN."""
    totals: dict[str, f64] = {}
    for row in range(len(keys)):
        totals[keys[row]] = totals.get(keys[row], 0.0) + values[row]
    for row in range(len(keys)):
        if keys[row] == "":
            assert found[row] != found[row], name
        else:
            assert found[row] == totals[keys[row]], name


def main():
    for rows in [0, 1, 40, 60000]:
        df = table(rows)
        names = [name.copy() for name in df.name]
        check("near", names, df.value, df.groupby("near")["value"].transform("sum"))
        check("far", names, df.value, df.groupby("far")["value"].transform("sum"))
        check("name", names, df.value, df.groupby("name")["value"].transform("sum"))
        check("two", names, df.value, df.groupby(["name", "far"])["value"].transform("sum"))
        levels = ["" if name == "g4" else name.copy() for name in names]
        check("level", levels, df.value, df.groupby("level")["value"].transform("sum"))
        gaps = ["" if name == "g2" else name.copy() for name in names]
        check("gap", gaps, df.value, df.groupby("gap")["value"].transform("sum"))
        assert (df.groupby("own")["value"].transform("max") == df.value).all()
        filled = df["count"].fillna(0).astype(f64)
        check("count", names, filled, df.groupby("near")["count"].transform("sum").astype(f64))
        print(rows)
    one = DataFrame({"k": Array([1, 2, 2]), "v": Array([1.7e308, 1.0, 2.0])})
    print(one.groupby("k").median().v, one.groupby("k")["v"].transform("median"))
"#;

#[test]
fn transform_gives_each_row_its_groups_reduction() {
    let (printed, _) = run("column_transformed", TRANSFORMED, &[], &[]).unwrap();
    assert_eq!(
        printed,
        "0\n1\n40\n60000\n[1.7e+308 1.5e+000] [1.7e+308 1.5e+000 1.5e+000]\n"
    );
}
