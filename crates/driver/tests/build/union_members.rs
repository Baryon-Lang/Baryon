//! A program that comes to hold each member of a union in a different way (roadmap 4.2.19.3): the
//! compiler leaves out the arms of a `match` for structs that nothing makes, so an arm it left
//! out wrongly would stop this program.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// A row read from a CSV file, a generic struct from a generic function, elements of a list and a
/// dict, a field of another struct and a copy of it, a struct with no fields, and one made only
/// in the body of a `prange` loop.
const WAYS: &str = "\
\"\"\"Each way a program can come to hold a member of a union.\"\"\"


class Point(Struct):
    x: f64
    name: str


class Pair[T](Struct):
    first: T
    second: T


class Empty(Struct):
    pass


class Listed(Struct):
    n: i64


class Keyed(Struct):
    n: i64


class Looped(Struct):
    n: i64


class Holder(Struct):
    inner: Listed
    n: i64


Any = Point | Pair[i64] | Empty | Listed | Keyed | Looped | Holder


def shown[T](value: Any, mark: T) -> str:
    \"\"\"What `value` holds; generic, so an arm not needed would be left out.\"\"\"
    match value:
        case Point() as point:
            return f\"{mark} point {point.x} {point.name}\"
        case Pair() as pair:
            return f\"{mark} pair {pair.first} {pair.second}\"
        case Empty():
            return f\"{mark} empty\"
        case Listed() as listed:
            return f\"{mark} listed {listed.n}\"
        case Keyed() as keyed:
            return f\"{mark} keyed {keyed.n}\"
        case Looped() as looped:
            return f\"{mark} looped {looped.n}\"
        case Holder() as holder:
            return f\"{mark} holder {holder.inner.n} {holder.n}\"


def made[T: Copy](n: T) -> Pair[T] | None:
    \"\"\"A generic struct from a generic function.\"\"\"
    return Pair(n, n)


def main() -> Raises[None, OSError | ValueError]:
    print(shown(Empty(), 0))
    with open(\"points.csv\", \"w\") as file:
        file.write(\"x,name\\n1.5,a\\n2.5,b\\n\")
    frame: DataFrame[Point] = DataFrame.read_csv(\"points.csv\")
    print(shown(frame[0], 1))
    for row in frame.itertuples():
        print(shown(row, 1))
    pair = made(3)
    if pair is not None:
        print(shown(pair, 2))
    many = [Listed(k) for k in range(3)]
    print(shown(many.pop(), 3))
    table = {\"k\": Keyed(4)}
    print(shown(table[\"k\"], 4))
    held = Holder(Listed(5), 6)
    held.inner.n = 7
    print(shown(held, 5))
    print(shown(held.inner.copy(), 6))
    total = 0
    for k in prange(4):
        total += len(shown(Looped(k), 7))
    print(total)
";

/// What [`WAYS`] prints.
const WAYS_PRINTED: &str = "\
0 empty
1 point 1.5 a
1 point 1.5 a
1 point 2.5 b
2 pair 3 3
3 listed 2
4 keyed 4
5 holder 7 6
6 listed 7
40
";

/// Every way of making a member keeps its arm.
#[test]
fn a_member_made_in_any_way_keeps_its_arm() {
    let directory = package("union_members_ways", &[("main.byn", WAYS)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(
        (
            String::from_utf8_lossy(&ran.stdout).as_ref(),
            stderr(&ran).as_str()
        ),
        (WAYS_PRINTED, "")
    );
}
