//! `eig` and `eigvals` of large matrices, by the QR iteration with many shifts in a sweep and early
//! deflation (roadmap 3.10.48). Each kind of matrix takes another way through it.

use super::prints;

/// Of each kind, whether every entry of a v − v w is within rounding of `a`'s size, whether every
/// eigenvector is 1 long, whether the eigenvalues add up to the diagonal's sum, and how many
/// eigenvalues `eigvals` gives with another bit than `eig`. Then, in `f32`, the lengths and the sum.
/// Equal eigenvalues, kind 6, divide the rounding by their own, so one digit more goes there.
#[test]
fn large_matrices_of_every_kind() {
    let program = "\
from linalg import LinAlgError, eig, eigvals
from math import sqrt
from random import Philox


def matrix(kind: int, n: int) -> Array[f64, 2]:
    rng = Philox(kind)
    a = Array.zeros((n, n), f64)
    for i in range(n):
        for j in range(n):
            r = rng.uniform() - 0.5
            if kind == 0:  # eigenvalues all over a disk
                a[i, j] = r
            elif kind == 1:  # real eigenvalues, for a matrix is symmetric but for rounding
                a[i, j] = a[j, i] * (1.0 + 1e-15 * r) if j < i else r
            elif kind == 2:  # a companion matrix
                a[i, j] = r if i == 0 else float(i == j + 1)
            elif kind == 3:  # a circle: no sweep with its own shifts, all 0, changes it
                a[i, j] = float(i == (j + 1) % n)
            elif kind == 4:  # entries over fifteen powers of ten
                a[i, j] = r * 10.0 ** (-7.5 * float(i + j) / float(n))
            elif kind == 5:  # rows that repeat, and so eigenvalues near 0 alone
                a[i, j] = r if i < 7 else a[i - 7, j]
            elif kind == 6:  # pairs of complex eigenvalues that are all the same
                block = 2.0 if j == i + 1 and i % 2 == 0 else 0.0
                block = -2.0 if i == j + 1 and j % 2 == 0 else block
                a[i, j] = 1.0 if i == j else (r if j > i + 1 else block)
    return a


def main() -> Raises[None, LinAlgError]:
    n = 401
    for kind in range(7):
        a = matrix(kind, n)
        w, v = eig(a)
        real = Array.zeros((n, n), f64)
        imaginary = Array.zeros((n, n), f64)
        for i in range(n):
            for j in range(n):
                real[i, j] = v[i, j].real
                imaginary[i, j] = v[i, j].imag
        first = a @ real
        second = a @ imaginary
        size = sqrt((a * a).sum())
        good = True
        limit = (1e-13 if kind == 6 else 1e-14) * size
        long = True
        total = 0.0
        for j in range(n):
            x = w[j].real
            y = w[j].imag
            length = 0.0
            for i in range(n):
                good = good and abs(first[i, j] - x * real[i, j] + y * imaginary[i, j]) < limit
                good = good and abs(second[i, j] - x * imaginary[i, j] - y * real[i, j]) < limit
                length += real[i, j] ** 2 + imaginary[i, j] ** 2
            long = long and abs(length - 1.0) < 1e-12
            total += x - a[j, j]
        alone = eigvals(a)
        other = sum([int(alone[i] != w[i]) for i in range(n)])
        print(kind, good, long, abs(total) < 1e-12 * size, other, end=\" \")
        values, vectors = eig(a.astype(f32))
        long = True
        total = 0.0
        for j in range(n):
            length = sum([float(abs(vectors[i, j])) ** 2.0 for i in range(n)])
            long = long and abs(length - 1.0) < 1e-5
            total += float(values[j].real) - a[j, j]
        print(long, abs(total) < 1e-4 * size)
";
    let expected = "\
0 True True True 0 True True
1 True True True 0 True True
2 True True True 0 True True
3 True True True 0 True True
4 True True True 0 True True
5 True True True 0 True True
6 True True True 0 True True
";
    prints("linalg-many-shifts", program, expected).unwrap();
}
