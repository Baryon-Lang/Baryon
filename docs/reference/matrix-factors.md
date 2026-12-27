# Triangles, Cholesky factors, null spaces and patterned matrices

`linalg` has these functions of `scipy.linalg` beside [NumPy's](linear-algebra.md), under SciPy's
names (roadmap 3.10.26). They take `f64` matrices.

| Name | Gives |
| --- | --- |
| `solve_triangular(a, b, trans=0, lower=False, unit_diagonal=False)` | The `x` with `a @ x == b`, for a triangular `a` |
| `cho_factor(a, lower=False)`, `cho_solve((c, lower), b)` | The same for a symmetric positive definite `a`, factored once and solved with many times |
| `lu(a)` | `p, l, u` with `a == p @ l @ u`, for a matrix of any shape |
| `null_space(A, rcond=None)` | The directions `x` for which `A @ x` is 0, one a column |
| `orth(A, rcond=None)` | The directions that `A @ x` can reach, one a column |
| `polar(a, side="right")` | `u, p` with `a == u @ p`: a turn and a stretch |
| `block_diag(a, b, ...)` | The matrices one after another down the diagonal |
| `toeplitz(c, r=None)`, `hankel(c, r=None)` | The same number along each diagonal, or along each line across it |
| `circulant(c)` | Each column the one before it, moved down by one around a circle |
| `companion(a)` | A matrix whose eigenvalues are the roots of the polynomial `a` |
| `hilbert(n)`, `hadamard(n)` | Two matrices for tests: one hard to solve with, one of 1 and -1 with rows at right angles |

## Solving with a covariance matrix

Measurements whose errors depend on each other have a covariance matrix `c`, and a fit needs
`r @ inv(c) @ r` for the differences `r` between data and model, at every step. Factor `c` once, and
each step costs n² instead of n³. No inverse is needed, and leaving it out keeps more digits:

```python
from linalg import LinAlgError, cho_factor, cho_solve, null_space, solve_triangular, toeplitz


def main() -> Raises[None, LinAlgError]:
    # Errors of size 1, each sharing half with the next measurement and a tenth with the one after.
    c = toeplitz(Array([1.0, 0.5, 0.1, 0.0]))
    factor = cho_factor(c)
    for r in [Array([0.5, 0.4, -0.2, 0.1]), Array([1.0, -1.0, 1.0, -1.0])]:
        print(f"chi squared {(r * cho_solve(factor, r)).sum():.4f}")

    slope = Array([[2.0, 0.0], [1.0, 4.0]])
    print(solve_triangular(slope, Array([2.0, 9.0]), lower=True))

    # Which mixes of C3H8, O2, CO2 and H2O balance carbon, hydrogen and oxygen?
    atoms = Array([[3.0, 0.0, -1.0, 0.0], [8.0, 0.0, 0.0, -2.0], [0.0, 2.0, -2.0, -1.0]])
    mix = null_space(atoms)[:, 0].copy()
    print((mix / mix[0]).round(6))
```

```text
chi squared 0.5559
chi squared 13.5294
[1. 2.]
[1. 5. 3. 4.]
```

One propane burns with five oxygen to three carbon dioxide and four water.

## What to know

- **Only one triangle is read.** `solve_triangular` reads the upper triangle of `a`, or the lower
  one with `lower=True`, and `cho_factor` does the same. The other triangle can hold anything.
- **`trans`** is 0, 1 or 2, or the letter `"N"`, `"T"` or `"C"`; anything but 0 and `"N"` solves
  with `a.T`.
- **Keep `cho_factor`'s result whole**, as `factor` above, to solve with it more than once. Writing
  `cho_solve((c, lower), b)` moves `c` into the tuple, as every tuple does with an array.
- **The signs of `null_space` and `orth`** can differ from SciPy's, and so can the choice among
  directions that do equally well. The space they span is the same: compare `n @ n.T`.
- **`polar`** gives the matrix of right angles nearest to `a`, which mends a rotation matrix that
  rounding has bent.

## Errors

A 0 on the diagonal raises `LinAlgError` in `solve_triangular`, and so does a matrix that is not
positive definite in `cho_factor`. Shapes that do not fit, a `hadamard` of a size that is no power
of 2 and a polynomial that starts with 0 stop the program with the reason, where SciPy raises
`ValueError`.

## How it is computed

`solve_triangular` and `cho_solve` work in halves, so most of the work is a matrix product, and
give a column the same bits beside any others. `lu` goes row by row and is meant for looking at the
factors; to solve a large system use
[`lu_factor`](linear-algebra.md#linalglu_factor-and-linalglu_solve). `null_space`, `orth` and
`polar` cost one [`svd`](linear-algebra.md#linalgsvd-and-linalgsvdvals). The tests compare every
function with SciPy 1.18.1, to 12 digits.

## Coming

`block_diag` of more than six matrices in one call (call it on its own results), `lu` with
`permute_l=` and `p_indices=`, complex matrices, and the rest of `scipy.linalg`: `sqrtm`, `logm`,
`schur`, `ldl`, `solve_toeplitz` and the solvers of matrix equations.
