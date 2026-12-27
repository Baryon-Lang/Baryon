//! Sorting the rows of a frame (roadmap 3.13.5, decision 0045), built and run:
//! `sort_values` by one column and by several, rising and falling, with the printed frames
//! those pandas 3.0.5 prints for the same sorts.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// A frame sorted by a float column with a NaN, which goes last in both directions; by two
/// columns, where rows equal in the first are ordered by the second; with one direction for
/// each column and one for all; by a `bool` column; with a direction known only when
/// running; and after a mask. Rows equal in every column sorted by keep their order, and
/// the frame sorted keeps its own.
#[test]
fn rows_are_sorted_by_one_column_and_by_several() {
    let program = r#"
import math


class Trade(Struct):
    symbol: i64
    price: f64
    volume: i64
    open: bool


def cheapest(trades: DataFrame[Trade], rising: bool) -> Trade:
    return trades.sort_values("price", ascending=rising)[0]


def main():
    trades: DataFrame[Trade] = DataFrame({
        "symbol": Array([2, 1, 2, 1, 3, 1]),
        "price": Array([189.5, 410.0, math.nan, 171.0, 189.5, 20.0]),
        "volume": Array([100, 250, 50, 250, 75, 10]),
        "open": Array([True, False, True, True, False, False]),
    })
    print(trades.sort_values("price"))
    print(trades.sort_values("price", ascending=False))
    print(trades.sort_values(["symbol", "price"]))
    print(trades.sort_values(by=["symbol", "volume"], ascending=[True, False]))
    print(trades.sort_values(["open", "volume"], ascending=False))
    print(cheapest(trades, True), cheapest(trades, False))
    print(trades.sort_values(["volume"]).head(2))
    print(trades[trades.price > 100.0].sort_values("volume", ascending=False).price)
    print(trades)
"#;
    let expected = [
        "   symbol  price  volume   open\n",
        "0       1   20.0      10  False\n",
        "1       1  171.0     250   True\n",
        "2       2  189.5     100   True\n",
        "3       3  189.5      75  False\n",
        "4       1  410.0     250  False\n",
        "5       2    NaN      50   True\n",
        "   symbol  price  volume   open\n",
        "0       1  410.0     250  False\n",
        "1       2  189.5     100   True\n",
        "2       3  189.5      75  False\n",
        "3       1  171.0     250   True\n",
        "4       1   20.0      10  False\n",
        "5       2    NaN      50   True\n",
        "   symbol  price  volume   open\n",
        "0       1   20.0      10  False\n",
        "1       1  171.0     250   True\n",
        "2       1  410.0     250  False\n",
        "3       2  189.5     100   True\n",
        "4       2    NaN      50   True\n",
        "5       3  189.5      75  False\n",
        "   symbol  price  volume   open\n",
        "0       1  410.0     250  False\n",
        "1       1  171.0     250   True\n",
        "2       1   20.0      10  False\n",
        "3       2  189.5     100   True\n",
        "4       2    NaN      50   True\n",
        "5       3  189.5      75  False\n",
        "   symbol  price  volume   open\n",
        "0       1  171.0     250   True\n",
        "1       2  189.5     100   True\n",
        "2       2    NaN      50   True\n",
        "3       1  410.0     250  False\n",
        "4       3  189.5      75  False\n",
        "5       1   20.0      10  False\n",
        "Trade(symbol=1, price=20.0, volume=10, open=False) Trade(symbol=1, price=410.0, volume=250, open=False)\n",
        "   symbol  price  volume   open\n",
        "0       1   20.0      10  False\n",
        "1       2    NaN      50   True\n",
        "[410.  171.  189.5 189.5]\n",
        "   symbol  price  volume   open\n",
        "0       2  189.5     100   True\n",
        "1       1  410.0     250  False\n",
        "2       2    NaN      50   True\n",
        "3       1  171.0     250   True\n",
        "4       3  189.5      75  False\n",
        "5       1   20.0      10  False\n",
    ];
    let (code, stdout, report) = run("frames-sorted", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, expected.concat());
}

/// A column of `str` whose texts repeat is put in order by its distinct texts, numbered with a
/// dict, and one whose texts mostly differ by a sort of every row (roadmap 3.13.37). For tables
/// on both sides of the 256 rows and of the one distinct text in 32 rows where the way changes,
/// with empty text, texts that begin alike and texts past ASCII, a sort by the column is in the
/// order of `<`, keeps the order of equal rows, and the groups' sums are those a dict gives.
#[test]
fn a_column_of_text_is_put_in_order_by_its_distinct_texts() {
    let program = r#"
class Row(Struct):
    name: str
    at: i64


def text(number: i64) -> str:
    if number == 0:
        return ""
    if number % 7 == 3:
        return f"é{number}"
    if number % 5 == 2:
        return "star" + f"{number}" + "\0"
    return f"star{number}"


def main():
    for rows, names in [
        (255, 3), (256, 1), (256, 8), (256, 9), (640, 19), (640, 20), (640, 21), (640, 640),
        (5000, 156), (5000, 157), (5000, 2500),
    ]:
        for step in [1, 7919]:
            frame = DataFrame([Row(text(at * step % names), at) for at in range(rows)])
            wrong = 0
            done = frame.sort_values("name")
            for at in range(1, rows):
                if done.name[at] < done.name[at - 1]:
                    wrong += 1
                if done.name[at] == done.name[at - 1] and done.at[at] <= done.at[at - 1]:
                    wrong += 1
            sums: dict[str, i64] = {}
            for at in range(rows):
                sums[frame.name[at].copy()] = sums.get(frame.name[at], 0) + at
            groups = frame.groupby("name").agg(total=("at", "sum"))
            for at in range(len(groups)):
                if groups.total[at] != sums[groups.name[at]]:
                    wrong += 1
                if at > 0 and not (groups.name[at - 1] < groups.name[at]):
                    wrong += 1
            if wrong > 0 or len(groups) != len(sums):
                print(rows, names, step, wrong, len(groups), len(sums))
    print("done")
"#;
    let (code, stdout, report) = run("frames-sorted-by-text", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "done\n");
}

/// What `arguments_that_change_nothing_may_be_written` prints.
const ARGUMENTS_PRINTED: &str = "  symbol  price
0      a    1.0
1      a    3.0
2      b    2.0
3      b    2.0
  symbol  price
0      a    3.0
1      b    2.0
2      b    2.0
3      a    1.0
[1. 2. 2. 3.]
[1. 2. 2. 3.]
[1. 2. 2. 3.]
[1. 2. 2. 3.]
  symbol  price
0      b    2.0
1      a    1.0
2      a    3.0
  symbol  price
0      b    2.0
1      a    3.0
";

/// pandas's `ignore_index=` and `kind=` build and leave the result as it is without them: pandas
/// 3.1.2 prints the same rows, numbered from 0, for `ignore_index=True` (roadmap 3.13.76).
#[test]
fn arguments_that_change_nothing_may_be_written() {
    let program = r#"
def main():
    symbols, prices = Array(["b", "a", "b", "a"]), Array([2.0, 1.0, 2.0, 3.0])
    trades = DataFrame({"symbol": symbols, "price": prices})
    print(trades.sort_values("symbol", ignore_index=True))
    print(trades.sort_values(["price"], ascending=False, kind="stable", ignore_index=True))
    for kept in [trades.sort_values("price", kind="mergesort"), trades.sort_values("price")]:
        print(kept.price)
    print(trades.sort_values("price", kind="quicksort", ignore_index=False).price)
    print(trades.sort_values("price", kind="heapsort").price)
    print(trades.drop_duplicates(ignore_index=True))
    print(trades.drop_duplicates("symbol", keep="last", ignore_index=True))
"#;
    let (code, stdout, report) = run("frames-sorted-arguments", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, ARGUMENTS_PRINTED);
}
