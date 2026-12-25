//! `linalg.svd`, `svdvals`, `eigh` and `eigvalsh` by divide and conquer (roadmap 3.10.22), on the
//! matrices that are hard for it: of a low rank, with equal or nearly equal values, with values
//! over many powers of ten, made of loose blocks, and near both ends of the type's range.

use super::super::examples::prints;
use std::io;

/// The factors have right angles and give the matrix back to a few roundings for each row, on both
/// sides of the sizes where the functions change their way, in `f64` and `f32`. The values come in
/// falling order, and are bit for bit those found without the vectors, but for the full `u` of a
/// matrix with many more rows than columns, which is not found by way of `qr`.
#[test]
fn hard_matrices_are_decomposed_to_rounding() -> io::Result<()> {
    prints("linalg-divided", HARD, "0\n")
}

/// A NaN or an infinite entry anywhere in the lower triangle makes the first eigenvalue NaN, and at
/// least all others but one, also of a matrix that is large enough to be divided; one above the
/// diagonal is not read.
#[test]
fn entries_that_are_no_numbers_reach_the_eigenvalues() -> io::Result<()> {
    prints("linalg-divided-nan", NO_NUMBERS, "done\n")
}

/// Prints the size and the place of each such entry that leaves too many eigenvalues numbers.
const NO_NUMBERS: &str = r#"
from linalg import LinAlgError, eigh, eigvalsh
from math import inf, isfinite, isnan, nan


def matrix(n: int) -> Array[f64, 2]:
    a = Array.zeros((n, n))
    for i in range(n):
        a[i, i] = f64(i % 7)
        if i > 0:
            a[i, i - 1] = 0.5
            a[i - 1, i] = 0.5
    return a


def spoiled(w: Array[f64, 1]) -> bool:
    return isnan(w[0]) and isnan(w).sum() >= len(w) - 1


def main() -> Raises[None, LinAlgError]:
    for n in [96, 97, 150]:
        for row, column in [(0, 0), (n // 2, 3), (n - 1, n - 2), (n - 1, n - 1)]:
            for value in [nan, inf]:
                a = matrix(n)
                a[row, column] = value
                w, _ = eigh(a)
                if not spoiled(w):
                    print("eigh", n, row, column, value)
        a = matrix(n)
        a[0, n - 1] = nan
        w, v = eigh(a)
        if not (isfinite(w).all() and isfinite(v).all()):
            print("eigh reads above the diagonal", n)
    n = 801
    for row in [0, n - 1]:
        a = matrix(n)
        a[row, row] = nan
        if not spoiled(eigvalsh(a)):
            print("eigvalsh", n, row)
    print("done")
"#;

/// Decomposes every kind of matrix and prints those that are off, then their number.
const HARD: &str = r#"
from linalg import LinAlgError, eigh, eigvalsh, svd, svdvals
from random import Philox

KINDS: Final = 13


def entry(kind: int, i: int, j: int, n: int, chance: f64) -> f64:
    """The entry in row `i` and column `j` of a matrix of this `kind`, not symmetric yet."""
    if kind == 0:
        return chance
    if kind == 1:
        return 1.0
    if kind == 2:
        return f64((i + j) % 2)
    if kind == 3:
        return 0.0
    if kind == 4:
        return 3.0 if i == j else 0.0
    if kind == 5:  # Rows over twelve powers of ten.
        return chance * 10.0 ** (-12.0 * f64(i) / f64(n))
    if kind == 6:
        return 1.0 / f64(i + j + 1)
    if kind == 7:  # Values that agree to thirteen digits.
        return 1.0 + 1e-13 * f64(i) if i == j else 0.0
    if kind == 8:  # Wilkinson's matrix of ten rows again and again, tied by almost nothing.
        if i == j:
            return f64(abs(i % 10 - 5))
        if abs(i - j) == 1:
            return 1.0 if i // 10 == j // 10 else 1e-8
        return 0.0
    if kind == 9:  # Every fourth row empty.
        return 0.0 if i % 4 == 0 else chance
    if kind == 10:
        return chance * 1e-30
    if kind == 11:
        return chance * 1e30
    return 5.0 if i == 3 and j == n // 2 else 0.0


def unit[T: Float](n: int, one: T) -> Array[T, 2]:
    a = Array.zeros((n, n), T)
    for i in range(n):
        a[i, i] = one
    return a


def check_svd[T: Float](a: Array[T, 2], epsilon: T) -> Raises[bool, LinAlgError]:
    m = a.shape[0]
    n = a.shape[1]
    limit = epsilon * T(40 + max(m, n))
    fine = True
    for full in [True, False]:
        u, s, vh = svd(a, full_matrices=full)
        count = len(s)
        alone = svdvals(a)
        for k in range(count):
            fine = fine and s[k] >= 0.0 and (k == 0 or s[k] <= s[k - 1])
            fine = fine and (s[k] == alone[k] or full and abs(s[k] - alone[k]) <= limit * s[0])
        fine = fine and abs(u.T @ u - unit(u.shape[1], limit / limit)).max() <= limit
        fine = fine and abs(vh @ vh.T - unit(vh.shape[0], limit / limit)).max() <= limit
        back = (u[:, :count] * s) @ vh[:count, :]
        fine = fine and abs(back - a).max() <= limit * s[0]
    return fine


def check_eigh[T: Float](a: Array[T, 2], epsilon: T) -> Raises[bool, LinAlgError]:
    n = a.shape[0]
    limit = epsilon * T(40 + n)
    w, v = eigh(a)
    alone = eigvalsh(a)
    size = max(abs(w[0]), abs(w[n - 1]))
    fine = True
    for k in range(n):
        fine = fine and abs(w[k] - alone[k]) <= limit * size
        fine = fine and (k == 0 or w[k] >= w[k - 1] and alone[k] >= alone[k - 1])
    fine = fine and abs(v.T @ v - unit(n, limit / limit)).max() <= limit
    return fine and abs((v * w) @ v.T - a).max() <= limit * size


def main() -> Raises[None, LinAlgError]:
    generator = Philox(29)
    wrong = 0
    shapes = [(20, 20), (21, 21), (97, 97), (150, 150), (90, 24), (24, 90), (31, 30)]
    for m, n in shapes:
        for kind in range(KINDS):
            a = Array([
                [entry(kind, i, j, n, generator.uniform() - 0.5) for j in range(n)]
                for i in range(m)
            ])
            if not check_svd(a, 2.220446049250313e-16):
                print("svd", kind, m, n)
                wrong += 1
            if not check_svd(a.astype(f32), f32(1.1920929e-07)):
                print("svd f32", kind, m, n)
                wrong += 1
            if m != n:
                continue
            b = a + a.T
            if not check_eigh(b, 2.220446049250313e-16):
                print("eigh", kind, n)
                wrong += 1
            if not check_eigh(b.astype(f32), f32(1.1920929e-07)):
                print("eigh f32", kind, n)
                wrong += 1
    # So many rows that the eigenvalues alone are found by dividing too.
    large = Array.zeros((810, 810))
    for i in range(810):
        for j in range(i + 1):
            large[i, j] = generator.uniform() - 0.5
            large[j, i] = large[i, j]
    if not check_eigh(large, 2.220446049250313e-16):
        print("eigh", 810)
        wrong += 1
    print(wrong)
"#;
