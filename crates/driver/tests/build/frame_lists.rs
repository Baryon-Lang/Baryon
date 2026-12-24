//! Frames built from lists and from one value for every row (roadmap 3.13.36), built and run.

use super::examples::prints;
use super::{baryon_build, package, panic_report, program_command, stderr};
use std::io;

/// The frame of pandas's beginner guide, a list held in a variable, which stays usable, and
/// columns that may hold `None`; pandas 3.1.2 gives the same values.
#[test]
fn lists_and_single_values_are_columns() -> io::Result<()> {
    let program = "\
import astrobaryon.units as u


def main():
    print(\"lists\")
    df = DataFrame({\"A\": 1.0, \"C\": Array.ones(4), \"D\": Array([3] * 4), \"E\": [\"test\", \"train\", \"test\", \"train\"], \"F\": \"foo\", \"ok\": True})
    print(df)
    kinds = [\"p\", \"q\", \"r\", \"s\"]
    more = df.assign(kind=kinds, D=[1, 2, 3, None], n=[4, 3, 2, 1])
    print(kinds, more[\"kind\"], more[\"D\"], more[\"n\"])
    names = [\"a\", \"b\"]
    g = DataFrame({\"n\": names, \"v\": [1, None], \"t\": [\"x\", None], \"z\": [1.5 + 1j, 2j], \"b\": [True, False], \"d\": 2.0 * u.m})
    print(names, g[\"n\"], g[\"v\"].isna(), g[\"t\"], g[\"z\"], g[\"b\"], g[\"d\"])
    print(DataFrame({\"a\": [1], \"b\": 2}))
    none: list[int] = []
    print(len(DataFrame({\"a\": none, \"b\": \"x\"})))
";
    let expected = "\
lists
     A    C  D      E    F    ok
0  1.0  1.0  3   test  foo  True
1  1.0  1.0  3  train  foo  True
2  1.0  1.0  3   test  foo  True
3  1.0  1.0  3  train  foo  True
['p', 'q', 'r', 's'] ['p' 'q' 'r' 's'] [1 2 3 None] [4 3 2 1]
['a', 'b'] ['a' 'b'] [False  True] ['x' None] [1.5+1.j 0. +2.j] [ True False] [2. 2.] m
   a  b
0  1  2
0
";
    prints("lists_and_single_values_are_columns", program, expected)
}

/// Whole numbers written for a column of floats are floats, in a list and alone, and a value
/// that raises leaves nothing behind.
#[test]
fn the_schema_gives_the_types() -> io::Result<()> {
    let program = "\
class Fee(Struct):
    price: f64
    fee: f64
    name: str


def build(text: str) -> Raises[DataFrame[Fee], ValueError]:
    return DataFrame({\"price\": [1, 2], \"fee\": float(text), \"name\": [\"a\", \"b\"]})


def main():
    rows: DataFrame[Fee] = DataFrame({\"price\": [1, 2], \"fee\": -3, \"name\": \"me\"})
    print(rows[\"price\"], rows[\"fee\"], rows[1].name)
    try:
        print(build(\"2.5\")[\"fee\"])
        print(build(\"none\")[\"fee\"])
    except ValueError as error:
        print(error.message)
";
    let expected = "\
[1. 2.] [-3. -3.] me
[2.5 2.5]
could not convert string to float: 'none'
";
    prints("the_schema_gives_the_types", program, expected)
}

/// Lists of two lengths stop the program, as arrays of two lengths do.
#[test]
fn lists_of_two_lengths_panic() -> io::Result<()> {
    let program = "\
def main():
    print(DataFrame({\"a\": [1, 2], \"b\": [1, 2, 3]}))
";
    let directory = package("frame-lists-lengths", &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).output()?;
    let report = panic_report(&ran);
    let expected = "panic: array lengths differ in dimension 0: 2 and 3";
    assert!(report.starts_with(expected), "{report}");
    Ok(())
}
