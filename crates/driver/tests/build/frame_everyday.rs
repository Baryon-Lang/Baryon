//! `take`, `round`, `equals` and `to_string` of a frame, built and run (roadmap 4.2.6.21), and
//! `isna` and `to_string(index=False)` (roadmap 3.13.92). The tables
//! without units are the ones pandas 3 prints; it printed 180 random ones alike, and 60 without row
//! numbers.

use super::time_columns;
use super::{baryon_build, package, panic_report};
use std::io;
use std::process::Command;

/// Each method on a frame with a column of every kind, with and without `None`.
const METHODS: &str = r#"
from astrobaryon import units as u
from astrobaryon.time import Time


class Star(Struct):
    n: i64
    name: str
    d: Quantity[u.m]
    f: f64 | None
    note: str | None
    seen: bool
    k: i64 | None


class Shot(Struct):
    seen: Time
    depth: f64


def main() -> Raises[None, ValueError]:
    stars = DataFrame([
        Star(17, "foo", 1.2345 * u.m, 2.3456, None, True, 5),
        Star(24, "bar", 2.5 * u.m, None, "x", False, None),
        Star(3, "baz", 3.0 * u.m, float("nan"), "z", False, 7),
    ])
    print(stars.take([2, 0, -1]))
    print(stars.take(stars.n.argsort()))
    print(stars.take(indices=Array([1])))
    none: list[int] = []
    print(len(stars.take(none)))
    print(stars.round(2))
    print(stars.round())
    print(stars.round(decimals=-1))
    print(stars.equals(stars.copy()), stars.equals(stars[:2]), stars.equals(stars.take([0, 2, 1])))
    other = stars.copy()
    other.seen[2] = True
    print(stars.equals(other))
    other = stars.copy()
    other.k[0] = None
    print(stars.equals(other), other.equals(other))
    shots = DataFrame([Shot(Time("2026-12-24"), 1.26), Shot(Time("2026-12-25"), 2.34)])
    print(shots.take([1, 0]).round(1).to_string())
"#;

/// What [`METHODS`] prints.
const METHODS_PRINTED: &str = "    n name       d       f  note   seen  k
                 m                        
0   3  baz  3.0000     NaN     z  False  7
1  17  foo  1.2345  2.3456  <NA>   True  5
2   3  baz  3.0000     NaN     z  False  7
    n name       d       f  note   seen     k
                 m                           
0   3  baz  3.0000     NaN     z  False     7
1  17  foo  1.2345  2.3456  <NA>   True     5
2  24  bar  2.5000    <NA>     x  False  <NA>
    n name    d     f note   seen     k
              m                        
0  24  bar  2.5  <NA>    x  False  <NA>
0
    n name     d     f  note   seen     k
               m                         
0  17  foo  1.23  2.35  <NA>   True     5
1  24  bar  2.50  <NA>     x  False  <NA>
2   3  baz  3.00   NaN     z  False     7
    n name    d     f  note   seen     k
              m                         
0  17  foo  1.0   2.0  <NA>   True     5
1  24  bar  2.0  <NA>     x  False  <NA>
2   3  baz  3.0   NaN     z  False     7
    n name    d     f  note   seen     k
              m                         
0  20  foo  0.0   0.0  <NA>   True     0
1  20  bar  0.0  <NA>     x  False  <NA>
2   0  baz  0.0   NaN     z  False    10
True False False
False
False True
                     seen  depth
0 2026-12-25 00:00:00.000    2.3
1 2026-12-24 00:00:00.000    1.3
";

/// The rows taken stand in the order asked for, numbers are rounded and nothing else, and two
/// frames are equal when every value is, a missing one included.
#[test]
fn everyday_methods_of_a_frame() -> io::Result<()> {
    let (printed, _) = time_columns::run("frame-everyday", METHODS, &[], &[])?;
    assert_eq!(printed, METHODS_PRINTED);
    Ok(())
}

/// `to_string` writes every row, every column and every character, where `print` leaves some out.
#[test]
fn to_string_leaves_nothing_out() -> io::Result<()> {
    let program = r#"
def main():
    word = "a text that is much longer than the fifty characters print shows"
    words = Array([word.copy() if at == 0 else "b" for at in range(61)])
    gaps: list[i64 | None] = [at if at % 2 == 0 else None for at in range(61)]
    half = Array.arange(61.0) / 2.0
    table = DataFrame({"at": Array.arange(61), "half": half, "gap": Array(gaps), "word": words.copy(), "again": words})
    text = table.to_string()
    lines = text.split("\n")
    print(len(lines), len(str(table).split("\n")))
    for at in [0, 1, 2, 31, 61]:
        print(lines[at])
    print(table[["at", "half"]][:3].to_string() == str(table[["at", "half"]][:3]))
"#;
    let (printed, _) = time_columns::run("frame-to-string", program, &[], &[])?;
    let expected = "62 14
    at  half   gap                                                              word                                                             again
0    0   0.0     0  a text that is much longer than the fifty characters print shows  a text that is much longer than the fifty characters print shows
1    1   0.5  <NA>                                                                 b                                                                 b
30  30  15.0    30                                                                 b                                                                 b
60  60  30.0    60                                                                 b                                                                 b
True
";
    assert_eq!(printed, expected);
    Ok(())
}

/// A row the frame does not have panics.
#[test]
fn take_of_a_row_that_is_not_there_panics() -> io::Result<()> {
    let program = "def main():\n    print(DataFrame({\"x\": Array([1, 2])}).take([0, -3]))\n";
    let directory = package("frame-take-beyond", &[("main.byn", program)])?;
    let (_, executable) = baryon_build(&directory)?;
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    let report = panic_report(&ran);
    assert_eq!(
        report.lines().next(),
        Some("panic: assertion failed: row -3 of a `DataFrame` of 2 rows")
    );
    Ok(())
}

/// Columns left out of a printed frame leave room for the `...` that stands for them, so no line
/// of this one, whose first columns would just fit without it, is wider than the 80 characters.
/// The text is what pandas 3.1.2 prints.
#[test]
fn a_wide_frame_leaves_room_for_the_dots() -> io::Result<()> {
    let program = r#"
def main():
    word = "".join(["x" for at in range(60)])
    small = Array([1234.5678, -0.0])
    table = DataFrame({"c": Array([word, "l"]), "b": small, "a": Array([-1000000000000, 7])})
    print(table.assign(g=Array([12345, 0]), m=Array([0.0, -0.0])))
"#;
    let (printed, _) = time_columns::run("frame-everyday-wide", program, &[], &[])?;
    let cut = format!("{}...", "x".repeat(46));
    let expected = format!(
        "{:>52}  ...    m\n0  {cut}  ...  0.0\n1  {:>49}  ... -0.0\n\n[2 rows x 5 columns]\n",
        "c", "l"
    );
    assert_eq!(printed, expected);
    Ok(())
}

/// What a frame misses in each column, a NaN and a `None` alike, and tables without row numbers:
/// numbers and text of every width, headings of their own room, a number that keeps its digits
/// where the table with row numbers would need powers of ten, and a frame without a row.
#[test]
fn frames_show_what_is_missing_and_print_without_row_numbers() -> io::Result<()> {
    let program = r#"
from math import nan


def main():
    some: Array[i64 | None, 1] = Array([1, None])
    frame = DataFrame({"region": ["N", "South"], "a": [1.5, nan], "n": [1, -22], "b": [True, False]})
    print(frame.isna())
    print(frame.isna().sum(), frame.copy().assign(k=some).notna().sum().to_string(index=False))
    complexes = DataFrame({"z": Array([1.0 + 2.0j, 1.0 + nan * 1j]), "t": ["x", "y"]})
    print(complexes.isna().z)
    again = DataFrame({"region": ["N", "South"], "a": [1.5, nan], "n": [1, -22], "b": [True, False]})
    for whole in [True, False]:
        print((again if whole else again.head(0)).to_string(index=False))
    print(again[["n"]].to_string(index=False))
    print(DataFrame({
        "large": [1234567.1234, 2.5], "larger": [123456789.25, 0.5], "tab": ["\tx", " y"],
    }).to_string(index=False))
    print(DataFrame({"f": Array([f32(1234567.5), f32(0.25)]), "z": [nan, nan]}).to_string(index=False))
"#;
    let printed = "   region      a      n      b
0   False  False  False  False
1   False   True  False  False
   region  a  n  b
0       0  1  0  0  region  a  n  b  k
      2  1  2  2  1
[False  True]
region   a   n     b
     N 1.5   1  True
 South NaN -22 False
Empty DataFrame
Columns: [region, a, n, b]
Index: []
  n
  1
-22
       large       larger tab
1234567.1234 123456789.25 \\tx
      2.5000         0.50   y
         f   z
1234567.50 NaN
      0.25 NaN
";
    let (found, _) = time_columns::run("frame-missing", program, &[], &[])?;
    assert_eq!(found, printed);
    Ok(())
}
