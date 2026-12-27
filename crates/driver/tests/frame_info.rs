//! What the compiler says about `df.info()` and about pandas's names for what a frame has not
//! (roadmap 3.13.39). Each test compares the full rendered text of every diagnostic.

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

/// `info` prints the same lines always, so pandas's keywords are errors.
#[test]
fn info_takes_no_arguments() {
    let program = r#"
def main() -> None:
    df = DataFrame({"a": [1.0, 2.0]})
    df.info(verbose=True)
    df.info(1)
"#;
    assert_eq!(
        check_one(program),
        r"error: `info` of a `DataFrame` takes no arguments
 --> main.byn:3:5
  |
3 |     df.info(verbose=True)
  |     ^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: `df.info()` prints a line for every column

error: `info` of a `DataFrame` takes no arguments
 --> main.byn:4:5
  |
4 |     df.info(1)
  |     ^^^^^^^^^^ wrong arguments
  = note: `df.info()` prints a line for every column"
    );
}

/// `agg` of a whole frame and the parts of dates have notes that show the line to write.
#[test]
fn what_is_not_built_says_what_to_write() {
    let program = r#"
def main() -> None:
    df = DataFrame({"a": [1.0, 2.0], "day": ["2019-05-07", "2019-06-21"]})
    print(df.agg({"a": ["min", "max"]}))
    print(df["day"].dt.month)
"#;
    assert_eq!(
        check_one(program),
        r#"error: a `DataFrame` has no method `agg` yet
 --> main.byn:3:11
  |
3 |     print(df.agg({"a": ["min", "max"]}))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not defined yet
  = note: reduce one column, `df["a"].min()`, every column, `df.min()`, or every column in eight ways, `df.describe()`; `agg` is for groups: `df.groupby("key").agg(...)`

error: `dt` is not built for an array of `str` yet
 --> main.byn:4:11
  |
4 |     print(df["day"].dt.month)
  |           ^^^^^^^^^^^^ an array of `str`
  = note: this is text: read the column as dates, with `when: datetime` in the frame's struct, or make it so, `Array([datetime.fromisoformat(day) for day in days])`"#
    );
}
