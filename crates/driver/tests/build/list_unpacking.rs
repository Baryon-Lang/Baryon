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
