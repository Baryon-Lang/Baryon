//! `a.argmax()` and `a.argmin()` of any rank and along an axis, `Array.unravel_index` and
//! `Array.where` (roadmap 4.2.18.21), built and run: the program prints what the same lines print
//! in `NumPy` 2.5.3, the reference's examples print what their comments say, and a position
//! outside the shape and an extreme of no elements panic.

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

/// Ties, NaNs, a transposed matrix, a view, `bool`s, an array expression, three dimensions, an
/// array with no rows left to search and, for `where`, broadcasting, single values on either
/// side, `f32`s, `bool`s and complex numbers: every line is what `NumPy` prints for it.
#[test]
fn positions_and_choices_are_numpys() {
    let program = "\
import math

def main() -> None:
    nan = math.nan
    m = Array([[1.0, 5.0, 2.0], [7.0, -1.0, 7.0]])
    print(m.argmax(), m.argmin())
    print(m.argmax(axis=0), m.argmin(1), m.argmax(axis=-1))
    row, column = Array.unravel_index(m.argmax(), m.shape)
    print(row, column)
    gaps = Array([[1.0, nan, 2.0], [nan, nan, 7.0]])
    print(gaps.argmax(), gaps.argmin(), gaps.argmax(axis=0), gaps.argmax(axis=1))
    print(m.T.argmax(), m.T.argmax(axis=0), (m > 4.0).argmax(), (m > 4.0).argmin(axis=1))
    print((m * 2.0).argmax(axis=1), m[:, 1:].argmax())
    cube = Array.arange(24).reshape((2, 3, 4)) % 7
    print(cube.argmax(), cube.argmin(axis=1), cube.argmax(axis=0))
    print(Array.unravel_index(cube.argmax(), cube.shape))
    v = Array([3, 9, 2])
    print(v.argmax(axis=0), v.argmin())
    rows, columns = Array.unravel_index(indices=Array([1, 5, 3]), shape=m.shape)
    print(rows, columns)
    print(Array.where(m > 2.0, m, 0.0))
    print(Array.where(v > 2, v, -1), Array.where(v > 2, 1.5, 0.0), Array.where(v > 2, v, 0.5))
    print(Array.where(m > 2.0, Array([1.0, 2.0, 3.0]), -m) * 2.0)
    print(Array.where(m > 2.0, True, m < 0.0))
    print(Array.where(Array([True, False]), 2.0, Array([1j, 3j])))
    small = Array([1.5, 2.5]).astype(f32)
    print(Array.where(small > 2.0, small, 0.0).astype(f64), Array.where(m > 2.0, m, 0.0).sum())
    print(Array.zeros((0, 3)).argmax(axis=1), m[0, :].argmax(axis=-1))
";
    let (status, printed, errors) = run("array-positions-values", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    let expected = "\
3 4
[1 0 1] [0 1] [1 0]
1 0
1 1 [1 0 1] [1 0]
1 [1 0] 1 [0 1]
[1 0] 3
6 [[0 0 0 1]
 [1 2 0 0]] [[1 1 0 0]
 [0 0 0 1]
 [1 0 0 0]]
(0, 1, 2)
1 2
[0 1 1] [1 2 0]
[[0. 5. 0.]
 [7. 0. 7.]]
[ 3  9 -1] [1.5 1.5 0. ] [3.  9.  0.5]
[[-2.  4. -4.]
 [ 2.  2.  6.]]
[[False  True False]
 [ True  True  True]]
[2.+0.j 0.+3.j]
[0.  2.5] 19.0
[] 1
";
    assert_eq!(printed, expected);
}

/// A position past the last element, and the extreme of an axis of length 0, where `NumPy` raises
/// `ValueError`.
#[test]
fn a_position_outside_the_shape_panics() {
    for (name, call, message) in [
        (
            "past",
            "Array.unravel_index(6, a.shape)",
            "index 6 is out of bounds for array with size 6",
        ),
        (
            "empty",
            "a[:0, :].argmax(axis=0)",
            "`a[:0, :].argmax(axis=0)` of an empty array",
        ),
    ] {
        let program =
            format!("def main() -> None:\n    a = Array.zeros((2, 3))\n    print({call})\n");
        let (status, printed, errors) = run(&format!("array-positions-{name}"), &program).unwrap();
        assert_eq!(status, Some(101), "{name}");
        assert_eq!(printed, "", "{name}");
        assert!(errors.contains(message), "{name}: {errors}");
    }
}

/// The examples of the reference's "Positions in an image" and "Choosing between two arrays"
/// print what their comments say.
#[test]
fn the_reference_examples_print_what_they_say() {
    let reference = include_str!("../../../../docs/reference/array-methods.md");
    for (name, heading) in [
        ("image", "### Positions in an image"),
        ("choose", "### Choosing between two arrays"),
    ] {
        let (_, section) = reference.split_once(heading).unwrap();
        let (_, code) = section.split_once("```python\n").unwrap();
        let (code, _) = code.split_once("```").unwrap();
        let said: Vec<&str> = code
            .lines()
            .filter_map(|line| line.split_once("  # "))
            .map(|(_, comment)| comment.trim())
            .collect();
        let (status, printed, errors) = run(&format!("array-positions-{name}"), code).unwrap();
        assert_eq!(errors, "", "{name}");
        assert_eq!(status, Some(0), "{name}");
        assert_eq!(printed.lines().collect::<Vec<_>>(), said, "{name}");
    }
}
