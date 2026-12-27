//! The checker's errors for `cut` and `qcut` (roadmap 3.13.71).
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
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

/// The program of `cut_and_qcut_are_checked`.
const CALLS: &str = r#"
def main() -> None:
    df = DataFrame({"age": Array([3, 18, 40]), "name": Array(["a", "b", "c"])})
    ages = df["age"].astype(f64)
    a = cut(df["age"], [0, 18, 120])
    b = qcut(ages, 4)
    c = cut(df["age"], [0, 18, 120], labels=["child", "adult"])
    d = cut(ages, labels=False)
    e = cut(df["name"], 3, labels=False)
    f = cut(ages, "x", labels=False)
    g = cut(ages, [0, 18], labels=False, retbins=True)
    h = cut(ages, [0, 18], True, False, True)
    i = cut(ages, [0, 18], right=1, labels=False)
    j = qcut(ages, 4, labels=False, duplicates="keep")
    k = qcut(ages, "x", labels=False)
    l = cut([1, 2], 2, labels=False)
    m = cut()
    n: Array[i64, 1] = cut(ages, 2, labels=False)
"#;

/// The diagnostics of [`CALLS`].
const EXPECTED: &str = r#"error: `cut` without `labels=False` is not built yet
 --> main.byn:4:9
  |
4 |     a = cut(df["age"], [0, 18, 120])
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ its intervals have no names
  = note: `labels=False` gives the number of each value's interval, and `map` names them: `cut(df["age"], [0, 18, 120], labels=False).map({0: "child", 1: "adult"})`

error: `qcut` without `labels=False` is not built yet
 --> main.byn:5:9
  |
5 |     b = qcut(ages, 4)
  |         ^^^^^^^^^^^^^ its intervals have no names
  = note: `labels=False` gives the number of each value's interval, and `map` names them: `qcut(df["price"], 4, labels=False).map({0: "low", 3: "high"})`

error: `cut` without `labels=False` is not built yet
 --> main.byn:6:9
  |
6 |     c = cut(df["age"], [0, 18, 120], labels=["child", "adult"])
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ its intervals have no names
  = note: `labels=False` gives the number of each value's interval, and `map` names them: `cut(df["age"], [0, 18, 120], labels=False).map({0: "child", 1: "adult"})`

error: `cut` takes a column of numbers and `bins`
 --> main.byn:7:9
  |
7 |     d = cut(ages, labels=False)
  |         ^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `cut(df["age"], [0, 18, 120], labels=False)`

error: `cut` takes a column of numbers, found `Array[str, 1]`
 --> main.byn:8:13
  |
8 |     e = cut(df["name"], 3, labels=False)
  |             ^^^^^^^^^^ no column of numbers

error: `bins` of `cut` is a number of intervals, or a list or an array of their edges, found `str`
 --> main.byn:9:19
  |
9 |     f = cut(ages, "x", labels=False)
  |                   ^^^ of another kind

error: `cut` takes `right`, `labels`, `include_lowest` and `duplicates`
  --> main.byn:10:9
   |
10 |     g = cut(ages, [0, 18], labels=False, retbins=True)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: `cut` takes a column of numbers and `bins`
  --> main.byn:11:9
   |
11 |     h = cut(ages, [0, 18], True, False, True)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `cut(df["age"], [0, 18, 120], labels=False)`

error: `right` of `cut` is `True` or `False`, written out
  --> main.byn:12:34
   |
12 |     i = cut(ages, [0, 18], right=1, labels=False)
   |                                  ^ of another kind

error: `duplicates` of `qcut` is `"raise"` or `"drop"`, written out
  --> main.byn:13:48
   |
13 |     j = qcut(ages, 4, labels=False, duplicates="keep")
   |                                                ^^^^^^ of another kind

error: `q` of `qcut` is a number of parts, or a list or an array of shares from 0 to 1, found `str`
  --> main.byn:14:20
   |
14 |     k = qcut(ages, "x", labels=False)
   |                    ^^^ of another kind

error: `cut` takes a column of numbers, found `list[i64]`
  --> main.byn:15:13
   |
15 |     l = cut([1, 2], 2, labels=False)
   |             ^^^^^^ no column of numbers

error: `cut` takes a column of numbers and `bins`
  --> main.byn:16:9
   |
16 |     m = cut()
   |         ^^^^^ wrong arguments
   = note: for example `cut(df["age"], [0, 18, 120], labels=False)`

error: expected `Array[i64, 1]`, found `Array[i64 | None, 1]`
  --> main.byn:17:24
   |
17 |     n: Array[i64, 1] = cut(ages, 2, labels=False)
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `Array[i64, 1]`
   = note: `cut(ages, 2, labels=False).dropna()` leaves the missing values out, and `cut(ages, 2, labels=False).fillna(0)` puts a number in their place"#;

/// Names of intervals and a column of text are refused, and so are arguments that are not built, an
/// answer that is not `True` or `False`, an edge that is no number, and a result without `None`.
#[test]
fn cut_and_qcut_are_checked() {
    assert_eq!(check_one(CALLS), EXPECTED);
}
