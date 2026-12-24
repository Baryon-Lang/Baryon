//! The `median` and the `nunique` of `groupby` (roadmap 3.13.33), built and run: each group's
//! result is compared with what a sort of its values gives.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// A program that groups made-up tables of eleven kinds of values by a near key, whose groups need
/// no sort, and by a far one, and compares each group with its values sorted one by one. The
/// kinds hold NaN, infinities, zeros of both signs, a few values far from all the others, the
/// smallest numbers, and whole numbers past 2**53; `large` holds `u64` values past the largest
/// `i64`. The tables of 200,000 rows are read in several parts.
const PROGRAM: &str = r#"
from math import copysign, inf, isnan, nan


class Row(Struct):
    key: i64
    far: i64
    value: f64
    whole: i64
    large: u64
    gap: f64 | None


def value_of(i: i64, kind: int) -> f64:
    """The value of row `i` in a table of the kind `kind`."""
    pick = (i * 2654435761 + 12345) % 1000003
    if kind == 0:
        return f64(pick) / 1000003.0
    if kind == 1:
        return f64(pick % 7) - 3.0
    if kind == 2:
        return copysign(0.0, f64(pick % 3) - 1.0) if pick % 3 > 0 else f64(pick % 5) - 2.0
    if kind == 3:
        return nan if pick % 3 == 0 else f64(i)
    if kind == 4:
        return inf if pick % 11 == 0 else (-inf if pick % 13 == 0 else f64(pick % 1000))
    if kind == 5:
        return 1e300 if pick % 1000 == 0 else f64(pick) * 1e-9
    if kind == 6:
        return f64(-i)
    if kind == 7:
        return f64(pick) * 5e-324
    if kind == 8:
        return 1.5
    if kind == 9:
        return copysign(0.0, f64(pick % 2) - 0.5)
    return f64(min(i % 1000, 1000 - i % 1000))


def table(rows: i64, groups: i64, kind: int) -> DataFrame[Row]:
    """`rows` rows of the kind `kind` with `groups` keys."""
    key = [(i * 7919) % groups for i in range(rows)]
    step = [1, 1000003, 9007199254740993, 4611686018427387][kind % 4]
    gap: list[f64 | None] = []
    for i in range(rows):
        if i % 5 == kind % 5 or key[i] == 1:
            gap.append(None)
        else:
            gap.append(value_of(i, kind))
    return DataFrame({
        "key": Array(key),
        "far": Array([k * 1000000007 for k in key]),
        "value": Array([value_of(i, kind) for i in range(rows)]),
        "whole": Array([((i * 40503) % 997 - 500) * step for i in range(rows)]),
        "large": Array([u64((i * 7) % 5) * u64(4000000000000000000) for i in range(rows)]),
        "gap": Array(gap),
    })


def middle(values: list[f64]) -> f64:
    """The median of `values` from a stable sort."""
    there = sorted([value for value in values if not isnan(value)])
    count = len(there)
    if count == 0:
        return nan
    return (there[(count - 1) // 2] + there[count // 2]) / 2.0


def different(values: list[f64]) -> int:
    """How many different values there are, NaN left out, from a sort."""
    there = sorted([value for value in values if not isnan(value)])
    changes = 0
    for at in range(len(there)):
        if at == 0 or there[at] != there[at - 1]:
            changes += 1
    return changes


def same(a: f64, b: f64) -> bool:
    """Whether two numbers are equal with the same sign, or both NaN."""
    if isnan(a) or isnan(b):
        return isnan(a) and isnan(b)
    return a == b and copysign(1.0, a) == copysign(1.0, b)


def check(rows: i64, groups: i64, kind: int):
    """Groups one table both ways and compares every group."""
    df = table(rows, groups, kind)
    near = df.groupby("key").agg(
        m=("value", "median"), n=("value", "nunique"), w=("whole", "nunique"),
        u=("large", "nunique"),
    )
    far = df.groupby("far").agg(
        m=("value", "median"), n=("value", "nunique"), w=("whole", "nunique"),
        u=("large", "nunique"),
    )
    gaps = df.groupby("key").agg(m=("gap", "median"), n=("gap", "nunique"))
    held: list[list[f64]] = [[] for group in range(groups)]
    there: list[list[f64]] = [[] for group in range(groups)]
    seen = Array.fill((groups, 997), False)
    large = Array.fill((groups, 5), False)
    wholes = [0 for group in range(groups)]
    larges = [0 for group in range(groups)]
    for i in range(rows):
        group = df.key[i]
        held[group].append(df.value[i])
        if i % 5 != kind % 5 and group != 1:
            there[group].append(df.value[i])
        if not seen[group, (i * 40503) % 997]:
            seen[group, (i * 40503) % 997] = True
            wholes[group] += 1
        if not large[group, (i * 7) % 5]:
            large[group, (i * 7) % 5] = True
            larges[group] += 1
    assert len(near) == min(rows, groups) and len(far) == len(near) and len(gaps) == len(near)
    for at in range(len(near)):
        group = near.key[at]
        assert far.far[at] == group * 1000000007 and gaps.key[at] == group
        median = middle(held[group])
        count = different(held[group])
        assert same(near.m[at], median) and same(far.m[at], median)
        assert near.n[at] == count and far.n[at] == count
        assert near.w[at] == wholes[group] and far.w[at] == wholes[group]
        assert near.u[at] == larges[group] and far.u[at] == larges[group]
        assert same(gaps.m[at], middle(there[group])) and gaps.n[at] == different(there[group])


def main() -> None:
    for kind in range(11):
        check(0, 1, kind)
        check(3, 3, kind)
        check(40, 3, kind)
        check(5000, 97, kind)
        check(200000, 1, kind)
        check(200000, 97, kind)
    print("every group agrees")
"#;

/// Every group of every kind has the median and the number of different values its sort gives.
#[test]
fn medians_and_different_values_match_a_sort() -> std::io::Result<()> {
    let directory = package("frame_middles", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "every group agrees\n");
    Ok(())
}
