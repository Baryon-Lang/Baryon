//! pandas's methods that walk down a column (roadmap 3.13.46), through every stage up to the type
//! checker: the type each gives, and the mistakes it reports.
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

/// The program of `walks_of_a_column_are_typed_and_checked`.
const PROGRAM: &str = r#"
class Row(Struct):
    k: str
    n: int
    a: f64
    o: int | None


def errors(df: DataFrame[Row], how: str, flag: bool) -> None:
    a = df["a"].rolling(3)
    b = df["a"].rolling("7D").mean()
    c = df["a"].rolling(3).apply(how)
    d = df["a"].rolling(3).mean(1)
    e = df["a"].shift("a")
    f = df["a"].shift(1, 2)
    g = df["a"].rank(method=how)
    h = df["a"].rank(ascending=flag)
    i = df["a"].between("a", "b")
    j = df["k"].shift(1)
    k = df["a"].quantile([0.1, 0.5])
    l = df["a"].cummax(axis=0)
    m = df.groupby("k").transform("mean")
    n = df.groupby("k")["a"].transform(how)
    o = df.groupby("k")["k"].shift(1)
    p = df.groupby("n")["n"].rank()
    q = df.groupby("k")[["a", "n"]].cumsum()
    r = df.groupby("k").cumcount(ascending=False)
    s = df.groupby("k")["w"].diff()
    t = df.shift(1)
    u: int = df["n"].cummax()
    v: int = df["o"].shift()
    w: int = df.groupby("k")["n"].transform("sum")
    x: int = df.groupby("a")["n"].transform("sum")
"#;

/// The diagnostics of [`PROGRAM`].
const EXPECTED: &str = r#"error: `Array[f64, 1]` has no method `rolling` taking these arguments
 --> main.byn:9:9
  |
9 |     a = df["a"].rolling(3)
  |         ^^^^^^^^^^^^^^^^^^ not defined
  = note: say what to work out for each window: `a.rolling(5).mean()`

error: `window` of `rolling` is a number of rows; windows of time are not built yet
  --> main.byn:10:25
   |
10 |     b = df["a"].rolling("7D").mean()
   |                         ^^^^ of another kind

error: a window has no method `apply` yet
  --> main.byn:11:9
   |
11 |     c = df["a"].rolling(3).apply(how)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a window has `mean`, `sum`, `min`, `max`, `median`, `std`, `var` and `count`: `a.rolling(5).mean()`

error: `mean` takes no arguments
  --> main.byn:12:9
   |
12 |     d = df["a"].rolling(3).mean(1)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: `periods` of `shift` is a whole number
  --> main.byn:13:23
   |
13 |     e = df["a"].shift("a")
   |                       ^^^ of another kind

error: `shift` takes `periods` alone
  --> main.byn:14:9
   |
14 |     f = df["a"].shift(1, 2)
   |         ^^^^^^^^^^^^^^^^^^^ wrong arguments

error: `method` of `rank` is `"average"`, `"min"`, `"max"`, `"first"` or `"dense"`, written out
  --> main.byn:15:29
   |
15 |     g = df["a"].rank(method=how)
   |                             ^^^ of another kind

error: `ascending` of `rank` is `True` or `False`, written out
  --> main.byn:16:32
   |
16 |     h = df["a"].rank(ascending=flag)
   |                                ^^^^ of another kind

error: `left` of `between` is a value like the column's, `f64`
  --> main.byn:17:25
   |
17 |     i = df["a"].between("a", "b")
   |                         ^^^ of another kind

error: `right` of `between` is a value like the column's, `f64`
  --> main.byn:17:30
   |
17 |     i = df["a"].between("a", "b")
   |                              ^^^ of another kind

error: the method `shift` is not built for an array of `str` yet
  --> main.byn:18:9
   |
18 |     j = df["k"].shift(1)
   |         ^^^^^^^^^^^^^^^^ an array of `str`
   = note: an array of `str` has `len`, `shape`, `size`, `ndim`, indexing, slices, masks, comparisons, `in`, `for` loops, `print`, `str` and the methods `copy`, `unique`, `nunique`, `isin`, `between`, `tolist`, `argsort`, `min` and `max`; for any other work, go through the elements: `Array([name.upper() for name in names])`

error: `q` of `quantile` is a number
  --> main.byn:19:26
   |
19 |     k = df["a"].quantile([0.1, 0.5])
   |                          ^^^^^^^^^^ of another kind

error: `cummax` takes no arguments
  --> main.byn:20:9
   |
20 |     l = df["a"].cummax(axis=0)
   |         ^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: `transform` of a grouping takes one column
  --> main.byn:21:9
   |
21 |     m = df.groupby("k").transform("mean")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no one column
   = note: choose it, and give the result a name: `df.assign(new=df.groupby("key")["a"].transform("sum"))`

error: `func` of `transform` is `"sum"`, `"min"`, `"max"`, `"first"`, `"last"`, `"count"`, `"mean"`, `"var"`, `"std"`, `"median"`, `"size"`, `"nunique"` or `"prod"`, written out
  --> main.byn:22:40
   |
22 |     n = df.groupby("k")["a"].transform(how)
   |                                        ^^^ of another kind

error: `shift` of a grouping takes a column of numbers, and `k` holds `str`
  --> main.byn:23:9
   |
23 |     o = df.groupby("k")["k"].shift(1)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not numbers
   = note: only numbers are moved inside their groups: a column of numbers that stand for the texts does the work

error: `n` is a key of the grouping
  --> main.byn:24:9
   |
24 |     p = df.groupby("n")["n"].rank()
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^ a key
   = note: choose another column: every row of a group has the same key

error: `cumsum` of a grouping takes one column
  --> main.byn:25:9
   |
25 |     q = df.groupby("k")[["a", "n"]].cumsum()
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no one column
   = note: choose it, and give the result a name: `df.assign(new=df.groupby("key")["a"].cumsum())`

error: `cumcount` takes no arguments
  --> main.byn:26:9
   |
26 |     r = df.groupby("k").cumcount(ascending=False)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: `DataFrame[Row]` has no column `w`
  --> main.byn:27:25
   |
27 |     s = df.groupby("k")["w"].diff()
   |                         ^^^ not a column
   = note: its columns are `k`, `n`, `a`, `o`

error: a `DataFrame` has no method `shift` yet
  --> main.byn:28:9
   |
28 |     t = df.shift(1)
   |         ^^^^^^^^^^^ not defined yet
   = note: choose a column, and give the result a name: `df.assign(b=df["a"].shift(1))` or `df.assign(b=df["a"].rolling(7).mean())`

error: expected `i64`, found `Array[i64, 1]`
  --> main.byn:29:14
   |
29 |     u: int = df["n"].cummax()
   |              ^^^^^^^^^^^^^^^^ the annotation says `i64`

error: expected `i64`, found `Array[f64, 1]`
  --> main.byn:30:14
   |
30 |     v: int = df["o"].shift()
   |              ^^^^^^^^^^^^^^^ the annotation says `i64`

error: expected `i64`, found `Array[i64, 1]`
  --> main.byn:31:14
   |
31 |     w: int = df.groupby("k")["n"].transform("sum")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: expected `i64`, found `Array[f64, 1]`
  --> main.byn:32:14
   |
32 |     x: int = df.groupby("a")["n"].transform("sum")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`"#;

/// A window with no reduction, an unknown one or a length of time; wrong and misplaced arguments,
/// words and flags that are not written out; text where numbers are needed; a grouping with no
/// column, a key, several columns or a missing one; and the type each form gives.
#[test]
fn walks_of_a_column_are_typed_and_checked() {
    assert_eq!(check_one(PROGRAM), EXPECTED);
}

#[test]
fn a_mistake_before_a_chain_is_one_error() {
    let found = check_one("def f(m: Array[f64, 2]) -> None:\n    a = m[1].groupby(2).sum()\n");
    assert_eq!(found.matches("error:").count(), 1, "{found}");
    let found =
        check_one("def f(m: Array[f64, 1]) -> None:\n    a = (m + \"b\").rolling(2).sum()\n");
    assert_eq!(found.matches("error:").count(), 1, "{found}");
}

/// The program of `weights_of_a_column_are_typed_and_checked`.
const WEIGHTS: &str = r#"
from math import nan


def main() -> None:
    a = Array([1.0, nan, 3.0])
    n: int = a.ewm(span=2).mean()
    b = a.ewm().mean()
    c = a.ewm(com=1, span=2).mean()
    d = a.ewm(span=2).median()
    e = a.ewm(span=2, times=a).mean()
    f = a.ewm(span=2, adjust=False).sum()
    g = a.ewm(span="2").var(bias=1)
    df = DataFrame({"k": Array([1, 1, 2]), "a": a.copy()})
    h = df.groupby("k")["a"].ewm(span=2).mean()
    i = a.ewm(span=2)
"#;

/// The diagnostics of [`WEIGHTS`].
const WEIGHTS_EXPECTED: &str = r#"error: expected `i64`, found `Array[f64, 1]`
 --> main.byn:6:14
  |
6 |     n: int = a.ewm(span=2).mean()
  |              ^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: `ewm` takes one of `com`, `span`, `halflife` and `alpha`
 --> main.byn:7:9
  |
7 |     b = a.ewm().mean()
  |         ^^^^^^^ none is given
  = note: `a.ewm(span=10)` weighs as a mean over about 10 rows; the others say the same in other numbers

error: `ewm` takes one of `com`, `span`, `halflife` and `alpha`
 --> main.byn:8:9
  |
8 |     c = a.ewm(com=1, span=2).mean()
  |         ^^^^^^^^^^^^^^^^^^^^ more than one is given
  = note: `a.ewm(span=10)` weighs as a mean over about 10 rows; the others say the same in other numbers

error: `ewm` has no method `median` yet
 --> main.byn:9:9
  |
9 |     d = a.ewm(span=2).median()
  |         ^^^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: it has `mean`, `sum`, `var` and `std`: `a.ewm(span=10).mean()`

error: `ewm` takes `com`, `span`, `halflife`, `alpha`, `min_periods`, `adjust` and `ignore_na`
  --> main.byn:10:9
   |
10 |     e = a.ewm(span=2, times=a).mean()
   |         ^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: `sum` of `ewm` is not defined with `adjust=False`
  --> main.byn:11:23
   |
11 |     f = a.ewm(span=2, adjust=False).sum()
   |                       ^^^^^^ not for a sum
   = note: pandas raises for it too; `mean` takes it

error: `span` of `ewm` is a number
  --> main.byn:12:20
   |
12 |     g = a.ewm(span="2").var(bias=1)
   |                    ^^^ of another kind

error: `bias` of `var` is `True` or `False`, written out
  --> main.byn:12:34
   |
12 |     g = a.ewm(span="2").var(bias=1)
   |                                  ^ of another kind

error: `ewm` of the groups of a `DataFrame` is not built yet
  --> main.byn:14:30
   |
14 |     h = df.groupby("k")["a"].ewm(span=2).mean()
   |                              ^^^ not a reduction
   = note: not built for groups yet: loop over them, `for key, rows in df.groupby("b"):`, and work on a column of each, `rows["a"].quantile(0.9)`

error: `Array[f64, 1]` has no method `ewm` taking these arguments
  --> main.byn:15:9
   |
15 |     i = a.ewm(span=2)
   |         ^^^^^^^^^^^^^ not defined
   = note: it stands before a reduction, in one expression: `a.ewm(span=10).mean()`"#;

/// `ewm` and its reduction give an array of `f64`. The mistakes: no speed and two of them, a
/// reduction and an argument that are not built, the sum that pandas refuses too, values of other
/// types, weights inside groups, and `ewm` with no reduction.
#[test]
fn weights_of_a_column_are_typed_and_checked() {
    assert_eq!(check_one(WEIGHTS), WEIGHTS_EXPECTED);
}

/// The program of `maps_of_a_column_are_typed_and_checked`.
const MAPS: &str = r#"
def upper(code: str) -> str:
    return code.upper()


def main() -> None:
    codes = Array(["a", "b"])
    a: int = codes.map({"a": 1.5})
    b = codes.map({1: 2})
    c = codes.map(upper)
    d = codes.map()
    e = codes.map({"a": 1}, na_action="ignore")
    f = codes.map({"a": [1]})
    g = Array([1.5]).map({1: 2})
    h = codes.map(lambda code: code.upper())
"#;

/// The diagnostics of [`MAPS`].
const MAPS_EXPECTED: &str = r#"error: expected `i64`, found `Array[f64 | None, 1]`
 --> main.byn:7:14
  |
7 |     a: int = codes.map({"a": 1.5})
  |              ^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: `map` looks up each `str` of the array, found a dict with keys of type `i64`
 --> main.byn:8:19
  |
8 |     b = codes.map({1: 2})
  |                   ^^^^^^ keys of another type

error: `map` of an array takes a dict, found `Callable[[str], str]`
 --> main.byn:9:19
  |
9 |     c = codes.map(upper)
  |                   ^^^^^ no dict
  = note: call a function for each element: `Array([f(x) for x in a])`

error: `map` of an array takes one dict
  --> main.byn:10:9
   |
10 |     d = codes.map()
   |         ^^^^^^^^^^^ wrong arguments
   = note: for example `df["code"].map({"a": 1.0, "b": 2.5})`

error: `map` of an array takes one dict
  --> main.byn:11:9
   |
11 |     e = codes.map({"a": 1}, na_action="ignore")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `df["code"].map({"a": 1.0, "b": 2.5})`

error: `map` gives an array of the dict's values, which cannot hold `list[i64]`
  --> main.byn:12:19
   |
12 |     f = codes.map({"a": [1]})
   |                   ^^^^^^^^^^ values of another type
   = note: the values are numbers, `bool` or `str`

error: `Array[f64, 1]` has no method `map` taking these arguments
  --> main.byn:13:9
   |
13 |     g = Array([1.5]).map({1: 2})
   |         ^^^^^^^^^^^^^^^^^^^^^^^^ not defined
   = note: call the function on the array, `sqrt(a)`, or on each element: `Array([f(x) for x in a])`; `map` takes a dict for an array of whole numbers, `bool`s or `str`

error: `map` of an array takes a dict, found a `lambda`
  --> main.byn:14:19
   |
14 |     h = codes.map(lambda code: code.upper())
   |                   ^^^^^^^^^^^^^^^^^^^^^^^^^ no dict
   = note: call a function for each element: `Array([f(x) for x in a])`"#;

/// `map` with a dict gives an array of its values that may hold `None`. The mistakes: keys of
/// another type, a function, no argument, pandas's `na_action=`, values no column holds, an array
/// of floats, which are no keys, and a lambda.
#[test]
fn maps_of_a_column_are_typed_and_checked() {
    assert_eq!(check_one(MAPS), MAPS_EXPECTED);
}
