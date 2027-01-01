//! Linear algebra whose loops go along the rows of a matrix (roadmap 3.10.43), with the digits it had
//! when they went down the columns: one right side beside a matrix of them, the eigenvalues of a
//! matrix that need not be symmetric, and least squares without negative values.

use super::examples::prints;
use std::io;

/// One right side gives the digits that the same column has among three, below and above the 16
/// rows from which the triangles are solved in halves: for every triangle of `solve_triangular`,
/// and for `cho_solve`, `lu_solve` and `solve`.
#[test]
fn one_right_side_has_the_digits_of_a_column() -> io::Result<()> {
    let program = "\
from linalg import LinAlgError, cho_factor, cho_solve, lu_factor, lu_solve, solve, solve_triangular
from random import Philox


def filled(rows: int, columns: int) -> Array[f64, 2]:
    rng = Philox(rows * 1000 + columns)
    a = Array.zeros((rows, columns))
    for i in range(rows):
        for j in range(columns):
            a[i, j] = rng.uniform() - 0.5
        if i < columns:
            a[i, i] += rng.uniform() + 2.0
    return a


def differ(one: Array[f64, 1], other: Array[f64, 1]) -> int:
    count = abs(len(one) - len(other))
    for i in range(len(one)):
        count += int(one[i] != other[i])
    return count


def solves(n: int) -> Raises[int, LinAlgError]:
    \"\"\"How many numbers of a right side alone are not those of a column among three.\"\"\"
    a = filled(n, n)
    b = filled(n, 3)
    count = 0
    for trans in [0, 1]:
        for lower in [False, True]:
            for unit in [False, True]:
                one = solve_triangular(a, b[:, 1], trans=trans, lower=lower, unit_diagonal=unit)
                all = solve_triangular(a, b, trans=trans, lower=lower, unit_diagonal=unit)
                count += differ(one, all[:, 1])
    lu, piv = lu_factor(a)
    count += differ(lu_solve(lu, piv, b[:, 1]), lu_solve(lu, piv, b)[:, 1])
    count += differ(lu_solve(lu, piv, b[:, 1]), lu_solve(lu, piv, b[:, 1:2])[:, 0])
    count += differ(solve(a, b[:, 1]), solve(a, b)[:, 1])
    square = a @ a.T
    for lower in [False, True]:
        c = cho_factor(square, lower=lower)
        count += differ(cho_solve(c, b[:, 1]), cho_solve(c, b)[:, 1])
    return count


def main() -> Raises[None, LinAlgError]:
    for n in [1, 2, 5, 16, 17, 32, 33, 100]:
        print(solves(n), end=\" \")
";
    prints("linear-solves-one-side", program, "0 0 0 0 0 0 0 0 ")
}

/// `eigvals` gives the digits of `eig`, below and above the 40 rows from which a sweep goes window
/// by window and for short columns of zeros and ones; the vectors fit, and a mix of all digits is
/// what it was. So it is for `nnls`, whose columns also leave again.
#[test]
fn eigenvalues_and_nnls_keep_their_digits() -> io::Result<()> {
    let program = "\
from linalg import LinAlgError, eig, eigvals
from optimize import nnls
from random import Philox


def filled(rows: int, columns: int) -> Array[f64, 2]:
    rng = Philox(rows * 1000 + columns)
    a = Array.zeros((rows, columns))
    for i in range(rows):
        for j in range(columns):
            a[i, j] = rng.uniform() - 0.5
        if i < columns:
            a[i, i] += rng.uniform() + 2.0
    return a


def mixed(values: Array[f64, 1]) -> f64:
    \"\"\"One number that changes when a digit of any of `values` does.\"\"\"
    total = 0.0
    for value in values:
        total = 0.999 * total + value
    return total


def main() -> Raises[None, LinAlgError | RuntimeError]:
    for n in [3, 40, 41, 97, 150]:
        a = filled(n, n)
        if n == 97:
            for i in range(n):
                for j in range(n):
                    a[i, j] = f64((i + j) % 2)
        w, v = eig(a)
        alone = eigvals(a)
        count = 0
        worst = 0.0
        for j in range(n):
            count += int(w[j] != alone[j])
            for i in range(n):
                total = complex(0.0, 0.0)
                for k in range(n):
                    total += a[i, k] * v[k, j]
                worst = max(worst, abs(total - w[j] * v[i, j]))
        print(n, count, worst < 1e-13 * f64(n), repr(mixed(w.real) + mixed(v.imag.flatten())))
    for n in [1, 4, 30, 60]:
        x, residual = nnls(filled(2 * n, n) @ filled(n, n), filled(2 * n, 1)[:, 0])
        print(n, repr(mixed(x)), repr(residual))
";
    let expected = "\
3 0 True 6.77586937647264
40 0 True 97.94425045677697
41 0 True 102.65310659324129
97 0 True -0.044152381099826825
150 0 True 343.54424625136585
1 0.6186266325254329 8.673617379884035e-19
4 0.452125057489142 1.6135782749266663
30 0.9710319713185284 2.1881348618823284
60 1.1443512042069854 3.7608074291521674
";
    prints("linear-solves-digits", program, expected)
}

/// A complex matrix has the factors and the swaps of the plain loops, to the sign of each zero,
/// below and above the 12 rows from which its rows are taken four together (roadmap 3.10.45), and
/// one without an inverse is refused on both sides.
#[test]
fn complex_factors_have_the_digits_of_the_plain_loops() -> io::Result<()> {
    let program = "\
from linalg import LinAlgError, lu_factor, solve
from random import Philox


def plain_lu(a: Array[complex128, 2]) -> tuple[Array[complex128, 2], list[int]]:
    \"\"\"One row at a time, with the largest `|re| + |im|` of a column as its pivot.\"\"\"
    lu = a.copy()
    n = lu.shape[0]
    swaps: list[int] = []
    for k in range(n):
        pivot = k
        for i in range(k + 1, n):
            size = abs(lu[i, k].real) + abs(lu[i, k].imag)
            if size > abs(lu[pivot, k].real) + abs(lu[pivot, k].imag):
                pivot = i
        swaps.append(pivot)
        for j in range(n):
            value = lu[k, j]
            lu[k, j] = lu[pivot, j]
            lu[pivot, j] = value
        for i in range(k + 1, n):
            lu[i, k] = lu[i, k] / lu[k, k]
            for j in range(k + 1, n):
                lu[i, j] -= lu[i, k] * lu[k, j]
    return lu, swaps


def main() -> Raises[None, LinAlgError]:
    count = 0
    for n in [1, 2, 11, 12, 13, 14, 15, 16, 17, 33, 60]:
        rng = Philox(n)
        a = Array.zeros((n, n), complex128)
        for i in range(n):
            for j in range(n):
                if rng.uniform() < 0.9:
                    a[i, j] = complex(rng.uniform() - 0.5, rng.uniform() - 0.5)
        lu, piv = lu_factor(a)
        plain, swaps = plain_lu(a)
        for i in range(n):
            count += int(piv[i] != swaps[i])
            for j in range(n):
                count += int(repr(lu[i, j]) != repr(plain[i, j]))
    print(count)
    for n in [5, 20]:
        a = Array.zeros((n, n), complex128)
        for i in range(n - 1):
            a[i, i] = 1j
        try:
            solve(a, Array.zeros(n, complex128))
        except LinAlgError as error:
            print(n, error)
";
    prints(
        "complex-factors",
        program,
        "0\n5 Singular matrix\n20 Singular matrix\n",
    )
}
