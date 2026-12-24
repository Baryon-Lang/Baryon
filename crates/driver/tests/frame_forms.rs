//! Checking pandas's short forms (roadmap 3.13.47), end to end: the types `nlargest`,
//! `duplicated`, `value_counts` of a column, `reset_index`, `idxmax`, `corr` and `concat` of a list
//! give, and what each reports, with the rendered diagnostics compared in full.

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

/// Each form has the type of the longer one it stands for, and a method of the program's own class
/// may have the same name.
#[test]
fn short_forms_check() {
    let program = r#"
class Trade(Struct):
    symbol: str
    price: f64
    volume: int
    side: bool


class Shop(Struct):
    name: str

    def rolling(self, days: int) -> int:
        return days

    def nlargest(self, count: int) -> int:
        return count


def fine(df: DataFrame[Trade], frames: list[DataFrame[Trade]]) -> None:
    top: DataFrame[Trade] = df.nlargest(3, "price")
    low: DataFrame[Trade] = df.nsmallest(n=3, columns=["volume", "price"])
    again: Array[bool, 1] = df.duplicated("symbol", keep="last")
    counts = df["symbol"].value_counts()
    names: Array[str, 1] = counts["symbol"].copy()
    sizes = df.groupby("symbol").size().reset_index(name="trades")
    trades: Array[i64, 1] = sizes["trades"].copy()
    whole: DataFrame[Trade] = concat(frames, ignore_index=True)
    place: int = df["price"].idxmax() + df["volume"].idxmin()
    share: f64 = (df["volume"] > 10).mean() + df["price"].corr(df["volume"])
    kept: Array[f64, 1] = df["price"].clip(lower=1.0, upper=2)
    print(Shop("a").nlargest(2) + Shop("b").rolling(3))
    print(len(top) + len(low) + len(again) + len(names) + len(trades) + len(whole) + place + len(kept), share)
"#;
    assert_eq!(check_one(program), "");
}

/// A count or a column of the wrong type, an index a frame does not have, and what is no list of
/// frames.
#[test]
fn what_short_forms_do_not_take_is_an_error() {
    let program = r#"
class Trade(Struct):
    symbol: str
    price: f64
    volume: int
    side: bool


def wrong(df: DataFrame[Trade], frames: list[DataFrame[Trade]], count: f64) -> None:
    a = df.nlargest(3)
    b = df.nlargest(count, "price")
    c = df.nsmallest(3, "symbol")
    d = df.duplicated(keep=1)
    e = df.reset_index()
    f = df.reset_index(name="x")
    g = df.groupby("symbol").sum().reset_index(name="symbol")
    h = concat(frames, axis=1)
    i = concat(count)
    j = df["price"].corr(df["symbol"])
    df.to_csv("trades.csv", index=True)
    df.to_parquet("trades.parquet", index=True)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `nlargest` takes a number of rows, then the column to compare
 --> main.byn:9:9
  |
9 |     a = df.nlargest(3)
  |         ^^^^^^^^^^^^^^ wrong arguments
  = note: for example `df.nlargest(3, "price")`

error: expected `i64`, found `f64`
  --> main.byn:10:21
   |
10 |     b = df.nlargest(count, "price")
   |                     ^^^^^ the number of rows is `i64`
   = note: say how it becomes whole: `int(count)` drops the fraction, `round(count)` rounds

error: `nsmallest` compares columns of numbers, and `symbol` holds `str`
  --> main.byn:11:25
   |
11 |     c = df.nsmallest(3, "symbol")
   |                         ^^^^^^^^ not numbers
   = note: sort and take the first rows: `df.sort_values("name").head(3)`

error: `keep` is `"first"`, `"last"` or `False`, written out
  --> main.byn:12:28
   |
12 |     d = df.duplicated(keep=1)
   |                            ^ not a way to keep rows
   = note: `"first"` keeps the first of the rows that repeat, `"last"` the last, and `False` none of them

error: a frame has no index to make a column of
  --> main.byn:13:9
   |
13 |     e = df.reset_index()
   |         ^^^^^^^^^^^^^^^^ no index
   = note: rows are numbered from 0 already: write `reset_index(drop=True)`, or for a column of the numbers `df.assign(index=Array.arange(len(df)))`

error: `reset_index` takes `drop=True`, or after a grouping `name=`
  --> main.byn:14:9
   |
14 |     f = df.reset_index(name="x")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: a frame has no index, and a grouping's keys are columns already; a new frame is given a name with `=` in place of `inplace=True`

error: the frame has a column `symbol` already
  --> main.byn:15:53
   |
15 |     g = df.groupby("symbol").sum().reset_index(name="symbol")
   |                                                     ^^^^^^^^ two of one name

error: `concat` takes a list of frames to stack, written out for `join=` or `axis=`
  --> main.byn:16:9
   |
16 |     h = concat(frames, axis=1)
   |         ^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `concat([january, february])`, with `join="outer"` or `join="inner"` for frames of other columns, or `axis=1` to put them side by side

error: `concat` takes a list of frames, found `f64`
  --> main.byn:17:16
   |
17 |     i = concat(count)
   |                ^^^^^ not a list of frames
   = note: for example `concat([january, february])`, or `concat(frames)` with `frames: list[DataFrame[Trade]]`

error: `other` of `corr` is another column of numbers
  --> main.byn:18:26
   |
18 |     j = df["price"].corr(df["symbol"])
   |                          ^^^^^^^^^^^^ of another kind

error: `to_csv` writes no index column
  --> main.byn:19:29
   |
19 |     df.to_csv("trades.csv", index=True)
   |                             ^^^^^ a frame has no index
   = note: leave `index` out or write `index=False`; to write the row numbers, give the frame a column: `df.assign(row=Array.arange(len(df)))`

error: `to_parquet` does not take `index` yet
  --> main.byn:20:37
   |
20 |     df.to_parquet("trades.parquet", index=True)
   |                                     ^^^^^ not built yet
   = note: this version takes the path alone, and compresses with Snappy"#
    );
}
