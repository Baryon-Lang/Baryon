//! Arithmetic on arrays with missing values (roadmap 3.13.6, decision 0045), up to the type
//! checker: the type each operator gives, and the mistakes and the operators not built yet
//! that it reports.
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

/// The result of each operator is an array with missing values whose elements have the type
/// the operator gives two plain arrays, so each annotation here holds.
#[test]
fn arithmetic_keeps_the_gaps_in_the_type() {
    let program = r"
def uses(asks: Array[f64, 1], counts: Array[i64 | None, 1]):
    bids: Array[f64 | None, 1] = Array([1.5, None])
    total: Array[f64 | None, 1] = bids + asks
    spread: Array[f64 | None, 1] = asks - bids
    scaled: Array[f64 | None, 1] = 2 * bids
    ratio: Array[f64 | None, 1] = bids / asks
    whole: Array[f64 | None, 1] = bids // 2.0
    rest: Array[f64 | None, 1] = bids % asks
    turned: Array[f64 | None, 1] = -bids
    more: Array[i64 | None, 1] = counts + 1
    fewer: Array[i64 | None, 1] = counts // counts
    shared: Array[f64 | None, 1] = counts / counts
    half: Array[f64 | None, 1] = counts / 2
    mixed: Array[f64 | None, 1] = counts * bids
    squared: Array[f64 | None, 1] = bids ** 2
    cubed: Array[i64 | None, 1] = counts ** 3
    raised: Array[f64 | None, 1] = counts ** bids
    low: Array[i64 | None, 1] = counts & 1
    either: Array[i64 | None, 1] = 4 | counts
    flipped: Array[i64 | None, 1] = ~(counts ^ counts)
    present: Array[f64, 1] = (bids + asks).fillna(0.0)
";
    assert_eq!(check_one(program), "");
}

/// A program with one mistake, or one operator on an array with missing values that is not
/// built yet, on each line.
const MISTAKES: &str = r#"
def uses(grid: Array[f64, 2]):
    bids: Array[f64 | None, 1] = Array([1.5, None])
    counts: Array[i64 | None, 1] = Array([1, None])
    flags: Array[bool | None, 1] = Array([True, None])
    names: Array[str | None, 1] = Array(["a", None])
    shifted = counts << 1
    both = flags + flags
    joined = names + names
    wide = bids + grid
    text = bids + "x"
    flipped = ~bids
    turned = -flags
    masked = bids & bids
    larger = bids in bids
    counts <<= 1
    counts /= 2
    plain: Array[f64, 1] = bids + 1.0
"#;

/// What the checker reports for [`MISTAKES`], in source order.
const EXPECTED: &str = r#"error: `<<` is not built for an array with missing values yet
 --> main.byn:6:15
  |
6 |     shifted = counts << 1
  |               ^^^^^^^^^^^ an array that may hold `None`
  = note: an array with missing values has `len`, `shape`, `size`, `ndim`, `print`, `values[i]`, which gives a `T | None` and can be assigned, `for` loops, slices, masks and arrays of positions, the methods `isna`, `notna`, `dropna`, `fillna`, `isin`, `copy`, `argsort`, `unique`, `nunique`, `count` and, for numbers, `sum`, `min`, `max`, `mean`, `var` and `std`, for `bool`s `sum`, `any` and `all`, for text `min` and `max`, the comparisons, and for numbers `+`, `-`, `*`, `/`, `//`, `%` and `**`, for whole numbers `&`, `|`, `^` and `~`, and for numbers a column's walks, such as `rolling`, `shift`, `rank`, `median` and `ffill`; the rest comes with roadmap item 3.24

error: `+` cannot combine `Array[bool | None, 1]` and `Array[bool | None, 1]`
 --> main.byn:7:12
  |
7 |     both = flags + flags
  |            ^^^^^^^^^^^^^ an array that may hold `None`
  = note: an array of numbers with missing values combines with another, with an `Array` of numbers of one dimension, or with a number

error: `+` cannot combine `Array[str | None, 1]` and `Array[str | None, 1]`
 --> main.byn:8:14
  |
8 |     joined = names + names
  |              ^^^^^^^^^^^^^ an array that may hold `None`
  = note: an array of numbers with missing values combines with another, with an `Array` of numbers of one dimension, or with a number

error: `+` cannot combine `Array[f64 | None, 1]` and `Array[f64, 2]`
 --> main.byn:9:12
  |
9 |     wide = bids + grid
  |            ^^^^^^^^^^^ an array that may hold `None`
  = note: an array of numbers with missing values combines with another, with an `Array` of numbers of one dimension, or with a number

error: `+` cannot combine `Array[f64 | None, 1]` and `str`
  --> main.byn:10:12
   |
10 |     text = bids + "x"
   |            ^^^^^^^^^^ an array that may hold `None`
   = note: an array of numbers with missing values combines with another, with an `Array` of numbers of one dimension, or with a number

error: `~` does not apply to `Array[f64 | None, 1]`
  --> main.byn:11:15
   |
11 |     flipped = ~bids
   |               ^^^^^ its elements are not whole numbers or `bool`s

error: `-` does not apply to `Array[bool | None, 1]`
  --> main.byn:12:14
   |
12 |     turned = -flags
   |              ^^^^^^ its elements are not numbers

error: `&` needs whole numbers or `bool`s, found `f64`
  --> main.byn:13:14
   |
13 |     masked = bids & bids
   |              ^^^^^^^^^^^ not a whole number

error: `in` is not built for an array with missing values yet
  --> main.byn:14:18
   |
14 |     larger = bids in bids
   |                  ^^^^^^^^ an array that may hold `None`
   = note: an array with missing values has `len`, `shape`, `size`, `ndim`, `print`, `values[i]`, which gives a `T | None` and can be assigned, `for` loops, slices, masks and arrays of positions, the methods `isna`, `notna`, `dropna`, `fillna`, `isin`, `copy`, `argsort`, `unique`, `nunique`, `count` and, for numbers, `sum`, `min`, `max`, `mean`, `var` and `std`, for `bool`s `sum`, `any` and `all`, for text `min` and `max`, the comparisons, and for numbers `+`, `-`, `*`, `/`, `//`, `%` and `**`, for whole numbers `&`, `|`, `^` and `~`, and for numbers a column's walks, such as `rolling`, `shift`, `rank`, `median` and `ffill`; the rest comes with roadmap item 3.24

error: `<<` is not built for an array with missing values yet
  --> main.byn:15:5
   |
15 |     counts <<= 1
   |     ^^^^^^^^^^^^ an array that may hold `None`
   = note: an array with missing values has `len`, `shape`, `size`, `ndim`, `print`, `values[i]`, which gives a `T | None` and can be assigned, `for` loops, slices, masks and arrays of positions, the methods `isna`, `notna`, `dropna`, `fillna`, `isin`, `copy`, `argsort`, `unique`, `nunique`, `count` and, for numbers, `sum`, `min`, `max`, `mean`, `var` and `std`, for `bool`s `sum`, `any` and `all`, for text `min` and `max`, the comparisons, and for numbers `+`, `-`, `*`, `/`, `//`, `%` and `**`, for whole numbers `&`, `|`, `^` and `~`, and for numbers a column's walks, such as `rolling`, `shift`, `rank`, `median` and `ffill`; the rest comes with roadmap item 3.24

error: `/=` gives `Array[f64 | None, 1]`, but the target has type `Array[i64 | None, 1]`
  --> main.byn:16:5
   |
16 |     counts /= 2
   |     ^^^^^^^^^^^ would change the target's type
   = note: a variable keeps one type for its whole scope; convert the value, or use a new name

error: expected `Array[f64, 1]`, found `Array[f64 | None, 1]`
  --> main.byn:17:28
   |
17 |     plain: Array[f64, 1] = bids + 1.0
   |                            ^^^^^^^^^^ the annotation says `Array[f64, 1]`
   = note: `(bids + 1.0).dropna()` leaves the missing values out, and `(bids + 1.0).fillna(nan)`, after `from math import nan`, puts NaN in their place"#;

#[test]
fn mistakes_in_arithmetic_are_reported() {
    assert_eq!(check_one(MISTAKES), EXPECTED);
}

/// An in-place operator replaces a variable or a column of a frame (roadmap 3.24.2). An
/// array held anywhere else, here in a list, is not replaced yet, and a column keeps its
/// type as a variable does.
#[test]
fn in_place_operators_need_a_variable_or_a_column() {
    let program = r#"
def main():
    quotes = DataFrame({"bid": Array([1.5, None]), "ask": Array([2.0, 2.5])})
    quotes.bid += 1.0
    quotes["bid"] *= quotes.ask
    quotes.ask += quotes.bid
    held = [quotes.bid.copy()]
    held[0] += 1.0
"#;
    let expected = r"
error: `+=` gives `Array[f64 | None, 1]`, but the target has type `Array[f64, 1]`
 --> main.byn:5:5
  |
5 |     quotes.ask += quotes.bid
  |     ^^^^^^^^^^^^^^^^^^^^^^^^ would change the target's type
  = note: a variable keeps one type for its whole scope; convert the value, or use a new name

error: `+=` on anything but a variable or a column is not built for an array with missing values yet
 --> main.byn:7:5
  |
7 |     held[0] += 1.0
  |     ^^^^^^^^^^^^^^ an array that may hold `None`
  = note: an array with missing values has `len`, `shape`, `size`, `ndim`, `print`, `values[i]`, which gives a `T | None` and can be assigned, `for` loops, slices, masks and arrays of positions, the methods `isna`, `notna`, `dropna`, `fillna`, `isin`, `copy`, `argsort`, `unique`, `nunique`, `count` and, for numbers, `sum`, `min`, `max`, `mean`, `var` and `std`, for `bool`s `sum`, `any` and `all`, for text `min` and `max`, the comparisons, and for numbers `+`, `-`, `*`, `/`, `//`, `%` and `**`, for whole numbers `&`, `|`, `^` and `~`, and for numbers a column's walks, such as `rolling`, `shift`, `rank`, `median` and `ffill`; the rest comes with roadmap item 3.24";
    assert_eq!(check_one(program), expected.trim_start());
}
