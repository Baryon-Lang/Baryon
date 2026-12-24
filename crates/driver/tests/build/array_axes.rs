//! Building `argmax`, `argmin`, `cumsum` and `cumprod` of a matrix or along an axis, the median of
//! a matrix, `Array.column_stack`, and `Array(...)` of arrays or tuples written out (roadmap
//! 1.14.32): the programs run and print what `NumPy` 2.5.5 gives.

use super::examples::prints;
use std::io;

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
