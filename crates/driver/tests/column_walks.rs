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
    j: int = df["k"].shift(1)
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

error: expected `i64`, found `Array[str | None, 1]`
  --> main.byn:18:14
   |
18 |     j: int = df["k"].shift(1)
   |              ^^^^^^^^^^^^^^^^ the annotation says `i64`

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
   = note: work on the values of each group by a function: `df.groupby("b")["a"].transform(lambda s: s.rolling(3).mean())`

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

/// The program of `functions_of_groups_are_typed_and_checked`.
const FUNCTIONS: &str = r#"
def centre(values: Array[f64, 1]) -> Array[f64, 1]:
    return values - values.mean()


def risky(values: Array[i64, 1]) -> Raises[i64, ValueError]:
    return int("1")


def halves(values: Array[i64, 1]) -> list[i64]:
    return [1]


def main() -> None:
    df = DataFrame({"k": Array(["a", "b"]), "n": Array([1, 2]), "x": Array([1.0, 2.0])})
    gaps: Array[i64 | None, 1] = Array([1, None])
    a: int = df.groupby("k")["n"].transform(lambda s: s - s.mean())
    b = df.groupby("k")["x"].transform(lambda s: s / s.std())
    c = df.groupby("k")["x"].transform(lambda s: s / s.dropna().var())
    d = df.groupby("k")["n"].transform(centre)
    e = df.groupby("k")["n"].transform(risky)
    f = df.groupby("k")["n"].transform(halves)
    g = df.groupby("k")["n"].transform(lambda s: "one")
    h = df.groupby("k")["n"].transform(lambda s, t: s)
    i = df.groupby("k")["n"].transform(lambda s: s.shift(1), 2)
    j = df.copy().assign(g=gaps).groupby("g")["n"].transform(lambda s: s * 2)
    k = df.groupby("k")["n"].rolling(2).mean()
    l = df.groupby("k")["n"].transform(lambda s: s)
    o = df.groupby("k")["k"].transform(lambda s: s)
    p = df.groupby("k").transform(lambda s: s - s.mean())
"#;

/// The diagnostics of [`FUNCTIONS`].
const FUNCTIONS_EXPECTED: &str = r#"error: expected `i64`, found `Array[f64, 1]`
  --> main.byn:16:14
   |
16 |     a: int = df.groupby("k")["n"].transform(lambda s: s - s.mean())
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: `std` of a table's column needs `ddof=0` or `ddof=1`
  --> main.byn:17:54
   |
17 |     b = df.groupby("k")["x"].transform(lambda s: s / s.std())
   |                                                      ^^^^^^^ divided by n, or by n - 1?
   = note: pandas divides by n - 1: `s.std(ddof=1)`; NumPy and AstroPy divide by n: `s.std(ddof=0)`

error: `var` of a table's column needs `ddof=0` or `ddof=1`
  --> main.byn:18:54
   |
18 |     c = df.groupby("k")["x"].transform(lambda s: s / s.dropna().var())
   |                                                      ^^^^^^^^^^^^^^^^ divided by n, or by n - 1?
   = note: pandas divides by n - 1: `s.dropna().var(ddof=1)`; NumPy and AstroPy divide by n: `s.dropna().var(ddof=0)`

error: the function of `transform` takes the values of a group, one `Array[i64, 1]`, found `Callable[[Array[f64, 1]], Array[f64, 1]]`
  --> main.byn:19:40
   |
19 |     d = df.groupby("k")["n"].transform(centre)
   |                                        ^^^^^^ takes something else

error: the function of `transform` gives an array of numbers or `bool`s, or one of them, found `Raises[i64, ValueError]`
  --> main.byn:20:40
   |
20 |     e = df.groupby("k")["n"].transform(risky)
   |                                        ^^^^^ gives something else
   = note: for example `lambda s: s - s.mean()` or `lambda s: s.max()`

error: the function of `transform` gives an array of numbers or `bool`s, or one of them, found `list[i64]`
  --> main.byn:21:40
   |
21 |     f = df.groupby("k")["n"].transform(halves)
   |                                        ^^^^^^ gives something else
   = note: for example `lambda s: s - s.mean()` or `lambda s: s.max()`

error: the function of `transform` gives an array of numbers or `bool`s, or one of them, found `str`
  --> main.byn:22:40
   |
22 |     g = df.groupby("k")["n"].transform(lambda s: "one")
   |                                        ^^^^^^^^^^^^^^^ gives something else
   = note: for example `lambda s: s - s.mean()` or `lambda s: s.max()`

error: this `lambda` takes 2 values, but is called with 1 value
  --> main.byn:23:40
   |
23 |     h = df.groupby("k")["n"].transform(lambda s, t: s)
   |                                        ^^^^^^^^^^^^^^ another number of values
   = note: it is called with `(Array[i64, 1])`

error: `transform` takes `func` alone
  --> main.byn:24:9
   |
24 |     i = df.groupby("k")["n"].transform(lambda s: s.shift(1), 2)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: a key of these groups may be missing, and a row without one has no `i64`
  --> main.byn:25:62
   |
25 |     j = df.copy().assign(g=gaps).groupby("g")["n"].transform(lambda s: s * 2)
   |                                                              ^^^^^^^^^^^^^^^ no value for a row of no group
   = note: give floats, which can be NaN, or drop the rows without a key first: `df.dropna(subset=["key"])`

error: `rolling` of the groups of a `DataFrame` is not built yet
  --> main.byn:26:30
   |
26 |     k = df.groupby("k")["n"].rolling(2).mean()
   |                              ^^^^^^^ not a reduction
   = note: work on the values of each group by a function: `df.groupby("b")["a"].transform(lambda s: s.rolling(3).mean())`

error: `s` is borrowed from the caller, so it cannot be moved
  --> main.byn:27:50
   |
27 |     l = df.groupby("k")["n"].transform(lambda s: s)
   |                                                  ^ moved here
   = note: move a copy instead: `l = df.groupby("k")["n"].transform(lambda s: s.copy())`

error: `transform` of a grouping takes a column of numbers, and `k` holds `str`
  --> main.byn:28:9
   |
28 |     o = df.groupby("k")["k"].transform(lambda s: s)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not numbers
   = note: only numbers are moved inside their groups: a column of numbers that stand for the texts does the work

error: `transform` of a grouping takes one column
  --> main.byn:29:9
   |
29 |     p = df.groupby("k").transform(lambda s: s - s.mean())
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no one column
   = note: choose it, and give the result a name: `df.assign(new=df.groupby("key")["a"].transform("sum"))`"#;

/// `transform` with a function gives an array of what the function gives. The mistakes: `std` and
/// `var` with no `ddof`, functions of another array, that can raise, or that give a list or text,
/// two parameters, an argument more, whole numbers where a key may be missing, windows of the groups
/// themselves, an array given back without a copy, a column of text, and no column.
#[test]
fn functions_of_groups_are_typed_and_checked() {
    assert_eq!(check_one(FUNCTIONS), FUNCTIONS_EXPECTED);
}
