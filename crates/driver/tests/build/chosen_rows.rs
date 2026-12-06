//! Choosing elements of an `Array` of rank 2 or more with a mask or positions (roadmap
//! 1.14.16), built and run: each program prints what the same lines print in `NumPy` 2.5.3,
//! and a mask of another shape panics.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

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

/// Masks of the array's shape, of floats, whole numbers, `bool`s and rank 3, choosing nothing
/// or everything; rank-1 masks and positions, arrays and lists, choosing rows, repeated and
/// reordered; an empty matrix; and a choice summed afterwards: every line is `NumPy`'s.
#[test]
fn choices_from_matrices_are_numpys() {
    let program = "\
def main() -> None:
    m = Array([[1.0, -2.0, 3.0], [-4.0, 5.0, -6.0]])
    print(m[m > 0.0])
    print(m[m > 100.0].shape)
    keep = Array([False, True])
    print(m[keep])
    print(m[Array([True, True])].shape)
    print(m[[True, False]])
    order = Array([1, 0, 1])
    print(m[order])
    print(m[[0]])
    whole = Array([[1, 2], [3, 4], [5, 6]])
    print(whole[whole % 2 == 0])
    print(whole[whole[:, 0] > 2])
    cube = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])
    print(cube[cube > 4])
    print(cube[Array([False, True])])
    print(cube[[1, 0]].shape)
    flags = Array([[True, False], [False, True]])
    print(flags[flags])
    e = Array.zeros((0, 3))
    print(e[Array.zeros(0, bool)].shape)
    sel = m[m < 0.0]
    print(sel.sum())
";
    let (status, printed, errors) = run("chosen-rows", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[1. 3. 5.]
(0,)
[[-4.  5. -6.]]
(2, 3)
[[ 1. -2.  3.]]
[[-4.  5. -6.]
 [ 1. -2.  3.]
 [-4.  5. -6.]]
[[ 1. -2.  3.]]
[2 4 6]
[[3 4]
 [5 6]]
[5 6 7 8]
[[[5 6]
  [7 8]]]
(2, 2, 2)
[ True  True]
(0, 3)
-12.0
"
    );
}

/// A mask of the matrix's rank whose lengths differ, and a rank-1 mask of another length than
/// the first axis, panic before anything is chosen, naming the dimension, where `NumPy`
/// raises `IndexError`. A position past the first axis panics as an index does.
#[test]
fn masks_of_other_shapes_panic() {
    let cases = [
        (
            "m[Array([[True, False], [False, True]])]",
            "panic: array lengths differ in dimension 1: 3 and 2",
        ),
        (
            "m[Array([True, False, True])]",
            "panic: array lengths differ in dimension 0: 2 and 3",
        ),
        (
            "m[[0, 2]]",
            "panic: index 2 is out of range for dimension 0 of length 2",
        ),
    ];
    for (number, (chosen, report)) in cases.into_iter().enumerate() {
        let program = format!(
            "\
def main() -> None:
    m = Array([[1.0, -2.0, 3.0], [-4.0, 5.0, -6.0]])
    print(\"before\")
    print({chosen})
"
        );
        let name = format!("chosen-rows-panic-{number}");
        let (status, printed, errors) = run(&name, &program).unwrap();
        assert_eq!(status, Some(101), "{chosen}");
        assert_eq!(printed, "before\n", "{chosen}");
        assert_eq!(errors, report, "{chosen}");
    }
}

/// The example of the reference's "Choosing from a matrix" prints what its comments say.
#[test]
fn the_reference_example_prints_what_it_says() {
    let program = "\
def main() -> None:
    m = Array([[1.0, -2.0, 3.0], [-4.0, 5.0, -6.0]])
    print(m[m > 0.0])
    print(m[m[:, 0] > 0.0])
    print(m[[1, 0, 1]].shape)
";
    let (status, printed, errors) = run("chosen-rows-reference", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(printed, "[1. 3. 5.]\n[[ 1. -2.  3.]]\n(3, 3)\n");
}
