//! `agg` of one chosen column of a grouping (roadmap 3.13.75), and `agg` by name with a
//! function (roadmap 3.13.77), through every stage up to the type checker: the mistakes it reports.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The program of `mistakes_are_reported`.
const PROGRAM: &str = r#"def main() -> None:
    df = DataFrame({"k": Array(["a", "b", "a"]), "n": Array([1, 2, 3]), "t": Array(["x", "y", "z"])})
    print(df.groupby("k")["n"].agg(lambda s: s - s.min()))
    print(df.groupby("k")["t"].agg(lambda s: s.size))
    print(df.groupby("k")["k"].agg(lambda s: s.size))
    print(df.groupby("k")["n"].agg(["sum", "sum"]))
    print(df.groupby("k")["n"].agg(["sum", "middle"]))
    print(df.groupby("k")["n"].agg([]))
    print(df.groupby("k")["n"].agg())
    print(df.groupby("k")["t"].agg("mean"))
    print(df.groupby("k")["m"].agg("mean"))
    print(df.groupby("k")["n"].agg(5))
    print(df.groupby("k")["n"].apply("mean"))
    print(df.groupby("k")["n"].agg({"n": "mean"}))
    print(df.groupby("k")["n"].agg(lambda s, t: s.sum()))
    print(df.groupby("k")["n"].agg(["k"]))
    print(df.groupby("k")[["n"]].agg(lambda s: s.sum()))
"#;

/// The diagnostics of [`PROGRAM`].
const EXPECTED: &str = r#"error: the function of `agg` gives one number or one `bool` for a group, found `Array[i64, 1]`
 --> main.byn:3:36
  |
3 |     print(df.groupby("k")["n"].agg(lambda s: s - s.min()))
  |                                    ^^^^^^^^^^^^^^^^^^^^^ gives something else
  = note: for example `lambda s: s.max() - s.min()`; `transform` takes a function that gives a value for each row

error: a function given to `agg` reads a column of numbers, and `t` holds `str`
 --> main.byn:4:11
  |
4 |     print(df.groupby("k")["t"].agg(lambda s: s.size))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not numbers

error: a grouping cannot reduce `k`, one of its keys, yet
 --> main.byn:5:27
  |
5 |     print(df.groupby("k")["k"].agg(lambda s: s.size))
  |                           ^^^ a key, not a value
  = note: the result already holds each group's value of it

error: the result would have two columns named `sum`
 --> main.byn:6:44
  |
6 |     print(df.groupby("k")["n"].agg(["sum", "sum"]))
  |                                            ^^^^^ one name for two columns

error: `agg` has no reduction `middle`
 --> main.byn:7:44
  |
7 |     print(df.groupby("k")["n"].agg(["sum", "middle"]))
  |                                            ^^^^^^^^ not a reduction
  = note: it has `sum`, `min`, `max`, `first`, `last`, `count`, `mean`, `var`, `std`, `median`, `size`, `nunique`, `prod`

error: `agg` of one column takes a reduction's name, a list of them, or a function of a group's values
 --> main.byn:8:11
  |
8 |     print(df.groupby("k")["n"].agg([]))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `.agg("mean")`, `.agg(["mean", "max"])` or `.agg(lambda s: s.max() - s.min())`

error: `agg` of one column takes a reduction's name, a list of them, or a function of a group's values
 --> main.byn:9:11
  |
9 |     print(df.groupby("k")["n"].agg())
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `.agg("mean")`, `.agg(["mean", "max"])` or `.agg(lambda s: s.max() - s.min())`

error: `mean` cannot reduce `t`, a column of `str`
  --> main.byn:10:27
   |
10 |     print(df.groupby("k")["t"].agg("mean"))
   |                           ^^^ a column of `str`
   = note: a column of `str` has `count`, `size`, `nunique`, `first`, `last`, `min` and `max`

error: `DataFrame[k: str, n: i64, t: str]` has no column `m`
  --> main.byn:11:27
   |
11 |     print(df.groupby("k")["m"].agg("mean"))
   |                           ^^^ not a column
   = note: its columns are `k`, `n`, `t`

error: `agg` of one column takes a reduction's name, a list of them, or a function of a group's values
  --> main.byn:12:11
   |
12 |     print(df.groupby("k")["n"].agg(5))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `.agg("mean")`, `.agg(["mean", "max"])` or `.agg(lambda s: s.max() - s.min())`

error: `apply` of the groups of a `DataFrame` is not built yet
  --> main.byn:13:32
   |
13 |     print(df.groupby("k")["n"].apply("mean"))
   |                                ^^^^^ not a reduction
   = note: loop over the groups, `for key, rows in df.groupby("b"):`, with `rows` a frame of one group; a sum or a mean of a column needs no loop: `df.groupby("b")["a"].sum()`

error: `agg` of one column takes a reduction's name, a list of them, or a function of a group's values
  --> main.byn:14:11
   |
14 |     print(df.groupby("k")["n"].agg({"n": "mean"}))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `.agg("mean")`, `.agg(["mean", "max"])` or `.agg(lambda s: s.max() - s.min())`

error: this `lambda` takes 2 values, but is called with 1 value
  --> main.byn:15:36
   |
15 |     print(df.groupby("k")["n"].agg(lambda s, t: s.sum()))
   |                                    ^^^^^^^^^^^^^^^^^^^^ another number of values
   = note: it is called with `(Array[i64, 1])`

error: `agg` has no reduction `k`
  --> main.byn:16:37
   |
16 |     print(df.groupby("k")["n"].agg(["k"]))
   |                                     ^^^ not a reduction
   = note: it has `sum`, `min`, `max`, `first`, `last`, `count`, `mean`, `var`, `std`, `median`, `size`, `nunique`, `prod`

error: `groupby` is followed by a reduction, which says what to work out for each group
  --> main.byn:17:11
   |
17 |     print(df.groupby("k")[["n"]].agg(lambda s: s.sum()))
   |           ^^^^^^^^^^^^^^^ groups with nothing worked out
   = note: for example `df.groupby("symbol").sum()` or `df.groupby("symbol").agg(total=("volume", "sum"))`"#;

/// A function that gives an array, a column of text and a key; a reduction twice, unknown, or not
/// one of text; no form, another form, and a name given to `apply`.
#[test]
fn mistakes_are_reported() {
    assert_eq!(check_one(PROGRAM), EXPECTED);
}

/// The program of `mistakes_of_a_named_function_are_reported`.
const NAMED: &str = r#"def shifted(values: Array[i64, 1]) -> Array[i64, 1]:
    return values - values.min()


def counted(values: Array[i64, 1]) -> i64:
    return len(values)


def halved(values: Array[f64, 1]) -> f64:
    return values[0] / 2.0


def main() -> None:
    df = DataFrame({"k": Array(["a", "b"]), "n": Array([1, 2]), "t": Array(["x", "y"])})
    print(df.groupby("k").agg(a=("n", shifted)))
    print(df.groupby("k").agg(a=("n", halved)))
    print(df.groupby("k").agg(a=("t", counted)))
    print(df.groupby("k").agg(a=("k", counted)))
    print(df.groupby("k").agg(a=("m", counted)))
    print(df.groupby("k").agg(k=("n", counted)))
    how = "sum"
    print(df.groupby("k").agg(a=("n", how)))
"#;

/// The diagnostics of [`NAMED`].
const NAMED_EXPECTED: &str = r#"error: the function of `agg` gives one number or one `bool` for a group, found `Array[i64, 1]`
  --> main.byn:15:39
   |
15 |     print(df.groupby("k").agg(a=("n", shifted)))
   |                                       ^^^^^^^ gives something else
   = note: for example `lambda s: s.max() - s.min()`; `transform` takes a function that gives a value for each row

error: the function of `agg` takes the values of a group, one `Array[i64, 1]`, found `Callable[[Array[f64, 1]], f64]`
  --> main.byn:16:39
   |
16 |     print(df.groupby("k").agg(a=("n", halved)))
   |                                       ^^^^^^ takes something else

error: a function given to `agg` reads a column of numbers, and `t` holds `str`
  --> main.byn:17:33
   |
17 |     print(df.groupby("k").agg(a=("t", counted)))
   |                                 ^^^^^^^^^^^^^^ not numbers

error: a grouping cannot reduce `k`, one of its keys, yet
  --> main.byn:18:34
   |
18 |     print(df.groupby("k").agg(a=("k", counted)))
   |                                  ^^^ a key, not a value
   = note: the result already holds each group's value of it

error: `DataFrame[k: str, n: i64, t: str]` has no column `m`
  --> main.byn:19:34
   |
19 |     print(df.groupby("k").agg(a=("m", counted)))
   |                                  ^^^ not a column
   = note: its columns are `k`, `n`, `t`

error: the result would have two columns named `k`
  --> main.byn:20:33
   |
20 |     print(df.groupby("k").agg(k=("n", counted)))
   |                                 ^^^^^^^^^^^^^^ one name for two columns

error: a reduction of `agg` is written as a string literal
  --> main.byn:22:39
   |
22 |     print(df.groupby("k").agg(a=("n", how)))
   |                                       ^^^ not a string literal
   = note: one of `sum`, `min`, `max`, `first`, `last`, `count`, `mean`, `var`, `std`, `median`, `size`, `nunique`, `prod`"#;

/// `agg(a=("n", function))` with a function that gives an array or takes other values, of a column
/// of text, a key and no column, under a key's name, and with a text the compiler does not know.
#[test]
fn mistakes_of_a_named_function_are_reported() {
    assert_eq!(check_one(NAMED), NAMED_EXPECTED);
}
