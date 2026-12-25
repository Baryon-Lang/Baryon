//! `groupby` by several keys, one of them floats, in tables whose rows are in the order of the keys
//! already (roadmap 3.13.72), built and run
//! under Valgrind.

use super::time_columns::run;
use std::io;

/// Tables with keys of whole numbers, floats with NaN and zeros of both signs, and text, in few
/// groups and in many. Each is grouped as it was made and once its rows are sorted by the keys: the
/// groups, their sums, counts, largest and middle values are the same, and the first and last value
/// of each are those that a pass over the rows finds. Two rows swapped then put one out of order.
const PROGRAM: &str = r#"
from math import nan


class Row(Struct):
    part: i64
    level: f64
    name: str
    value: f64


def table(rows: int, parts: int, levels: int) -> DataFrame[Row]:
    made: list[Row] = []
    for row in range(rows):
        at = row * 7919 % 1_000_003
        level = f64(at // parts % levels - 2) / 4.0
        if level == 0.0 and row % 2 == 0:
            level = -0.0
        if at // parts % levels == 5:
            level = nan
        made.append(Row(at % parts, level, f"n{at % parts % 9}", f64(row * 31 % 1009) / 2.0))
    return DataFrame(made)


def check(df: DataFrame[Row], of: DataFrame[Row]) -> int:
    """Groups `df` and `of`, the same rows in another order, by two keys and by three."""
    one = df.groupby(["part", "level"]).agg(
        total=("value", "sum"), count=("value", "count"), largest=("value", "max"),
        middle=("value", "median"), first=("value", "first"), last=("value", "last"),
    )
    other = of.groupby(["part", "level"]).agg(
        total=("value", "sum"), count=("value", "count"), largest=("value", "max"),
        middle=("value", "median"),
    )
    assert (one.part == other.part).all() and (one.level == other.level).all(), "keys"
    assert (one.total == other.total).all() and (one["count"] == other["count"]).all(), "sums"
    assert (one.largest == other.largest).all() and (one.middle == other.middle).all(), "middle"
    firsts: dict[str, f64] = {}
    lasts: dict[str, f64] = {}
    for row in range(len(df)):
        key = f"{df.part[row]} {df.level[row] + 0.0}"
        if key not in firsts:
            firsts[key.copy()] = df.value[row]
        lasts[key] = df.value[row]
    for at in range(len(one)):
        key = f"{one.part[at]} {one.level[at] + 0.0}"
        assert one.first[at] == firsts[key] and one.last[at] == lasts[key], "first and last"
    three = df.groupby(["name", "part", "level"]).agg(total=("value", "sum"))
    again = of.groupby(["name", "part", "level"]).agg(total=("value", "sum"))
    assert (three.total == again.total).all() and (three.name == again.name).all(), "three"
    assert len(df.drop_duplicates(subset=["part", "level"])) >= len(one), "distinct"
    return len(one)


def main():
    shapes = [(1, 1, 1), (50, 4, 6), (3000, 7, 11), (3000, 900, 9), (6000, 2000, 6)]
    for (rows, parts, levels) in shapes:
        made = table(rows, parts, levels)
        in_order = made.sort_values(["part", "level"])
        by_three = made.sort_values(["name", "part", "level"])
        swapped = in_order.copy()
        if rows > 1:
            swapped.part[rows - 1] = in_order.part[0]
            swapped.part[0] = in_order.part[rows - 1]
        assert check(in_order, made) == check(by_three, made)
        print(rows, check(made, in_order), check(swapped, swapped))
"#;

/// Tables sorted by their keys give each group what the same rows in any other order give it.
#[test]
fn keys_in_order_group_as_shuffled_ones() -> io::Result<()> {
    assert_eq!(
        run("frame-pairs", PROGRAM, &[], &[])?.0,
        "1 1 1\n50 20 20\n3000 70 70\n3000 2665 2664\n20000 14926 14925\n"
    );
    Ok(())
}
