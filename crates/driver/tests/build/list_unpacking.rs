//! Lists unpacked into names, `y, x = position` (roadmap 1.9.428): in assignments, loops,
//! comprehensions and nested targets, and the report of a list of another length. The ownership
//! sweep runs the same forms under Valgrind for every kind of element that owns memory.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Elements of a copy type are read, so a borrowed list, an element and a field can be unpacked
/// and stay usable, and every element is read before the first target is stored. Python prints
/// the same lines.
#[test]
fn a_list_of_numbers_unpacks_and_stays() {
    let program = r"
class Star(Struct):
    position: list[float]


def area(size: list[int]) -> int:
    height, width = size
    return height * width + size[0]


def turn(pair: InOut[list[int]]):
    pair[1], pair[0] = pair


def add[T: Number](pair: list[T]) -> T:
    a, b = pair
    return a + b


def main():
    print(area([3, 4]), add([1, 2]), add([1.5, 2.5]))
    grid = [[1, 2], [3, 4]]
    y, x = grid[1]
    print(y, x, grid)
    star = Star([38.0, 279.0])
    dec, ra = star.position
    print(dec, ra, star.position)
    turn(grid[0])
    print(grid)
    for a, b in grid:
        print(a - b)
    print([a * b for a, b in grid if a > 2])
    for i, (a, b) in enumerate(grid):
        print(i, a, b)
    (p, q), r = [[1.5, 2.5], [3.5]]
    print(p, q, r)
";
    let expected = "15 3 4.0\n3 4 [[1, 2], [3, 4]]\n38.0 279.0 [38.0, 279.0]\n[[2, 1], [3, 4]]\n\
                    1\n-1\n[12]\n0 2 1\n1 3 4\n1.5 2.5 [3.5]\n";
    prints("unpacked-numbers", program, expected).unwrap();
}

/// Elements that own memory move into the names, and a loop's names borrow them. Python prints
/// the same lines.
#[test]
fn a_list_of_text_unpacks() {
    let program = r#"
def main():
    key, value = "RA = 279.2".split(" = ")
    print(value, key)
    count, (first, last) = 2, ["Vega", "Altair"]
    print(count, last + first)
    pairs = [["a", "b"], ["c", "d"]]
    for left, right in pairs:
        print(left + right)
    print({left.copy(): right.copy() for left, right in pairs})
    (name, one), (other, two) = [("x", 1), ("y", 2)]
    print(name, one, other, two)
"#;
    let expected = "279.2 RA\n2 AltairVega\nab\ncd\n{'a': 'b', 'c': 'd'}\nx 1 y 2\n";
    prints("unpacked-text", program, expected).unwrap();
}

/// A list of another length panics with both counts and Python's words, in an assignment and in
/// a loop.
#[test]
fn a_list_of_another_length_panics() {
    for (name, body, report) in [
        (
            "unpacked-too-many",
            "a, b = \"one two three\".split()\n    print(a, b)",
            "panic: too many values to unpack (expected 2, got 3)\n  --> main.byn:2:5\n",
        ),
        (
            "unpacked-too-few",
            "for x, y, z in [[1.0]]:\n        print(x, y, z)",
            "panic: not enough values to unpack (expected 3, got 1)\n  --> main.byn:2:9\n",
        ),
    ] {
        let program = format!("def main():\n    {body}\n");
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        let (output, program) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&program).output().unwrap();
        assert_eq!(ran.status.code(), Some(101));
        assert_eq!(panic_report(&ran), report);
    }
}

/// An array of rank 2 or more unpacks into copies of its rows, as `NumPy`'s does into views of
/// them (roadmap 1.14.49): a table, its columns through `.T`, a slice, a parameter and an array
/// of rank 3. The names own their rows, every row is copied before the first target is stored,
/// and a field and a list item are targets too.
#[test]
fn a_table_unpacks_into_its_rows() {
    let program = r"
class Track(Struct):
    x: Array[f64, 1]


def spread(m: Array[f64, 2]) -> f64:
    first, second = m.T
    return first.sum() - second.sum()


def main():
    m = Array([[1.0, 2.0], [3.0, 4.0]])
    a, b = m
    a[0] = 9.0
    print(a, b, m[0, 0], spread(m))
    x, y = m[::-1, :]
    print(x, y)
    low, high = Array.arange(12).reshape(2, 3, 2)
    print(high, low.shape)
    (u, v), w = Array([[1, 2], [3, 4]])
    print(u, v, w)
    track = Track(Array.zeros(1))
    xs = [Array.zeros(1), Array.zeros(1)]
    track.x, xs[1] = m
    print(track.x, xs)
    for n in range(3):
        a, b = Array.ones((2, n))
        print(a, b.shape)
";
    let expected = "[9. 2.] [3. 4.] 1.0 -2.0\n[3. 4.] [1. 2.]\n[[ 6  7]\n [ 8  9]\n [10 11]] \
                    (3, 2)\n1 2 [3 4]\n[1. 2.] [[0.], [3. 4.]]\n[] (0,)\n[1.] (1,)\n[1. 1.] (2,)\n";
    prints("unpacked-table", program, expected).unwrap();
}

/// A table of another number of rows than there are names panics with both counts, as a list
/// does, where `NumPy` raises `ValueError`.
#[test]
fn a_table_of_other_rows_is_reported() {
    let program = "\
def main():
    a, b = Array.zeros((3, 2))
    print(a, b)
";
    let directory = package("unpacked-table-count", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(executable).output().unwrap();
    assert_eq!(run.status.code(), Some(101));
    assert!(
        stderr(&run).starts_with("panic: too many values to unpack (expected 2, got 3)\n"),
        "{}",
        stderr(&run)
    );
}
