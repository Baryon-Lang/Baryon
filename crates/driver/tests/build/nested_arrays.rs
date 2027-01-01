//! Arrays of rank 2 or more from nested lists, written out (roadmap 1.14.10) or held in
//! variables (1.14.14), built and run: each program prints what `numpy.array` of the same
//! lists prints in `NumPy` 2.5.3, except where a test names a difference.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name` and runs it, giving its exit status, what it printed
/// and what it wrote to standard error.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable).output()?;
    Ok((
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    ))
}

/// Rank 2 and 3 from floats, whole numbers and computed elements, whole numbers converted to
/// floats where the annotation asks for them, a matrix product with a column written as a
/// literal, and an empty list where the context needs rank 2: the shapes, elements and printed
/// arrays are `NumPy`'s.
#[test]
fn nested_literals_build_numpys_arrays() {
    let program = "\
def main() -> None:
    a = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    print(a)
    print(a.shape, a[1, 2], a.sum())
    b: Array[f64, 2] = Array([[1, 2], [3, 4]])
    print(b)
    c = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])
    print(c.shape, c[1, 0, 1])
    print(c)
    n = 3
    d = Array([[n, n * 2]])
    print(d.shape, d)
    print(a @ Array([[1.0], [0.0], [1.0]]))
    e: Array[f64, 2] = Array([])
    print(e.shape)
";
    let (status, printed, errors) = run("nested-array-literals", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[1. 2. 3.]
 [4. 5. 6.]]
(2, 3) 6.0 21.0
[[1. 2.]
 [3. 4.]]
(2, 2, 2) 6
[[[1 2]
  [3 4]]

 [[5 6]
  [7 8]]]
(1, 2) [[3 6]]
[[ 4.]
 [10.]]
(0, 0)
"
    );
}

/// Whole numbers written beside floats are floats, in any order (roadmap 1.14.59): in one list, a
/// tuple, nested rows, with signs and in base 16, and where the context asks for another float
/// type. A list of whole numbers alone still holds whole numbers.
#[test]
fn whole_numbers_beside_floats_are_floats() {
    let program = "\
def total(values: Array[f64, 1]) -> f64:
    return values.sum()

def main() -> None:
    print(Array([1, 2.5]), Array([1, -2, 1.25, +0]), Array((3, 0.5)))
    print(Array([[1, 2.5], [3, 4]]))
    print(Array([[1, 2], [3, 4.5]]), Array([(1, 2), (3, 0.5)]).shape)
    print(Array([[[1], [2]], [[3], [0.5]]]).sum())
    print(Array([0x10, 0.5]), Array([9007199254740992, 0.5])[0] == 9007199254740992.0)
    narrow: Array[f32, 1] = Array([1, 2.5])
    print(narrow, total(Array([1, 2.5])))
    print(Array([1, 2]), Array([[1, 2], [3, 4]])[1, 1])
";
    let (status, printed, errors) = run("whole-numbers-beside-floats", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[1.  2.5] [ 1.   -2.    1.25  0.  ] [3.  0.5]
[[1.  2.5]
 [3.  4. ]]
[[1.  2. ]
 [3.  4.5]] (2, 2)
6.5
[16.   0.5] True
[1.  2.5] 3.5
[1 2] 4
"
    );
}

/// Lists held in variables (roadmap 1.14.14), at the top or inside a literal, build the array
/// `NumPy` builds: the array is a copy, so a later `append` to the list leaves it as it was.
/// An empty list where rank 2 is needed gives shape `(0, 0)`, where `NumPy` gives `(0,)`, a
/// documented difference; empty inner lists give `(2, 0)`, as in `NumPy`.
#[test]
fn held_lists_build_numpys_arrays() {
    let program = "\
def main() -> None:
    rows = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]
    a = Array(rows)
    print(a.shape, a)
    rows.append([7.0, 8.0, 9.0])
    print(a.shape, Array(rows).shape)
    row = [1, 2]
    b = Array([row.copy(), [3, 4], row])
    print(b)
    first = [1.0, 2.0]
    second = [3.0, 4.0]
    print(Array([first, second]).T)
    cube = [[[1, 2], [3, 4]], [[5, 6], [7, 8]]]
    c = Array(cube)
    print(c.shape, c[1, 0, 1])
    empty: list[list[f64]] = []
    print(Array(empty).shape)
    hollow: list[list[int]] = [[], []]
    print(Array(hollow).shape)
";
    let (status, printed, errors) = run("nested-array-held", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
(2, 3) [[1. 2. 3.]
 [4. 5. 6.]]
(2, 3) (3, 3)
[[1 2]
 [3 4]
 [1 2]]
[[1. 3.]
 [2. 4.]]
(2, 2, 2) 6
(0, 0)
(2, 0)
"
    );
}

/// A ragged list held in a variable panics where the array is built, naming the dimension and
/// the two lengths, where `NumPy` raises `ValueError`.
#[test]
fn ragged_held_lists_panic() {
    let program = "\
def main() -> None:
    rows = [[1.0, 2.0], [3.0]]
    print(\"before\")
    print(Array(rows))
";
    let (status, printed, errors) = run("nested-array-held-ragged", program).unwrap();
    assert_eq!(status, Some(101));
    assert_eq!(printed, "before\n");
    assert_eq!(
        errors.lines().next(),
        Some("panic: array lengths differ in dimension 1: 2 and 1")
    );
}
