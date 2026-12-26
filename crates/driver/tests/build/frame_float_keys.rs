//! `groupby` by floats with many different values, in tables long enough for the sort to divide the
//! rows into parts (roadmap 3.13.79), built and run under Valgrind.

use super::time_columns::run;
use std::io;

/// Tables of 102,000 rows with a key of floats that lie evenly, that one far value sets apart, that
/// gather near zero, that hold NaN, infinities and zeros of both signs, or that are few. Each group
/// is compared with what a plain list of its values gives, by the floats alone and with a whole
/// number beside them. Some values need more than two floats for their exact sum, and some are NaN.
const PROGRAM: &str = r#"
from math import copysign, fsum, inf, nan

ROWS: Final = 102000


def key_of(kind: int, code: int, groups: int) -> f64:
    """The float of group `code`, larger for a larger code but where the kind says otherwise."""
    if kind == 1 and code == groups - 1:
        return 1.0e300
    if kind == 2:
        near = f64(code) / f64(groups) - 0.5
        return near * near * near
    if kind == 3 and code >= groups - 3:
        return [inf, nan, nan][code - groups + 3]
    return f64(code - groups // 2) * 0.25


def value_of(row: int) -> f64:
    """The value of row `row`: a NaN, a large number that others cancel, or a plain one."""
    pick = row * 40503 % 65521
    if pick % 11 == 0:
        return nan
    if pick % 5 == 0:
        return 1.0e30 if pick % 2 == 0 else -1.0e30
    return f64(pick) * 0.1


def same(a: f64, b: f64) -> bool:
    return (a == b and copysign(1.0, a) == copysign(1.0, b)) or (a != a and b != b)


def check(kind: int, groups: int):
    codes = Array([row * 7919 % ROWS % groups for row in range(ROWS)])
    keys = Array([key_of(kind, code, groups) for code in codes])
    for row in range(0, ROWS, 2):
        if keys[row] == 0.0:
            keys[row] = -0.0
    df = DataFrame({
        "level": keys, "part": codes % 3, "value": Array([value_of(row) for row in range(ROWS)])
    })
    held: list[list[f64]] = [[] for group in range(groups)]
    for row in range(ROWS):
        if df.value[row] == df.value[row]:
            held[codes[row]].append(df.value[row])
    one = df.groupby("level").agg(
        total=("value", "sum"), mean=("value", "mean"), least=("value", "min"),
        most=("value", "max"), first=("value", "first"), last=("value", "last"),
        count=("value", "count"),
    )
    two = df.groupby(["level", "part"]).agg(total=("value", "sum"), most=("value", "max"))
    known = groups - 2 if kind == 3 else groups
    assert len(one) == known and len(two) == known, "groups"
    for group in range(known):
        values = held[group].copy()
        count = len(values)
        total = fsum(values)
        assert one.level[group] == key_of(kind, group, groups), "keys"
        assert two.level[group] == one.level[group] and two.part[group] == group % 3, "pairs"
        assert one["count"][group] == count, "count"
        assert same(one.total[group], total) and same(two.total[group], total), "sum"
        assert same(one.mean[group], total / f64(count) if count > 0 else nan), "mean"
        assert same(one.least[group], min(values) if count > 0 else nan), "least"
        assert same(one.most[group], max(values) if count > 0 else nan), "most"
        assert same(two.most[group], one.most[group]), "most of a pair"
        assert same(one.first[group], values[0] if count > 0 else nan), "first"
        assert same(one.last[group], values[count - 1] if count > 0 else nan), "last"
    print(kind, len(one), len(two))


def main():
    for (kind, groups) in [(0, 51000), (0, 10200), (1, 51000), (2, 34000), (3, 34000), (4, 90)]:
        check(kind, groups)
"#;

/// Every group gets the exact sum and the mean of its values, and the least, most, first and last.
#[test]
fn many_float_keys_group_as_lists_do() -> io::Result<()> {
    assert_eq!(
        run("frame-float-keys", PROGRAM, &[], &[])?.0,
        "0 51000 51000\n0 10200 10200\n1 51000 51000\n2 34000 34000\n3 33998 33998\n4 90 90\n"
    );
    Ok(())
}
