//! The code that the notes for the lines of `NumPy`'s quickstart show (roadmap 1.14.36), built and
//! run, so that no error tells its reader to write something that does not compile.

use super::examples::prints;
use std::io;

/// What the notes for the lines of `NumPy`'s quickstart show, one after another, on arrays
/// whose results are `NumPy` 2.5's.
#[test]
fn the_notes_for_the_quickstart_show_code_that_runs() -> io::Result<()> {
    let program = "\
from math import cos, exp, sin


def main() -> Raises[None, OSError | ValueError]:
    a = Array([[0, 1, 2], [3, 4, 5]])
    i = Array([0, 1])
    j = Array([2, 1])
    print(a[i], a.T[j].T, Array([a[r, c] for r, c in zip(i, j)]), a[i][:, 2])
    keep = Array([True, True])
    print(Array([a[r, c] for r, c in zip(keep.nonzero()[0], j)]))
    table = Array([[1, 0], [0, 1]])
    print(j[table.flatten()].copy().reshape(2, 2), a[table.flatten()].copy().reshape(2, 2, 3))
    cube = Array.zeros((2, 3, 4))
    print(cube[1, :, :].shape, cube[:, :, 2].shape, Array([[10 * i + j for j in range(4)] for i in range(5)]))
    b = Array.arange(12)
    d = b.reshape(2, 6).copy()
    print(b[:, None].shape, b[:, None] + b[None, :3], d.shape)
    z = Array([1.0, 2.0]) * 1j
    print(exp(z.real) * (cos(z.imag) + sin(z.imag) * 1j))
    print(a.copy().reshape(3, 2))
    print((a + a).T[j].T, (a + a)[i][:, 1:3], Array([1.0, 2.0]).astype(f32))
    for r, c in zip(i, j):
        a[r, c] += 7
    for c in j:
        a[:, c] *= 2
    for r in i:
        a[r, 1:3] += 1
    for r in keep.nonzero()[0]:
        a[r, 0] = 50
    print(a)
    for k in table.flatten():
        a[k, :] = 3
        b[k] = 9
    print(a, b[:3])
";
    let expected = "\
[[0 1 2]
 [3 4 5]] [[2 1]
 [5 4]] [2 4] [2 5]
[2 4]
[[1 2]
 [2 1]] [[[3 4 5]
  [0 1 2]]

 [[0 1 2]
  [3 4 5]]]
(3, 4) (2, 3) [[ 0  1  2  3]
 [10 11 12 13]
 [20 21 22 23]
 [30 31 32 33]
 [40 41 42 43]]
(12, 1) [[ 0  1  2]
 [ 1  2  3]
 [ 2  3  4]
 [ 3  4  5]
 [ 4  5  6]
 [ 5  6  7]
 [ 6  7  8]
 [ 7  8  9]
 [ 8  9 10]
 [ 9 10 11]
 [10 11 12]
 [11 12 13]] (2, 6)
[ 0.54030231+0.84147098j -0.41614684+0.90929743j]
[[0 1]
 [2 3]
 [4 5]]
[[ 4  2]
 [10  8]] [[ 2  4]
 [ 8 10]] [1. 2.]
[[50  3 19]
 [50 23 11]]
[[3 3 3]
 [3 3 3]] [9 9 2]
";
    prints(
        "the_notes_for_the_quickstart_show_code_that_runs",
        program,
        expected,
    )
}

/// What the notes for `NumPy`'s names without their import, and for `ravel`, `mgrid` and `unpack`,
/// show (roadmap 1.14.46).
#[test]
fn the_notes_for_borrowed_prefixes_show_code_that_runs() -> io::Result<()> {
    let program = "\
import linalg
from math import isnan, nan, pi
from stats import median


def row(a: Array[f64, 2]) -> Array[f64, 1]:
    return a.flatten()


def main() -> Raises[None, OSError | ValueError]:
    a = Array([[3.0, 4.0], [1.0, nan]])
    print(isnan(a), 2.0 * pi, median(Array([1.0, 5.0, 2.0])), linalg.norm(Array([3.0, 4.0])))
    print(row(a), a[:, 0].sum())
    rows, columns = Array.indices((2, 3))
    y = Array.arange(2)
    x = Array.arange(3)
    print(rows, columns, y[:, None] + x[None, :])
    print(Array.concatenate([y, x]), Array.column_stack([y, y]))
    Array.savetxt(\"table.txt\", Array([[1.0, 2.0], [3.0, 4.0]]))
    data = Array.loadtxt(\"table.txt\")
    z = data[:, 0].copy()
    print(z)
";
    let expected = "\
[[False False]
 [False  True]] 6.283185307179586 2.0 5.0
[ 3.  4.  1. nan] 4.0
[[0 0 0]
 [1 1 1]] [[0 1 2]
 [0 1 2]] [[0 1 2]
 [1 2 3]]
[0 1 0 1 2] [[0 0]
 [1 1]]
[1. 3.]
";
    prints(
        "the_notes_for_borrowed_prefixes_show_code_that_runs",
        program,
        expected,
    )
}
