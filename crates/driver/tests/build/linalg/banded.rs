//! `linalg.solve_banded`, `eigh_tridiagonal` and `eigh(a, b)` (roadmap 3.10.20): the program of the
//! reference page, against what `SciPy` 1.18.1 prints for the same calls; and residuals against full
//! matrices for every small number of diagonals and around the sizes where the method changes.

use super::super::examples::prints;
use std::io;

/// The program of `docs/reference/banded-matrices.md` prints what the page says, `SciPy`'s numbers.
#[test]
fn the_reference_program_prints_scipys_numbers() -> io::Result<()> {
    let page = include_str!("../../../../../docs/reference/banded-matrices.md");
    let mut blocks = page.split("```");
    let program = blocks
        .nth(1)
        .and_then(|block| block.strip_prefix("python\n"));
    let expected = blocks.nth(1).and_then(|block| block.strip_prefix("text\n"));
    prints(
        "banded_reference",
        program.unwrap_or_default(),
        expected.unwrap_or("the page has no output"),
    )
}

/// Every count of diagonals up to three on each side and every size up to 29 gives what `solve`
/// gives for the full matrix, for one and two right-hand sides, real and complex; `f32` agrees to
/// its own digits. A singular matrix raises, whether it has three diagonals or more, and none needs
/// entries.
#[test]
fn banded_systems_are_solved_as_full_ones() -> io::Result<()> {
    let program = r"
from linalg import LinAlgError, solve, solve_banded
from random import Philox


def departure(l: int, u: int, n: int, generator: InOut[Philox]) -> Raises[f64, LinAlgError]:
    ab = Array.zeros((l + u + 1, n))
    a = Array.zeros((n, n))
    b = Array.zeros((n, 2))
    for i in range(l + u + 1):
        for j in range(n):
            ab[i, j] = generator.uniform() - 0.5
            row = j + i - u
            if 0 <= row and row < n:
                a[row, j] = ab[i, j]
    for i in range(n):
        for k in range(2):
            b[i, k] = generator.uniform()
    full = solve(a, b)
    size = abs(full).max()
    several = solve_banded((l, u), ab, b)
    single = solve_banded((l, u), ab, b[:, 0])
    turned = ab.astype(complex128) * 1j
    complex_several = solve_banded((l, u), turned, b.astype(complex128) * 1j)
    complex_single = solve_banded((l, u), turned, b[:, 0].astype(complex128) * 1j)
    worst = max(abs(several - full).max(), abs(single - full[:, 0]).max())
    worst = max(worst, abs(complex_several.real - full).max(), abs(complex_several.imag).max())
    worst = max(worst, abs(complex_single.real - full[:, 0]).max(), abs(complex_single.imag).max())
    return worst / size


def main() -> Raises[None, LinAlgError]:
    generator = Philox(3)
    worst = 0.0
    for l in range(4):
        for u in range(4):
            for n in range(1, 30):
                worst = max(worst, departure(l, u, n, generator))
    print(worst < 1e-12)

    ab = Array([[0.0, 1.0, 1.0], [4.0, 4.0, 4.0], [1.0, 1.0, 0.0]])
    ones = solve_banded((1, 1), ab.astype(f32), Array([5.0, 6.0, 5.0]).astype(f32))
    print(abs(ones - 1.0).max() < 1e-6)
    print(solve_banded((1, 1), Array.zeros((3, 0)), Array.zeros(0)).shape)
    for l in range(3):
        try:
            print(solve_banded((l, 1), Array.zeros((l + 2, 4)), Array.zeros(4)))
        except LinAlgError as error:
            print(error.message)
";
    prints(
        "banded_systems",
        program,
        "True\nTrue\n(0,)\nSingular matrix\nSingular matrix\nSingular matrix\n",
    )
}

/// Residuals and orthogonality stay within a few roundings: for random matrices around 64 rows,
/// where a few vectors start to be found one by one, some of them in separate pieces; for matrices
/// with equal and nearly equal eigenvalues, zero ones and entries near the ends of the range of
/// `f64`; and for the generalized problem, whose vectors are orthogonal in the measure of `b`.
#[test]
fn three_diagonals_and_two_matrices_give_eigenvectors() -> io::Result<()> {
    prints(
        "three_diagonals",
        THREE_DIAGONALS,
        "[1. 3.]\n[1. 3.]\nMatrix is not positive definite\n",
    )
}

/// Checks each matrix and prints the name and size of those that are off, then a few results.
const THREE_DIAGONALS: &str = r#"
from linalg import LinAlgError, eigh, eigh_tridiagonal, eigvalsh, eigvalsh_tridiagonal
from math import isnan, nan
from random import Philox


def unit(n: int) -> Array[f64, 2]:
    a = Array.zeros((n, n))
    for i in range(n):
        a[i, i] = 1.0
    return a


def largest(a: Array[f64, 2]) -> f64:
    return abs(a).max() if a.size > 0 else 0.0


def right(
    d: Array[f64, 1], e: Array[f64, 1], w: Array[f64, 1], v: Array[f64, 2],
) -> bool:
    """Whether the columns of `v` are orthonormal eigenvectors of `w`, which ascends."""
    n = len(d)
    size = max(abs(d).max(), abs(e).max() if n > 1 else 0.0)
    residual = 0.0
    for k in range(len(w)):
        if k > 0 and w[k] < w[k - 1]:
            return False
        for i in range(n):
            total = (d[i] - w[k]) * v[i, k]
            if i > 0:
                total += e[i - 1] * v[i - 1, k]
            if i + 1 < n:
                total += e[i] * v[i + 1, k]
            residual = max(residual, abs(total))
    return residual <= 1e-14 * size and largest(v.T @ v - unit(len(w))) < 1e-14


def check(name: str, d: Array[f64, 1], e: Array[f64, 1]) -> Raises[None, LinAlgError]:
    n = len(d)
    w, v = eigh_tridiagonal(d, e)
    fine = right(d, e, w, v) and (eigvalsh_tridiagonal(d, e) == w).all()
    # The largest share of the vectors that is found one by one.
    few_in = 33 if n > 128 else 9
    first = n // 3
    last = first + max(n // few_in, 1) - 1
    few, vectors = eigh_tridiagonal(d, e, select="i", select_range=(first, last))
    fine = fine and len(few) == last - first + 1 and right(d, e, few, vectors)
    fine = fine and abs(few - w[first:last + 1]).max() <= 1e-14 * max(abs(w[0]), abs(w[n - 1]))
    low = w[0] - 1e-3 * (1.0 + abs(w[0]))
    if n > 9:
        # Between two eigenvalues, where counting them has no doubt.
        high = 0.5 * (w[n // few_in] + w[n // few_in + 1])
        some, others = eigh_tridiagonal(d, e, select="v", select_range=(low, high))
        far = w[n // few_in + 1] - w[n // few_in] > 1e-9 * abs(w[n - 1])
        fine = fine and (not far or len(some) == n // few_in + 1) and right(d, e, some, others)
    none, _ = eigh_tridiagonal(d, e, select="v", select_range=(low - 1.0 - abs(low), low))
    if not fine or len(none) != 0:
        print(name, n)


def main() -> Raises[None, LinAlgError]:
    generator = Philox(3)
    for n in [1, 2, 3, 50, 64, 65, 100, 128, 129, 200]:
        d = Array.zeros(n)
        e = Array.zeros(n - 1)
        k = Array.zeros((n, n))
        m = Array.zeros((n, n))
        for i in range(n):
            d[i] = generator.uniform()
            if i > 0:
                e[i - 1] = generator.uniform() if i % 7 != 0 else 0.0
            for j in range(i + 1):
                k[i, j] = generator.uniform() - 0.5
                m[i, j] = 0.1 * generator.uniform() / n
            m[i, i] = 1.0 + generator.uniform()
        check("random", d, e)
        w, v = eigh(k, m)
        for i in range(n):
            for j in range(i):
                k[j, i] = k[i, j]
                m[j, i] = m[i, j]
        if largest(k @ v - (m @ v) * w) > 5e-14 or largest(v.T @ m @ v - unit(n)) > 5e-14:
            print("two matrices", n)
        # Past 96 rows `eigh` divides the matrix and `eigvalsh` does not.
        if abs(eigvalsh(k, m) - w).max() > (1e-13 if n > 96 else 0.0):
            print("eigvalsh of two matrices", n)

    check("equal", Array.zeros(100) + 2.0, Array.zeros(99))
    check("zero", Array.zeros(100), Array.zeros(99))
    d = Array.zeros(210)
    e = Array.zeros(209)
    for i in range(210):
        d[i] = f64(abs(i % 21 - 10))
        if i < 209:
            e[i] = 1.0 if i % 21 != 20 else 1e-8
    check("nearly equal", d, e)
    check("large", d * 1e200, e * 1e200)
    check("small", d * 1e-250, e * 1e-250)

    # A NaN shows in the first eigenvalue also where the matrix is large enough to be divided.
    for n in [128, 129, 200]:
        for place in [0, n - 1]:
            d = Array.zeros(n) + 1.0
            d[place] = nan
            e = Array.zeros(n - 1) + 0.5
            w, _ = eigh_tridiagonal(d, e)
            if not isnan(w).all() or not isnan(eigvalsh_tridiagonal(d, e)).all():
                print("NaN", n, place)

    a = Array([[2.0, 1.0], [1.0, 2.0]])
    print(eigvalsh(a.astype(f32), unit(2).astype(f32)))
    print(eigvalsh_tridiagonal(Array([2.0, 2.0]).astype(f32), Array([1.0]).astype(f32)))
    try:
        print(eigvalsh(a, -a))
    except LinAlgError as error:
        print(error.message)
"#;
