//! NaN as a missing value (decision 0045, part 3 as amended, roadmap 3.13.43), built and run:
//! `isna`, `notna`, `dropna`, `fillna`, `count` and the reductions of columns and frames, with
//! what pandas 3.1.2 gives for the same data.

use super::time_columns::run;
use std::io;

/// A line of plain floats, of both widths, has `isna`, `notna`, `dropna` and `fillna`, which take
/// a NaN as missing. Its own totals stay `NumPy`'s, so one NaN makes the sum NaN. An infinity is a
/// number, and a line with no NaN or no elements comes back whole.
#[test]
fn a_line_of_floats_takes_nan_as_missing() -> io::Result<()> {
    let program = r"
from math import inf, nan


def main():
    a = Array([1.5, nan, inf, nan, -2.0])
    print(a.isna(), a.notna())
    print(a.dropna(), a.fillna(0), a.fillna(value=9.5))
    print(a.isna().sum(), a.sum(), a.dropna().min())
    small: Array[f32, 1] = Array([f32(nan), 0.25])
    print(small.isna(), small.dropna(), small.fillna(0.5))
    whole = Array([1.0, 2.0])
    print(whole.dropna(), whole.isna())
    none = Array([nan, nan])
    print(len(none.dropna()), len(none.dropna().dropna()), none.fillna(1.0))
";
    assert_eq!(
        run("nan_missing_line", program, &[], &[])?.0,
        "[False  True False  True False] [ True False  True False  True]\n\
         [ 1.5  inf -2. ] [ 1.5  0.   inf  0.  -2. ] [ 1.5  9.5  inf  9.5 -2. ]\n\
         2 nan -2.0\n\
         [ True False] [0.25] [0.5  0.25]\n\
         [1. 2.] [False False]\n\
         0 0 [1. 1.]\n"
    );
    Ok(())
}

/// An array that may hold `None` takes a NaN as missing beside the `None`s: `count` and the
/// reductions skip both, `dropna` drops both and `fillna` fills both. Reading one element, a
/// comparison and arithmetic still tell the two apart. With no number there, `sum` is 0 and
/// `mean` NaN.
#[test]
fn an_array_with_gaps_takes_nan_as_missing_too() -> io::Result<()> {
    let program = r"
from math import nan


def main():
    a: Array[f64 | None, 1] = Array([1.0, None, nan, 4.0, 7.0])
    print(a.isna(), a.notna())
    print(a.count(), a.sum(), a.mean(), a.min(), a.max(), a.var(), a.std(ddof=1))
    print(a.dropna(), a.fillna(0.0))
    print(a[1] is None, a[2] is None)
    print(a + 1.0)
    print(a[Array([value is not None for value in a])])
    small: Array[f32 | None, 1] = Array([f32(nan), None, 0.5])
    print(small.count(), small.sum(), small.max(), small.dropna(), small.fillna(2.0))
    odd: Array[f64 | None, 1] = Array([nan, None])
    print(odd.count(), odd.sum(), odd.mean(), len(odd.dropna()))
";
    assert_eq!(
        run("nan_missing_gaps", program, &[], &[])?.0,
        "[False  True  True False False] [ True False False  True  True]\n\
         3 12.0 4.0 1.0 7.0 6.0 3.0\n\
         [1. 4. 7.] [1. 0. 0. 4. 7.]\n\
         True False\n\
         [2.0 None nan 5.0 8.0]\n\
         [1.0 nan 4.0 7.0]\n\
         1 0.5 0.5 [0.5] [2.  2.  0.5]\n\
         0 0.0 nan 0\n"
    );
    Ok(())
}

/// A frame drops and fills by both kinds of gap, in plain floats, floats that may be `None` and
/// columns with a unit. `subset=` and `how="all"` look at both. One number fills every column of
/// numbers; a dict's value for a column with a unit is converted to it.
#[test]
fn a_frame_drops_and_fills_nan() -> io::Result<()> {
    let program = r#"
import astrobaryon.units as u
from math import nan


class Star(Struct):
    name: str
    v: f64
    b: f64 | None
    lot: i64 | None


class Far(Struct):
    name: str
    away: Quantity[u.pc]


def main():
    stars: DataFrame[Star] = DataFrame(
        {
            "name": Array(["a", "b", "c", "d"]),
            "v": Array([1.0, nan, 3.0, nan]),
            "b": Array([nan, 2.0, 3.5, None]),
            "lot": Array([1, 2, 3, None]),
        }
    )
    print(stars.dropna())
    print(stars.dropna(subset="v"))
    print(stars.dropna(subset=["v", "b", "lot"], how="all"))
    print(stars[["name", "v", "b"]].fillna(0))
    print(stars.fillna({"v": -1.0}).v, stars.fillna({"b": -1.0}).b)
    far: DataFrame[Far] = DataFrame({"name": Array(["a", "b"]), "away": Array([1.0, nan]) * u.pc})
    print(far.away.isna(), far.away.dropna(), far.away.fillna(2.0 * u.kpc))
    print(far.dropna().name, far.fillna({"away": 1.0 * u.kpc}).away)
"#;
    assert_eq!(
        run("nan_missing_frame", program, &[], &[])?.0,
        "\x20 name    v    b  lot\n\
         0    c  3.0  3.5    3\n\
         \x20 name    v    b  lot\n\
         0    a  1.0  NaN    1\n\
         1    c  3.0  3.5    3\n\
         \x20 name    v    b  lot\n\
         0    a  1.0  NaN    1\n\
         1    b  NaN  2.0    2\n\
         2    c  3.0  3.5    3\n\
         \x20 name    v    b\n\
         0    a  1.0  0.0\n\
         1    b  0.0  2.0\n\
         2    c  3.0  3.5\n\
         3    d  0.0  0.0\n\
         [ 1. -1.  3. -1.] [-1.   2.   3.5 -1. ]\n\
         [False  True] [1.] pc [1.e+00 2.e+03] pc\n\
         ['a'] [   1. 1000.] pc\n"
    );
    Ok(())
}

/// Around 262,144 elements, where every core starts to take a part, each method agrees with a
/// plain loop over the same elements, for lines with no NaN, some, and nothing else.
#[test]
fn long_columns_agree_with_a_plain_loop() -> io::Result<()> {
    let program = r"
from math import nan


def check(count: int, every: int) -> bool:
    plain = Array([nan if at % every == 0 else f64(at % 1000) for at in range(count)])
    items: list[f64 | None] = []
    there = 0
    total = 0.0
    for at in range(count):
        if at % 7 == 3:
            items.append(None)
        else:
            items.append(plain[at])
            if at % every != 0:
                there += 1
                total += plain[at]
    gaps = Array(items)
    same = gaps.count() == there and gaps.sum() == total and len(gaps.dropna()) == there
    same = same and gaps.isna().sum() == count - there and gaps.notna().sum() == there
    same = same and gaps.dropna().sum() == total and gaps.fillna(0.0).sum() == total
    kept = plain.dropna()
    missing = (count + every - 1) // every
    same = same and len(kept) == count - missing and plain.isna().sum() == missing
    filled = plain.fillna(-1.0)
    at = 0
    for place in range(count):
        if place % every == 0:
            same = same and filled[place] == -1.0
        else:
            same = same and filled[place] == plain[place] and kept[at] == plain[place]
            at += 1
    return same


def main():
    for count in [0, 1, 262143, 262144, 262145, 300001]:
        print(count, check(count, 1), check(count, 5), check(count, 1000000))
";
    assert_eq!(
        run("nan_missing_long", program, &[], &[])?.0,
        "0 True True True\n1 True True True\n262143 True True True\n262144 True True True\n\
         262145 True True True\n300001 True True True\n"
    );
    Ok(())
}
