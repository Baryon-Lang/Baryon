//! How a join finds its rows (roadmap 3.13.27): by looking keys up in a table that is direct for
//! keys in a narrow range and hashed for others. Each program compares joins with the pairs that
//! two nested loops find, whose rows and order are what the reference states.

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

/// The joins of frames whose keys are of type `KEY`, made from a row number and a case by
/// `key_at`, with the pairs that nested loops find. Case 0 has every key once in the right
/// frame, 1 repeats keys on both sides and leaves some without a partner, 2 spreads them far
/// apart, 3 holds the ends of the type's range, and 4 has no rows on one side.
const JOINS: &str = r#"
class Left(Struct):
    key: KEY
    left: i64


class Right(Struct):
    right: i64
    key: KEY


def same(first: KEY, second: KEY) -> bool:
    return first == second or (first != first and second != second)


def left_frame(rows: int, case: int) -> DataFrame[Left]:
    return DataFrame({
        "key": Array([key_at(at * 7 % 40, case) for at in range(rows)]),
        "left": Array([at for at in range(rows)]),
    })


def right_frame(rows: int, case: int) -> DataFrame[Right]:
    return DataFrame({
        "right": Array([at for at in range(rows)]),
        "key": Array([key_at(at * 3 % 40, case) for at in range(rows)]),
    })


def check(rows: int, others: int, case: int) -> str:
    """The number of pairs of an inner, a left and a right join, and `!` after a wrong one."""
    left = left_frame(rows, case)
    right = right_frame(others, case)
    inner: list[tuple[int, int]] = []
    kept: list[tuple[int, int]] = []
    for at in range(rows):
        found = False
        for other in range(others):
            if same(left.key[at], right.key[other]):
                inner.append((at, other))
                kept.append((at, other))
                found = True
        if not found:
            kept.append((at, -1))
    turned: list[tuple[int, int]] = []
    for other in range(others):
        found = False
        for at in range(rows):
            if same(left.key[at], right.key[other]):
                turned.append((at, other))
                found = True
        if not found:
            turned.append((-1, other))
    a = left.merge(right, on="key")
    b = left.merge(right, on="key", how="left")
    c = left.merge(right, on="key", how="right")
    b_right = b.right.fillna(-1)
    c_left = c.left.fillna(-1)
    a_good = len(a) == len(inner)
    for at in range(len(inner)):
        a_good = a_good and (a.left[at], a.right[at]) == inner[at]
        a_good = a_good and same(a.key[at], left.key[a.left[at]])
    b_good = len(b) == len(kept)
    for at in range(len(kept)):
        b_good = b_good and (b.left[at], b_right[at]) == kept[at]
        b_good = b_good and same(b.key[at], left.key[b.left[at]])
    c_good = len(c) == len(turned)
    for at in range(len(turned)):
        c_good = c_good and (c_left[at], c.right[at]) == turned[at]
        c_good = c_good and same(c.key[at], right.key[c.right[at]])
    marks = ["" if good else "!" for good in [a_good, b_good, c_good]]
    return f"{len(a)}{marks[0]} {len(b)}{marks[1]} {len(c)}{marks[2]}"


def main():
    print(check(50, 40, 0))
    print(check(90, 12, 1))
    print(check(5, 70, 2))
    print(check(60, 50, 3))
    print(check(0, 20, 1), check(20, 0, 1), check(0, 0, 0))
"#;

/// Runs [`JOINS`] for keys of type `ty`, made by the function `key_at`.
fn joins(name: &str, ty: &str, key_at: &str, expected: &str) -> io::Result<()> {
    let program = format!("{key_at}\n{}", JOINS.replace("KEY", ty));
    prints(name, &program, expected)
}

/// Whole numbers, among them the smallest and the largest `i64`, whose distance does not fit.
#[test]
fn whole_number_keys_are_looked_up() -> io::Result<()> {
    let key_at = "\
def key_at(at: int, case: int) -> i64:
    if case == 0:
        return at - 20
    if case == 1:
        return at % 9 * (1 if at % 2 == 0 else -1)
    if case == 2:
        return (at % 9 - 4) * 1000000000039
    if at % 3 == 0:
        return -9223372036854775807 - 1 + at % 2
    return 9223372036854775807 - at % 4
";
    let expected = "\
50 50 50
86 145 86
39 39 70
505 505 505
0 0 20 0 20 0 0 0 0
";
    joins("frame-lookup-i64", "i64", key_at, expected)
}

/// Unsigned numbers past the largest `i64`.
#[test]
fn unsigned_keys_are_looked_up() -> io::Result<()> {
    let key_at = "\
def key_at(at: int, case: int) -> u64:
    if case == 0:
        return u64(at)
    if case == 1:
        return u64(at % 9)
    if case == 2:
        return u64(at % 9) * u64(1000000000039)
    if at % 3 == 0:
        return u64(at % 2)
    return u64(9223372036854775807) * u64(2) - u64(at % 4)
";
    let expected = "\
50 50 50
124 183 124
39 39 70
505 505 505
0 0 20 0 20 0 0 0 0
";
    joins("frame-lookup-u64", "u64", key_at, expected)
}

/// Floats: NaN joins NaN, `-0.0` joins `0.0`, and infinities and subnormal numbers their equals.
#[test]
fn float_keys_are_looked_up() -> io::Result<()> {
    let key_at = "\
from math import inf, nan


def key_at(at: int, case: int) -> f64:
    if case == 0:
        return at * 0.25
    if case == 1:
        return at % 9 * 0.5 * (1 if at % 2 == 0 else -1)
    if case == 2:
        return (at % 9 - 4) * 1e300
    return [nan, 0.0, -0.0, inf, -inf, 5e-324, -5e-324, 1.0][at % 8]
";
    let expected = "\
50 50 50
86 145 86
39 39 70
459 459 459
0 0 20 0 20 0 0 0 0
";
    joins("frame-lookup-f64", "f64", key_at, expected)
}

/// When each left row has one partner the left frame's columns are copied whole, and otherwise
/// taken row by row. Both ways give columns of their own, of every kind a frame holds.
#[test]
fn columns_of_every_kind_are_joined() -> io::Result<()> {
    let program = r#"
from astrobaryon.time import Time


class Shot(Struct):
    star: i64
    name: str
    flux: f64 | None
    note: str | None
    seen: Time


class Star(Struct):
    star: i64
    kind: str


def shown(shots: DataFrame[Shot], stars: DataFrame[Star]):
    """The two joins, one of them changed to show that `shots` keeps its own columns."""
    joined = shots.merge(stars, on="star")
    joined.star += 10
    joined.name = Array([f"{name}!" for name in joined.name])
    print(joined)
    print(shots.merge(stars, on="star", how="left").kind)
    print(shots.name, shots.star)


def main() -> Raises[None, ValueError]:
    notes: list[str | None] = ["first", None, "last"]
    fluxes: list[f64 | None] = [1.5, 2.5, None]
    shots: DataFrame[Shot] = DataFrame({
        "star": Array([2, 1, 2]),
        "name": Array(["a", "b", "c"]),
        "flux": Array(fluxes),
        "note": Array(notes),
        "seen": Time(Array([60000.0, 60001.0, 60002.0]), format="mjd"),
    })
    all_stars: DataFrame[Star] = DataFrame({"star": Array([1, 2]), "kind": Array(["G", "K"])})
    one_star: DataFrame[Star] = DataFrame({"star": Array([2]), "kind": Array(["K"])})
    shown(shots, all_stars)
    shown(shots, one_star)
"#;
    let expected = "   star name  flux   note     seen kind
0    12   a!   1.5  first  60000.0    K
1    11   b!   2.5   <NA>  60001.0    G
2    12   c!  <NA>   last  60002.0    K
['K' 'G' 'K']
['a' 'b' 'c'] [2 1 2]
   star name  flux   note     seen kind
0    12   a!   1.5  first  60000.0    K
1    12   c!  <NA>   last  60002.0    K
['K' None 'K']
['a' 'b' 'c'] [2 1 2]
";
    prints("frame-lookup-columns", program, expected)
}
