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
