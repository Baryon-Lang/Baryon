//! `take`, `round`, `equals` and `to_string` of a frame through the checker (roadmap 4.2.6.21).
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

/// Arguments of another type, a frame of other columns, a column that cannot be compared yet, and
/// arguments a method does not take are each reported.
#[test]
fn arguments_of_everyday_methods_are_checked() {
    let program = r"
from astrobaryon.time import Time


class Trade(Struct):
    price: f64


class Shot(Struct):
    seen: Time


def asking(trades: DataFrame[Trade], shots: DataFrame[Shot]):
    a = trades.take(0)
    b = trades.take()
    c = trades.round(1.5)
    d = trades.equals(shots)
    e = shots.equals(shots)
    f = trades.to_string(header=False)
    g: int = trades.take([1]).round(2).to_string()
";
    assert_eq!(
        check_one(program),
        r"error: expected row numbers, a `list[int]` or an `Array[int, 1]`, found `i64`
  --> main.byn:13:21
   |
13 |     a = trades.take(0)
   |                     ^ of another type

error: `take` of a `DataFrame` takes other arguments
  --> main.byn:14:9
   |
14 |     b = trades.take()
   |         ^^^^^^^^^^^^^ wrong arguments
   = note: write `df.take([0, 2])`, or `df.take(order)` with an array of row numbers

error: expected a whole number of decimals, found `f64`
  --> main.byn:15:22
   |
15 |     c = trades.round(1.5)
   |                      ^^^ of another type

error: expected a frame of the same columns, `DataFrame[Trade]`, found `DataFrame[Shot]`
  --> main.byn:16:23
   |
16 |     d = trades.equals(shots)
   |                       ^^^^^ of another type

error: `equals` cannot compare the column `seen`, which holds `Time[f64]`, yet
  --> main.byn:17:9
   |
17 |     e = shots.equals(shots)
   |         ^^^^^^^^^^^^^^^^^^^ not built yet
   = note: leave it out of both with `drop(columns=...)`

error: `to_string` of a `DataFrame` takes other arguments
  --> main.byn:18:9
   |
18 |     f = trades.to_string(header=False)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: write `df.to_string()`, the text of every row, or `df.to_string(index=False)`, without the row numbers; `df.head(10).to_string()` is that of the first ten

error: expected `i64`, found `str`
  --> main.byn:19:14
   |
19 |     g: int = trades.take([1]).round(2).to_string()
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `i64`"
    );
}
