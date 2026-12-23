//! The sorts behind `sort_values`, `groupby` and `merge` on frames long enough to take their
//! fast paths (roadmap 3.13.12): the bucket sort of a column of `f64` and the counting sort of
//! a column of `i64`, which the short frames of the other tests never reach. Arrays longer than
//! 400,000 elements take the path that sorts pieces on every core (roadmap 3.13.26 and 3.13.34).

use super::{baryon_build, package, stderr};
use std::process::Command;

/// A program that sorts 20000 rows five ways and checks each result itself: that it is in
/// order, that rows with equal values kept the order they came in, and that NaN is last. The
/// five tables are plain numbers, a few NaN, one value far from the rest (which crowds the
/// others into one bucket), two infinities (which the bucket sort hands to the merge sort),
/// and integer keys too far apart to count. It then groups and joins the first table.
const PROGRAM: &str = r#"
from math import inf, isnan, nan


class Row(Struct):
    id: i64
    value: f64
    key: i64


class Weight(Struct):
    key: i64
    weight: f64


def table(rows: i64, kind: i64) -> DataFrame[Row]:
    """`rows` rows of made-up numbers with many equal values. `kind` 1 adds a few NaN, 2 one
    value far from the rest, 3 an infinity, and 4 gives keys spread over a wide range."""
    id = Array.fill((rows,), 0)
    value = Array.zeros(rows)
    key = Array.fill((rows,), 0)
    for i in range(rows):
        id[i] = i
        value[i] = f64((i * 7919) % 5003) / 100.0 - 20.0
        key[i] = (i * 31) % 97 - 40
        if kind == 4:
            key[i] = ((i * 7919) % 5003) * 1000000007 - 2500000000000
    if kind == 1:
        for i in range(0, rows, 1001):
            value[i] = nan
    if kind == 2:
        value[rows // 2] = 1.0e12
    if kind == 3:
        value[rows // 3] = inf
        value[rows // 5] = -inf
    return DataFrame({"id": id, "value": value, "key": key})


def float_order(frame: DataFrame[Row], rising: bool) -> bool:
    """Whether `frame` is sorted by `value` in the direction given, NaN last, and rows with
    equal values are in the order of their `id`."""
    for at in range(1, len(frame)):
        before = frame.value[at - 1]
        value = frame.value[at]
        if isnan(before) and not isnan(value):
            return False
        if isnan(value):
            if isnan(before) and frame.id[at - 1] > frame.id[at]:
                return False
            continue
        if (before > value) if rising else (before < value):
            return False
        if before == value and frame.id[at - 1] > frame.id[at]:
            return False
    return True


def key_order(frame: DataFrame[Row], rising: bool) -> bool:
    """`float_order` for the column `key`."""
    for at in range(1, len(frame)):
        before = frame.key[at - 1]
        key = frame.key[at]
        if (before > key) if rising else (before < key):
            return False
        if before == key and frame.id[at - 1] > frame.id[at]:
            return False
    return True


def main():
    for kind in range(5):
        frame = table(20000, kind)
        up = frame.sort_values("value")
        down = frame.sort_values("value", ascending=False)
        keys_up = frame.sort_values("key")
        keys_down = frame.sort_values("key", ascending=False)
        both = frame.sort_values(["key", "value"], ascending=[True, False])
        print(
            kind,
            float_order(up, True) and float_order(down, False),
            key_order(keys_up, True) and key_order(keys_down, False),
            up.id.sum() == frame.id.sum() and keys_down.id.sum() == frame.id.sum(),
            both.id[0], both.id[19999],
        )
    frame = table(20000, 0)
    groups = frame.groupby("key").agg(total=("value", "sum"), rows=("id", "count"))
    total = groups.total.sum()
    print(len(groups), groups.key[0], groups.key[96], groups.rows.sum(), f"{total:.6f}")
    weights: DataFrame[Weight] = DataFrame({
        "key": Array([at - 40 for at in range(0, 97, 2)]),
        "weight": Array([f64(at) for at in range(0, 97, 2)]),
    })
    joined = frame.merge(weights, on="key")
    print(len(joined), joined.id[0], joined.id[len(joined) - 1], f"{joined.weight.sum():.1f}")
"#;

/// What the program prints: for each table its number, three checks, and the first and last
/// row of a sort by two columns, then the group and join results. Every number is what pandas
/// 3.0.5 gives for the same tables with `kind="stable"`.
const EXPECTED: &str = "\
0 True True True 3977 9143
1 True True True 3977 9143
2 True True True 3977 9143
3 True True True 3977 9143
4 True True True 0 15872
97 -40 56 20000 100223.070000
10101 0 19999 484824.0
";

/// Long frames sort, group and join as pandas does.
#[test]
fn long_frames_sort_group_and_join_as_pandas_does() {
    let directory = package("frame-order", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED);
}

/// A program that puts arrays of 5, 5,000, 150,001 and 400,001 elements in order and checks each
/// order itself: every position once, the values rising, equal ones in the order they stand,
/// and NaN last. The kinds are numbers in no order, a few values repeated, one value alone, a
/// third of them NaN, all NaN, and infinities beside very large and very small numbers. Each is
/// also sorted as `f32`, as whole numbers of 16 bits, as ones too far apart to count, some past
/// 2**53, and as truth values. The distinct elements are checked against a `dict`.
const ARRAYS: &str = r#"
from math import inf, nan
from random import Philox


def in_order[T: Number](values: Array[T, 1], order: Array[i64, 1]) -> bool:
    """Whether `order` is the stable order of `values`, NaN last."""
    seen = Array.fill((len(values),), False)
    for at in range(len(order)):
        if seen[order[at]]:
            return False
        seen[order[at]] = True
        if at == 0:
            continue
        before = values[order[at - 1]]
        value = values[order[at]]
        tied = before == value or (before != before and value != value)
        if tied:
            if order[at - 1] > order[at]:
                return False
        elif before != before or before > value:
            return False
    return len(order) == len(values)


def distinct(values: Array[i64, 1]) -> bool:
    """Whether `unique` gives the first of each value of `values`, and `nunique` counts them."""
    seen: dict[int, bool] = {}
    firsts: list[int] = []
    for value in values:
        if value not in seen:
            seen[value] = True
            firsts.append(value)
    found = values.unique()
    if len(found) != len(firsts) or values.nunique() != len(firsts):
        return False
    for at in range(len(firsts)):
        if found[at] != firsts[at]:
            return False
    return True


def distinct_floats(values: Array[f64, 1]) -> bool:
    """`distinct` for floats: the firsts are the rows that begin a run of equal values in their
    stable order, and every NaN is one value, which `nunique` leaves out."""
    order = values.argsort()
    begins = Array.fill((len(values),), False)
    counted = 0
    for at in range(len(order)):
        value = values[order[at]]
        before = values[order[at - 1]] if at > 0 else 0.0
        if at == 0 or value != before and (value == value or before == before):
            begins[order[at]] = True
            if value == value:
                counted += 1
    firsts = values[begins]
    found = values.unique()
    if len(found) != len(firsts) or values.nunique() != counted:
        return False
    for at in range(len(firsts)):
        same = found[at] == firsts[at] or (found[at] != found[at] and firsts[at] != firsts[at])
        if not same:
            return False
    return True


def main():
    draws = Philox(26)
    for kind in range(6):
        for count in [5, 5000, 150001, 400001]:
            values = Array.zeros(count)
            for at in range(count):
                draw = draws.uniform() * 200.0 - 100.0
                if kind == 1:
                    draw = f64(int(draw / 30.0))
                elif kind == 2:
                    draw = -0.0 if at % 2 == 0 else 0.0
                elif kind == 3 and at % 3 == 0 or kind == 4:
                    draw = nan
                elif kind == 5:
                    draw = draw ** 151
                    if at % 1000 == 3:
                        draw = inf if at % 2 == 0 else -inf
                values[at] = draw
            floats = in_order(values, values.argsort())
            single = values.astype(f32)
            short = in_order(single, single.argsort())
            whole = Array.zeros(count, i64)
            for at in range(count):
                value = values[at]
                whole[at] = int(value) if abs(value) <= 100.0 else at % 7
            small = whole.astype(i16)
            far = whole * 1000003 + 17
            huge = whole * 90000000000000001
            integers = (
                in_order(whole, whole.argsort())
                and in_order(small, small.argsort())
                and in_order(far, far.argsort())
                and in_order(huge, huge.argsort())
            )
            flags = in_order((whole > 0).astype(i64), (whole > 0).argsort())
            firsts = (
                distinct(whole) and distinct(far) and distinct(huge)
                and distinct_floats(values) and distinct_floats(whole.astype(f64) * 0.37)
                and distinct_floats(whole.astype(f64) * 1.0e-300)
            )
            print(kind, count, floats, short, integers, flags, firsts)
"#;

/// Arrays of every length and kind are put in the one stable order, and give their distinct
/// elements in the order they first appear.
#[test]
fn long_arrays_are_ordered_and_counted() {
    let directory = package("array-order", &[("main.byn", ARRAYS)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success(), "{}", stderr(&run));
    let printed = String::from_utf8_lossy(&run.stdout);
    let expected: Vec<String> = (0..6)
        .flat_map(|kind| [5, 5000, 150_001, 400_001].map(|count| (kind, count)))
        .map(|(kind, count)| format!("{kind} {count} True True True True True"))
        .collect();
    assert_eq!(printed.lines().collect::<Vec<_>>(), expected);
}

/// Every column of a frame long enough to be copied on every core follows its row, whatever the
/// type, in frames one row to either side of the length where the other cores join in.
#[test]
fn every_column_follows_its_row_in_long_frames() {
    let program = "\
class Row(Struct):
    id: i64
    value: f64
    small: i16
    single: f32
    flag: bool
    gap: f64 | None


def main():
    for rows in [99999, 100000, 250007]:
        ids = Array([(at * 7919) % rows for at in range(rows)])
        frame: DataFrame[Row] = DataFrame({
            \"id\": ids.copy(),
            \"value\": Array([f64(id) * 0.5 for id in ids]),
            \"small\": Array([i16(id % 1000) for id in ids]),
            \"single\": Array([f32(id) for id in ids]),
            \"flag\": Array([id % 3 == 0 for id in ids]),
            \"gap\": Array([None if id % 5 == 0 else f64(id) for id in ids]),
        })
        wrong = 0
        for name in range(2):
            done = frame.sort_values(\"id\") if name == 0 else frame.sort_values(\"value\")
            for at in range(rows):
                gap = done.gap[at]
                held = at % 5 == 0 if gap is None else at % 5 != 0 and gap == f64(at)
                if (
                    done.id[at] != at or done.value[at] != f64(at) * 0.5 or not held
                    or done.small[at] != i16(at % 1000) or done.single[at] != f32(at)
                    or done.flag[at] != (at % 3 == 0)
                ):
                    wrong += 1
        print(rows, wrong)
";
    let directory = package("frame-long-copy", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "99999 0\n100000 0\n250007 0\n"
    );
}
