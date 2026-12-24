//! `linalg` on matrices large enough to be factored and solved in halves (roadmap 3.10.16): each
//! size around the ones where the method changes, against the definition of what it computes and
//! against the plain loops, and the entries a function must read, leave alone or refuse.

use super::super::examples::prints;
use std::io;

/// Every size up to `SMALL` gets the factors of `LAPACK`'s plain loops bit for bit, and larger
/// ones the same rows swapped. `inv` and `cholesky` leave a residual of a few roundings
/// at every size, in `f64` and `f32`: `residual` is the largest of `|a @ x - b|` over the
/// largest sum of `|a| @ |x|`, in units of the type's epsilon.
#[test]
fn factors_in_halves_solve_as_the_plain_loops_do() -> io::Result<()> {
    let program = r#"
from linalg import LinAlgError, cholesky, inv, lu_factor
from random import Philox


def plain[T: Float](a: Array[T, 2]) -> tuple[Array[T, 2], Array[int, 1]]:
    lu = a.copy()
    n = a.shape[0]
    piv = Array.zeros(n, int)
    for k in range(n):
        pivot = k
        for i in range(k + 1, n):
            if abs(lu[i, k]) > abs(lu[pivot, k]):
                pivot = i
        piv[k] = pivot
        if pivot != k:
            row = lu[k, :].copy()
            lu[k, :] = lu[pivot, :]
            lu[pivot, :] = row
        for i in range(k + 1, n):
            lu[i, k] /= lu[k, k]
            for j in range(k + 1, n):
                lu[i, j] -= lu[i, k] * lu[k, j]
    return lu, piv


def residual[T: Float](a: Array[T, 2], x: Array[T, 2], b: Array[T, 2], epsilon: T) -> T:
    size = (abs(a) @ abs(x)).max()
    return abs(a @ x - b).max() / (size * epsilon)


def check[T: Float](a: Array[T, 2], epsilon: T) -> Raises[bool, LinAlgError]:
    n = a.shape[0]
    lu, piv = lu_factor(a)
    expected, swaps = plain(a)
    fine = (piv == swaps).all() and (n > 160 or (lu == expected).all())
    identity = Array.zeros((n, n), T)
    for i in range(n):
        identity[i, i] = 1.0
    fine = fine and residual(a, inv(a), identity, epsilon) < 8.0
    symmetric = a @ a.T + identity
    l = cholesky(symmetric)
    for i in range(n):
        for j in range(i + 1, n):
            fine = fine and l[i, j] == 0.0
    return fine and residual(l, l.T, symmetric, epsilon) < 8.0


def main() -> Raises[None, LinAlgError]:
    generator = Philox(31)
    wrong = 0
    for n in [1, 2, 3, 15, 16, 17, 31, 33, 64, 100, 159, 160, 161, 162, 200, 257, 321]:
        a = Array.zeros((n, n))
        for i in range(n):
            for j in range(n):
                a[i, j] = generator.uniform() - 0.5
        if not check(a, 2.220446049250313e-16):
            print("f64", n)
            wrong += 1
        if not check(a.astype(f32), f32(1.1920929e-07)):
            print("f32", n)
            wrong += 1
    print(wrong)
"#;
    prints("linalg-halves", program, "0\n")
}

/// What large matrices share with small ones: views and transposed matrices give the bits of
/// their copies, each column of a matrix of right-hand sides those it gets beside others,
/// `cholesky` never reads above the diagonal, a zero or negative pivot near the end is found,
/// and a NaN reaches the result.
#[test]
fn large_matrices_keep_the_rules_of_small_ones() -> io::Result<()> {
    let program = r#"
from math import nan
from linalg import LinAlgError, cholesky, det, inv, lu_factor, lu_solve, solve
from random import Philox


def refusal(a: Array[f64, 2], symmetric: bool) -> str:
    try:
        result = cholesky(a) if symmetric else inv(a)
    except LinAlgError as error:
        return error.message
    return f"{result.shape[0]} rows"


def main() -> Raises[None, LinAlgError]:
    n = 190
    generator = Philox(7)
    wide = Array.zeros((2 * n, 2 * n))
    for i in range(2 * n):
        for j in range(2 * n):
            wide[i, j] = generator.uniform() - 0.5
    a = wide[::2, 1::2].copy()
    b = wide[:n, :40].copy()
    x = solve(a, b)
    print((solve(wide[::2, 1::2], wide[:n, :40]) == x).all())
    print((inv(a.T) == inv(a.T.copy())).all())
    lu, piv = lu_factor(a)
    print((lu_solve(lu, piv, b) == x).all(), (solve(a, b[:, 7:9]) == x[:, 7:9]).all())
    print(abs(solve(a, b[:, 7]) - x[:, 7]).max() < 1e-12)
    print(solve(a, b[:, :0]).shape)

    singular = a.copy()
    singular[180, :] = 0.0
    print(refusal(singular, False), det(singular))

    positive = a @ a.T
    l = cholesky(positive)
    lower = positive.copy()
    for i in range(n):
        for j in range(i + 1, n):
            lower[i, j] = nan
    print((cholesky(lower) == l).all())
    lower[185, 185] = -1.0
    print(refusal(lower, True))
    lower[185, 185] = nan
    print(refusal(lower, True))

    a[3, 5] = nan
    lost = inv(a)
    print((lost != lost).any())
"#;
    let expected = "True\nTrue\nTrue True\nTrue\n(190, 0)\nSingular matrix 0.0\nTrue\n\
                    Matrix is not positive definite\nMatrix is not positive definite\nTrue\n";
    prints("linalg-large-rules", program, expected)
}
