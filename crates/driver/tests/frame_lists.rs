//! What the compiler says about the values of `DataFrame({...})` that make no column (roadmap
//! 3.13.36), end to end: each program goes through the parser, the syntax check, the resolver and
//! the checker, and the rendered diagnostics are compared in full. What the programs print is
//! tested in `build/frame_lists.rs`.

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

/// pandas raises `ValueError` for a frame of single values; here the message shows the list
/// form.
#[test]
fn single_values_alone_have_no_rows() {
    let program = r#"

def main() -> None:
    print(DataFrame({"a": 1, "b": "x"}))
"#;
    assert_eq!(
        check_one(program),
        r#"error: a `DataFrame` of single values has no number of rows
 --> main.byn:3:21
  |
3 |     print(DataFrame({"a": 1, "b": "x"}))
  |                     ^^^^^^^^^^^^^^^^^^ no array or list
  = note: write one of the values as a list: `DataFrame({"a": [1], "b": 2})`"#
    );
}

/// A list of lists, of quantities or of two types, a dict and `None`.
#[test]
fn what_is_not_a_column_is_named() {
    let program = r#"

import astrobaryon.units as u


def main() -> None:
    a = DataFrame({"a": [[1, 2], [3, 4]], "b": [1.5 * u.m, 2.5 * u.m]})
    b = DataFrame({"a": [1, "b"], "c": None, "d": {"x": 1}})
"#;
    assert_eq!(
        check_one(program),
        r#"error: a column of a `DataFrame` cannot hold `list[i64]` yet
 --> main.byn:6:25
  |
6 |     a = DataFrame({"a": [[1, 2], [3, 4]], "b": [1.5 * u.m, 2.5 * u.m]})
  |                         ^^^^^^^^^^^^^^^^ not a column yet
  = note: a column holds numbers, `bool` or `str` today, any of which may be `None`, or floats with a unit, `Quantity[u.pc]`, `datetime`s, `timedelta`s, `Time`s or `SkyCoord`s, which may not

error: a column cannot be made from `list[Quantity[f64, m]]` yet
 --> main.byn:6:48
  |
6 |     a = DataFrame({"a": [[1, 2], [3, 4]], "b": [1.5 * u.m, 2.5 * u.m]})
  |                                                ^^^^^^^^^^^^^^^^^^^^^^ a list of these
  = note: make one value that holds them all, such as `Array([1.5, 2.5]) * u.m` or `Time(Array(days), format="mjd", scale="utc")`

error: list items must share one type, found `i64` and `str`
 --> main.byn:7:29
  |
7 |     b = DataFrame({"a": [1, "b"], "c": None, "d": {"x": 1}})
  |                             ^^^ a different type
  = note: a list holds values of one type; a tuple, `(1, "a")`, or a `Struct` holds different ones

error: a column is an array of rank 1, a list or one value for every row, found `None`
 --> main.byn:7:40
  |
7 |     b = DataFrame({"a": [1, "b"], "c": None, "d": {"x": 1}})
  |                                        ^^^^ not a column
  = note: one number, `bool`, `str`, quantity or `Time` fills every row

error: a column is an array of rank 1, a list or one value for every row, found `dict[str, i64]`
 --> main.byn:7:51
  |
7 |     b = DataFrame({"a": [1, "b"], "c": None, "d": {"x": 1}})
  |                                                   ^^^^^^^^ not a column
  = note: one number, `bool`, `str`, quantity or `Time` fills every row"#
    );
}
