//! Choosing elements of a matrix with arrays beside other indices (roadmap 1.14.80), built and
//! run: the program of `tests/fixtures/crossed_choices/` prints what the same lines print in
//! `NumPy` 2.5.3, and arrays or positions that don't fit panic.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// Reads and stores in every arrangement of arrays, numbers and slices.
const PROGRAM: &str = include_str!("../fixtures/crossed_choices/main.byn");

/// What `NumPy` prints for it.
const OUTPUT: &str = include_str!("../fixtures/crossed_choices/output.txt");

/// Builds `program` as the package `name` and runs it, giving its exit status, what it printed
/// and the first line it wrote to standard error.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable).output()?;
    let errors = String::from_utf8_lossy(&ran.stderr);
    Ok((
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        errors.lines().next().unwrap_or_default().to_owned(),
    ))
}

/// Pairs of positions, arrays beside numbers and slices on either side, masks, lists, a call
/// that gives one, and stores of one value, of arrays that broadcast and in place.
#[test]
fn arrays_beside_other_indices_choose_as_numpys() {
    let (status, printed, errors) = run("crossed-choices", PROGRAM).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(printed, OUTPUT);
}

/// Arrays of different lengths, positions out of bounds, a mask of another length and values
/// that don't broadcast panic, naming the dimension.
#[test]
fn what_does_not_fit_panics() {
    for (name, statement, expected) in [
        (
            "pairs",
            "print(m[rows, [0, 1, 2]])",
            "panic: array lengths differ in dimension 0: 2 and 3",
        ),
        (
            "position",
            "m[:, [0, 4]] = 5",
            "panic: index 4 is out of range for dimension 1 of length 4",
        ),
        (
            "mask",
            "print(m[1, [True, False]])",
            "panic: array lengths differ in dimension 1: 4 and 2",
        ),
        (
            "values",
            "m[rows, 1:3] = Array([1, 2, 3])",
            "panic: array lengths differ in dimension 1: 2 and 3",
        ),
    ] {
        let program = format!(
            "def main() -> None:\n    m = Array.arange(12).reshape(3, 4).copy()\n    \
             rows = Array([2, 0])\n    print(rows)\n    {statement}\n"
        );
        let (status, printed, errors) = run(&format!("crossed-{name}"), &program).unwrap();
        assert_eq!((status, printed.as_str()), (Some(101), "[2 0]\n"), "{name}");
        assert_eq!(errors, expected, "{name}");
    }
}

/// Iterations of a parallel loop that each write one row, in chosen columns, share nothing.
#[test]
fn a_parallel_loop_writes_chosen_columns_of_its_row() {
    let program = "\
def main() -> None:
    m = Array.zeros((400, 4))
    columns = Array([3, 1])
    for i in prange(400):
        m[i, columns] = f64(i)
    print(m.sum(axis=0), m[399, :])
";
    let (status, printed, errors) = run("crossed-parallel", program).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "[    0. 79800.     0. 79800.] [  0. 399.   0. 399.]\n"
    );
}

/// The example of the reference's "Arrays beside other indices" prints what its comments say.
#[test]
fn the_reference_example_prints_what_it_says() {
    let program = "\
def main() -> None:
    m = Array.arange(12).reshape(3, 4).copy()
    rows = Array([2, 0])
    print(m[rows, 1])
    print(m[:, [3, 0]])
    print(m[rows, 1:3])
    print(m[rows, [0, 3]])
    m[m[:, 0] > 3, 0] = -1
    m[:, [1, 2]] *= 10
    print(m)
";
    let (status, printed, errors) = run("crossed-reference", program).unwrap();
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert_eq!(
        printed,
        "\
[9 1]
[[ 3  0]
 [ 7  4]
 [11  8]]
[[ 9 10]
 [ 1  2]]
[8 3]
[[  0  10  20   3]
 [ -1  50  60   7]
 [ -1  90 100  11]]
"
    );
}
