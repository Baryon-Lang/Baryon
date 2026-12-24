//! The reductions of `groupby` that need no sorted rows (roadmap 3.13.31), built and run: each
//! result is compared, bit for bit, with what the sorted rows give.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// A program that groups tables by a near key, a far one, text and `bool`s, once with the
/// reductions that need no sort and once with a `first` of text beside them, which makes the
/// compiler sort the rows, and compares every column. A quarter of the floats are NaN, all of them
/// in one group, and some are zeros of both signs, whose least and greatest depend on the order.
const PROGRAM: &str = r#"
from math import copysign, inf, isnan, nan


class Row(Struct):
    key: i64
    far: i64
    flag: bool
    name: str
    value: f64
    single: f32
    whole: i64
    small: i32
    gap: i64 | None
    odd: bool
    word: str


def value_of(i: i64, key: i64) -> f64:
    """The value of row `i`, whose key is `key`: NaN for every row of key 5, a zero of either sign
    or below or above it for keys 6 and 7."""
    pick = (i * 2654435761) % 1000003
    if key == 5 or pick % 4 == 0:
        return nan
    if key == 6:
        return copysign(0.0, f64(pick % 3) - 1.5) if pick % 5 > 0 else 1.0
    if key == 7:
        return copysign(0.0, f64(pick % 3) - 1.5) if pick % 5 > 0 else -1.0
    return f64(pick) / 1000003.0 - 0.4


def table(rows: i64) -> DataFrame[Row]:
    """`rows` rows of made-up numbers with 97 keys."""
    key = [(i * 7919) % 97 - 40 for i in range(rows)]
    gap: list[i64 | None] = []
    for i in range(rows):
        if i % 13 == 0:
            gap.append(None)
        else:
            gap.append(i % 701)
    return DataFrame({
        "key": Array(key),
        "far": Array([k * 1000000007 for k in key]),
        "flag": Array([k % 3 == 0 for k in key]),
        "name": Array([f"n{k + 40}" for k in key]),
        "value": Array([value_of(i, key[i]) for i in range(rows)]),
        "single": Array([f32(value_of(i, key[i])) for i in range(rows)]),
        "whole": Array([(i * 40503) % 999983 - 500000 for i in range(rows)]),
        "small": Array([i32((i * 31) % 2003 - 1000) for i in range(rows)]),
        "gap": Array(gap),
        "odd": Array([i % 5 == 1 for i in range(rows)]),
        "word": Array([f"w{i % 3}" for i in range(rows)]),
    })


def same(a: Array[f64, 1], b: Array[f64, 1]) -> bool:
    """Whether two columns hold the same numbers with the same signs, or NaN in both."""
    for at in range(len(a)):
        if isnan(a[at]) != isnan(b[at]):
            return False
        if not isnan(a[at]) and (a[at] != b[at] or copysign(1.0, a[at]) != copysign(1.0, b[at])):
            return False
    return len(a) == len(b)


def check(rows: i64):
    """Groups a table of `rows` rows each way."""
    df = table(rows)
GROUPINGS
    gaps = df.groupby("key").agg(n=("gap", "count"), s=("gap", "sum"), z=("gap", "size"))
    assert gaps.n.sum() == rows - (rows + 12) // 13 and gaps.z.sum() == rows
    print(rows, len(gaps))


def spreads_past_the_floats():
    """Compares the spreads of groups that hold an infinity, or whose mean or squares pass the
    largest `f64`, with and without the sort."""
    df = table(200000)
    for at in range(3):
        for i in range(200000):
            df.value[i] = value_of(i, 0)
        if at == 0:
            df.value[70001] = inf
        elif at == 1:
            df.value[70001] = 1e200
        else:
            for i in range(200000):
                if df.key[i] == 3:
                    df.value[i] = 1.7e308
        quick = df.groupby("key").agg(a=("value", "var"), b=("value", "std"))
        slow = df.groupby("key").agg(
            a=("value", "var"), b=("value", "std"), c=("word", "first")
        )
        assert same(quick.a, slow.a) and same(quick.b, slow.b)


def main() -> None:
    spreads_past_the_floats()
    for rows in [0, 1, 60, 5000, 200000]:
        check(rows)
    df = table(200000)
    print(df.groupby("flag").agg(n=("name", "size"), low=("whole", "min"), total=("whole", "sum")))
    print(df.groupby("odd", sort=False).size())
"#;

/// The comparison of one grouping, with `KEY` for the name of its key column.
const GROUPING: &str = r#"
    KEY_quick = df.groupby("KEY").agg(
        a=("value", "min"), b=("value", "max"), c=("value", "first"), d=("value", "last"),
        e=("value", "count"), f=("value", "size"), g=("value", "sum"), h=("single", "min"),
        i=("single", "last"), j=("whole", "sum"), k=("whole", "min"), l=("whole", "max"),
        m=("whole", "first"), n=("whole", "last"), o=("whole", "count"), p=("small", "sum"),
        q=("small", "max"), r=("odd", "sum"), s=("odd", "min"), t=("odd", "last"),
        u=("word", "count"), v=("word", "size"), w=("whole", "mean"),
        y=("value", "std"), z=("whole", "var"),
        xa=("value", "median"), xb=("value", "nunique"), xc=("single", "nunique"),
        xd=("whole", "nunique"), xe=("odd", "nunique"), xf=("word", "nunique"),
    )
    KEY_slow = df.groupby("KEY").agg(
        a=("value", "min"), b=("value", "max"), c=("value", "first"), d=("value", "last"),
        e=("value", "count"), f=("value", "size"), g=("value", "sum"), h=("single", "min"),
        i=("single", "last"), j=("whole", "sum"), k=("whole", "min"), l=("whole", "max"),
        m=("whole", "first"), n=("whole", "last"), o=("whole", "count"), p=("small", "sum"),
        q=("small", "max"), r=("odd", "sum"), s=("odd", "min"), t=("odd", "last"),
        u=("word", "count"), v=("word", "size"), w=("whole", "mean"),
        y=("value", "std"), z=("whole", "var"),
        xa=("value", "median"), xb=("value", "nunique"), xc=("single", "nunique"),
        xd=("whole", "nunique"), xe=("odd", "nunique"), xf=("word", "nunique"),
        x=("word", "first"),
    )
    assert len(KEY_quick) == len(KEY_slow)
    for group in range(len(KEY_quick)):
        assert KEY_quick.KEY[group] == KEY_slow.KEY[group]
    assert same(KEY_quick.a, KEY_slow.a) and same(KEY_quick.b, KEY_slow.b)
    assert same(KEY_quick.c, KEY_slow.c) and same(KEY_quick.d, KEY_slow.d)
    assert (KEY_quick.e == KEY_slow.e).all() and (KEY_quick.f == KEY_slow.f).all()
    assert same(KEY_quick.g, KEY_slow.g) and same(KEY_quick.w, KEY_slow.w)
    assert same(KEY_quick.y, KEY_slow.y) and same(KEY_quick.z, KEY_slow.z)
    assert same(KEY_quick.h.astype(f64), KEY_slow.h.astype(f64))
    assert same(KEY_quick.i.astype(f64), KEY_slow.i.astype(f64))
    assert (KEY_quick.j == KEY_slow.j).all() and (KEY_quick.k == KEY_slow.k).all()
    assert (KEY_quick.l == KEY_slow.l).all() and (KEY_quick.m == KEY_slow.m).all()
    assert (KEY_quick.n == KEY_slow.n).all() and (KEY_quick.o == KEY_slow.o).all()
    assert (KEY_quick.p == KEY_slow.p).all() and (KEY_quick.q == KEY_slow.q).all()
    assert (KEY_quick.r == KEY_slow.r).all() and (KEY_quick.s == KEY_slow.s).all()
    assert (KEY_quick.t == KEY_slow.t).all() and (KEY_quick.u == KEY_slow.u).all()
    assert (KEY_quick.v == KEY_slow.v).all() and same(KEY_quick.xa, KEY_slow.xa)
    assert (KEY_quick.xb == KEY_slow.xb).all() and (KEY_quick.xc == KEY_slow.xc).all()
    assert (KEY_quick.xd == KEY_slow.xd).all() and (KEY_quick.xe == KEY_slow.xe).all()
    assert (KEY_quick.xf == KEY_slow.xf).all()
"#;

/// What `PROGRAM` prints.
const EXPECTED: &str = "\
0 0
1 1
60 60
5000 97
200000 97
    flag       n     low    total
0  False  134021 -500000 -4996063
1   True   65979 -499957  2181337
     odd    size
0  False  160000
1   True   40000
";

/// Tables of up to 200,000 rows, which are read in several parts, give the same bits with and
/// without the sort.
#[test]
fn reductions_without_a_sort_keep_their_bits() -> std::io::Result<()> {
    let groupings: String = ["key", "far", "flag", "name"]
        .iter()
        .map(|key| GROUPING.replace("KEY", key))
        .collect();
    let program = PROGRAM.replace("GROUPINGS", &groupings);
    let directory = package("frame_group_no_sort", &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED);
    Ok(())
}
