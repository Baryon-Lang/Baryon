//! `matrix @ vector` and `vector @ matrix`, whose rows the runtime reads several together and
//! the cores share when the matrix is large (roadmap 3.10.23, 3.10.44 and 3.10.47), beside the
//! products added one at a time.

use super::examples::prints;
use std::io;

/// Every entry has the bits of the plain loops for every remainder of eight rows, on either side of
/// each size at which the way to work it out changes, for `f64` and `f32`, for views, and with
/// infinities, NaN and zeros below zero.
#[test]
fn both_sides_have_the_bits_of_the_loops() -> io::Result<()> {
    let program = "\
from math import inf, nan
from random import Philox


def filled[T: Float](rows: int, columns: int, like: T) -> Array[T, 2]:
    rng = Philox(rows * 1000 + columns)
    a = Array.zeros((rows, columns), T)
    for i in range(rows):
        for j in range(columns):
            a[i, j] = (T(rng.uniform()) - T(0.5)) * T(1e6)
            if rng.uniform() < 0.01:
                a[i, j] = T(-0.0)
    return a


def differs[T: Float](one: T, other: T) -> bool:
    if one != one or other != other:
        return one == one or other == other
    return one != other or T(1.0) / one != T(1.0) / other


def wrong[T: Float](a: Array[T, 2], x: Array[T, 1], y: Array[T, 1]) -> int:
    \"\"\"How many entries of `a @ x` and of `y @ a` are not those of the loops.\"\"\"
    count = 0
    right = a @ x
    left = y @ a
    count += abs(len(right) - len(y)) + abs(len(left) - len(x))
    for i in range(len(y)):
        total = T(0.0)
        for j in range(len(x)):
            total += a[i, j] * x[j]
        count += int(differs(right[i], total))
    sums = Array.zeros(len(x), T)
    for i in range(len(y)):
        for j in range(len(x)):
            sums[j] += y[i] * a[i, j]
    for j in range(len(x)):
        count += int(differs(left[j], sums[j]))
    return count


def check[T: Float](rows: int, columns: int, like: T) -> int:
    a = filled(rows, columns, like)
    x = filled(columns, 2, like)
    y = filled(rows, 2, like)
    return wrong(a, x[:, 0], y[:, 1]) + wrong(a[::-1, 1:], x[1:, 1], y[:, 0])


def main():
    count = 0
    for rows in range(1, 20):
        for columns in [1, 2, 5, 8, 13, 40]:
            count += check(rows, columns, 1.0) + check(rows, columns, f32(1.0))
    print(count, end=\" \")
    for shape in [
        (15, 40000), (16, 13000), (17, 40000), (31, 9000), (32, 9000), (39, 9001), (361, 363),
        (363, 363), (447, 448), (450, 450), (707, 708), (1002, 1001),
        (40000, 15), (40001, 17), (200, 3001), (3003, 256), (3003, 257),
    ]:
        print(check(shape[0], shape[1], 1.0), check(shape[0], shape[1], f32(1.0)), end=\" \")
    a = filled(1003, 1005, 1.0)
    a[1002, 57] = inf
    a[450, 58] = nan
    a[7, 59] = -inf
    a[8, 59] = inf
    x = Array.ones(1005)
    print(wrong(a, x, Array.ones(1003)), end=\" \")
    count = 0
    for k in prange(6):
        count += check(701 + k, 803, 1.0)
    print(count)
";
    let zeros = ["0"; 37].join(" ");
    prints("matrix-vector-both-sides", program, &format!("{zeros}\n"))
}
