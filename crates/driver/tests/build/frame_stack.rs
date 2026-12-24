//! Stacking frames (roadmap 3.13.9, decision 0045), built and run: `concat` of one frame
//! and of several, with the printed frames those pandas 3.0.5 prints for
//! `pd.concat(frames, ignore_index=True)`.

use super::time_columns;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// Three frames stacked, one of them twice, with a NaN and a `bool` column; a row of the
/// result as the frames' struct; one frame alone, which is copied; a frame with no rows;
/// frames borrowed from a caller; and a frame made by a mask. The frames read keep their
/// rows.
#[test]
fn frames_are_stacked() {
    let program = r#"
import math


class Trade(Struct):
    symbol: i64
    price: f64
    open: bool


def both(first: DataFrame[Trade], second: DataFrame[Trade]) -> DataFrame[Trade]:
    return concat([first, second])


def main():
    monday: DataFrame[Trade] = DataFrame({
        "symbol": Array([7, 3]),
        "price": Array([189.5, math.nan]),
        "open": Array([True, False]),
    })
    tuesday: DataFrame[Trade] = DataFrame({
        "symbol": Array([5]),
        "price": Array([20.0]),
        "open": Array([True]),
    })
    week = concat([monday, tuesday, monday])
    print(week)
    print(week[4])
    print(concat([monday]))
    print(concat([monday, monday.head(0)]))
    print(both(tuesday, monday).sort_values("symbol"))
    print(concat([monday[monday.open], tuesday]).price.sum())
    print(len(monday), len(tuesday))
"#;
    let expected = [
        "   symbol  price   open\n",
        "0       7  189.5   True\n",
        "1       3    NaN  False\n",
        "2       5   20.0   True\n",
        "3       7  189.5   True\n",
        "4       3    NaN  False\n",
        "Trade(symbol=3, price=nan, open=False)\n",
        "   symbol  price   open\n",
        "0       7  189.5   True\n",
        "1       3    NaN  False\n",
        "   symbol  price   open\n",
        "0       7  189.5   True\n",
        "1       3    NaN  False\n",
        "   symbol  price   open\n",
        "0       3    NaN  False\n",
        "1       5   20.0   True\n",
        "2       7  189.5   True\n",
        "209.5\n",
        "2 1\n",
    ];
    let (code, stdout, report) = run("frames-stacked", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, expected.concat());
}

/// Stacks and sets side by side frames of other columns, of every kind of element.
const OTHER_COLUMNS: &str = r#"
from astrobaryon import units as u
from astrobaryon.time import Time


class Left(Struct):
    a: i64
    b: str
    q: Quantity[u.m]


class Right(Struct):
    d: str
    e: f64 | None
    f: bool
    b: str | None


class Shot(Struct):
    seen: Time
    d: str


def main() -> Raises[None, ValueError]:
    left = DataFrame([Left(1, "foo", 1.0 * u.km), Left(2, "bar", 2.0 * u.m)])
    right = DataFrame([Right("ham", 1.5, True, None), Right("spam", None, False, "x")])
    print(concat([left, right, left[:1]], join="outer"))
    print(concat([right, left], join="inner"))
    print(concat([left[:0], right], join="outer"))
    print(concat([right], join="outer"))
    shots = DataFrame([Shot(Time("2026-12-24"), "one"), Shot(Time("2026-12-25"), "two")])
    print(concat([shots, right], join="inner"))
    print(concat([shots, shots], join="inner"))
    print(concat([left, shots], axis=1))
    print(concat([left, right.drop(columns="b")], axis=1))
    print(len(left), len(shots))
"#;

/// What [`OTHER_COLUMNS`] prints.
const OTHER_COLUMNS_PRINTED: &str = "      a     b       q     d     e      f
                    m                   
0     1   foo  1000.0  <NA>  <NA>   <NA>
1     2   bar     2.0  <NA>  <NA>   <NA>
2  <NA>  <NA>     NaN   ham   1.5   True
3  <NA>     x     NaN  spam  <NA>  False
4     1   foo  1000.0  <NA>  <NA>   <NA>
      b
0  <NA>
1     x
2   foo
3   bar
      a     b   q     d     e      f
                m                   
0  <NA>  <NA> NaN   ham   1.5   True
1  <NA>     x NaN  spam  <NA>  False
      d     e      f     b
0   ham   1.5   True  <NA>
1  spam  <NA>  False     x
      d
0   one
1   two
2   ham
3  spam
                     seen    d
0 2026-12-24 00:00:00.000  one
1 2026-12-25 00:00:00.000  two
2 2026-12-24 00:00:00.000  one
3 2026-12-25 00:00:00.000  two
   a    b       q                    seen    d
                m                             
0  1  foo  1000.0 2026-12-24 00:00:00.000  one
1  2  bar     2.0 2026-12-25 00:00:00.000  two
   a    b       q     d     e      f
                m                   
0  1  foo  1000.0   ham   1.5   True
1  2  bar     2.0  spam  <NA>  False
2 2
";

/// `join="outer"` fills what a frame lacks, `join="inner"` keeps what all have, and `axis=1` puts
/// columns side by side. The frames stay the program's, and nothing is lost or freed twice.
#[test]
fn frames_of_other_columns_are_stacked() -> io::Result<()> {
    let (printed, _) = time_columns::run("frames-stacked-other", OTHER_COLUMNS, &[], &[])?;
    assert_eq!(printed, OTHER_COLUMNS_PRINTED);
    Ok(())
}

/// Frames of two lengths do not go side by side.
#[test]
fn frames_side_by_side_have_one_length() -> io::Result<()> {
    let program = r#"
def main():
    a = DataFrame({"x": Array([1, 2])})
    b = DataFrame({"y": Array([1])})
    print(concat([a, b], axis=1))
"#;
    let (code, printed, report) = run("frames-beside-lengths", program)?;
    assert_eq!((code, printed.as_str()), (Some(101), ""));
    assert_eq!(
        report,
        "panic: array lengths differ in dimension 0: 2 and 1\n  --> main.byn:5:22\n"
    );
    Ok(())
}
