//! Arrays of rank 2 or more from nested list literals (roadmap 1.14.10), built and run: each
//! program prints what `numpy.array` of the same lists prints in `NumPy` 2.5.3.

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
