//! `print` of every value built and run: `None`, optional values, tuples, enum members,
//! structs, lists and dicts as Python writes them, arrays as `NumPy` writes them, and the `sep=`
//! and `end=` keywords (roadmap 1.10.12, 1.13.11, 1.10.15).

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Builds `program` as `main.byn` of a package named `name`, runs it, and returns what it
/// printed to standard output.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Each kind of value prints as Python's `print` writes it. Inside a tuple or a struct a `str`
/// is quoted, as Python's `repr` writes it; a generic struct prints without its type arguments.
#[test]
fn every_value_prints_as_python_does() {
    let program = "\
class Phase(Enum):
    SOLID = 1
    LIQUID = 2
    GAS = 3


class Point(Struct, Copy):
    x: f64
    y: f64


class Sample(Struct):
    label: str
    phase: Phase
    at: Point


class Pair[T: Copy](Struct, Copy):
    first: T
    second: T


def lookup(found: bool) -> i64 | None:
    if found:
        return 42
    return None


def main():
    print(None)
    print(lookup(True), lookup(False))
    print((1, 2.5), (True,), ())
    print((\"heat\", (Phase.GAS, 2)))
    print(Phase.SOLID, Phase.LIQUID, Phase.GAS)
    print(Point(1.0, -2.5))
    print(Sample(\"it's\", Phase.LIQUID, Point(0.0, 1e16)))
    print(Sample(\"run\", Phase.GAS, Point(3.0, 4.0)))
    print(Pair(1, 2))
    name: str | None = \"argon\"
    print(name)
";
    assert_eq!(
        printed("values", program).unwrap(),
        "\
None
42 None
(1, 2.5) (True,) ()
('heat', (Phase.GAS, 2))
Phase.SOLID Phase.LIQUID Phase.GAS
Point(x=1.0, y=-2.5)
Sample(label=\"it's\", phase=Phase.LIQUID, at=Point(x=0.0, y=1e+16))
Sample(label='run', phase=Phase.GAS, at=Point(x=3.0, y=4.0))
Pair(first=1, second=2)
argon
"
    );
}

/// `sep=` goes between the values and `end=` after the last, a literal or a `str` variable;
/// `None` keeps the default, as in Python. Output that does not end its line still reaches
/// standard output when the program ends.
#[test]
fn sep_and_end_replace_the_space_and_line_end() {
    let program = "\
def main():
    comma = \", \"
    print(1, 2, 3, sep=comma)
    print(\"a\", \"b\", sep=\"\", end=\"|\")
    print(\"c\", end=None, sep=None)
    print(\"x\", \"y\", sep=\"-\", end=\"\")
    print(end=\"!\")
";
    assert_eq!(
        printed("separators", program).unwrap(),
        "1, 2, 3\nab|c\nx-y!"
    );
}

/// A list prints as `[1, 2, 3]` and a dict as `{'a': 1}`, as Python's `print` writes them, with
/// each element, key and value written as Python's `repr` writes it: a `str` quoted, a nested
/// list or tuple the same way. A dict lists its entries in insertion order, so a key popped and
/// one added later print where Python prints them.
#[test]
fn lists_and_dicts_print_as_python_does() {
    let program = "\
class Point(Struct, Copy):
    x: f64
    y: f64


def main():
    print([1, 2, 3], [\"a\", \"it's\"])
    print([[1.5, 2.0], [], [3.25]])
    empty: list[i64] = []
    print(empty, [True, False], [(1, \"z\")], [Point(1.0, 2.0)])
    names = [\"argon\"]
    names.append(\"neon\")
    print(names, len(names))
    masses = {\"Ar\": 39.948, \"He\": 4.0026}
    print(masses)
    series: dict[str, list[f64]] = {}
    print(series)
    series[\"x\"] = [0.1, 1e20]
    series[\"y\"] = []
    print(series)
    counts = {1: \"one\", 2: \"two\"}
    counts.pop(1)
    counts[3] = \"three\"
    print(counts)
";
    assert_eq!(
        printed("collections", program).unwrap(),
        "\
[1, 2, 3] ['a', \"it's\"]
[[1.5, 2.0], [], [3.25]]
[] [True, False] [(1, 'z')] [Point(x=1.0, y=2.0)]
['argon', 'neon'] 2
{'Ar': 39.948, 'He': 4.0026}
{}
{'x': [0.1, 1e+20], 'y': []}
{2: 'two', 3: 'three'}
"
    );
}

/// Arrays print as `NumPy`'s `print` writes them, byte for byte (decision 0033): one format per
/// array, rows on their own lines, a view as the elements it sees, the corners of an array of
/// more than 1000 elements, and the same form inside a tuple or a struct. Each expected line is
/// what `NumPy` 2.5 prints for the same array.
#[test]
fn arrays_print_as_numpy_does() {
    let program = "\
Mat2 = Fixed[i64, (2, 2)]


class Grid(Struct):
    cells: Array[f64, 1]


def main():
    a = Array([1.0, 2.5, 0.1 + 0.2])
    print(a, a[::-1])
    grid = Array.zeros((3, 4))
    grid[1, 2] = 1e-5
    grid[2, 3] = -7.0
    print(grid)
    print(grid[:, 3])
    big = Array.fill((40, 40), 2, dtype=i32)
    big[39, 39] = -100
    print(big)
    print(Mat2((1, -20), (3, 4)), (Array([True, False]), 1))
    print(Grid(Array.ones(2)))
    print(Array([1 + 2j, -0.5j]), Array.zeros((2, 0)))
";
    assert_eq!(
        printed("printed_arrays", program).unwrap(),
        "\
[1.  2.5 0.3] [0.3 2.5 1. ]
[[ 0.e+00  0.e+00  0.e+00  0.e+00]
 [ 0.e+00  0.e+00  1.e-05  0.e+00]
 [ 0.e+00  0.e+00  0.e+00 -7.e+00]]
[ 0.  0. -7.]
[[   2    2    2 ...    2    2    2]
 [   2    2    2 ...    2    2    2]
 [   2    2    2 ...    2    2    2]
 ...
 [   2    2    2 ...    2    2    2]
 [   2    2    2 ...    2    2    2]
 [   2    2    2 ...    2    2 -100]]
[[  1 -20]
 [  3   4]] ([ True False], 1)
Grid(cells=[1. 1.])
[ 1.+2.j  -0.-0.5j] []
"
    );
}

/// Python's and `NumPy`'s text of 4,075 floats, recorded in `tests/fixtures/float_text/`, read and
/// printed again comes back the same, and as an f-string writes it: random bits, subnormals,
/// powers of two and their neighbours, the largest values and exact ties, in `f64` and `f32`
/// (roadmap 1.13.23).
#[test]
fn floats_are_written_as_python_writes_them() -> io::Result<()> {
    let program = include_str!("../fixtures/float_text/float_text.byn");
    let directory = package("float-text", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/float_text");
    let mut expected = String::new();
    for name in ["f64.txt", "f32.txt"] {
        fs::copy(fixtures.join(name), directory.join(name))?;
        expected.push_str(&fs::read_to_string(fixtures.join(name))?);
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}
