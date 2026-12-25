//! pandas's short forms (roadmap 3.13.47), built and run: `nlargest`, `nsmallest`, `duplicated`,
//! `value_counts` of one column, `reset_index`, `idxmax`, `corr`, the mean of a mask, and `concat`
//! of a list the program made. pandas 3.1.2 gives the same values for the same lines.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// The program of `the_short_forms_are_those_of_pandas`.
const FORMS: &str = r#"
from math import inf, nan


def main() -> None:
    maybe: list[int | None] = [2, None, -7, 4, None, 4]
    words: list[str | None] = ["a", None, "b", "a", None, "a"]
    df = DataFrame(
        {
            "k": Array(["x", "y", "x", "y", "x", "x"]),
            "n": Array([3, 1, 5, 5, 1, 3]),
            "a": Array([1.0, nan, 3.0, inf, 2.5, 1.0]),
            "o": Array(maybe),
            "w": Array(words),
        }
    )
    print(df.nlargest(3, "n"))
    print(df.nsmallest(n=4, columns=["n", "a"]))
    print(df.nlargest(9, "a"), df.nsmallest(0, "o").shape)
    print(df.nlargest(2, "o"), df[:0].nlargest(3, "n").shape)
    print(df.duplicated("k"), df.duplicated(subset=["k", "n"], keep="last"))
    print(df.duplicated(), df.duplicated(["o"], keep=False), df[:0].duplicated())
    print(df["k"].value_counts(), df.n.value_counts(ascending=True))
    print(df["w"].value_counts(normalize=True))
    print(df.groupby("k")["n"].sum().reset_index(), df.reset_index(drop=True).shape)
    print(df.groupby("k").size().reset_index(name="rows"))
    print(df["n"].idxmax(), df["n"].idxmin(), df["a"].idxmax(), df["o"].idxmin(), df["o"].argmax())
    print(df["n"].corr(df["a"]), df["n"].corr(df["o"]), df["n"][:1].corr(df["n"][:1]))
    print((df["n"] > 1).mean(), df["n"].clip(lower=2), df["n"].clip(upper=3))
"#;

/// What [`FORMS`] prints.
const FORMED: &str = r"   k  n    a   o  w
0  x  5  3.0  -7  b
1  y  5  inf   4  a
2  x  3  1.0   2  a
   k  n    a     o     w
0  x  1  2.5  <NA>  <NA>
1  y  1  NaN  <NA>  <NA>
2  x  3  1.0     2     a
3  x  3  1.0     4     a
   k  n    a     o     w
0  y  5  inf     4     a
1  x  5  3.0    -7     b
2  x  1  2.5  <NA>  <NA>
3  x  3  1.0     2     a
4  x  3  1.0     4     a
5  y  1  NaN  <NA>  <NA> (0, 5)
   k  n    a  o  w
0  y  5  inf  4  a
1  x  3  1.0  4  a (0, 5)
[False False  True  True  True  True] [ True False False False False False]
[False False False False False False] [False  True False  True  True  True] []
   k  count
0  x      4
1  y      2    n  count
0  3      2
1  1      2
2  5      2
   w  proportion
0  a        0.75
1  b        0.25
   k   n
0  x  12
1  y   6 (6, 5)
   k  rows
0  x     4
1  y     2
2 1 3 2 3
nan -0.49468473893638143 nan
0.6666666666666666 [3 2 5 5 2 3] [3 1 3 3 1 3]
";

/// Each form, on whole numbers, floats with NaN and infinity, columns that may hold `None`, ties,
/// and frames of no rows.
#[test]
fn the_short_forms_are_those_of_pandas() {
    let (printed, _) = run("frame_forms", FORMS, &[], &[]).unwrap();
    assert_eq!(printed, FORMED);
}

/// The program of `a_list_of_frames_is_stacked`.
const LISTED: &str = r#"
class Row(Struct):
    k: str
    n: int
    a: f32
    o: int | None
    t: str | None
    b: bool | None


def make(rows: int, seed: int) -> DataFrame[Row]:
    return DataFrame(
        {
            "k": Array([f"é{at * seed}" for at in range(rows)]),
            "n": Array([at * seed for at in range(rows)]),
            "a": Array([f32(at) / f32(seed) for at in range(rows)]),
            "o": Array([None if at % 3 == seed % 3 else at for at in range(rows)]),
            "t": Array([None if at % 4 == 1 else f"t{at}" * (at % 5) for at in range(rows)]),
            "b": Array([None if at % 5 == 1 else at % 2 == 0 for at in range(rows)]),
        }
    )


def main() -> None:
    frames = [make(rows, at + 2) for at, rows in enumerate([3, 0, 5, 9, 1, 40])]
    whole = concat(frames, ignore_index=True)
    print(len(frames), whole.shape)
    print(whole.head(12))
    written = [make(3, 2), make(0, 3), make(5, 4), make(9, 5), make(1, 6), make(40, 7)]
    first = concat([written[0], written[1], written[2]])
    print(whole.equals(concat([first, written[3], written[4], written[5]])))
    print(len(concat([make(2, 3) for _ in range(4)])))
"#;

/// What [`LISTED`] prints.
const STACKED: &str = r"6 (58, 6)
      k   n     a     o         t      b
0    é0   0  0.00     0             True
1    é2   2  0.50     1      <NA>   <NA>
2    é4   4  1.00  <NA>      t2t2   True
3    é0   0  0.00     0             True
4    é4   4  0.25  <NA>      <NA>   <NA>
5    é8   8  0.50     2      t2t2   True
6   é12  12  0.75     3    t3t3t3  False
7   é16  16  1.00  <NA>  t4t4t4t4   True
8    é0   0  0.00     0             True
9    é5   5  0.20     1      <NA>   <NA>
10  é10  10  0.40  <NA>      t2t2   True
11  é15  15  0.60     3    t3t3t3  False
True
8
";

/// A list of frames of every kind of column, empty ones among them, gives the rows that the same
/// frames written out give, and frees what it made.
#[test]
fn a_list_of_frames_is_stacked() {
    let (printed, _) = run("frame_list_stack", LISTED, &[], &[]).unwrap();
    assert_eq!(printed, STACKED);
}

/// The example of the reference, "pandas's short forms", with what it says it prints.
#[test]
fn the_example_of_the_reference_runs() {
    let page = include_str!("../../../../docs/reference/dataframe-operations.md");
    let (_, section) = page.split_once("## pandas's short forms").unwrap();
    let mut blocks = section.split("```");
    let program = blocks.nth(1).unwrap().strip_prefix("python").unwrap();
    let expected = blocks.nth(1).unwrap().strip_prefix("text\n").unwrap();
    let (printed, _) = run("frame_forms_example", program, &[], &[]).unwrap();
    assert_eq!(printed, expected);
}

/// `concat` of a list of no frames panics, where pandas raises `ValueError`.
#[test]
fn no_frames_cannot_be_stacked() {
    let program = r"
class Row(Struct):
    a: f64


def main() -> None:
    frames: list[DataFrame[Row]] = []
    print(len(concat(frames)))
";
    let directory = package("frame_no_frames", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(executable).output().unwrap();
    assert!(!ran.status.success());
    let message = stderr(&ran);
    assert!(
        message.contains("panic: assertion failed: No objects to concatenate"),
        "{message}"
    );
}

/// The program of `a_column_counted_by_attribute_has_its_whole_name`.
const NAMED: &str = r#"
class Row(Struct):
    at: int
    cats: int
    when: str
    maybe: f64 | None


def main() -> None:
    df = DataFrame([Row(1, 5, "am", 2.5), Row(2, 5, "pm", None), Row(3, 6, "pm", 2.5)])
    print(df.cats.value_counts())
    print(df.when.value_counts(ascending=True))
    print(df.maybe.value_counts(normalize=True))
    print(df[df.at > 1].cats.value_counts().head(1))
"#;

/// Issue 3371: the name of a column written as an attribute lost its first and last characters,
/// so `df.cats.value_counts()` counted the column `at` of the same frame, and stopped the build
/// where there was none.
#[test]
fn a_column_counted_by_attribute_has_its_whole_name() {
    let (printed, _) = run("frame_forms_named", NAMED, &[], &[]).unwrap();
    let counted = r"   cats  count
0     5      2
1     6      1
  when  count
0   am      1
1   pm      2
   maybe  proportion
0    2.5         1.0
   cats  count
0     5      1
";
    assert_eq!(printed, counted);
}
