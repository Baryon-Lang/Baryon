//! Frame columns that may hold `None` (roadmap 3.13.6, decision 0045), through every stage
//! up to the type checker: the schema, building the frame from its columns, reading and
//! replacing a column, and the mistakes it reports.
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

/// A program with one mistake in the use of a frame with a column that may hold `None` on
/// each line, or one use of such a column that is not built yet.
const MISTAKES: &str = r#"
class Quote(Struct):
    price: i64
    bid: f64 | None


class Named(Struct):
    name: list[str] | None


class Price(Struct):
    price: f64


def uses(quotes: DataFrame[Quote], rows: list[Quote], prices: DataFrame[Price]):
    names: DataFrame[Named] = DataFrame({"name": Array(["a"])})
    words = Array(["a", None])
    filled = words.fillna(1)
    longest = words.sum()
    first: f64 = quotes[0].bid
    narrow = quotes.fillna({"price": 1.0})
    full = quotes.dropna(thresh=2)
    order = quotes.bid.cumsum()
    groups = quotes.groupby("price").agg(top=("bid", "top"))
    joined = prices.merge(quotes, on="bid")
    stacked = quotes.bid.prod()
    for row in quotes.itertuples():
        total = row.bid + 1.0
    kept = quotes.bid
    wrong: DataFrame[Quote] = DataFrame({"price": Array([1]), "bid": Array(["a"])})
"#;

/// What the checker reports for [`MISTAKES`], in source order.
const EXPECTED: &str = r#"error: a column of a `DataFrame` cannot hold `list[str] | None` yet
  --> main.byn:15:22
   |
15 |     names: DataFrame[Named] = DataFrame({"name": Array(["a"])})
   |                      ^^^^^ the field `name` would be such a column
   = note: a column holds numbers, `bool` or `str` today, any of which may be `None`, or floats with a unit, `Quantity[u.pc]`, `datetime`s, `timedelta`s, `Time`s or `SkyCoord`s, which may not

error: expected `str`, found `i64`
  --> main.byn:17:27
   |
17 |     filled = words.fillna(1)
   |                           ^ the array holds `str`

error: the method `sum` is not built for an array with missing values yet
  --> main.byn:18:15
   |
18 |     longest = words.sum()
   |               ^^^^^^^^^^^ an array that may hold `None`
   = note: an array with missing values has `len`, `shape`, `size`, `ndim`, `print`, `values[i]`, which gives a `T | None` and can be assigned, `for` loops, slices, masks and arrays of positions, the methods `isna`, `notna`, `dropna`, `fillna`, `isin`, `copy`, `argsort`, `unique`, `nunique`, `count` and, for numbers, `sum`, `min`, `max`, `mean`, `var` and `std`, for `bool`s `sum`, `any` and `all`, for text `min` and `max`, the comparisons, and for numbers `+`, `-`, `*`, `/`, `//`, `%` and `**`, for whole numbers `&`, `|`, `^` and `~`, and for numbers a column's walks, such as `rolling`, `shift`, `rank`, `median` and `ffill`; the rest comes with roadmap item 3.24

error: this value may be `None`
  --> main.byn:19:18
   |
19 |     first: f64 = quotes[0].bid
   |                  ^^^^^^^^^^^^^ has type `f64 | None`
   = note: give it a name and check it first: `if value is not None:`

error: the column `price` cannot hold `None` or NaN
  --> main.byn:20:29
   |
20 |     narrow = quotes.fillna({"price": 1.0})
   |                             ^^^^^^^ has nothing to fill

error: `dropna` of a `DataFrame` has no argument `thresh`
  --> main.byn:21:26
   |
21 |     full = quotes.dropna(thresh=2)
   |                          ^^^^^^ not an argument that is built
   = note: `how=` and `subset=` are built; `thresh=` and `axis=` are not

error: the method `cumsum` is not built for an array with missing values yet
  --> main.byn:22:13
   |
22 |     order = quotes.bid.cumsum()
   |             ^^^^^^^^^^^^^^^^^^^ an array that may hold `None`
   = note: an array with missing values has `len`, `shape`, `size`, `ndim`, `print`, `values[i]`, which gives a `T | None` and can be assigned, `for` loops, slices, masks and arrays of positions, the methods `isna`, `notna`, `dropna`, `fillna`, `isin`, `copy`, `argsort`, `unique`, `nunique`, `count` and, for numbers, `sum`, `min`, `max`, `mean`, `var` and `std`, for `bool`s `sum`, `any` and `all`, for text `min` and `max`, the comparisons, and for numbers `+`, `-`, `*`, `/`, `//`, `%` and `**`, for whole numbers `&`, `|`, `^` and `~`, and for numbers a column's walks, such as `rolling`, `shift`, `rank`, `median` and `ffill`; the rest comes with roadmap item 3.24

error: `agg` has no reduction `top`
  --> main.byn:23:54
   |
23 |     groups = quotes.groupby("price").agg(top=("bid", "top"))
   |                                                      ^^^^^ not a reduction
   = note: it has `sum`, `min`, `max`, `first`, `last`, `count`, `mean`, `var`, `std`, `median`, `size`, `nunique`, `prod`

error: `DataFrame[Price]` has no column `bid`
  --> main.byn:24:38
   |
24 |     joined = prices.merge(quotes, on="bid")
   |                                      ^^^^^ not a column
   = note: its columns are `price`

error: the method `prod` is not built for an array with missing values yet
  --> main.byn:25:15
   |
25 |     stacked = quotes.bid.prod()
   |               ^^^^^^^^^^^^^^^^^ an array that may hold `None`
   = note: an array with missing values has `len`, `shape`, `size`, `ndim`, `print`, `values[i]`, which gives a `T | None` and can be assigned, `for` loops, slices, masks and arrays of positions, the methods `isna`, `notna`, `dropna`, `fillna`, `isin`, `copy`, `argsort`, `unique`, `nunique`, `count` and, for numbers, `sum`, `min`, `max`, `mean`, `var` and `std`, for `bool`s `sum`, `any` and `all`, for text `min` and `max`, the comparisons, and for numbers `+`, `-`, `*`, `/`, `//`, `%` and `**`, for whole numbers `&`, `|`, `^` and `~`, and for numbers a column's walks, such as `rolling`, `shift`, `rank`, `median` and `ffill`; the rest comes with roadmap item 3.24

error: this value may be `None`
  --> main.byn:27:17
   |
27 |         total = row.bid + 1.0
   |                 ^^^^^^^ has type `f64 | None`
   = note: give it a name and check it first: `if value is not None:`

error: a column cannot be moved out of its `DataFrame`
  --> main.byn:28:12
   |
28 |     kept = quotes.bid
   |            ^^^^^^^^^^ moved out of the frame
   = note: a column can be read, passed to a call or assigned to; to keep it on its own, copy it: `quotes.bid.copy()`

error: list items must share one type, found `f64 | None` and `str`
  --> main.byn:29:77
   |
29 |     wrong: DataFrame[Quote] = DataFrame({"price": Array([1]), "bid": Array(["a"])})
   |                                                                             ^^^ a different type"#;

/// A program that uses a frame with a column that may hold `None` only in the ways that are
/// built.
const BUILT: &str = r#"
class Quote(Struct):
    price: f64
    bid: f64 | None


def fine(quotes: DataFrame[Quote]) -> DataFrame[Quote]:
    count = len(quotes) + quotes.shape[1] + len(quotes.columns)
    bid = quotes.bid[0]
    there = quotes.bid.notna() | quotes["bid"].isna()
    twin = quotes.copy()
    twin.bid = Array([None, 2.0])
    narrow = quotes[["bid"]]
    rows = quotes[quotes.bid.notna()][1:].head(2).tail(1).sort_values("price")
    both = concat([rows, quotes.copy().assign(bid=Array([None, 1.0]))])
    wider = both.assign(ask=quotes.bid.copy()).drop(columns=["price"]).rename(columns={"ask": "a"})
    total = quotes.dropna().bid.sum() + quotes.fillna(0.0).bid.sum()
    return twin
"#;

/// Each mistake and each operation that is not built yet is reported once, where it is, with
/// what a frame with a column that may hold `None` has today.
#[test]
fn unbuilt_uses_of_a_frame_with_missing_values_are_reported() {
    assert_eq!(check_one(MISTAKES), EXPECTED);
}

/// The schema, `len`, `shape`, `columns`, a column read as an array with missing values,
/// `copy`, a column replaced, columns chosen by name, rows chosen by a mask, a slice, `head`
/// and `tail` and sorted by a column of numbers, and `dropna` and `fillna`, whose columns are
/// numbers, check clean.
#[test]
fn the_built_uses_of_a_frame_with_missing_values_check_clean() {
    assert_eq!(check_one(BUILT), "");
}
