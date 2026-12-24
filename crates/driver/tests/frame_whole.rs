//! What the compiler says about reducing every column of a frame and about `isin` (roadmap
//! 3.13.35), end to end: each program goes through the parser, the syntax check, the resolver and
//! the checker, and the rendered diagnostics are compared in full. What the programs print is
//! tested in `build/frame_whole.rs`.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A column of `str` has no mean, and leaving it out must leave a column of numbers.
#[test]
fn text_needs_numeric_only() {
    let program = r#"

def main() -> None:
    df = DataFrame({"name": Array(["x"]), "a": Array([1.5])})
    print(df.mean())
    print(df[["name"]].sum(numeric_only=True))
    print(df.max(), df.mean(numeric_only=True), df.nunique())
"#;
    assert_eq!(
        check_one(program),
        r#"error: `mean` of every column cannot reduce `name`, a column of `str`
 --> main.byn:4:11
  |
4 |     print(df.mean())
  |           ^^^^^^^^^ a column of `str`
  = note: write `mean(numeric_only=True)` to leave the columns of `str` out, or choose the columns to reduce

error: `DataFrame[name: str]` has no column of numbers
 --> main.byn:5:11
  |
5 |     print(df[["name"]].sum(numeric_only=True))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ nothing to reduce"#
    );
}

/// pandas's `axis=1` is answered with what reduces each row here, and `count` takes nothing.
#[test]
fn other_arguments_are_refused() {
    let program = r#"

def main() -> None:
    df = DataFrame({"a": Array([1.5]), "b": Array([2.5])})
    print(df.mean(axis=1))
    print(df.median(axis=1))
    print(df.count(1), df.std(ddof=0))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `mean` of a `DataFrame` takes `numeric_only=True` or nothing
 --> main.byn:4:11
  |
4 |     print(df.mean(axis=1))
  |           ^^^^^^^^^^^^^^^ wrong arguments
  = note: it reduces each column; to reduce each row, make a matrix of the columns: `Array.stack([df["a"], df["b"]], axis=1).mean(axis=1)`

error: `median` of a `DataFrame` takes `numeric_only=True` or nothing
 --> main.byn:5:11
  |
5 |     print(df.median(axis=1))
  |           ^^^^^^^^^^^^^^^^^ wrong arguments

error: `count` of a `DataFrame` takes no arguments
 --> main.byn:6:11
  |
6 |     print(df.count(1), df.std(ddof=0))
  |           ^^^^^^^^^^^ wrong arguments

error: `std` of a `DataFrame` takes `numeric_only=True` or nothing
 --> main.byn:6:24
  |
6 |     print(df.count(1), df.std(ddof=0))
  |                        ^^^^^^^^^^^^^^ wrong arguments"#
    );
}

/// Complex numbers have no order and times no sum, so the message says to choose other columns.
#[test]
fn columns_that_are_not_real_numbers_are_named() {
    let program = r#"

from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    waves = DataFrame({"z": Array([1.5 + 2j]), "a": Array([1.0])})
    print(waves.mean())
    seen = DataFrame({"t": Time(Array([2460000.5]), format="jd", scale="utc")})
    print(seen.count())
"#;
    assert_eq!(
        check_one(program),
        r#"error: `mean` of every column cannot reduce `z`, which holds `complex128`
 --> main.byn:7:11
  |
7 |     print(waves.mean())
  |           ^^^^^^^^^^^^ cannot be reduced
  = note: choose the columns of numbers first, for example `df[["a", "b"]].mean()`

error: `count` of every column cannot reduce `t`, which holds `Time[f64]`
 --> main.byn:9:11
  |
9 |     print(seen.count())
  |           ^^^^^^^^^^^^ cannot be reduced
  = note: choose the columns of numbers first, for example `df[["a", "b"]].count()`"#
    );
}

/// A value that could never be found is an error, and so is anything but one list or array.
#[test]
fn isin_takes_values_of_the_columns_type() {
    let program = r#"

def main() -> None:
    df = DataFrame({"name": Array(["one"]), "n": Array([1]), "flag": Array([True])})
    print(df["name"].isin([1]), df["n"].isin(Array(["a"])))
    print(df["name"].isin("one"), df["n"].isin(1, 2))
    print(df["flag"].isin([True]), Array([[1, 2]]).isin([1]))
"#;
    assert_eq!(
        check_one(program),
        r#"error: list items must share one type, found `str` and `i64`
 --> main.byn:4:28
  |
4 |     print(df["name"].isin([1]), df["n"].isin(Array(["a"])))
  |                            ^ a different type

error: expected `list[i64]`, found `Array[str, 1]`
 --> main.byn:4:46
  |
4 |     print(df["name"].isin([1]), df["n"].isin(Array(["a"])))
  |                                              ^^^^^^^^^^^^ `isin` looks for `list[i64]`

error: expected `list[str]`, found `str`
 --> main.byn:5:27
  |
5 |     print(df["name"].isin("one"), df["n"].isin(1, 2))
  |                           ^^^^^ `isin` looks for `list[str]`
  = note: `list("one")` is the list of its characters, and `["one"]` a list of one text

error: `isin` takes one list or array of values
 --> main.byn:5:35
  |
5 |     print(df["name"].isin("one"), df["n"].isin(1, 2))
  |                                   ^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `df[df["name"].isin(["a", "b"])]`

error: `isin` searches an array of rank 1 of numbers or `str`, found `Array[bool, 1]`
 --> main.byn:6:11
  |
6 |     print(df["flag"].isin([True]), Array([[1, 2]]).isin([1]))
  |           ^^^^^^^^^^^^^^^^^^^^^^^ not searched

error: `isin` searches an array of rank 1 of numbers or `str`, found `Array[i64, 2]`
 --> main.byn:6:36
  |
6 |     print(df["flag"].isin([True]), Array([[1, 2]]).isin([1]))
  |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^ not searched"#
    );
}
