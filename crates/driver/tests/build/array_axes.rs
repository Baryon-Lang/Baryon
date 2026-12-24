//! Building `cumsum` and `cumprod` of a matrix or along an axis, the median of
//! a matrix, `Array.column_stack`, and `Array(...)` of arrays or tuples written out (roadmap
//! 1.14.32): the programs run and print what `NumPy` 2.5.5 gives.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// The positions and running totals of a matrix, whole and along each axis, as `NumPy` 2.5.5
/// gives them; a NaN is the largest and the smallest.
#[test]
fn argmax_and_running_sums_take_an_axis() -> io::Result<()> {
    let program = "\
from math import nan


def main() -> None:
    m = Array([[3, 1, 2], [0, 5, 4]])
    print(m.argmax(), m.argmin())
    print(m.argmax(axis=0), m.argmax(axis=1), m.argmin(axis=0), m.argmin(-1))
    print(m.cumsum(axis=0))
    print(m.cumsum(axis=1))
    print(m.cumprod(axis=1))
    print(m.cumsum(), m.cumprod())
    print(m.T.cumsum(axis=0))
    gaps = Array([[1.0, nan], [2.0, 3.0]])
    print(gaps.argmax(axis=0), gaps.argmin(axis=1), gaps.argmax())
    v = Array([3.0, 1.0])
    print(v.argmax(axis=0), v.cumsum(axis=0), v.cumprod(axis=-1))
    print(m.astype(complex128).cumsum(axis=1)[1, 2])
";
    let expected = "\
4 3
[0 1 1] [0 1] [1 0 0] [1 0]
[[3 1 2]
 [3 6 6]]
[[3 4 6]
 [0 5 9]]
[[3 3 6]
 [0 0 0]]
[ 3  4  6  6 11 15] [3 3 6 0 0 0]
[[3 0]
 [4 5]
 [6 9]]
[1 0] [1 0] 1
0 [3. 4.] [3. 3.]
(9+0j)
";
    prints("argmax_and_running_sums_take_an_axis", program, expected)
}

/// The running totals of three dimensions, whole and along each axis, of a view and of arrays
/// with no elements, as `NumPy` 2.5.5 gives them (roadmap 1.14.41).
#[test]
fn running_sums_take_three_dimensions() -> io::Result<()> {
    let program = "\
def main() -> None:
    c = Array([[[1, 2, 3], [4, 5, 6]], [[2, 0, 1], [1, 1, 2]]])
    print(c.cumsum(axis=0))
    print(c.cumsum(axis=1))
    print(c.cumsum(axis=2))
    print(c.cumprod(axis=0)[1, :, :], c.cumprod(axis=1)[:, 1, :], c.cumprod(axis=-1)[:, :, 2])
    print(c.cumsum(), c.cumprod())
    print(c[::-1, :, 1:].cumsum(axis=-3))
    print(Array.zeros((0, 2, 3)).cumsum(axis=1).shape, Array.zeros((2, 0, 3)).cumsum().shape)
";
    let expected = "\
[[[1 2 3]
  [4 5 6]]

 [[3 2 4]
  [5 6 8]]]
[[[1 2 3]
  [5 7 9]]

 [[2 0 1]
  [3 1 3]]]
[[[ 1  3  6]
  [ 4  9 15]]

 [[ 2  2  3]
  [ 1  2  4]]]
[[ 2  0  3]
 [ 4  5 12]] [[ 4 10 18]
 [ 2  0  2]] [[  6 120]
 [  0   2]]
[ 1  3  6 10 15 21 23 23 24 25 26 28] [   1    2    6   24  120  720 1440    0    0    0    0    0]
[[[0 1]
  [1 2]]

 [[2 4]
  [6 8]]]
(0, 2, 3) (0,)
";
    prints("running_sums_take_three_dimensions", program, expected)
}

/// An axis three dimensions do not have, computed while the program runs, panics with `NumPy`'s
/// message.
#[test]
fn an_axis_past_three_dimensions_panics() -> io::Result<()> {
    let program = "\
def main() -> None:
    c = Array.zeros((2, 2, 2))
    print(c.cumsum(axis=len(c) + 1))
";
    let directory = package("axis-past-three", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(ran.status.code(), Some(101));
    let report = panic_report(&ran);
    assert!(
        report.contains("axis 3 is out of bounds for array of dimension 3"),
        "{report}"
    );
    Ok(())
}

/// The median of a whole matrix and along each axis, as `numpy.median` gives it.
#[test]
fn a_median_takes_a_matrix() -> io::Result<()> {
    let program = "\
from math import nan

from stats import median


def main() -> None:
    m = Array([[3.0, 1.0, 2.0], [0.0, 5.0, 4.0]])
    print(median(m))
    print(median(m, axis=0), median(m, axis=1), median(m, -1))
    m[0, 0] = nan
    print(median(m), median(m, axis=0))
    print(median(m[:, 1:]))
";
    let expected = "\
2.5
[1.5 3.  3. ] [2. 4.] [2. 4.]
nan [nan  3.  3.]
3.0
";
    prints("a_median_takes_a_matrix", program, expected)
}

/// `Array((a, b))` stacks arrays, which stay usable, `column_stack` puts them side by side, and
/// tuples are read as lists.
#[test]
fn arrays_and_tuples_make_an_array() -> io::Result<()> {
    let program = "\
def main() -> None:
    a = Array([1.0, 2.0])
    b = Array([3.0, 4.0])
    print(Array((a, b)))
    print(Array([a, b * 2.0, a + b]).shape)
    print(Array.column_stack((a, b)))
    pair = Array.stack([a, b])
    print(Array.column_stack((pair, pair)))
    print(Array((pair, pair)).shape, a, b)
    print(Array((2, 3, 4)))
    print(Array([(1.5, 2, 3), (4, 5, 6)]))
    row = [1, 2]
    print(Array((row, (3, 4))))
    print(Array((\"a\", \"bc\")))
    print(Array((1.0, None)))
";
    let expected = "\
[[1. 2.]
 [3. 4.]]
(3, 2)
[[1. 3.]
 [2. 4.]]
[[1. 2. 1. 2.]
 [3. 4. 3. 4.]]
(2, 2, 2) [1. 2.] [3. 4.]
[2 3 4]
[[1.5 2.  3. ]
 [4.  5.  6. ]]
[[1 2]
 [3 4]]
['a' 'bc']
[1.0 None]
";
    prints("arrays_and_tuples_make_an_array", program, expected)
}
