//! Assigning into a list slice, `xs[i:j] = ys` (roadmap 1.13.13), built and run: the list grows
//! or shrinks as Python's does, and a range past the end panics as a slice read does. A slice
//! with a step, `xs[::2] = ys`, keeps the list's length, so the lengths must match (roadmap
//! 1.7.55). The ownership sweep runs both under Valgrind.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Replacing a range with more, fewer or no elements, inserting with an empty range, assigning
/// a list into a slice of itself, and a list of `str`s whose values stay usable. Each line is
/// what CPython prints for the same program.
#[test]
fn list_slice_assignment_builds_and_runs() {
    let program = r#"
def main():
    xs = [1, 2, 3, 4, 5]
    xs[1:3] = [9, 8, 7]
    print(xs)
    xs[2:2] = [0]
    print(xs)
    xs[:2] = []
    print(xs)
    xs[-2:] = [6, 6, 6]
    print(xs)
    xs[1:2] = xs
    print(xs)
    names = ["neon", "argon", "xenon"]
    extra = ["helium"]
    names[0:1] = extra
    names[3:] = ["radon", "krypton"]
    print(names, extra)
    weights = [1.5]
    weights[0:0] = [0.5, 1.0]
    print(weights)
"#;
    let directory = package("list-slice-assignment", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[1, 9, 8, 7, 4, 5]\n[1, 9, 0, 8, 7, 4, 5]\n[0, 8, 7, 4, 5]\n[0, 8, 7, 6, 6, 6]\n\
         [0, 0, 8, 7, 6, 6, 6, 7, 6, 6, 6]\n\
         ['helium', 'argon', 'xenon', 'radon', 'krypton'] ['helium']\n[0.5, 1.0, 1.5]\n"
    );
}

/// A range past the end panics, where Python would shorten it, as for a slice read.
#[test]
fn a_list_slice_past_the_end_panics() {
    let program = "def main():\n    xs = [1, 2, 3]\n    xs[2:9] = [1]\n";
    let directory = package("list-slice-assignment-panic", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: slice 2:9 is out of range for dimension 0 of length 3\n  --> main.byn:3:8\n"
    );
}

/// A step forward, backward, known only at run time, and of one, which is no step; a list
/// turned round by a slice of itself; and elements that are text or tuples. Each line is what
/// `CPython` prints for the same program.
#[test]
fn a_slice_with_a_step_is_assigned_in_place() {
    let program = r#"
def stepped(xs: list[int], step: int, ys: list[int]) -> list[int]:
    work = xs.copy()
    work[::step] = ys
    return work


def main():
    xs = [0, 1, 2, 3, 4, 5, 6]
    xs[::2] = [10, 20, 30, 40]
    print(xs)
    xs[5:0:-2] = [7, 8, 9]
    print(xs)
    xs[::-1] = xs
    print(xs)
    xs[1:3:1] = [5]
    print(xs)
    xs[0:0:3] = []
    print(xs)
    print(stepped([1, 2, 3], 1, [9, 9, 9, 9]), stepped([1, 2, 3], -1, [7, 8, 9]))
    print(stepped([1, 2, 3], 2, [7, 8]))
    words = ["a", "bb", "ccc", "dddd"]
    more = ["x" * 3, "y"]
    words[1::2] = more
    print(words, more)
    words[::-1] = words
    print(words)
    grid = [[1, 2, 3], [4, 5, 6]]
    grid[1][::2] = grid[0][1:]
    print(grid)
    pairs = [(1, 2.5), (2, 3.5), (3, 4.5)]
    pairs[::2] = [(8, 8.0), (9, 9.0)]
    print(pairs)
"#;
    let expected = "[10, 1, 20, 3, 30, 5, 40]\n[10, 9, 20, 8, 30, 7, 40]\n\
                    [40, 7, 30, 8, 20, 9, 10]\n[40, 5, 8, 20, 9, 10]\n[40, 5, 8, 20, 9, 10]\n\
                    [9, 9, 9, 9] [9, 8, 7]\n[7, 2, 8]\n\
                    ['a', 'xxx', 'ccc', 'y'] ['xxx', 'y']\n['y', 'ccc', 'xxx', 'a']\n\
                    [[1, 2, 3], [2, 5, 3]]\n[(8, 8.0), (2, 3.5), (9, 9.0)]\n";
    prints("list-stepped-slice", program, expected).unwrap();
}

/// A list of another length than a slice with a step panics, in the words of Python's
/// `ValueError`, before anything is written.
#[test]
fn a_stepped_slice_of_another_length_panics() {
    let program = "def main():\n    xs = [1, 2, 3]\n    xs[::2] = [7, 8, 9]\n";
    let directory = package("list-stepped-slice-panic", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: attempt to assign sequence of size 3 to extended slice of size 2\n  \
         --> main.byn:3:5\n"
    );
}

/// The copies the checker shows for a slice, `+` and `*` of elements that own memory (roadmap
/// 1.7.83) build, run and give what Python's own slice, `+` and `*` print.
#[test]
fn the_copies_an_error_shows_run() -> std::io::Result<()> {
    let program = "\
class Star(Struct):
    flux: f64


def main():
    stars = [Star(1.0), Star(2.0), Star(3.0)]
    print([stars[i].copy() for i in range(len(stars) - 1)])
    print([stars[i].copy() for i in range(0, len(stars), 2)])
    print([stars[i].copy() for i in range(len(stars) - 1, -1, -1)])
    print([stars[i].copy() for i in range(len(stars) - 2, len(stars) - 1)])
    pairs = [(1, \"a\"), (2, \"b\")]
    print([(pairs[i][0], pairs[i][1].copy()) for i in range(1, len(pairs))])
    print([(value[0], value[1].copy()) for _ in range(2) for value in pairs])
    print(pairs.copy() + pairs.copy())
    print([value.copy() for _ in range(2) for value in stars])
    print([[0] * 3 for _ in range(2)])
    gaps = [Star(1.0), None]
    print(gaps.copy() + gaps.copy())
    stars += stars.copy()
    stars.extend(stars.copy())
    print(len(stars))
";
    prints(
        "list-copies-written",
        program,
        "\
[Star(flux=1.0), Star(flux=2.0)]
[Star(flux=1.0), Star(flux=3.0)]
[Star(flux=3.0), Star(flux=2.0), Star(flux=1.0)]
[Star(flux=2.0)]
[(2, 'b')]
[(1, 'a'), (2, 'b'), (1, 'a'), (2, 'b')]
[(1, 'a'), (2, 'b'), (1, 'a'), (2, 'b')]
[Star(flux=1.0), Star(flux=2.0), Star(flux=3.0), Star(flux=1.0), Star(flux=2.0), Star(flux=3.0)]
[[0, 0, 0], [0, 0, 0]]
[Star(flux=1.0), None, Star(flux=1.0), None]
12
",
    )
}
