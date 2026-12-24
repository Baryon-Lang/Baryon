//! `a.ndim`, `a.flatten()`, `a.transpose()`, `Array.vstack` and `Array.hstack` (roadmap 1.14.30),
//! built and run: each program prints what the same lines print in `NumPy` 2.5.5.

use super::examples::prints;

/// The rank of arrays and views; flattening of views whose elements do not lie side by side, of
/// four dimensions, of `bool`s, of a computed array and of nothing, always a copy; and a
/// transpose by its long name, read, written through and multiplied.
#[test]
fn ranks_flattening_and_transposes_are_numpys() {
    let program = "\
def main() -> None:
    a = Array([[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]])
    print(a.ndim, a[0, :].ndim, Array.zeros((2, 3, 4)).ndim, a.T.ndim)
    print(a.transpose())
    print(a.T.flatten(), a.transpose().shape)
    print(a.flatten(), a[:, ::-2].flatten(), a[1, 1:].flatten(), a[:2, :].flatten())
    b = a.flatten()
    b[0] = 99
    print(a[0, 0], b)
    many = Array.arange(48).reshape(2, 3, 4, 2)[:, ::-1, :, :].flatten()
    print(many)
    print(Array.zeros((0, 3)).flatten(), Array.zeros((3, 0)).flatten().size)
    print((a > 6).flatten().sum(), (a * 2).flatten()[11])
    square = Array([[1, 2], [3, 4]])
    square.transpose()[0, 1] = 50
    print(square, square.transpose() @ square)
";
    let expected = "\
2 1 3 2
[[ 1  5  9]
 [ 2  6 10]
 [ 3  7 11]
 [ 4  8 12]]
[ 1  5  9  2  6 10  3  7 11  4  8 12] (4, 3)
[ 1  2  3  4  5  6  7  8  9 10 11 12] [ 4  2  8  6 12 10] [6 7 8] [1 2 3 4 5 6 7 8]
1 [99  2  3  4  5  6  7  8  9 10 11 12]
[16 17 18 19 20 21 22 23  8  9 10 11 12 13 14 15  0  1  2  3  4  5  6  7
 40 41 42 43 44 45 46 47 32 33 34 35 36 37 38 39 24 25 26 27 28 29 30 31]
[] 0
6 24
[[ 1  2]
 [50  4]] [[2501  202]
 [ 202   20]]
";
    prints("array-shapes-flatten", program, expected).unwrap();
}

/// Arrays above and beside one another, of rank 1, 2 and 3, one array alone, views, and a tuple
/// where a list was needed; the arrays joined are still there afterwards.
#[test]
fn arrays_joined_up_and_across_are_numpys() {
    let program = "\
def main() -> None:
    a = Array([[1, 1], [2, 2]])
    b = Array([[3, 3], [4, 4]])
    print(Array.vstack((a, b)), Array.hstack((a, b)))
    p = Array([1, 2, 3])
    q = Array([4, 5])
    print(Array.vstack((p, p + 1)), Array.hstack((p, q)), Array.vstack([p]), Array.hstack([q]))
    print(Array.concatenate((p, q)), Array.stack((p, p), axis=1), Array.concatenate((a, b), 1))
    print(p, q, a)
    print(Array.hstack((Array.ones((2, 1)), Array.zeros((2, 2)))))
    cube = Array.zeros((1, 2, 2))
    print(Array.vstack((cube, cube, cube)).shape, Array.hstack((cube, cube)).shape)
    print(Array.vstack((a, b[1:, :])), Array.hstack((a[:, 0], b[:, 1])))
";
    let expected = "\
[[1 1]
 [2 2]
 [3 3]
 [4 4]] [[1 1 3 3]
 [2 2 4 4]]
[[1 2 3]
 [2 3 4]] [1 2 3 4 5] [[1 2 3]] [4 5]
[1 2 3 4 5] [[1 1]
 [2 2]
 [3 3]] [[1 1 3 3]
 [2 2 4 4]]
[1 2 3] [4 5] [[1 1]
 [2 2]]
[[1. 0. 0.]
 [1. 0. 0.]]
(3, 2, 2) (1, 4, 2)
[[1 1]
 [2 2]
 [4 4]] [1 2 3 4]
";
    prints("array-shapes-joined", program, expected).unwrap();
}

/// A `Fixed` array's rank and transpose, and those of an array with a unit, which the transpose
/// and the flattened array keep.
#[test]
fn fixed_arrays_and_quantities_have_them_too() {
    let program = "\
import astrobaryon.units as u

Mat = Fixed[f64, (2, 2)]


def main() -> None:
    m = Mat((1.0, 2.0), (3.0, 4.0))
    print(m.ndim, m.transpose())
    d = Array([[1.0, 2.0], [3.0, 4.0]]) * u.m
    print(d.ndim, d.transpose(), d.flatten())
";
    let expected = "\
2 [[1. 3.]
 [2. 4.]]
2 [[1. 3.]
 [2. 4.]] m [1. 2. 3. 4.] m
";
    prints("array-shapes-fixed", program, expected).unwrap();
}
