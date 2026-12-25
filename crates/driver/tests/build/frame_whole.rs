//! Programs that reduce every column of a frame, `df.mean()` and the like, and that choose rows
//! with `isin` (roadmap 3.13.35), built and run. The numbers are those pandas 3.1.2 gives.

use super::examples::prints;
use super::{baryon_build, package, panic_report, program_command, stderr};
use std::io;

/// The nine reductions of floats with a NaN, whole numbers and `bool`s: pandas 3.1.2 gives each
/// of these numbers.
#[test]
fn every_reduction_has_the_numbers_of_pandas() -> io::Result<()> {
    let program = "\
from math import nan


def main():
    print(\"one row each\")
    df = DataFrame({\"a\": Array([1.5, 2.5, 4.0, nan]), \"b\": Array([1, 2, 3, 5]), \"c\": Array([True, False, True, True])})
    print(df.sum(), df.min(), df.max(), df.count(), sep=\"\\n\")
    print(df.mean(), df.var(), df.std(), df.median(), df.nunique(), sep=\"\\n\")
    print(df.mean()[\"a\"][0], df[\"b\"].mean())
";
    let expected = "\
one row each
     a   b  c
0  8.0  11  3
     a  b      c
0  1.5  1  False
     a  b     c
0  4.0  5  True
   a  b  c
0  3  4  4
          a     b     c
0  2.666667  2.75  0.75
          a         b     c
0  1.583333  2.916667  0.25
          a         b    c
0  1.258306  1.707825  0.5
     a    b    c
0  2.5  2.5  1.0
   a  b  c
0  3  4  2
2.6666666666666665 2.75
";
    prints(
        "every_reduction_has_the_numbers_of_pandas",
        program,
        expected,
    )
}

/// Columns of text, of `None`, of small number types and with a unit; `numeric_only=True`
/// leaves the text out.
#[test]
fn text_none_and_units_are_reduced_as_in_a_grouping() -> io::Result<()> {
    let program = "\
import astrobaryon.units as u


def main():
    print(\"text and None\")
    df = DataFrame({\"t\": Array([\"x\", \"b\", \"x\"]), \"o\": Array([1.5, None, 3.0]), \"i\": Array([None, 4, 2]), \"to\": Array([\"q\", None, \"c\"])})
    print(df.min(), df.max(), df.count(), df.nunique(), sep=\"\\n\")
    print(df.mean(numeric_only=True), df.sum(numeric_only=True), sep=\"\\n\")
    lengths = DataFrame({\"d\": Array([1.5, 2.5]) * u.m, \"f\": Array([1.0, 2.0]).astype(f32), \"s\": Array([1, 2]).astype(i16)})
    print(lengths.mean(), lengths.var(), lengths.sum(), lengths.max(), sep=\"\\n\")
";
    let expected = "\
text and None
   t    o  i to
0  b  1.5  2  c
   t    o  i to
0  x  3.0  4  q
   t  o  i  to
0  3  2  2   2
   t  o  i  to
0  2  2  2   2
      o    i
0  2.25  3.0
     o  i
0  4.5  6
     d    f    s
     m          
0  2.0  1.5  1.5
     d    f    s
    m2          
0  0.5  0.5  0.5
     d    f  s
     m        
0  4.0  3.0  3
     d    f  s
     m        
0  2.5  2.0  2
";
    prints(
        "text_none_and_units_are_reduced_as_in_a_grouping",
        program,
        expected,
    )
}

/// pandas gives the same for each of these.
#[test]
fn a_frame_of_no_rows_has_sums_of_zero_and_means_of_nan() -> io::Result<()> {
    let program = "\
def main():
    print(\"no rows\")
    df = DataFrame({\"z\": Array([1.5]), \"i\": Array([1]), \"o\": Array([2.5, None])[:1], \"t\": Array([\"a\"])})
    none = df[df[\"z\"] > 5.0]
    print(none.sum(numeric_only=True), none.count(), none.nunique(), sep=\"\\n\")
    print(none.mean(numeric_only=True), none.std(numeric_only=True), none.median(numeric_only=True), sep=\"\\n\")
";
    let expected = "\
no rows
     z  i    o
0  0.0  0  0.0
   z  i  o  t
0  0  0  0  0
   z  i  o  t
0  0  0  0  0
    z   i   o
0 NaN NaN NaN
    z   i   o
0 NaN NaN NaN
    z   i   o
0 NaN NaN NaN
";
    prints(
        "a_frame_of_no_rows_has_sums_of_zero_and_means_of_nan",
        program,
        expected,
    )
}

/// Numbers of every kind, NaN, `None` and text, from a list or an array, a few values and many,
/// close together and far apart.
#[test]
fn isin_finds_each_kind_of_value() -> io::Result<()> {
    let program = "\
from math import nan


def main():
    df = DataFrame({\"E\": Array([\"one\", \"two\", \"three\"]), \"n\": Array([1, 2, 3]), \"f\": Array([1.5, nan, 4.0]), \"o\": Array([1, None, 3]), \"t\": Array([\"a\", None, \"c\"])})
    print(len(df[df[\"E\"].isin([\"two\", \"four\"])]), ~df[\"n\"].isin([1]))
    print(df[\"n\"].isin([1, 3, 9]), df[\"f\"].isin([4, nan]), df[\"f\"].isin([4.0]))
    print(df[\"o\"].isin([0, 3]), df[\"t\"].isin([\"\", \"c\"]))
    names = [\"one\"]
    print(df[\"E\"].isin(names), df[\"E\"].isin(Array([\"three\"])), df[\"n\"].isin(df[\"n\"][1:]))
    small = Array([1, 2, 300]).astype(i16)
    print(small.isin([2, 300]), small.isin(Array([300]).astype(i16)))
    print(Array([u64(1), u64(2)]).isin([u64(2)]), Array([1, 2]).isin([]), Array([1, 2])[:0].isin([1]))
    even = Array([i % 2 == 0 for i in range(20)])
    near = Array.arange(20)
    far = near * 1000000000000000
    print((near.isin(near[::2]) == even).all(), (far.isin(far[::2]) == even).all())
    print(((far * 1.0).isin(far[::2] * 1.0) == even).all())
    many = [nan, 1.0, nan, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
    print(Array([nan, 0.0, 8.0, 9.0]).isin(many), Array([nan, 0.0]).isin(many[1:2] + many[3:] + many[3:]))
    ends = [9223372036854775807, -9223372036854775808, 1, 2, 3, 4, 5, 6, 7, 8]
    print(Array([9223372036854775807, 0, -9223372036854775808]).isin(ends))
    words = Array([str(i) for i in range(12)])
    print(words.isin([str(i) for i in range(0, 24, 2)]))
";
    let expected = "\
1 [False  True  True]
[ True False  True] [False  True  True] [False False  True]
[False False  True] [False False  True]
[ True False False] [False False  True] [False  True  True]
[False  True  True] [False False  True]
[False  True] [False False] []
True True
True
[ True False  True False] [False False]
[ True False  True]
[ True False  True False  True False  True False  True False  True False]
";
    prints("isin_finds_each_kind_of_value", program, expected)
}

/// No value is the smallest of none, so `min` of a frame with no rows stops the program.
#[test]
fn the_smallest_of_no_rows_panics() -> io::Result<()> {
    let program = "\
def main():
    df = DataFrame({\"z\": Array([1.5])})
    print(df[df[\"z\"] > 5.0].min())
";
    let directory = package("frame-whole-empty", &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).output()?;
    let report = panic_report(&ran);
    let expected = "panic: assertion failed: `min` and `max` of a frame with no rows";
    assert!(report.starts_with(expected), "{report}");
    Ok(())
}

/// Which reductions of an `f32` column are an `f64`: a group's mean alone, as in pandas 3.1. A
/// group's median, and the mean and median of a whole frame and of one column, stay `f32`
/// (roadmap 1.9.2217). The mean of 8388608 and 8388609 needs one digit more than an `f32` has.
#[test]
fn the_mean_of_a_group_of_f32_is_an_f64() -> io::Result<()> {
    let program = "\
def main() -> None:
    a = Array([8388608.0, 8388609.0]).astype(f32)
    df = DataFrame({\"k\": Array([1, 1]), \"a\": a})
    grouped: f64 = df.groupby(\"k\").mean().a[0]
    middle: f32 = df.groupby(\"k\").median().a[0]
    whole: f32 = df[[\"a\"]].mean().a[0]
    whole_middle: f32 = df[[\"a\"]].median().a[0]
    column: f32 = df.a.mean()
    print(grouped, f64(middle), f64(whole), f64(whole_middle), f64(column))
";
    prints(
        "the_mean_of_a_group_of_f32_is_an_f64",
        program,
        "8388608.5 8388608.0 8388608.0 8388608.0 8388608.0\n",
    )
}

/// Reduces columns that may hold `None` and compares each result with a loop's: no row, one, a few
/// and enough for several cores, with no gap, some and nothing but gaps. The floats are halves, so
/// that a loop adds them exactly, and some are NaN, which counts as missing.
const WITH_GAPS: &str = r#"
from math import nan


class Row(Struct):
    f: f64 | None
    i: i64 | None
    u: u16 | None
    b: bool | None


def table(rows: int, there: int) -> DataFrame[Row]:
    """`rows` rows, of which `there` of every 7 have their values."""
    f: list[f64 | None] = []
    i: list[i64 | None] = []
    u: list[u16 | None] = []
    b: list[bool | None] = []
    for row in range(rows):
        kept = row * 3 % 7 < there
        number = row * 7919 % 1001 - 500
        f.append((nan if row % 11 == 5 else f64(number) / 2.0) if kept else None)
        i.append(number if kept else None)
        u.append(u16(60000 + number) if kept else None)
        b.append(number > 0 if kept else None)
    return DataFrame({"f": f, "i": i, "u": u, "b": b})


def check(rows: int, there: int):
    df = table(rows, there)
    halves: list[f64] = []
    numbers: list[int] = []
    for at in range(rows):
        half = df.f[at]
        number = df.i[at]
        if half is not None and half == half:
            halves.append(half)
        if number is not None:
            numbers.append(number)
    count = len(numbers)
    above = sum([1 for number in numbers if number > 0])
    totals = df.sum()
    assert totals.f[0] == sum(halves) and totals.i[0] == sum(numbers)
    assert totals.u[0] == u64(sum(numbers) + 60000 * count) and totals.b[0] == above
    counts = df.count()
    assert counts.f[0] == len(halves) and counts.i[0] == count and counts.b[0] == count
    means = df.mean()
    if count == 0:
        assert means.f[0] != means.f[0] and means.i[0] != means.i[0]
    else:
        assert means.f[0] == sum(halves) / f64(len(halves))
        assert means.i[0] == f64(sum(numbers)) / f64(count)
    if rows > 0:
        low = df.min()
        high = df.max()
        if count == 0:
            assert low.i[0] is None and high.f[0] is None and high.b[0] is None
        else:
            assert low.f[0] == min(halves) and high.f[0] == max(halves)
            assert low.i[0] == min(numbers) and high.i[0] == max(numbers)
            assert high.u[0] == u16(60000 + max(numbers)) and high.b[0] == (above > 0)
    print(rows, count)


def main():
    for there in [7, 4, 0]:
        for rows in [0, 1, 9, 270000]:
            check(rows, there)
    small = table(9, 4)
    print(small.std(), small.median(), sep="\n")
    zeros: list[f64 | None] = [None, 0.0, -0.0, -0.0]
    one: list[f64 | None] = [None, None, 1.7e308, nan]
    edges = DataFrame({"zeros": zeros, "one": one}).median()
    print(edges.zeros[0], edges.one[0])
"#;

/// The columns that may hold `None` are reduced without sorting their rows (roadmap 3.13.53), and
/// the arrays made on the way are freed.
#[test]
fn columns_with_gaps_are_reduced_as_a_loop_does() -> io::Result<()> {
    let (printed, _) = super::time_columns::run("frame-whole-gaps", WITH_GAPS, &[], &[])?;
    let expected = "\
0 0
1 1
9 9
270000 270000
0 0
1 1
9 6
270000 154286
0 0
1 0
9 0
270000 0
            f           i           u         b
0  181.471623  326.858022  326.858022  0.547723
      f     i        u    b
0 -61.0 -33.0  59967.0  0.5
-0.0 1.7e+308
";
    assert_eq!(printed, expected);
    Ok(())
}

/// A `u64` column is reduced as it is, so a value or a sum past the largest `i64` is right (issue
/// #3174): the whole frame, sorted and unsorted groups, keys that lie far apart, and a column that
/// may hold `None`.
#[test]
fn large_unsigned_numbers_are_reduced() -> io::Result<()> {
    prints(
        "frame-whole-unsigned",
        LARGE_UNSIGNED,
        "\
18446744073709551614 9223372036854775807 2
18446744073709551615 9223372036854775807 3
[18446744073709551614 18446744073709551615]
[18446744073709551614 18446744073709551615]
[18446744073709551614 18446744073709551615]
[ 9223372036854775807 18446744073709551615] [ 9223372036854775807 18446744073709551615]
[ 9223372036854775807 18446744073709551615] [ 9223372036854775807 18446744073709551615] [2 1]
18446744073709551614 18446744073709551615 9223372036854775807 3
[18446744073709551614 18446744073709551615]
[18446744073709551614 18446744073709551615]
[18446744073709551614 18446744073709551615]
18446744073709551615 9223372036854775807 18446744073709551615 9223372036854775807 [2 1]
[18446744073709551614 18446744073709551615]
",
    )
}

/// The program of [`large_unsigned_numbers_are_reduced`].
const LARGE_UNSIGNED: &str = "\
def main():
    big = u64(9223372036854775807)
    top = big * u64(2) + u64(1)
    pair = DataFrame({\"n\": Array([big, big])})
    print(pair.sum().n[0], pair.max().n[0], pair.count().n[0])
    df = DataFrame({\"k\": Array([1, 1, 2]), \"far\": Array([1, 1, 10**12]), \"n\": Array([big, big, top])})
    print(df.max().n[0], df.min().n[0], df.count().n[0])
    print(df.groupby(\"k\").sum().n)
    print(df.groupby(\"k\", sort=False).sum().n)
    print(df.groupby(\"far\", sort=False).n.sum().n)
    print(df.groupby(\"k\").max().n, df.groupby(\"k\").min().n)
    print(df.groupby(\"k\", sort=False).first().n, df.groupby(\"k\", sort=False).last().n, end=\" \")
    print(df.groupby(\"k\", sort=False).count().n)
    values: list[u64 | None] = [big, None, big, top]
    some = DataFrame({\"k\": Array([1, 1, 1, 2]), \"far\": Array([1, 1, 1, 10**12]), \"n\": values})
    print(some.head(3).sum().n[0], some.max().n[0], some.min().n[0], some.count().n[0])
    print(some.groupby(\"k\").sum().n)
    print(some.groupby(\"k\", sort=False).sum().n)
    print(some.groupby(\"far\", sort=False).n.sum().n)
    print(some.groupby(\"k\").max().n[1], some.groupby(\"k\").first().n[0], end=\" \")
    print(some.groupby(\"k\", sort=False).max().n[1], end=\" \")
    print(some.groupby(\"k\", sort=False).last().n[0], some.groupby(\"k\", sort=False).count().n)
    half = DataFrame({\"k\": Array([1, 1, 2]), \"n\": Array([big, u64(2), top])})
    print(half.groupby(\"k\").prod().n)
";

/// The median of an odd count of values is the one in the middle, however large: above 9e307 it
/// was added to itself, which is infinite (issue #3168). The mean of two such values is infinite,
/// as in pandas.
#[test]
fn a_large_median_is_the_value_in_the_middle() -> io::Result<()> {
    prints(
        "frame-large-medians",
        LARGE_MEDIANS,
        "\
[1.70e+308 1.50e+000 1.65e+308]
[1.70e+308 1.50e+000 1.65e+308]
[inf]
",
    )
}

/// The program of [`a_large_median_is_the_value_in_the_middle`].
const LARGE_MEDIANS: &str = "\
def main():
    keys = Array([1, 2, 2, 3, 3, 3])
    df = DataFrame({\"k\": keys, \"v\": Array([1.7e308, 1.0, 2.0, 1.6e308, 1.7e308, 1.65e308])})
    print(df.groupby(\"k\").v.median().v)
    print(df.groupby(\"k\", sort=False).v.median().v)
    pair = DataFrame({\"k\": Array([1, 1]), \"v\": Array([1.7e308, 1.7e308])})
    print(pair.groupby(\"k\").v.median().v)
";

/// Reduces columns of every plain type and compares each result with a loop's: one row, a few and
/// enough for several leaves of the pairwise sum. The first of the unsigned 64-bit numbers is past
/// the largest `i64`, and the floats are halves, which a loop adds exactly, with and without NaN.
const PLAIN: &str = r#"
from math import isnan, nan, sqrt


class Row(Struct):
    a: i8
    b: i16
    c: i32
    d: i64
    e: u8
    f: u16
    g: u32
    h: u64
    i: bool
    j: f32
    k: f64


def value(row: int) -> int:
    """A number from 0 to 100."""
    return row * 7919 % 101


def table(rows: int, holes: bool) -> DataFrame[Row]:
    halves = Array([nan if holes and row % 3 == 0 else f64(value(row)) / 2.0 for row in range(rows)])
    return DataFrame({
        "a": Array([i8(value(row) - 100) for row in range(rows)]),
        "b": Array([i16(value(row) - 32768) for row in range(rows)]),
        "c": Array([i32(value(row) - 2147483648) for row in range(rows)]),
        "d": Array([value(row) - 50 for row in range(rows)]),
        "e": Array([u8(value(row) + 155) for row in range(rows)]),
        "f": Array([u16(value(row) + 65435) for row in range(rows)]),
        "g": Array([u32(value(row) + 4294967195) for row in range(rows)]),
        "h": Array([u64(9223372036854775807 if row == 0 else 0) + u64(value(row) + 1) for row in range(rows)]),
        "i": Array([value(row) > 50 for row in range(rows)]),
        "j": halves.astype(f32),
        "k": halves.copy(),
    })


def check(rows: int, holes: bool):
    df = table(rows, holes)
    numbers = [value(row) for row in range(rows)]
    total = sum(numbers)
    low = df.min()
    high = df.max()
    assert low.a[0] == i8(min(numbers) - 100) and high.a[0] == i8(max(numbers) - 100)
    assert low.b[0] == i16(min(numbers) - 32768) and high.c[0] == i32(max(numbers) - 2147483648)
    assert low.d[0] == min(numbers) - 50 and high.d[0] == max(numbers) - 50
    assert low.e[0] == u8(min(numbers) + 155) and high.f[0] == u16(max(numbers) + 65435)
    assert high.g[0] == u32(max(numbers) + 4294967195)
    assert low.h[0] == u64(1) + (u64(9223372036854775807) if rows == 1 else u64(min(numbers[1:])))
    assert high.h[0] == u64(9223372036854775807) + u64(1)
    assert low.i[0] == (min(numbers) > 50) and high.i[0] == (max(numbers) > 50)
    totals = df.sum()
    assert totals.a[0] == total - 100 * rows and totals.b[0] == total - 32768 * rows
    assert totals.c[0] == total - 2147483648 * rows and totals.d[0] == total - 50 * rows
    assert totals.e[0] == u64(total + 155 * rows) and totals.f[0] == u64(total + 65435 * rows)
    assert totals.g[0] == u64(total + 4294967195 * rows)
    assert totals.h[0] == u64(9223372036854775807) + u64(total + rows)
    assert totals.i[0] == len([number for number in numbers if number > 50])
    means = df.mean()
    assert means.a[0] == f64(total - 100 * rows) / f64(rows)
    assert means.c[0] == f64(total - 2147483648 * rows) / f64(rows)
    assert means.g[0] == f64(total + 4294967195 * rows) / f64(rows)
    assert means.i[0] == f64(totals.i[0]) / f64(rows)
    counts = df.count()
    assert counts.a[0] == rows and counts.i[0] == rows

    halves = [half for half in df.k if not isnan(half)]
    assert counts.j[0] == len(halves) and counts.k[0] == len(halves)
    assert f64(totals.j[0]) == sum(halves) and totals.k[0] == sum(halves)
    if len(halves) > 0:
        assert f64(low.j[0]) == min(halves) and f64(high.j[0]) == max(halves)
        assert low.k[0] == min(halves) and high.k[0] == max(halves)
        assert means.k[0] == sum(halves) / f64(len(halves))
        assert means.j[0] == f32(means.k[0])
    else:
        assert isnan(low.k[0]) and isnan(high.j[0]) and isnan(means.k[0])
    spreads = df.var()
    roots = df.std()
    assert rows > 1 or isnan(spreads.a[0]) and isnan(roots.i[0]) and isnan(spreads.k[0])
    if len(halves) > 1:
        assert roots.k[0] == sqrt(spreads.k[0]) and spreads.j[0] == f32(spreads.k[0])
        assert roots.d[0] == sqrt(spreads.d[0])
    print(rows, len(halves))


def main():
    for holes in [False, True]:
        for rows in [1, 2, 9, 1000]:
            check(rows, holes)
    small = table(9, True)
    spreads = small.var()
    middles = small.median()
    print(spreads.b[0], spreads.k[0], spreads.i[0], middles.a[0], middles.k[0])
"#;

/// Each plain column is reduced in its own type (roadmap 3.13.54), and the arrays made on the way
/// are freed.
#[test]
fn plain_columns_are_reduced_as_a_loop_does() -> io::Result<()> {
    let (printed, _) = super::time_columns::run("frame-whole-plain", PLAIN, &[], &[])?;
    let expected = "\
1 1
2 2
9 9
1000 1000
1 0
2 1
9 6
1000 666
981.2777777777777 266.64166666666665 0.25 -59.0 26.0
";
    assert_eq!(printed, expected);
    Ok(())
}
