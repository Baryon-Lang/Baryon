//! Choosing the rows of a frame, and the elements of an array, where a mask is true (roadmap
//! 3.13.29 and 3.13.30): on one core below 262,144 rows, and in blocks of 65,536 rows on every
//! core from there on. The programs compare what is chosen with a plain loop over the rows.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and compares what it prints with `expected`.
fn prints(name: &str, program: &str, expected: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(String::from_utf8_lossy(&run.stdout), expected);
    Ok(())
}

/// Rows are chosen from a frame with a plain column, one of `bool` and two with gaps, just
/// below and just above the length that is chosen in blocks, by masks that keep about half the
/// rows, none, all, only the first and last, and those of one block.
#[test]
fn rows_chosen_in_blocks_are_those_of_a_loop() -> io::Result<()> {
    prints(
        "frame-choice-blocks",
        r#"
class Row(Struct):
    at: i64
    odd: bool
    bid: f64 | None
    size: i64 | None


def table(rows: int) -> DataFrame[Row]:
    return DataFrame({
        "at": Array([at for at in range(rows)]),
        "odd": Array([at * 7 % 5 % 2 == 1 for at in range(rows)]),
        "bid": Array([None if at % 7 == 3 else f64(at) * 0.5 for at in range(rows)]),
        "size": Array([None if at % 11 == 0 else at * 3 for at in range(rows)]),
    })


def keeps(at: int, rows: int, case: int) -> bool:
    if case == 0:
        return at * 2654435761 % 1000003 % 2 == 0
    if case == 1:
        return False
    if case == 2:
        return True
    if case == 3:
        return at == 0 or at == rows - 1
    return 65536 <= at < 131072


def check(df: DataFrame[Row], case: int) -> str:
    """The number of rows kept, and `!` after it when a row or its place is wrong."""
    rows = len(df)
    chosen = df[Array([keeps(at, rows, case) for at in range(rows)])]
    to = 0
    right = True
    for at in range(rows):
        if keeps(at, rows, case):
            if to >= len(chosen) or chosen.at[to] != at or chosen.odd[to] != df.odd[at]:
                right = False
            elif chosen.bid[to] != df.bid[at] or chosen.size[to] != df.size[at]:
                right = False
            to += 1
    if to != len(chosen):
        right = False
    return f"{len(chosen)}" if right else f"{len(chosen)}!"


def main() -> None:
    for rows in [0, 9, 262143, 262144, 300007]:
        df = table(rows)
        print(rows, check(df, 0), check(df, 1), check(df, 2), check(df, 3), check(df, 4))
"#,
        "0 0 0 0 0 0\n\
         9 4 0 9 2 0\n\
         262143 131069 0 262143 2 65536\n\
         262144 131069 0 262144 2 65536\n\
         300007 149992 0 300007 2 65536\n",
    )
}

/// `dropna()`, a mask that holds `None` itself, a mask on an array with missing values, and the
/// reductions of one give at 300,007 rows what a loop over the elements gives.
#[test]
fn missing_values_are_left_out_in_blocks() -> io::Result<()> {
    prints(
        "frame-choice-gaps",
        r#"
class Row(Struct):
    at: i64
    bid: i64 | None


def main() -> None:
    rows = 300007
    df: DataFrame[Row] = DataFrame({
        "at": Array([at for at in range(rows)]),
        "bid": Array([None if at % 7 == 3 else at % 1000 for at in range(rows)]),
    })
    there = 0
    total = 0
    places = 0
    over = 0
    for at in range(rows):
        bid = df.bid[at]
        if bid is not None:
            there += 1
            total += bid
            places += at
            if bid > 500:
                over += at
    kept = df.dropna()
    print(len(kept) == there, kept.bid.sum() == total, kept.at.sum() == places)
    print(df[df.bid > 500].at.sum() == over)
    print(df.bid.count() == there, df.bid.sum() == total)
    print(df.bid.mean() == f64(total) / f64(there))
    chosen = df.bid[df.at >= 3]
    print(len(chosen), chosen[0], chosen[1], chosen.isna().sum() == rows - there)
"#,
        "True True True\nTrue\nTrue True\nTrue\n300004 None 4 True\n",
    )
}

/// `a[mask]` on a plain array copies with no branch on the mask, so an element not chosen is
/// stored over by the next one: the last elements, an empty result and views all come out right.
#[test]
fn a_mask_on_an_array_keeps_the_elements_chosen() -> io::Result<()> {
    prints(
        "frame-choice-arrays",
        r"
def main() -> None:
    a = Array([1.5, 2.5, 3.5, 4.5, 5.5, 6.5])
    print(a[a > 2.0])
    print(a[a < 3.0])
    print(a[a > 9.0], len(a[a > 9.0]))
    print(a[::2][Array([False, True, True])], a[1:4][Array([True, False, False])])
    flags = Array([True, False, True])
    print(flags[flags], flags[Array([False, True, False])])
    grid = Array([[1, 2, 3], [4, 5, 6]])
    print(grid[grid % 2 == 0])
",
        "[2.5 3.5 4.5 5.5 6.5]\n\
         [1.5 2.5]\n\
         [] 0\n\
         [3.5 5.5] [2.5]\n\
         [ True  True] [False]\n\
         [2 4 6]\n",
    )
}

/// The reductions of an array with missing values add up exactly what a loop over the elements
/// that are there does, whichever of them are missing: none, all, every other one, all but the
/// first and last, and whole blocks, at lengths around a byte of the bitmap and around the
/// length that is reduced in blocks. The numbers are whole, so every order of adding them gives
/// the same sum, and the arrays of floats and integers must agree with the loop.
#[test]
fn reductions_with_gaps_anywhere_are_those_of_a_loop() -> io::Result<()> {
    prints(
        "frame-choice-reductions",
        r#"
def is_missing(at: int, count: int, case: int) -> bool:
    if case == 0:
        return False
    if case == 1:
        return True
    if case == 2:
        return at % 2 == 0
    if case == 3:
        return 0 < at < count - 1
    return at // 65536 % 2 == 0


def check(count: int, case: int) -> str:
    """How many elements are there, and `!` after it when a reduction is wrong."""
    floats: Array[f64 | None, 1] = Array(
        [None if is_missing(at, count, case) else f64(at) for at in range(count)]
    )
    small: Array[i32 | None, 1] = Array(
        [None if is_missing(at, count, case) else i32(at % 100) for at in range(count)]
    )
    there = 0
    total = 0
    small_total = 0
    for at in range(count):
        if not is_missing(at, count, case):
            there += 1
            total += at
            small_total += at % 100
    right = floats.count() == there and small.count() == there
    right = right and floats.sum() == f64(total) and int(small.sum()) == small_total
    if there > 0:
        right = right and floats.mean() == f64(total) / f64(there)
    else:
        right = right and floats.mean() != floats.mean()
    return f"{there}" if right else f"{there}!"


def main() -> None:
    for count in [0, 1, 7, 8, 9, 65, 262143, 262144, 262145, 327681]:
        print(count, [check(count, case) for case in range(5)])
"#,
        "0 ['0', '0', '0', '0', '0']\n\
         1 ['1', '0', '0', '1', '0']\n\
         7 ['7', '0', '3', '2', '0']\n\
         8 ['8', '0', '4', '2', '0']\n\
         9 ['9', '0', '4', '2', '0']\n\
         65 ['65', '0', '32', '2', '0']\n\
         262143 ['262143', '0', '131071', '2', '131071']\n\
         262144 ['262144', '0', '131072', '2', '131072']\n\
         262145 ['262145', '0', '131072', '2', '131072']\n\
         327681 ['327681', '0', '163840', '2', '131073']\n",
    )
}
