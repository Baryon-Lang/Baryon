//! The reductions of a grouping written as methods (roadmap 3.13.22, decision 0045's
//! amendment of 2026-11-19), through every stage up to the type checker: the type each
//! gives, and the mistakes it reports;
//! the arguments of `groupby` (roadmap 3.13.23); and `agg` with a dict or one name (roadmap
//! 3.13.24).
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

/// The program of `reductions_written_as_methods_are_typed_and_checked`.
const PROGRAM: &str = r#"
class Summary(Struct):
    k: i64
    v: f64


def main() -> None:
    df = DataFrame({"k": Array([2, 1]), "s": Array(["b", "a"]), "v": Array([1.5, 2.5])})
    kept: DataFrame[Summary] = df.groupby("k")["v"].mean()
    a: int = df.groupby("k").max()
    b: int = df.groupby(["k", "s"]).size()
    c: int = df.groupby("s").median(numeric_only=True)
    d = df.groupby("k").sum()
    e = df.groupby("k")["k"].sum()
    f = df.groupby("k").w.sum()
    g = df.groupby("k")["v"].sum(1)
    h = df.groupby("k")["s"].mean()
    i = df.groupby("k")["w"].max()
    j = df.groupby("k").sum(numeric_only=df)
    k = df.groupby("k").size(numeric_only=True)
    l = df.groupby("k")["s"].min(numeric_only=True)
    m = DataFrame({"size": Array([1])}).groupby("size").size()
    n = df.groupby("k").sem()
"#;

/// The diagnostics of [`PROGRAM`].
const EXPECTED: &str = r#"error: expected `i64`, found `DataFrame[k: i64, s: str, v: f64]`
 --> main.byn:9:14
  |
9 |     a: int = df.groupby("k").max()
  |              ^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: expected `i64`, found `DataFrame[k: i64, s: str, size: i64]`
  --> main.byn:10:14
   |
10 |     b: int = df.groupby(["k", "s"]).size()
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: expected `i64`, found `DataFrame[s: str, k: f64, v: f64]`
  --> main.byn:11:14
   |
11 |     c: int = df.groupby("s").median(numeric_only=True)
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: `sum` of every column cannot reduce `s`, a column of `str`
  --> main.byn:12:25
   |
12 |     d = df.groupby("k").sum()
   |                         ^^^ a column of `str`
   = note: write `sum(numeric_only=True)` to leave the columns of `str` out, or choose the columns to reduce

error: a grouping cannot reduce `k`, one of its keys, yet
  --> main.byn:13:25
   |
13 |     e = df.groupby("k")["k"].sum()
   |                         ^^^ a key, not a value
   = note: the result already holds each group's value of it

error: the frame has no column `w` to reduce for each group
  --> main.byn:14:25
   |
14 |     f = df.groupby("k").w.sum()
   |                         ^ not a column
   = note: its columns are `k`, `s`, `v`

error: `sum` of a grouping takes `numeric_only=True` or nothing
  --> main.byn:15:9
   |
15 |     g = df.groupby("k")["v"].sum(1)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: to reduce some columns only, choose them first: `df.groupby("symbol")[["price", "volume"]].sum()`

error: `mean` cannot reduce `s`, a column of `str`
  --> main.byn:16:25
   |
16 |     h = df.groupby("k")["s"].mean()
   |                         ^^^ a column of `str`
   = note: a column of `str` has `count`, `size`, `nunique`, `first`, `last`, `min` and `max`

error: `DataFrame[k: i64, s: str, v: f64]` has no column `w`
  --> main.byn:17:25
   |
17 |     i = df.groupby("k")["w"].max()
   |                         ^^^ not a column
   = note: its columns are `k`, `s`, `v`

error: `sum` of a grouping takes `numeric_only=True` or nothing
  --> main.byn:18:9
   |
18 |     j = df.groupby("k").sum(numeric_only=df)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: to reduce some columns only, choose them first: `df.groupby("symbol")[["price", "volume"]].sum()`

error: `size` of a grouping takes no arguments
  --> main.byn:19:9
   |
19 |     k = df.groupby("k").size(numeric_only=True)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: `numeric_only=True` leaves out `s`, the one column chosen
  --> main.byn:20:25
   |
20 |     l = df.groupby("k")["s"].min(numeric_only=True)
   |                         ^^^ a column of `str`
   = note: a column of `str` is not a column of numbers

error: the result would have two columns named `size`
  --> main.byn:21:57
   |
21 |     m = DataFrame({"size": Array([1])}).groupby("size").size()
   |                                                         ^^^^ one name for two columns

error: `groupby` is followed by a reduction, which says what to work out for each group
  --> main.byn:22:9
   |
22 |     n = df.groupby("k").sem()
   |         ^^^^^^^^^^^^^^ groups with nothing worked out
   = note: for example `df.groupby("symbol").sum()` or `df.groupby("symbol").agg(total=("volume", "sum"))`"#;

/// A reduction as a method gives the key columns, then each reduced column under its own
/// name and with the type `agg` gives it, or a column `size`; `numeric_only=True` leaves
/// the columns of `str` out. The mistakes: text under a sum of every column or of a chosen
/// one, a key or a missing column chosen, wrong arguments, `numeric_only=True` for one
/// column of `str`, a second column `size`, and a method a grouping does not have.
#[test]
fn reductions_written_as_methods_are_typed_and_checked() {
    assert_eq!(check_one(PROGRAM), EXPECTED);
}

/// The program of `arguments_of_groupby_are_checked`.
const ARGUMENTS: &str = r#"
def main() -> None:
    df = DataFrame({"k": Array([2, 1]), "v": Array([1.5, 2.5])})
    flag = False
    kept: int = df.groupby("k", as_index=False, sort=False).sum()
    a = df.groupby("k", as_index=True).sum()
    b = df.groupby("k", sort=flag).sum()
    c = df.groupby("k", as_index=flag).agg(n=("v", "count"))
    d = df.groupby("k", dropna=False).sum()
    e = df.groupby("k", sort=False, sort=True).sum()
    f = df.groupby("k", by="k").sum()
    g = df.groupby(sort=False).sum()
"#;

/// The diagnostics of [`ARGUMENTS`].
const ARGUMENTS_EXPECTED: &str = r#"error: `sort=` is given twice
 --> main.byn:9:37
  |
9 |     e = df.groupby("k", sort=False, sort=True).sum()
  |                                     ^^^^ given again here
  = note: a call takes each keyword once

error: expected `i64`, found `DataFrame[k: i64, v: f64]`
 --> main.byn:4:17
  |
4 |     kept: int = df.groupby("k", as_index=False, sort=False).sum()
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: a `DataFrame` has no index for `as_index=True` to make of the keys
 --> main.byn:5:34
  |
5 |     a = df.groupby("k", as_index=True).sum()
  |                                  ^^^^ no index
  = note: leave it out or write `as_index=False`: keys are columns of the result

error: `sort` of `groupby` is `True` or `False`, written out
 --> main.byn:6:30
  |
6 |     b = df.groupby("k", sort=flag).sum()
  |                              ^^^^ not `True` or `False`

error: `as_index` of `groupby` is `True` or `False`, written out
 --> main.byn:7:34
  |
7 |     c = df.groupby("k", as_index=flag).agg(n=("v", "count"))
  |                                  ^^^^ not `True` or `False`

error: `groupby` does not take `dropna=` yet
 --> main.byn:8:25
  |
8 |     d = df.groupby("k", dropna=False).sum()
  |                         ^^^^^^ not built yet
  = note: a row whose key is missing is in no group

error: `groupby` takes the columns whose values make the groups
  --> main.byn:10:9
   |
10 |     f = df.groupby("k", by="k").sum()
   |         ^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `df.groupby("symbol")` or `df.groupby(["symbol", "day"])`

error: `groupby` takes the columns whose values make the groups
  --> main.byn:11:9
   |
11 |     g = df.groupby(sort=False).sum()
   |         ^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `df.groupby("symbol")` or `df.groupby(["symbol", "day"])`"#;

/// `as_index=False` and `sort=False` change no type (roadmap 3.13.23). The mistakes:
/// `as_index=True`, a flag that is not written out, `dropna=`, a keyword given twice, the
/// keys given twice, and no keys.
#[test]
fn arguments_of_groupby_are_checked() {
    assert_eq!(check_one(ARGUMENTS), ARGUMENTS_EXPECTED);
}

/// The program of `the_other_forms_of_agg_are_typed_and_checked`.
const FORMS: &str = r#"
def main() -> None:
    df = DataFrame({"k": Array([2, 1]), "s": Array(["b", "a"]), "v": Array([1.5, 2.5])})
    how = "sum"
    kept: int = df.groupby("k").agg({"v": "mean", "s": "count"})
    also: int = df.groupby("s").agg("median")
    a = df.groupby("k").agg("sum")
    b = df.groupby("k").agg(["sum", "mean"])
    c = df.groupby("k").agg({})
    d = df.groupby("k").agg({"v": "sum", "v": "max"})
    e = df.groupby("k").agg({"k": "max"})
    f = df.groupby("k").agg({"w": "max"})
    g = df.groupby("k").agg({"v": how})
    h = df.groupby("k").agg({"s": "mean"})
    i = df.groupby("k").agg("total")
    j = df.groupby("k").agg(how)
    k = df.groupby("k").agg({"v": "sum"}, n=("v", "count"))
"#;

/// The diagnostics of [`FORMS`].
const FORMS_EXPECTED: &str = r#"error: expected `i64`, found `DataFrame[k: i64, v: f64, s: i64]`
 --> main.byn:4:17
  |
4 |     kept: int = df.groupby("k").agg({"v": "mean", "s": "count"})
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: expected `i64`, found `DataFrame[s: str, k: f64, v: f64]`
 --> main.byn:5:17
  |
5 |     also: int = df.groupby("s").agg("median")
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: `sum` of every column cannot reduce `s`, a column of `str`
 --> main.byn:6:29
  |
6 |     a = df.groupby("k").agg("sum")
  |                             ^^^^^ a column of `str`
  = note: write `sum(numeric_only=True)` to leave the columns of `str` out, or choose the columns to reduce

error: `agg` does not take a list of reductions
 --> main.byn:7:29
  |
7 |     b = df.groupby("k").agg(["sum", "mean"])
  |                             ^^^^^^^^^^^^^^^ two levels of column names
  = note: pandas names each new column by a column and a reduction; here, name each: `.agg(total=("volume", "sum"), mean=("volume", "mean"))`

error: `agg` needs at least one column
 --> main.byn:8:29
  |
8 |     c = df.groupby("k").agg({})
  |                             ^^ no columns

error: the result would have two columns named `v`
 --> main.byn:9:42
  |
9 |     d = df.groupby("k").agg({"v": "sum", "v": "max"})
  |                                          ^^^ one name for two columns

error: a grouping cannot reduce `k`, one of its keys, yet
  --> main.byn:10:30
   |
10 |     e = df.groupby("k").agg({"k": "max"})
   |                              ^^^ a key, not a value
   = note: the result already holds each group's value of it

error: `DataFrame[k: i64, s: str, v: f64]` has no column `w`
  --> main.byn:11:30
   |
11 |     f = df.groupby("k").agg({"w": "max"})
   |                              ^^^ not a column
   = note: its columns are `k`, `s`, `v`

error: a reduction of `agg` is written as a string literal
  --> main.byn:12:35
   |
12 |     g = df.groupby("k").agg({"v": how})
   |                                   ^^^ not a string literal
   = note: one of `sum`, `min`, `max`, `first`, `last`, `count`, `mean`, `var`, `std`, `median`, `size`, `nunique`, `prod`

error: `mean` cannot reduce `s`, a column of `str`
  --> main.byn:13:30
   |
13 |     h = df.groupby("k").agg({"s": "mean"})
   |                              ^^^ a column of `str`
   = note: a column of `str` has `count`, `size`, `nunique`, `first`, `last`, `min` and `max`

error: `agg` has no reduction `total`
  --> main.byn:14:29
   |
14 |     i = df.groupby("k").agg("total")
   |                             ^^^^^^^ not a reduction
   = note: it has `sum`, `min`, `max`, `first`, `last`, `count`, `mean`, `var`, `std`, `median`, `size`, `nunique`, `prod`

error: `agg` takes new columns by name, a dict of reductions, or one reduction's name
  --> main.byn:15:9
   |
15 |     j = df.groupby("k").agg(how)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `.agg(total=("volume", "sum"))`, `.agg({"volume": "sum"})` or `.agg("sum")`

error: `agg` takes new columns by name, a dict of reductions, or one reduction's name
  --> main.byn:16:9
   |
16 |     k = df.groupby("k").agg({"v": "sum"}, n=("v", "count"))
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `.agg(total=("volume", "sum"))`, `.agg({"volume": "sum"})` or `.agg("sum")`"#;

/// `agg` with a dict gives each named column reduced under its own name, and `agg` with
/// one name the columns that method gives (roadmap 3.13.24). The mistakes: text under a
/// sum, a list of reductions, an empty dict, a column twice, a key, a missing column, a
/// reduction that is not written out or not one of `agg`'s, and a dict beside keywords.
#[test]
fn the_other_forms_of_agg_are_typed_and_checked() {
    assert_eq!(check_one(FORMS), FORMS_EXPECTED);
}

/// The program of `products_and_quantiles_of_groups_are_checked`.
const SHARES: &str = r#"
from astrobaryon import units as u


def main() -> None:
    df = DataFrame({"k": Array([2, 1]), "b": Array([True, False]), "v": Array([1, 2])})
    kept: int = df.groupby("k").prod()
    a: int = df.groupby("k")["v"].quantile(q=0.9, numeric_only=True)
    b = df.groupby("k")["b"].quantile(0.5)
    c = df.groupby("k")["v"].quantile([0.1, 0.5])
    d = df.groupby("k")["v"].quantile(0.5, interpolation="lower")
    e = df.groupby("k").agg("quantile")
    f = df.assign(u=df["v"] * u.m).groupby("k")["u"].prod()
"#;

/// The diagnostics of [`SHARES`].
const SHARES_EXPECTED: &str = r#"error: expected `i64`, found `DataFrame[k: i64, b: i64, v: i64]`
 --> main.byn:7:17
  |
7 |     kept: int = df.groupby("k").prod()
  |                 ^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: expected `i64`, found `DataFrame[k: i64, v: f64]`
 --> main.byn:8:14
  |
8 |     a: int = df.groupby("k")["v"].quantile(q=0.9, numeric_only=True)
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`

error: `quantile` cannot reduce `b`, a column of `bool`
 --> main.byn:9:25
  |
9 |     b = df.groupby("k")["b"].quantile(0.5)
  |                         ^^^ a column of `bool`
  = note: the share of `True` is its mean: `df.groupby("key")["a"].mean()`

error: `q` of `quantile` is a number
  --> main.byn:10:39
   |
10 |     c = df.groupby("k")["v"].quantile([0.1, 0.5])
   |                                       ^^^^^^^^^^ of another kind

error: `quantile` takes `q` alone
  --> main.byn:11:9
   |
11 |     d = df.groupby("k")["v"].quantile(0.5, interpolation="lower")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: `agg` has no reduction `quantile`
  --> main.byn:12:29
   |
12 |     e = df.groupby("k").agg("quantile")
   |                             ^^^^^^^^^^ not a reduction
   = note: it has `sum`, `min`, `max`, `first`, `last`, `count`, `mean`, `var`, `std`, `median`, `size`, `nunique`, `prod`

error: `prod` cannot reduce `u`, which has a unit
  --> main.byn:13:49
   |
13 |     f = df.assign(u=df["v"] * u.m).groupby("k")["u"].prod()
   |                                                 ^^^ has a unit
   = note: the product's unit would depend on how many rows a group has"#;

/// `prod` has the types of `sum`, and `quantile` gives `f64`s. The mistakes: a quantile of
/// `bool`s, which pandas refuses too, several fractions at once, pandas's `interpolation=`, which is
/// not built, `quantile` as a name for `agg`, and a product of numbers with a unit.
#[test]
fn products_and_quantiles_of_groups_are_checked() {
    assert_eq!(check_one(SHARES), SHARES_EXPECTED);
}
