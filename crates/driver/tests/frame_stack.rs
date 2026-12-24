//! Stacking frames (roadmap 3.13.9, decision 0045), through every stage up to the type
//! checker: the built-in `concat`, the type it gives, and the mistakes it reports.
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

/// `concat` gives a frame of the type of its first frame, and reads frames borrowed from
/// the caller without moving them. It reports frames outside a list, a list the program
/// made with `axis=1`, pandas's
/// other arguments, an empty list, a value that is no frame, and a frame whose columns are
/// in another order or of another type than the first frame's.
#[test]
fn concat_keeps_the_type_and_reports_mistakes() {
    let program = r#"
class Trade(Struct):
    price: f64
    volume: i64


def stacking(first: DataFrame[Trade], second: DataFrame[Trade], several: list[DataFrame[Trade]]):
    swapped = second[["volume", "price"]]
    whole = DataFrame({"price": Array([1]), "volume": Array([2])})
    a = concat(first, second)
    b = concat([first, second], axis=1)
    c = concat(several, axis=1)
    d = concat([])
    e = concat([first, 3])
    f = concat([first, swapped])
    g = concat([first, whole, first])
    wrong: int = concat([first, first])
"#;
    assert_eq!(
        check_one(program),
        r#"error: `concat` takes a list of frames to stack, written out for `join=` or `axis=`
 --> main.byn:9:9
  |
9 |     a = concat(first, second)
  |         ^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `concat([january, february])`, with `join="outer"` or `join="inner"` for frames of other columns, or `axis=1` to put them side by side

error: two of the frames have a column named `price`
  --> main.byn:10:24
   |
10 |     b = concat([first, second], axis=1)
   |                        ^^^^^^ one name for two columns
   = note: rename one first, with `rename(columns={...})`, or leave it out with `drop(columns=...)`

error: `concat` takes a list of frames to stack, written out for `join=` or `axis=`
  --> main.byn:11:9
   |
11 |     c = concat(several, axis=1)
   |         ^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `concat([january, february])`, with `join="outer"` or `join="inner"` for frames of other columns, or `axis=1` to put them side by side

error: `concat` needs at least one frame to stack
  --> main.byn:12:16
   |
12 |     d = concat([])
   |                ^^ no frames

error: `concat` stacks frames, found `i64`
  --> main.byn:13:24
   |
13 |     e = concat([first, 3])
   |                        ^ not a `DataFrame`

error: `concat` stacks frames of one schema: this frame is `DataFrame[volume: i64, price: f64]`, the first is `DataFrame[Trade]`
  --> main.byn:14:24
   |
14 |     f = concat([first, swapped])
   |                        ^^^^^^^ other columns
   = note: give the frames the same columns, in one order and of one type, with `df[[...]]`, `rename` or `assign` first; or say `join="outer"` to keep every column, with gaps, or `join="inner"` to keep those all frames have

error: `concat` stacks frames of one schema: this frame is `DataFrame[price: i64, volume: i64]`, the first is `DataFrame[Trade]`
  --> main.byn:15:24
   |
15 |     g = concat([first, whole, first])
   |                        ^^^^^ other columns
   = note: give the frames the same columns, in one order and of one type, with `df[[...]]`, `rename` or `assign` first

error: expected `i64`, found `DataFrame[Trade]`
  --> main.byn:16:18
   |
16 |     wrong: int = concat([first, first])
   |                  ^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`"#
    );
}

/// The forms for frames of other columns report a column of two types, a column of times that
/// would have gaps, frames with nothing in common, and an argument that is no literal or that a
/// frame does not have.
#[test]
fn stacks_of_other_columns_are_checked() {
    let program = r#"
from astrobaryon.time import Time


class Trade(Struct):
    price: f64
    volume: i64


class Shot(Struct):
    seen: Time
    price: f64


def stacking(trades: DataFrame[Trade], shots: DataFrame[Shot], how: str):
    whole = DataFrame({"price": Array([1])})
    other = DataFrame({"name": Array(["a"])})
    a = concat([trades, whole], join="outer")
    b = concat([trades, shots], join="outer")
    c = concat([trades, other], join="inner")
    d = concat([trades, trades], join=how)
    e = concat([trades, trades], keys=["a", "b"])
    f = concat([trades, 3], axis=1)
    g: int = concat([trades, other], join="outer")
"#;
    assert_eq!(
        check_one(program),
        r#"error: the column `price` is `i64` in this frame and `f64` in one before it
  --> main.byn:17:25
   |
17 |     a = concat([trades, whole], join="outer")
   |                         ^^^^^ another type
   = note: make the two one type first, with `assign`

error: the column `seen`, which holds `Time[f64]`, is not in every frame
  --> main.byn:18:9
   |
18 |     b = concat([trades, shots], join="outer")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ would have gaps
   = note: a missing time or position has no value to stand for it: use `join="inner"`, or leave the column out with `drop(columns=...)`

error: the frames have no column in common
  --> main.byn:19:9
   |
19 |     c = concat([trades, other], join="inner")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no columns
   = note: `join="outer"` keeps every column

error: `concat` takes a list of frames to stack, written out for `join=` or `axis=`
  --> main.byn:20:9
   |
20 |     d = concat([trades, trades], join=how)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `concat([january, february])`, with `join="outer"` or `join="inner"` for frames of other columns, or `axis=1` to put them side by side

error: `concat` takes a list of frames to stack, written out for `join=` or `axis=`
  --> main.byn:21:9
   |
21 |     e = concat([trades, trades], keys=["a", "b"])
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: to say which frame a row came from, give each frame a column that says so first, with `assign`

error: `concat` stacks frames, found `i64`
  --> main.byn:22:25
   |
22 |     f = concat([trades, 3], axis=1)
   |                         ^ not a `DataFrame`

error: expected `i64`, found `DataFrame[price: f64 | None, volume: i64 | None, name: str | None]`
  --> main.byn:23:14
   |
23 |     g: int = concat([trades, other], join="outer")
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`"#
    );
}
