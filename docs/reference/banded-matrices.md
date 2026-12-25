# Banded matrices and vibrations

[What works and what is coming](status.md#linear-algebra-and-fft) says which parts of this chapter
the compiler builds into programs yet.

Many matrices of physics are nearly empty. A step of the heat equation joins each point to its two
neighbours, and so does the Schrödinger equation on a grid, so only three diagonals hold numbers.
The functions here use that: a system of 1000 points takes 20 microseconds instead of the 30
milliseconds of [`linalg.solve`](linear-algebra.md#linalgsolve). The last one finds the frequencies
at which masses joined by springs vibrate.

They are functions of the module `linalg` with the names of `scipy.linalg`, so
`scipy.linalg.solve_banded(...)` is written `linalg.solve_banded(...)`. All raise
[`LinAlgError`](linear-algebra.md#errors).

```python
from linalg import LinAlgError, eigh, eigh_tridiagonal, eigvalsh, eigvalsh_tridiagonal, solve_banded
from math import exp, sqrt


def oscillator(points: int) -> Raises[tuple[Array[f64, 1], Array[f64, 2]], LinAlgError]:
    """The three lowest states of a particle in the well x²/2, in units where ħ = m = 1."""
    x = Array.linspace(-8.0, 8.0, points)
    step = x[1] - x[0]
    diagonal = 1.0 / step**2 + 0.5 * x**2
    beside = Array.zeros(points - 1) - 0.5 / step**2
    return eigh_tridiagonal(diagonal, beside, select="i", select_range=(0, 2))


def cool(rod: InOut[Array[f64, 1]], steps: int) -> Raises[None, LinAlgError]:
    """Steps the heat equation with both ends held at 0, implicitly, so that no step is too long."""
    ratio = 0.5
    ab = Array.zeros((3, len(rod)))
    ab[0, 1:] = -ratio
    ab[1, :] = 1.0 + 2.0 * ratio
    ab[2, :-1] = -ratio
    for _ in range(steps):
        rod[:] = solve_banded((1, 1), ab, rod)


def main():
    try:
        energies, states = oscillator(1001)
        print(energies)
        print(states.shape)

        rod = Array.zeros(9)
        rod[4] = 1.0
        cool(rod, 10)
        print(rod)

        # Two masses between three springs, the second mass twice as heavy.
        stiffness = Array([[2.0, -1.0], [-1.0, 2.0]])
        mass = Array([[1.0, 0.0], [0.0, 2.0]])
        squares, shapes = eigh(stiffness, mass)
        for i in range(2):
            print(f"{sqrt(squares[i]):.6f} {shapes[1, i] / shapes[0, i]:.6f}")
    except LinAlgError as error:
        print(error.message)
```

prints

```text
[0.499992 1.49996  2.499896]
(1001, 3)
[0.03338197 0.06688305 0.09818276 0.12166821 0.13057814 0.12166821
 0.09818276 0.06688305 0.03338197]
0.796225 1.366025
1.538189 -0.366025
```

The energies are ½, 1½ and 2½ but for the error of the grid. In the slower vibration both masses move
the same way, in the faster one against each other.

## `linalg.solve_banded`

```python
def solve_banded(l_and_u: tuple[int, int], ab: Array[f64, 2], b: Array[f64, 1]) -> Raises[Array[f64, 1], LinAlgError]: ...
def solve_banded(l_and_u: tuple[int, int], ab: Array[f64, 2], b: Array[f64, 2]) -> Raises[Array[f64, 2], LinAlgError]: ...
```

and the same two for `f32` and `complex128`. The solution `x` of `a @ x == b`, where the square matrix
`a` has `l` diagonals below the main one and `u` above it, and zeros elsewhere. `ab` holds the
diagonals as its rows, the highest first, each entry in the column it has in `a`:
`ab[u + i - j, j]` is `a[i, j]`. With `l = u = 1` and five points:

| Row of `ab` | 0 | 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- | --- |
| 0, above the main diagonal | not read | `a[0, 1]` | `a[1, 2]` | `a[2, 3]` | `a[3, 4]` |
| 1, the main diagonal | `a[0, 0]` | `a[1, 1]` | `a[2, 2]` | `a[3, 3]` | `a[4, 4]` |
| 2, below it | `a[1, 0]` | `a[2, 1]` | `a[3, 2]` | `a[4, 3]` | not read |

- A matrix `b` holds one right-hand side in each column, and `a` is factored once.
- The method is Gaussian elimination with partial pivoting, as in LAPACK: about `n * l * (l + u)`
  multiply-adds, and a copy of `ab`. With three diagonals 1000 points take about 20 microseconds,
  and 40 as `complex128`: half of SciPy's time. With eleven diagonals it is about 1.6 times SciPy's.
- Raises `LinAlgError("Singular matrix")` when a pivot is exactly zero.
- Panics when `ab` has not `l + u + 1` rows, or not as many columns as `b` has rows, where SciPy
  raises `ValueError`.

A step of the Schrödinger equation has a complex matrix, so its `ab` and `b` are both
`Array[complex128, 2]` and `Array[complex128, 1]`. `linalg.solve_banded` does not take a real matrix
with a complex `b`: write `ab.astype(complex128)`.

## `linalg.eigh_tridiagonal` and `linalg.eigvalsh_tridiagonal`

```python
def eigh_tridiagonal[T: Float](d: Array[T, 1], e: Array[T, 1]) -> Raises[tuple[Array[T, 1], Array[T, 2]], LinAlgError]: ...
def eigh_tridiagonal(d: Array[f64, 1], e: Array[f64, 1], *, select: Literal["i"], select_range: tuple[int, int]) -> Raises[tuple[Array[f64, 1], Array[f64, 2]], LinAlgError]: ...
def eigh_tridiagonal(d: Array[f64, 1], e: Array[f64, 1], *, select: Literal["v"], select_range: tuple[f64, f64]) -> Raises[tuple[Array[f64, 1], Array[f64, 2]], LinAlgError]: ...
def eigvalsh_tridiagonal[T: Float](d: Array[T, 1], e: Array[T, 1]) -> Raises[Array[T, 1], LinAlgError]: ...
```

`w, v = eigh_tridiagonal(d, e)` gives the eigenvalues `w`, in ascending order, and the unit
eigenvectors, the columns of `v`, of the symmetric matrix with `d` on its diagonal and `e`, one
shorter, on both sides of it. `eigvalsh_tridiagonal(d, e)` gives `w` alone, with the same bits
except from 65 to 128 rows, where each takes the faster way and the two agree to within rounding.

- `select="i", select_range=(0, 4)` gives only the eigenvalues in places 0 to 4, the lowest five, and
  their vectors. `select="v", select_range=(low, high)` gives those above `low` and up to `high`,
  which may be none.
- **Ask for the few you need.** The lowest five of 2000 take 5 milliseconds, as in SciPy. All 2000
  vectors of an oscillator on a grid take 0.5 seconds on one core, where SciPy takes 0.3. The
  method is the divide and conquer of [`eigh`](linear-algebra.md#linalgeigh-and-linalgeigvalsh).
- Past 64 rows, at most one in 32 of the vectors are found by bisection and inverse iteration,
  LAPACK's `stebz` and `stein`. The two ways agree to within rounding, not to the last bit.
- A vector's sign is not part of the answer, and it can differ from SciPy's.
- Raises `LinAlgError("Eigenvalues did not converge")` as `eigh` does. Panics when `e` is not one
  shorter than `d`, and when the places are not in order or not in the matrix.

Differences from SciPy: `eigvals_only=True` is `eigvalsh_tridiagonal`, which takes no `select`; no
`tol` and no `lapack_driver`.

## `linalg.eigh` of two matrices

```python
def eigh(a: Array[f64, 2], b: Array[f64, 2]) -> Raises[tuple[Array[f64, 1], Array[f64, 2]], LinAlgError]: ...
def eigvalsh(a: Array[f64, 2], b: Array[f64, 2]) -> Raises[Array[f64, 1], LinAlgError]: ...
```

and the same two for `f32`. The numbers `w`, in ascending order, and the columns `v[:, i]` with
`a @ v[:, i] == w[i] * (b @ v[:, i])`, for a symmetric `a` and a symmetric positive definite `b`:
SciPy's `eigh(a, b)`. With the stiffness matrix of a structure and its mass matrix, `sqrt(w)` are the
angular frequencies of its vibrations and the columns of `v` their shapes.

- The columns are orthogonal in the measure of `b`: `v.T @ b @ v` is the identity, as in SciPy.
- Reads only the lower triangles of both.
- `b` is factored by [`cholesky`](linear-algebra.md#linalgcholesky), which turns the problem into an
  ordinary one: about 7n³/3 multiply-adds more than `eigh(a)`. When `b` is nearly singular the
  eigenvalues near zero lose digits, as in LAPACK.
- Raises `LinAlgError("Matrix is not positive definite")` for such a `b`, and as `eigh` does. Panics
  when the matrices are not square and of one size.

Differences from SciPy: no `subset_by_index`, `subset_by_value`, `type` or `driver`, and no
`complex128` matrices.
