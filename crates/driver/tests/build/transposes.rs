//! Transposes of arrays of three and more dimensions, `c.T` and `c.transpose(1, 2, 0)`, as views
//! (decision 0074, roadmap 1.14.40), built and run in a debug and a release build.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Transposes in every kind of order read, passed to a function, reduced, written through and
/// copied over the array they view, and a loop that reads through one what the iteration before
/// wrote; every line is what `NumPy` 2.5 prints for the same program.
#[test]
fn transposes_of_three_dimensions_are_numpys() {
    build_runtime();
    let directory = package("transposes", &[("main.byn", PROGRAM)]).unwrap();
    for mode in [&["run"][..], &["run", "--release"][..]] {
        let ran = Command::new(BARYON)
            .args(mode)
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert_eq!(stderr(&ran), "", "{mode:?}");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), NUMPY, "{mode:?}");
    }
}

/// The program of [`transposes_of_three_dimensions_are_numpys`].
const PROGRAM: &str = "\
LAST: Final = -1


def first(c: Array[f64, 3]) -> f64:
    return c[1, 0, 0]


def fill(c: InOut[Array[f64, 3]]):
    c[0, 1, 0] = 99.0


def follow(c: InOut[Array[f64, 3]], n: int):
    for i in range(1, n):
        c[i, 3, 2] = c[i, 3, 2] + c.transpose(1, 2, 0)[3, 2, i - 1]


def main():
    c = Array.arange(24.0).reshape(2, 3, 4).copy()
    print(c.T.shape, c.transpose(1, 2, 0).shape, c.transpose((LAST, 0, -2)).shape)
    print(c.T[1, :, :], c.transpose(1, 2, 0)[2, 3, 1], first(c.T), first(c.transpose(1, 2, 0)))
    c.transpose(2, 0, 1)[3, 1, 2] = 50.0
    fill(c.transpose(1, 2, 0))
    c.T[:, 0, 1] += 1.0
    c.transpose(0, 2, 1)[0, :, 2] = 5.0
    print(c)
    print(c.T.sum(axis=0), c.transpose(1, 0, 2).max(axis=(0, 1)), c[:, 1:, :].T.shape)
    m = Array([[1.0, 2.0], [3.0, 4.0]])
    print(m.transpose(1, 0), m.transpose(0, 1))
    cube = Array.arange(8.0).reshape(2, 2, 2).copy()
    cube[:, :, :] = cube.transpose(1, 2, 0)
    print(cube)
    kept = cube.transpose(2, 0, 1).copy()
    cube.fill(0.0)
    print(kept[1, :, :])
    long = Array.ones((40, 5, 4))
    follow(long, 40)
    print(long[39, 3, 2], long.sum())
";

/// What `NumPy` 2.5 prints for [`PROGRAM`].
const NUMPY: &str = "\
(4, 3, 2) (3, 4, 2) (4, 2, 3)
[[ 1. 13.]
 [ 5. 17.]
 [ 9. 21.]] 23.0 1.0 4.0
[[[ 0. 99.  2.  3.]
  [ 4.  5.  6.  7.]
  [ 5.  5.  5.  5.]]

 [[13. 14. 15. 16.]
  [16. 17. 18. 19.]
  [20. 21. 22. 50.]]]
[[104.  58.]
 [ 22.  70.]
 [ 20. 113.]] [20. 99. 22. 50.] (4, 2, 2)
[[1. 3.]
 [2. 4.]] [[1. 2.]
 [3. 4.]]
[[[0. 4.]
  [1. 5.]]

 [[2. 6.]
  [3. 7.]]]
[[4. 5.]
 [6. 7.]]
40.0 1580.0
";
