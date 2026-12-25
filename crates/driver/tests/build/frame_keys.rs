//! `groupby`, `merge`, `drop_duplicates` and `value_counts` by keys that the library numbers with a
//! hash table (roadmap 3.13.45), built and run: several columns, text, floats, and whole numbers
//! far apart. Each program counts by a `dict` too and compares.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Groups, joins and counts by three key columns at once and by each alone. `total` of a group is
/// compared with a `dict`'s, by the key as text, and each group with the one before it, for the
/// order of the keys. The texts have a common beginning, or are longer than eight bytes, or hold a
/// zero byte; the whole numbers reach both ends of `i64`; and the floats hold NaN and both zeros.
const PROGRAM: &str = r#"
from math import nan


class Row(Struct):
    number: i64
    name: str
    level: f64
    part: i64 | None
    row: i64


class Side(Struct):
    number: i64
    name: str
    level: f64
    part: i64 | None
    other: i64


def number(at: int) -> i64:
    if at % 11 == 0:
        return 9223372036854775807
    if at % 11 == 1:
        return -9223372036854775807 - 1
    return (at % 11 - 5) * 1000000000003


def name(at: int) -> str:
    kinds = ["", "a", "a\0", "b", "a name of many bytes", "a name of many bytes, longer", "é"]
    return kinds[at % 7].copy()


def level(at: int) -> f64:
    kinds = [0.0, -0.0, nan, 1.5, -2.5, 1.0e300]
    return kinds[at % 6]


def rows(count: int) -> DataFrame[Row]:
    return DataFrame({
        "number": Array([number(at * 7919 // 5) for at in range(count)]),
        "name": Array([name(at * 104729 // 3) for at in range(count)]),
        "level": Array([level(at * 31 // 2) for at in range(count)]),
        "part": Array([None if at % 4 == 3 else at * 17 % 5 for at in range(count)]),
        "row": Array([at for at in range(count)]),
    })


def side(count: int) -> DataFrame[Side]:
    return DataFrame({
        "number": Array([number(at * 5) for at in range(count)]),
        "name": Array([name(at * 3) for at in range(count)]),
        "level": Array([level(at) for at in range(count)]),
        "part": Array([None if at % 3 == 2 else at % 7 for at in range(count)]),
        "other": Array([at for at in range(count)]),
    })


def text(number: i64, name: str, level: f64) -> str:
    return f"{number}|{name}|{level + 0.0}"


def grouped(df: DataFrame[Row]):
    totals: dict[str, i64] = {}
    for at in range(len(df)):
        if df.level[at] == df.level[at]:
            key = text(df.number[at], df.name[at], df.level[at])
            totals[key.copy()] = totals.get(key, 0) + df.row[at]
    found = df.groupby(["number", "name", "level"]).agg(total=("row", "sum"), middle=("row", "median"))
    assert len(found) == len(totals)
    for at in range(len(found)):
        assert found.total[at] == totals[text(found.number[at], found.name[at], found.level[at])]
        if at > 0:
            rises = found.number[at] > found.number[at - 1]
            if found.number[at] == found.number[at - 1]:
                rises = found.name[at] > found.name[at - 1]
                if found.name[at] == found.name[at - 1]:
                    rises = found.level[at] > found.level[at - 1]
            assert rises
    print(len(found), end=" ")


def joined(df: DataFrame[Row], other: DataFrame[Side]):
    partners: dict[str, i64] = {}
    for at in range(len(other)):
        key = text(other.number[at], other.name[at], other.level[at])
        partners[key.copy()] = partners.get(key, 0) + 1
    pairs = 0
    alone = 0
    for at in range(len(df)):
        count = partners.get(text(df.number[at], df.name[at], df.level[at]), 0)
        pairs += count
        alone += 1 if count == 0 else 0
    keys = other[["number", "name", "level", "other"]]
    inner = df.merge(keys, on=["number", "name", "level"])
    assert len(inner) == pairs
    for at in range(len(inner)):
        assert inner.name[at] == other.name[inner.other[at]]
        assert inner.number[at] == other.number[inner.other[at]]
        assert inner.number[at] == df.number[inner.row[at]]
        assert at == 0 or inner.row[at] >= inner.row[at - 1]
    left = df.merge(keys, on=["number", "name", "level"], how="left")
    assert len(left) == pairs + alone and left.other.count() == pairs
    outer = df.merge(keys, on=["number", "name", "level"], how="outer")
    assert outer.row.count() == pairs + alone
    for at in range(1, len(outer)):
        assert outer.number[at] >= outer.number[at - 1]
    print(pairs, alone, len(outer), end=" ")


def alone(df: DataFrame[Row], other: DataFrame[Side]):
    print(df.groupby("number").agg(n=("row", "size")).n, end=" ")
    print(df.groupby("name").agg(n=("row", "count")).n, end=" ")
    print(df.groupby("level").agg(n=("row", "count")).n, end=" ")
    print(df.groupby("part").agg(n=("row", "count")).n)
    by_name = df[["name", "row"]].merge(other[["name", "other"]], on="name", how="outer")
    by_level = df[["level", "row"]].merge(other[["level", "other"]], on="level", how="outer")
    by_part = df[["part", "row"]].merge(other[["part", "other"]], on="part", how="outer")
    print(len(by_name), len(by_level), len(by_part), by_part.part.count(), end=" ")
    print(len(df.drop_duplicates(subset=["name", "level"])), end=" ")
    print(df.number.nunique(), df.level.nunique(), df.name.nunique(), end=" ")
    print(df.value_counts("name")["count"])


def main():
    for count in [0, 1, 40, 700, 60000]:
        df = rows(count)
        other = side(min(count, 90))
        grouped(df)
        joined(df, other)
        alone(df, other)
"#;

/// Two texts of a long column that differ in one byte alone, at each place of texts of 1 to 40
/// bytes, are two groups, in the order of their bytes.
const NEAR_TEXTS: &str = r#"
class Row(Struct):
    name: str
    n: i64


def main():
    for size in [1, 7, 8, 9, 16, 17, 40]:
        names: list[str] = []
        for at in range(200):
            place = at % (size + 1)
            text = ""
            for byte in range(size):
                text += "b" if byte == place else "a"
            names.append(text)
        df: DataFrame[Row] = DataFrame({"name": Array(names), "n": Array.arange(0, 200, 1)})
        found = df.groupby("name").agg(first=("n", "first"), n=("n", "size"))
        print(size, len(found), found["first"][: min(3, len(found))])
"#;

/// What [`NEAR_TEXTS`] prints: the length, the number of groups, and the first row of the first
/// groups.
const NEAR_TEXTS_PRINTED: &str = r"
1 2 [1 0]
7 8 [7 6 5]
8 9 [8 7 6]
9 10 [9 8 7]
16 17 [16 15 14]
17 18 [17 16 15]
40 41 [40 39 38]
";

/// What [`PROGRAM`] prints, for 0, 1, 40, 700 and 60,000 rows.
const PRINTED: &str = r"
0 0 0 0 [] [] [] []
0 0 0 0 0 0 0 0 []
1 1 0 1 [1] [1] [1] [1]
1 1 1 1 1 1 1 1 [1]
34 6 34 74 [4 5 5 5 5 5 5 5 1] [6 6 6 6 5 6 5] [ 7 14  7  6] [6 6 6 6 6]
228 365 257 127 31 9 4 7 [6 6 6 6 6 5 5]
249 180 525 723 [60 60 64 65 65 65 65 65 65 65 61] [101 100 101 100  99 100  99] [117 234 117 116] [105 105 105 105 105]
9000 14010 9886 4636 35 11 4 7 [101 101 100 100 100  99  99]
308 15582 44936 60518 [5454 5455 5455 5455 5455 5455 5455 5455 5455 5455 5451] [8573 8572 8571 8571 8571 8571 8571] [10000 20000 10000 10000] [9000 9000 9000 9000 9000]
771429 1200000 846016 396016 35 11 4 7 [8573 8572 8571 8571 8571 8571 8571]
";

/// Keys of which half the rows hold a different one, for which the rows are sorted instead: floats,
/// floats and whole numbers far apart that may be missing, and a float beside a whole number. Rows
/// `at` and `at + 30_000` share a key, and each group is checked from its first row.
const MANY_KEYS: &str = r#"
from math import nan


class Row(Struct):
    level: f64
    maybe: f64 | None
    far: i64 | None
    part: i64
    row: i64


def check(half: int):
    """Groups twice `half` rows by every key, each value of which stands in two rows."""
    place = [at % half * 7919 % half for at in range(2 * half)]
    df: DataFrame[Row] = DataFrame({
        "level": Array([nan if at % 100 == 7 else f64(at) * 0.5 - 900.0 for at in place]),
        "maybe": Array([None if at % 10 == 3 else f64(at) * 0.25 for at in place]),
        "far": Array([None if at % 10 == 4 else (at - 9000) * 1000000000003 for at in place]),
        "part": Array([at % 3 for at in place]),
        "row": Array.arange(0, 2 * half, 1),
    })
    levels = df.groupby("level").agg(total=("row", "sum"), first=("row", "first"))
    pairs = df.groupby(["level", "part"]).agg(total=("row", "sum"), first=("row", "first"))
    turned = df.groupby(["part", "level"]).agg(total=("row", "sum"), first=("row", "first"))
    maybe = df.groupby("maybe").agg(total=("row", "sum"), first=("row", "first"))
    far = df.groupby("far").agg(total=("row", "sum"), first=("row", "first"))
    print(len(levels), len(pairs), len(turned), len(maybe), len(far))
    for at in range(len(levels)):
        assert levels.level[at] == df.level[levels.first[at]] == pairs.level[at]
        assert levels.total[at] == 2 * levels.first[at] + half == pairs.total[at]
        assert at == 0 or levels.level[at] > levels.level[at - 1]
        assert turned.level[at] == df.level[turned.first[at]]
        assert turned.total[at] == 2 * turned.first[at] + half
        assert at == 0 or turned.part[at] >= turned.part[at - 1]
    for at in range(len(maybe)):
        assert maybe.total[at] == 2 * maybe.first[at] + half
        assert at == 0 or place[maybe.first[at]] > place[maybe.first[at - 1]]
    for at in range(len(far)):
        assert far.total[at] == 2 * far.first[at] + half
        assert at == 0 or place[far.first[at]] > place[far.first[at - 1]]
    print(df.level.nunique(), len(df.level.unique()), df.far.nunique(), end=" ")
    print(len(df.drop_duplicates(subset="maybe")), len(df.value_counts("level")))


def main():
    # The first table is short enough for one core, the second is not.
    check(1200)
    check(30000)
"#;

/// What [`MANY_KEYS`] prints for each table: the number of groups of each key, then of different
/// values.
const MANY_KEYS_PRINTED: &str = r"
1188 1188 1188 1080 1080
1188 1189 1080 1081 1188
29700 29700 29700 27000 27000
29700 29701 27000 27001 29700
";

/// Groups tables by a float that is often missing and another, and compares each group's first,
/// last, sum and count with those a dictionary gathers row by row, and prints the tables that
/// differ. Some keys are zeros of both signs, which are one key, and NaN, which is in no group.
const MISSING: &str = r#"
from math import inf, nan
from random import Random


class Row(Struct):
    a: f64 | None
    b: f64
    v: i64


def key(i: int, odd: bool) -> f64:
    """The key numbered `i`: an uncommon one for the first few when `odd`."""
    uncommon = [0.0, -0.0, nan, inf, -inf, 5e-324]
    return uncommon[i] if odd and i < 6 else f64(i + 1) / 7.0


def name(a: f64, b: f64) -> str:
    """The text of a pair of keys, the same for both zeros."""
    return f"{a + 0.0} {b + 0.0}"


def differs(rows: int, keys: int, gap: int, odd: bool) -> bool:
    """Whether a group of a table of `rows` rows is wrong, with `gap` of 9 first keys missing."""
    random = Random(rows + keys + gap)
    a: list[f64 | None] = []
    b: list[f64] = []
    first: dict[str, int] = {}
    last: dict[str, int] = {}
    total: dict[str, int] = {}
    count: dict[str, int] = {}
    for i in range(rows):
        left = key(random.randrange(keys), odd)
        right = key(random.randrange(keys), odd)
        missing = random.randrange(9) < gap
        a.append(None if missing else left)
        b.append(right)
        if missing or left != left or right != right:
            continue
        pair = name(left, right)
        if pair not in first:
            first[pair] = i
            total[pair] = 0
            count[pair] = 0
        last[pair] = i
        total[pair] += i
        count[pair] += 1
    table: DataFrame[Row] = DataFrame({"a": a, "b": b, "v": Array.arange(rows)})
    found = table.groupby(["a", "b"]).agg(
        first=("v", "first"), last=("v", "last"), total=("v", "sum"), count=("v", "count")
    )
    if len(found) != len(first):
        return True
    for i in range(len(found)):
        kept = found.a[i]
        if kept is None:
            return True
        pair = name(kept, found.b[i])
        if (
            pair not in first or found["first"][i] != first[pair] or found["last"][i] != last[pair]
            or found.total[i] != total[pair] or found["count"][i] != count[pair]
        ):
            return True
    return False


def main():
    for rows, keys in [(1900, 12), (1900, 40), (3000, 30), (4100, 60)]:
        for gap in [0, 4, 5, 6, 7]:
            for odd in [False, True]:
                if differs(rows, keys, gap, odd):
                    print(rows, keys, gap, odd)
    print("done")
"#;

/// Builds and runs `program` in a package named `name`, and gives what it prints.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    assert_eq!(run.status.code(), Some(0), "{}", panic_report(&run));
    Ok(String::from_utf8_lossy(&run.stdout).into_owned())
}

#[test]
fn keys_of_every_kind_group_and_join() -> io::Result<()> {
    assert_eq!(
        printed("frame_keys", PROGRAM)?,
        PRINTED.trim_start_matches('\n')
    );
    Ok(())
}

#[test]
fn texts_that_differ_in_one_byte_are_different_keys() -> io::Result<()> {
    assert_eq!(
        printed("frame_keys_near", NEAR_TEXTS)?,
        NEAR_TEXTS_PRINTED.trim_start_matches('\n')
    );
    Ok(())
}

#[test]
fn keys_of_many_different_values_group_in_order() -> io::Result<()> {
    assert_eq!(
        printed("frame_keys_many", MANY_KEYS)?,
        MANY_KEYS_PRINTED.trim_start_matches('\n')
    );
    Ok(())
}

/// Tables of about 2,000 to 4,000 rows whose first key is often missing give each group its own
/// first, last, sum and count. Before #3086, 1,900 rows with 12 keys gave nearly every group a wrong
/// first.
#[test]
fn two_float_keys_with_many_missing_group_right() -> io::Result<()> {
    assert_eq!(printed("frame_keys_missing", MISSING)?, "done\n");
    Ok(())
}

/// Tables of which a fifth of the rows bring a new key, which a hash table numbers up to about
/// 100,000 keys. Every group by a float, with zeros of both signs and NaN, and by two whole numbers
/// gives the sum, count, first, largest and middle value that a dictionary gathers row by row.
const FIFTH: &str = r#"
from collections import defaultdict
from math import nan


class Row(Struct):
    level: f64
    near: i64
    far: i64
    name: str
    value: f64


def table(rows: int, uneven: bool) -> DataFrame[Row]:
    made: list[Row] = []
    for row in range(rows):
        group = row * 7919 % 1_000_003 % (rows // 5)
        if uneven:
            group = group % 100 if group % 2 == 0 else rows + row
        level = nan if group == 4 else f64(group - 5) / 4.0
        if group == 5 and row % 2 == 0:
            level = -0.0
        value = f64(row * 31 % 1009) / 2.0
        made.append(Row(level, group % 7, group * 77_000_000_003, f"g{group}", value))
    return DataFrame(made)


def check(
    df: DataFrame[Row], names: Array[str, 1], total: Array[f64, 1], count: Array[f64, 1],
    first: Array[f64, 1], largest: Array[f64, 1], middle: Array[f64, 1],
):
    """Whether each named group has its own sum, count, first, largest and middle value."""
    members: defaultdict[str, list[f64]] = defaultdict(list)
    for row in range(len(df)):
        members[df.name[row].copy()].append(df.value[row])
    for at in range(len(names)):
        values = Array(members[names[at]])
        assert total[at] == values.sum(), "sum"
        assert count[at] == f64(len(values)), "count"
        assert first[at] == values[0], "first"
        assert largest[at] == values.max(), "max"
        assert middle[at] == values.median(), "median"


def main():
    for (uneven, in_order) in [(False, False), (True, False), (False, True), (True, True)]:
        for rows in [900, 6000, 60000]:
            df = table(rows, uneven)
            if in_order:
                df = df.sort_values("level")
            one = df.groupby("level").agg(
                name=("name", "first"), total=("value", "sum"), count=("value", "count"),
                first=("value", "first"), largest=("value", "max"), middle=("value", "median"),
            )
            counts = one["count"].astype(f64)
            check(df, one.name, one.total, counts, one.first, one.largest, one.middle)
            two = df.groupby(["near", "far"]).agg(
                name=("name", "first"), total=("value", "sum"), count=("value", "count"),
                first=("value", "first"), largest=("value", "max"), middle=("value", "median"),
            )
            counts = two["count"].astype(f64)
            check(df, two.name, two.total, counts, two.first, two.largest, two.middle)
            for at in range(1, len(one)):
                assert one.level[at - 1] < one.level[at], "order"
            kept = df.drop_duplicates(subset=["level"])
            if in_order:
                assert (kept.value[:len(one)] == one.first).all(), "kept in order"
            else:
                assert (kept.value[:3] == df.value[:3]).all(), "kept"
            print(rows, len(one), len(two), len(kept), len(df.level.unique()), len(df.far.unique()))
"#;

/// The tables of [`FIFTH`] give every group its own values, in the order of the keys, also where
/// half the rows share 50 keys and the others have one each, and where the rows are in order.
#[test]
fn keys_that_a_fifth_of_the_rows_bring_group_right() -> io::Result<()> {
    assert_eq!(
        printed("frame_keys_fifth", FIFTH)?,
        "900 179 180 180 180 180\n\
         6000 1199 1200 1200 1200 1200\n\
         60000 11999 12000 12000 12000 12000\n\
         900 498 499 499 499 499\n\
         6000 3049 3050 3050 3050 3050\n\
         60000 30048 30049 30049 30049 30049\n\
         900 179 180 180 180 180\n\
         6000 1199 1200 1200 1200 1200\n\
         60000 11999 12000 12000 12000 12000\n\
         900 498 499 499 499 499\n\
         6000 3049 3050 3050 3050 3050\n\
         60000 30048 30049 30049 30049 30049\n"
    );
    Ok(())
}

/// Groups by whole numbers of which most are different and `f64` holds few exactly: at both ends of
/// `i64`, and neighbours past `2 ** 53`. The keys come out in order, each with the rows it had.
const FAR_APART: &str = r#"
class Row(Struct):
    source: i64
    value: f64


def source_of(group: int) -> int:
    if group % 3 == 0:
        return 9223372036854775807 - group
    if group % 3 == 1:
        return group - 9223372036854775807 - 1
    return 9007199254740992 + group


def main():
    for rows in [500, 40000, 130000]:
        rows_of: dict[int, float] = {}
        made: list[Row] = []
        for row in range(rows):
            source = source_of(row * 7919 % rows // 2 * 3 % rows)
            rows_of[source] = rows_of.get(source, 0.0) + f64(row)
            made.append(Row(source, f64(row)))
        df = DataFrame(made)
        groups = df.groupby("source").agg(total=("value", "sum"), middle=("value", "median"))
        for at in range(len(groups)):
            assert groups.total[at] == rows_of[groups.source[at]], "sum"
            assert at == 0 or groups.source[at - 1] < groups.source[at], "order"
        distinct = df.source.unique()
        assert len(distinct) == len(groups) and distinct[0] == df.source[0], "unique"
        print(rows, len(groups) == len(rows_of), len(df.drop_duplicates(subset=["source"])))
"#;

/// The groups of [`FAR_APART`] stand in the order of their keys, each with its own rows.
#[test]
fn keys_that_no_float_holds_group_in_order() -> io::Result<()> {
    assert_eq!(
        printed("frame_keys_far", FAR_APART)?,
        "500 True 250\n40000 True 20000\n130000 True 65000\n"
    );
    Ok(())
}
