# Linear algebra and FFT

[What works and what is coming](status.md#linear-algebra-and-fft) says which parts of this chapter
the compiler builds into programs yet.

The standard modules `linalg` and `fft` solve linear systems, factor matrices and take Fourier
transforms, with NumPy's names and results ([decision 0040](../decisions/0040-linear-algebra-and-fft.md)).
A NumPy program ports by writing `linalg.solve(a, b)` where it wrote `np.linalg.solve(a, b)`.

Both modules are written in Baryon, in the standard library's source files
([decision 0038](../decisions/0038-standard-library-in-baryon.md)), and compile with the program
like its own functions: inlined, vectorized, and left out of a program that never calls them. They
fix their order of operations, so a result has the same bits on every machine, on any number of
cores and every run.
NumPy calls LAPACK, which adds in its own order, so the last bits of a result can differ from
NumPy's; the tests compare to 12 significant digits.

Every `linalg` function takes `f64` matrices, and all but `lstsq`, `pinv`, `matrix_rank`, `expm` and
[those with SciPy's names alone](matrix-factors.md) take `f32` ones too and compute in that type: an `f32` matrix gives an `f32` result, at half the
memory and with about seven significant digits, as NumPy's `float32` does, and `eig` of an `f32`
matrix gives `complex64`. Most functions are [generic](generics.md#generics) over `T: Float`; the
rest have one overload for each type ([decision 0067](../decisions/0067-library-overloading.md)).
The tests compare `f32` results to NumPy's to 4 significant digits.

`solve`, `lu_factor`, `lu_solve`, `det`, `inv`, `cholesky`, `qr`, `eigh` and `eigvalsh` also
take `complex128` matrices, NumPy's default complex type, through overloads beside the real ones,
and compute in `complex128`. A complex column's pivot is the entry with the largest
`|re| + |im|`, the size LAPACK compares, so the rows swap as in NumPy. `svd`, `svdvals`, `eig`
and `eigvals` do not take complex matrices yet, and no function takes `complex64` ones (idea
I.78).

Matrices of a few diagonals, and the frequencies of masses joined by springs, have
[a page of their own](banded-matrices.md). So have SciPy's `solve_triangular`, `cho_factor`,
`cho_solve`, `lu`, `null_space`, `orth`, `polar` and the matrices that a few numbers spell out, such
as `toeplitz`: [Triangles, Cholesky factors, null spaces and patterned matrices](matrix-factors.md).

The matrix product is the operator [`@`](array-methods.md#the-matrix-product), not a function.

## Errors

A shape that does not fit, such as a matrix that is not square, is a bug and
[panics](errors.md#panics). A matrix the algorithm cannot handle is an
[error](errors.md) the program can catch: `linalg.LinAlgError`, as NumPy's
`numpy.linalg.LinAlgError`.

```python
class LinAlgError(Exception):
    message: str  # NumPy's text, such as "Singular matrix"
```

A function that can raise it returns `Raises[..., LinAlgError]`, so its caller handles the error
with `try` or lists it in its own `Raises`.

## Large matrices

Past 160 rows, `lu_factor`, `solve`, `det`, `inv` and `cholesky` of `f64` and `f32` matrices work
in halves: they factor the left half of the columns, take its part out of the right half with one
[matrix product](array-methods.md#the-matrix-product), and go on with the right half. Nearly all of
the work is then products, which run in the processor's caches and on every core. `inv`, and `solve`,
`lu_solve`, `solve_triangular` and `cho_solve`, which then give a right-hand side the same bits
alone and as a column among others, do so from 17 rows up. The halves depend on the
size alone, so the bits do not depend on the machine.

These are milliseconds for `f64` matrices, beside NumPy 2.5 with OpenBLAS, on a 2.3 GHz Xeon with
AVX-512:

| Call | One core | NumPy, one core | Four cores | NumPy, four cores |
| --- | --- | --- | --- | --- |
| `solve`, 1000 × 1000 and a vector | 32 | 17 | 24 | 8.3 |
| `solve`, 2000 × 2000 and a vector | 199 | 111 | 121 | 38 |
| `inv`, 1000 × 1000 | 107 | 72 | 75 | 24 |
| `inv`, 2000 × 2000 | 717 | 422 | 400 | 141 |
| `cholesky`, 1000 × 1000 | 22 | 12 | 19 | 6.7 |
| `cholesky`, 2000 × 2000 | 128 | 87 | 99 | 48 |
| `qr`, 1000 × 1000 | 106 | 84 | 74 | 65 |
| `eigh`, 1000 × 1000 | 279 | 194 | 238 | 110 |
| `eigvalsh`, 1000 × 1000 | 158 | 95 | 142 | 54 |
| `svd`, 300 × 300 | 22 | 16 | 22 | 17 |
| `svd`, 1000 × 1000 | 661 | 495 | 435 | 354 |
| `svdvals`, 1000 × 1000 | 375 | 291 | 273 | 218 |

The results are as accurate as NumPy's. The residual of 1000 × 1000 systems, relative to the size of
the matrix and the solution and in units of `f64`'s epsilon, 2.2 × 10⁻¹⁶:

| Call | Condition 10 | NumPy | Condition 10¹² | NumPy |
| --- | --- | --- | --- | --- |
| `solve` | 4.7 | 4.4 | 0.29 | 0.32 |
| `inv` | 5.0 | 5.3 | 0.31 | 0.33 |
| `cholesky` | 1.2 | 0.43 | 1.9 | 0.36 |

`qr` gathers the reflections of 32 columns into matrix products once there are more than 128 of
them, and those of 128 columns once there are more than 512; up to 128 it applies each on its own.
`svd` past 20 rows and columns and `eigh` past 96 rows work by divide and conquer, LAPACK's way too.
They reduce the matrix to one with two diagonals or three, half of it in matrix products; split that
one in halves until 12 or 24 rows are left; and join the halves' vectors, again in matrix products.
The other half of the reduction, products of the matrix and a vector, is bound by the speed of
memory, so more cores help less. `complex128` matrices and `eig` run on one core.

## `linalg.solve`

```python
def solve(a: Array[f64, 2], b: Array[f64, 1]) -> Raises[Array[f64, 1], LinAlgError]: ...
def solve(a: Array[f64, 2], b: Array[f64, 2]) -> Raises[Array[f64, 2], LinAlgError]: ...
def solve(a: Array[f32, 2], b: Array[f32, 1]) -> Raises[Array[f32, 1], LinAlgError]: ...
def solve(a: Array[f32, 2], b: Array[f32, 2]) -> Raises[Array[f32, 2], LinAlgError]: ...
def solve(a: Array[complex128, 2], b: Array[complex128, 1]) -> Raises[Array[complex128, 1], LinAlgError]: ...
def solve(a: Array[complex128, 2], b: Array[complex128, 2]) -> Raises[Array[complex128, 2], LinAlgError]: ...
```

The vector `x` with `a @ x == b`, for a square matrix `a`: Gaussian elimination with partial
pivoting, which at each step swaps up the row with the largest entry in the column. `a` and `b`
are left unchanged. `solve` has six overloads
([decision 0067](../decisions/0067-library-overloading.md)), so the call picks the one that fits
its arguments:

- **A matrix `b` of several right-hand sides**, k columns, gives a matrix `x` of k columns, as
  in NumPy: each column of `x` solves `a` against that column of `b`. `a` is factored once, so
  k right-hand sides cost about 2n³/3 + 2kn² multiply-adds, not k full solves. A column gets the
  same bits beside any others; solved as a vector, it can differ in the last ones.
- **`f32` matrices** are solved in `f32`, as NumPy does for `float32`.
- **`complex128` matrices** are solved in `complex128`, as NumPy's `zgesv` does.

- Raises `LinAlgError("Singular matrix")` when a pivot is exactly zero, as NumPy does. A matrix
  that is nearly singular gives a result with large error and no exception, as in NumPy.
- Panics when `a` is not square, or `b` has not as many rows as `a`.
- Cost: about 2n³/3 multiply-adds, and a copy of `a` and `b`; about 0.03 s for n = 1000 on one core
  ([Large matrices](#large-matrices)).
  To solve many systems with one matrix, factor it once with [`lu_factor`](#linalglu_factor-and-linalglu_solve).

```python
import linalg
from linalg import LinAlgError


def currents(conductance: Array[f64, 2], injected: Array[f64, 1]) -> Raises[Array[f64, 1], LinAlgError]:
    return linalg.solve(conductance, injected)


def main():
    g = Array.zeros((3, 3))
    g[0, 0] = 2.0
    g[0, 1] = 1.0
    g[1, 0] = 1.0
    g[1, 1] = 3.0
    g[2, 0] = 1.0
    g[2, 2] = 4.0
    try:
        print(currents(g, Array([1.0, 2.0, 3.0])))
    except LinAlgError as error:
        print("no solution:", error.message)
```

prints

```text
[0.2 0.6 0.7]
```

Differences from NumPy: `a` holds `f64`, `f32` or `complex128`, not `complex64`, and a stack
of matrices of three or more dimensions is not taken. NumPy converts an integer matrix to
`float64`; here it is a type error, since every conversion is a call.

## `linalg.lu_factor` and `linalg.lu_solve`

```python
def lu_factor[T: Float](a: Array[T, 2]) -> Raises[tuple[Array[T, 2], Array[int, 1]], LinAlgError]: ...
def lu_factor(a: Array[complex128, 2]) -> Raises[tuple[Array[complex128, 2], Array[int, 1]], LinAlgError]: ...
def lu_solve(lu: Array[f64, 2], piv: Array[int, 1], b: Array[f64, 1]) -> Array[f64, 1]: ...
def lu_solve(lu: Array[f64, 2], piv: Array[int, 1], b: Array[f64, 2]) -> Array[f64, 2]: ...
def lu_solve(lu: Array[f32, 2], piv: Array[int, 1], b: Array[f32, 1]) -> Array[f32, 1]: ...
def lu_solve(lu: Array[f32, 2], piv: Array[int, 1], b: Array[f32, 2]) -> Array[f32, 2]: ...
def lu_solve(lu: Array[complex128, 2], piv: Array[int, 1], b: Array[complex128, 1]) -> Array[complex128, 1]: ...
def lu_solve(lu: Array[complex128, 2], piv: Array[int, 1], b: Array[complex128, 2]) -> Array[complex128, 2]: ...
```

NumPy has no LU factorization, so these are SciPy's `scipy.linalg.lu_factor` and `lu_solve`.
`lu_factor(a)` returns `(lu, piv)`, the factors `solve` computes: `lu` holds the lower triangle
`L`, whose diagonal of ones is not stored, below its diagonal, and the upper triangle `U` on and
above it; at step `k`, row `k` was swapped with row `piv[k]`. `lu_solve(lu, piv, b)` then solves
`a @ x == b` in about 2n² multiply-adds instead of 2n³/3, for each column when `b` is a matrix,
so a time-stepping loop with a fixed matrix factors it once:

```python
from linalg import LinAlgError, lu_factor, lu_solve


def implicit_steps(system: Array[f64, 2], start: Array[f64, 1], steps: int) -> Raises[Array[f64, 1], LinAlgError]:
    lu, piv = lu_factor(system)
    u = start.copy()
    for _ in range(steps):
        u = lu_solve(lu, piv, u)
    return u
```

Differences from SciPy: `lu_solve` takes `lu` and `piv` as two arguments, where SciPy takes the
tuple `(lu, piv)`; `lu_factor` of a singular matrix raises `LinAlgError`, where SciPy warns and
returns factors with a zero on the diagonal.

## `linalg.det` and `linalg.inv`

```python
def det[T: Float](a: Array[T, 2]) -> T: ...
def inv[T: Float](a: Array[T, 2]) -> Raises[Array[T, 2], LinAlgError]: ...
def det(a: Array[complex128, 2]) -> complex128: ...
def inv(a: Array[complex128, 2]) -> Raises[Array[complex128, 2], LinAlgError]: ...
```

`det(a)` is the determinant, in the matrix's own type, as `numpy.linalg.det` gives it
(`scipy.linalg.det` gives an `f64` for an `f32` matrix): the product of `U`'s diagonal, negated for
each row swap. A singular matrix gives `0.0`, or `0j` when it is complex, and an empty one `1.0`, as in NumPy. Only a
determinant itself out of range overflows: `det(diag([1e200, 1e200, 1e-200, 1e-200]))` is `1.0`.
`inv(a)` is the
inverse, the `lu_solve` of the identity, and raises `LinAlgError("Singular matrix")` as
`solve` does. Both cost about n³ operations and panic when `a` is not square.

To apply an inverse, call `solve(a, b)` rather than `inv(a) @ b`: it does a third of the work
and rounds less.

## `linalg.cholesky`

```python
def cholesky[T: Float](a: Array[T, 2]) -> Raises[Array[T, 2], LinAlgError]: ...
def cholesky(a: Array[complex128, 2]) -> Raises[Array[complex128, 2], LinAlgError]: ...
```

The lower triangular matrix `l` with `l @ lᵀ == a`, for a symmetric positive definite `a`, such
as a covariance or a stiffness matrix. It is `numpy.linalg.cholesky`; SciPy's gives the upper
triangle, `l.T`, unless `lower=True`. It reads only `a`'s lower triangle, as NumPy does, and
costs about n³/3 multiply-adds, half of `lu_factor`'s. Raises
`LinAlgError("Matrix is not positive definite")` when `a` is not; panics when `a` is not square.

A complex `a` must be Hermitian, equal to its conjugate transpose, and positive definite; then
`l @ lᴴ == a`, where `lᴴ` is `l`'s conjugate transpose, and `l`'s diagonal is real. The imaginary
parts of `a`'s diagonal are not read, as in LAPACK.

## `linalg.qr`

```python
def qr[T: Float](a: Array[T, 2]) -> tuple[Array[T, 2], Array[T, 2]]: ...
def qr(a: Array[complex128, 2]) -> tuple[Array[complex128, 2], Array[complex128, 2]]: ...
```

`q, r = qr(a)` factors an m × n matrix as `q @ r`, NumPy's default `mode="reduced"`: `q` is
m × k with orthonormal columns and `r` is k × n and upper triangular, for k the smaller of m and
n. It uses Householder reflections with LAPACK's signs, so `q` and `r` match NumPy's entry by
entry, not only up to sign. A column shorter than 2⁻⁹⁶⁹ (2⁻¹⁰² in `f32`) is scaled up by a power
of two first, as LAPACK does, so columns down to the least number an `f64` holds are factored too.
It never fails. Cost: about 4mn² - 4n³/3 multiply-adds.

For a complex `a`, `q`'s columns are orthonormal in the complex sense, `qᴴ @ q` being the
identity, and `r`'s diagonal is real. The reflections are made as LAPACK's `zlarfg` makes them,
so `q` and `r` match NumPy's with their phases.

QR is the stable way to fit least squares: for a tall `a`, the `x` that minimizes the length of
`a @ x - b` solves `r @ x == qᵀ b`, with no squaring of `a`'s condition number.

Differences from NumPy: only the default mode; `mode="complete"`, `"r"` and `"raw"` are not
built.

## `linalg.eigh` and `linalg.eigvalsh`

```python
def eigh[T: Float](a: Array[T, 2]) -> Raises[tuple[Array[T, 1], Array[T, 2]], LinAlgError]: ...
def eigvalsh[T: Float](a: Array[T, 2]) -> Raises[Array[T, 1], LinAlgError]: ...
def eigh(a: Array[complex128, 2]) -> Raises[tuple[Array[f64, 1], Array[complex128, 2]], LinAlgError]: ...
def eigvalsh(a: Array[complex128, 2]) -> Raises[Array[f64, 1], LinAlgError]: ...
```

`w, v = eigh(a)` gives the eigenvalues of a symmetric matrix in ascending order and, as the columns
of `v`, their unit eigenvectors: `a @ v[:, i]` is `w[i] * v[:, i]`. `eigvalsh(a)` gives `w` alone.
The two give the same `w` to within rounding. Both read only `a`'s lower triangle, as NumPy does, so
a matrix that rounding made slightly unsymmetric is still treated as symmetric. Use them for normal
modes, the inertia tensor, a Hamiltonian, or a covariance matrix's principal axes.

The algorithm reduces `a` to a tridiagonal matrix with Householder reflections, then finds its
eigenvalues by the implicit QL iteration, EISPACK's `tred2` and `tql2`, about 9n³ multiply-adds.
Past 96 rows it divides the tridiagonal matrix instead (Cuppen, 1981; Gu and Eisenstat, 1995), at
most 14n³/3 in all, and fewer where eigenvalues lie close: 0.03 s for n = 400 on one core.
`eigvalsh` needs 4n³/3 of them, and a little over half of the time; it divides past 800 rows. An
eigenvector's sign is not part of the answer, and it can differ from NumPy's. Raises
`LinAlgError("Eigenvalues did not converge")` if the iteration does not converge within 30 steps for
an eigenvalue, as LAPACK does; panics when `a` is not square.
A matrix whose largest entry is past 2^±458 (2^±39 in `f32`) is scaled by a power of two first,
as LAPACK does, so the iteration neither overflows nor underflows.

A complex `a` must be Hermitian, equal to its conjugate transpose, as a quantum Hamiltonian is.
Its eigenvalues are real, so `w` is `f64`, and `v` is `complex128` with `vᴴ @ v` the identity.
The reflections leave a complex tridiagonal matrix, which a phase on each column turns real, and
the same QL iteration finishes: about four times the work of a real `eigh`. An eigenvector's
phase, a complex number of size 1 it can be multiplied by, is not part of the answer, and it can
differ from NumPy's. Only the lower triangle and the real parts of the diagonal are read.

Differences from NumPy: no `UPLO="U"` argument; of a complex matrix, `eigvalsh` costs as much as
`eigh`.

## `linalg.svd` and `linalg.svdvals`

```python
def svd[T: Float](a: Array[T, 2], full_matrices: bool = True) -> Raises[tuple[Array[T, 2], Array[T, 1], Array[T, 2]], LinAlgError]: ...
def svdvals[T: Float](a: Array[T, 2]) -> Raises[Array[T, 1], LinAlgError]: ...
```

`u, s, vh = svd(a)` is the singular value decomposition of an m × n matrix: `a` is
`u @ diag(s) @ vh`, where `s` holds the k = min(m, n) singular values in descending order and the
columns of `u` and the rows of `vh` are orthonormal. `u` is m × m and `vh` is n × n, or m × k and
k × n with `full_matrices=False`, NumPy's reduced form. `svdvals(a)` gives `s` alone. Use them for
a matrix's rank and condition number (the ratio of the largest singular value to the smallest),
principal component analysis, and least squares on a matrix that may be rank deficient.

A matrix of at most 20 rows or columns is decomposed by one-sided Jacobi rotations (Hestenes):
pairs of columns are turned until every pair is orthogonal to working precision. Each sweep over
the pairs costs about 3mn² multiply-adds, and 6 to 10 sweeps are typical. A larger one is reduced
to a bidiagonal matrix, which is divided (Gu and Eisenstat, 1995): about 9n³ multiply-adds for a
square matrix, 0.02 s for 300 × 300 on one core. One with half as many rows again as columns, or
columns as rows, goes through `qr` first unless `full_matrices` asks for all of `u` or `vh`.
A matrix whose largest entry is past 2^±240 (2^±25 in `f32`) is scaled by a power of two first.
Like LAPACK's, its error is small relative to the largest singular value, so a singular value
near 10⁻¹⁰ of the largest keeps only about six digits, and one below about 10⁻¹⁴⁶ of it can come
back as 0, unless its column is orthogonal to the others. A singular vector's sign is not
part of the answer, and it can differ from NumPy's. Raises `LinAlgError("SVD did not converge")`
when the rotations do not end within 60 sweeps, as NumPy raises the same message, and for a matrix
with an infinite or NaN entry, where NumPy raises it for NaN but returns NaN singular values for
an infinite entry.
An empty matrix, with no rows or no columns, gives no singular values, and with `full_matrices`
an identity `u` or `vh` for the side that has length, as in NumPy.

Differences from NumPy: no `compute_uv` argument, so call `svdvals` for the values alone, in a
little over half of `svd`'s time. They are the `s` of `svd(a, full_matrices=False)`, bit for bit.

## `linalg.eig` and `linalg.eigvals`

```python
def eig(a: Array[f64, 2]) -> Raises[tuple[Array[complex128, 1], Array[complex128, 2]], LinAlgError]: ...
def eig(a: Array[f32, 2]) -> Raises[tuple[Array[complex64, 1], Array[complex64, 2]], LinAlgError]: ...
def eigvals(a: Array[f64, 2]) -> Raises[Array[complex128, 1], LinAlgError]: ...
def eigvals(a: Array[f32, 2]) -> Raises[Array[complex64, 1], LinAlgError]: ...
```

`w, v = eig(a)` gives the eigenvalues of a square matrix that need not be symmetric, and as the
columns of `v` their eigenvectors: `a @ v[:, i]` is `w[i] * v[:, i]`. Both are complex, since a real
matrix can have complex eigenvalues: `complex128` for an `f64` matrix and `complex64`, the complex
number of two `f32` parts, for an `f32` one, as in NumPy. The eigenvalues come in conjugate pairs,
the one with positive imaginary part first. Each eigenvector has length 1 and its largest entry
real, as LAPACK's `geev` returns them. `eigvals(a)` gives `w` alone. Use them for the stability of a
linear system, a Markov chain's stationary distribution, or the roots of a polynomial, which are the
eigenvalues of its companion matrix. For a symmetric matrix call
[`eigh`](#linalgeigh-and-linalgeigvalsh), which is faster and returns real values in order.

```python
from linalg import LinAlgError, eigvals, svdvals


def main():
    spring = Array.zeros((2, 2))  # x'' = -4x as a first-order system
    spring[0, 1] = 1.0
    spring[1, 0] = -4.0
    a = Array.zeros((3, 2))
    a[0, 0] = 3.0
    a[1, 1] = 2.0
    a[2, 0] = 4.0
    try:
        print(eigvals(spring))
        print(svdvals(a))
    except LinAlgError as error:
        print("failed:", error.message)
```

prints

```text
[0.+2.j 0.-2.j]
[5. 2.]
```

The algorithm first swaps rows and columns to set aside those that hold only zeros beside the
diagonal, whose diagonal entries are eigenvalues as they stand. It balances the rest by powers of
two, so that rows and columns of very different sizes do not lose digits, reduces it to Hessenberg
form with Householder reflections, then runs the shifted double QR iteration and finds the
eigenvectors by back-substitution: EISPACK's `balanc`, `orthes` and `hqr2`, with the diagonal
counted in the balancing and an entry below the diagonal taken as 0 only by LAPACK's stricter test,
as in `geev`. A matrix whose largest
entry is past 2^±458 (2^±39 in `f32`) is scaled by a power of two, so the iteration cannot
overflow: a small one before the balancing, as LAPACK's `geev` does, and a large one after it,
which keeps the small entries of a matrix graded over 10^±100. An eigenvector whose entries would
pass the largest number when the balancing is undone is scaled down as a whole.

From 400 rows on, the same steps work on blocks that fit the processor's fast memory. The reduction
takes 32 columns at a time (Dongarra, Sorensen and Hammarling, 1989). The iteration takes 16 shifts
in a sweep, 32 from 800 rows on and 64 from 1,200, and before each sweep looks in the last rows for
eigenvalues that are found already (Braman, Byers and Mathias, "The multishift QR algorithm", parts
I and II, 2002).

Either way it costs about 25n³ multiply-adds, and `eigvals` a good third of them; both give the same
eigenvalues to the last digit. On one core at 2.8 GHz, `eig` of 300 rows takes 90 ms and `eigvals`
42; of 1,000 rows 1.2 s and 0.6, and of 2,000 rows 10 s and 4.3, or 6.4 and 2.7 on four cores.
Raises `LinAlgError("Array must not contain infs or NaNs")` for such an entry, as NumPy does, and
`LinAlgError("Eigenvalues did not converge")` if the iteration does not converge within 100 steps
for an eigenvalue, the first time within 200, or from 400 rows on within 60 sweeps; panics when `a`
is not square.

Accuracy: the eigenvalues match NumPy's on matrices that break simple eigenvalue codes, among them
Jordan blocks, a matrix with entries from 10⁻¹⁰ to 10¹⁰, two eigenvalues 10⁻¹² apart and the
companion matrix of Wilkinson's polynomial, whose roots it finds closer to the exact ones than
NumPy does. A matrix that mixes entries near 1 with ones near 10⁻¹⁶⁰ or subnormal ones can still
give an eigenvector without correct digits, about as often as in NumPy. A defective matrix, one
without a full set of eigenvectors, gives eigenvalues with error near the square root of the
rounding error, in NumPy as here.

Differences from NumPy: the order of the eigenvalues is the algorithm's, and can differ from
NumPy's; sort them when the order matters. An `f32` matrix is computed in `f32` throughout, its
iteration stopping at `f32`'s machine epsilon, so its eigenvalues match NumPy's to about 4
significant digits. A complex matrix is not taken yet.

## `linalg.norm`

```python
def norm(x: Array[f64, 1], ord: f64 = 2.0) -> f64: ...
def norm(x: Array[f64, 2]) -> f64: ...
def norm(x: Array[f64, 2], ord: f64) -> Raises[f64, LinAlgError]: ...
def norm(x: Array[f64, 2], ord: str) -> Raises[f64, LinAlgError]: ...
def norm(x: Array[f64, 2], ord: f64 = 2.0, *, axis: int) -> Array[f64, 1]: ...
```

`norm(x)` is the length of a vector, the square root of the sum of the squares of its entries, such
as the distance of a point from the origin or the size of a residual. `norm(points, axis=1)` gives
the length of each row of a matrix, and `axis=0` that of each column.

```python
from math import inf
from linalg import norm


def main():
    points = Array([[3.0, 4.0], [6.0, -8.0], [0.0, 2.0]])
    print(norm(points, axis=1))
    step = Array([0.5, -2.0, 1.0])
    print(norm(step, 1), norm(step, inf))
```

prints

```text
[ 5. 10.  2.]
3.5 2.0
```

`ord` chooses another norm:

| `ord` | Of a vector, or of each line with `axis=` | Of a matrix |
| --- | --- | --- |
| not given | The length | The Frobenius norm: the square root of the sum of the squares of every entry |
| `2`, `-2` | For 2 the length, for -2 the last row of this table | The largest and the smallest singular value |
| `1`, `-1` | For 1 the sum of the sizes, for -1 the last row | The largest and the smallest sum of sizes down a column |
| `inf`, `-inf` | The largest and the smallest size | The largest and the smallest sum of sizes along a row |
| `0` | How many entries are not 0 | Panics |
| `"fro"` | Does not compile | The Frobenius norm |
| `"nuc"` | Does not compile | The nuclear norm, the sum of the singular values |
| Another number p | The sum of `\|x[i]\|**p` to the power `1 / p` | Panics |

- An `f32` array gives an `f32` result, through overloads like those above. A `complex128` array
  gives an `f64` one, from the sizes of its entries: a vector with any `ord`, a matrix by its
  Frobenius norm or with `axis=`.
- A matrix norm with `ord` returns `Raises[..., LinAlgError]`: 2, -2 and `"nuc"` need the singular
  values, which [`svdvals`](#linalgsvd-and-linalgsvdvals) cannot find for an infinite or NaN entry.
- An `ord` a matrix does not take panics with `Invalid norm order for matrices.`, and an `axis`
  past the second with `axis 2 is out of bounds for array of dimension 2`, where NumPy raises
  `ValueError`.
- An infinite entry gives `inf` and a NaN gives NaN. A vector without entries has length 0.
- An empty array has no smallest value, so `-inf` of an empty vector, and -1, -2 or `-inf` of a
  matrix with nothing to choose from, panics, as `min()` of an empty array does. NumPy raises
  `ValueError`.
- Cost: one pass, about 1.3 ms for a million `f64`s on one core.

Differences from NumPy: the length of `[3e200, 4e200]` is `5e200` and that of `[3e-200, 4e-200]`
is `5e-200`, where NumPy gives `inf` and 0, since the squares leave the range of `f64`. Where such a
sum overflows or loses digits, `norm` takes it again with the entries scaled by a power of two,
which costs a second pass. `axis` is written by its name, and takes one axis; there is no
`keepdims`, and `x` has one dimension or two.

## `linalg.lstsq`, `linalg.pinv` and `linalg.matrix_rank`

```python
def lstsq(a: Array[f64, 2], b: Array[f64, 1], rcond: f64 | None = None) -> Raises[tuple[Array[f64, 1], Array[f64, 1], int, Array[f64, 1]], LinAlgError]: ...
def lstsq(a: Array[f64, 2], b: Array[f64, 2], rcond: f64 | None = None) -> Raises[tuple[Array[f64, 2], Array[f64, 1], int, Array[f64, 1]], LinAlgError]: ...
def pinv(a: Array[f64, 2], rtol: f64 | None = None) -> Raises[Array[f64, 2], LinAlgError]: ...
def matrix_rank(a: Array[f64, 2], rtol: f64 | None = None) -> Raises[int, LinAlgError]: ...
```

`x, residuals, rank, s = lstsq(a, b)` finds the `x` for which the squares of `a @ x - b` add up to
the least: a fit of any sum of known curves, one column of `a` for each. This fits a straight line
and a wave to five measurements:

```python
from linalg import LinAlgError, lstsq
from math import sin


def main() -> Raises[None, LinAlgError]:
    times = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    heights = Array([1.0, 3.7, 4.8, 4.3, 3.5])
    curves = Array([[1.0, t, sin(t)] for t in times])
    x, residuals, rank, s = lstsq(curves, heights)
    print(x.round(3), residuals.round(4), rank)
```

```text
[1.006 1.001 1.992] [0.0008] 3
```

`residuals` holds the least sum of squares, one for each column of `b`. As in NumPy, it is empty
when `a` has no more rows than columns or when some columns follow from the others. Then many `x`
do equally well, and `lstsq` gives the shortest. `s` holds the singular values of `a`, and `rank`
counts those above `rcond` times the largest; the rest are taken as 0. Left out, `rcond` is the
machine epsilon times the longer side of `a`; `rcond=-1`, which older NumPy programs write, is the
machine epsilon alone. SciPy names it `cond`.

`pinv(a)` is the matrix that gives that `x` for any `b`, `pinv(a) @ b`, and is `inv(a)` where that
exists. To solve for one `b`, `lstsq` does less work. `matrix_rank(a)` is the `rank` alone.

All three go by singular values. `pinv` and `matrix_rank` call `svd` and `svdvals`. `lstsq` works out
no singular vector of `a`, only what the vectors make of `b`, and a matrix with many more rows than
columns is first reduced to a triangle, in blocks of rows that the cores share. On one core 300
points and 300 curves take 23 ms (NumPy 13) and 20,000 points and 100 curves 97 (NumPy 110).
They raise `LinAlgError` as `svd` does, and `lstsq` panics when `b` has not one row for each of `a`.
They take `f64` only.

## `linalg.expm`

```python
def expm(a: Array[f64, 2]) -> Array[f64, 2]: ...
def expm(a: Array[complex128, 2]) -> Array[complex128, 2]: ...
```

The exponential of a square matrix, as `scipy.linalg.expm`: the sum of `aⁿ / n!`. It is not
`exp(a)`, which takes the exponential of each entry. It solves an equation with constant
coefficients in one step: when `dy/dt == a @ y`, `y` at time `t` is `expm(a * t) @ y0`, and a
quantum state moves on by `expm(-1j * t * h) @ state` in units where ħ = 1. A decay of two steps,
one gram of the first kind at the start:

```python
from linalg import expm


def main():
    rates = Array([[-0.5, 0.0, 0.0], [0.5, -0.2, 0.0], [0.0, 0.2, 0.0]])
    print(expm(rates * 3.0) @ Array([1.0, 0.0, 0.0]))
```

```text
[0.22313016 0.54280246 0.23406738]
```

Panics when `a` is not square. A matrix with a value that is not finite gives NaN throughout, as in
SciPy. The method is SciPy's: scaling and squaring with the Padé approximant of degree 13, scaled by
the size of the powers of `a` (Al-Mohy and Higham, 2009). It costs six to eight matrix products, a
`solve` and one product for each squaring; a 4 by 4 matrix takes about 2 µs. Against 80
digits, 122 matrices with norms from 0.1 to 10¹⁰, half of them triangular, were off by at most 2e-13
of the largest entry.

## Files under `linalg`

`linalg` is one public file, `<std>/linalg.byn`, that re-exports each function and
`LinAlgError` from an internal file of its family, as `from linalg_factor import solve as solve`
([decision 0062](../decisions/0062-standard-library-reexports.md)). A program cannot import the
internal files, and a program's own `linalg_factor.byn` is never hidden by them. This table is
for those working on the library. A panic inside a function names the file it is in, such as
`<std>/linalg_factor.byn` for `solve`.

| File | Holds |
| --- | --- |
| `linalg_common` | `LinAlgError`, and `epsilon`, the machine epsilon of a float type, which the iterations of `eigh` and `svd` stop at; `scaling_power` and `reflection_power`, the powers of two a matrix or a tiny column is divided by first |
| `linalg_factor` | `lu_factor`, `lu_solve`, `solve`, `det`, `inv` and `cholesky` |
| `linalg_qr` | `qr`: Householder reflections, gathered into matrix products for a large matrix |
| `linalg_blocks` | Factoring and triangular solving in halves, which `linalg_factor` calls for large matrices: `factor_columns`, `solve_lower`, `solve_upper` and `factor_symmetric` |
| `linalg_banded` | `solve_banded`: LAPACK's `gbtf2`, and `gtsv` for three diagonals, once for real and once for complex numbers |
| `linalg_eigh_tridiagonal` | `eigh_tridiagonal` and `eigvalsh_tridiagonal`: the divide and conquer of `linalg_cuppen`, or bisection and inverse iteration for a few vectors |
| `linalg_complex` | The bodies of the `complex128` overloads of `lu_factor`, `lu_solve`, `solve`, `det`, `inv`, `cholesky` and `qr` |
| `linalg_symmetric` | `eigh` and `eigvalsh`, of one matrix or of two, and their Hermitian `complex128` overloads |
| `linalg_cuppen` | `eigh` of many rows: the reduction with its reflections gathered, and divide and conquer of the tridiagonal matrix |
| `linalg_tridiagonal` | The two steps of `eigh`: `tridiagonalize`, by Householder reflections, and `diagonalize`, the implicit QL iteration |
| `linalg_svd` | `svd` and `svdvals`, which choose the way by the size of the matrix |
| `linalg_jacobi` | `svd` of a small matrix: one-sided Jacobi rotations |
| `linalg_bidiagonal` | The reduction to a bidiagonal matrix, and the way back for the vectors |
| `linalg_divide` | Divide and conquer of the bidiagonal matrix |
| `linalg_join`, `linalg_secular` | What joining two halves takes for `svd` and `eigh` alike: ordering and turning vectors, and the roots of the secular equation |
| `linalg_vectors` | Products of a matrix and a vector for the reductions, shared by the cores when large |
| `linalg_eig` | `eig` and `eigvals`: balancing and Hessenberg reduction |
| `linalg_lstsq` | `lstsq`, `pinv` and `matrix_rank`, by singular values |
| `linalg_solution` | The shortest solution behind `lstsq`, with the reflections of `linalg_bidiagonal` turned on `b` alone |
| `linalg_expm` | `expm` |
| `linalg_norm` | `norm`: one overload for each type, and the generic functions behind them |
| `linalg_patterns` | `block_diag`, `toeplitz`, `hankel`, `circulant`, `companion`, `hilbert` and `hadamard` |
| `linalg_spaces` | `orth`, `null_space` and `polar`, by singular values |
| `linalg_triangular` | `solve_triangular`, `cho_factor`, `cho_solve` and `lu` |
| `linalg_hessenberg` | The reduction of a large matrix to Hessenberg form, a panel of columns at a time |
| `linalg_schur` | The shifted double QR iteration that `eig` ends with, for a small matrix or a small window of a large one |
| `linalg_multishift` | The same iteration for a large matrix, with many shifts in a sweep |
| `linalg_deflation` | The early deflation that finds converged eigenvalues of a large matrix, and the next shifts |
| `linalg_reorder` | The exchange of neighbouring eigenvalues that the deflation needs |
| `linalg_schur_vectors` | The eigenvectors, by back-substitution |
| `linalg_sweep` | The reflections of one sweep of that iteration, in windows that fit the fastest memory |

## `fft`

```python
def fft(x: Array[complex128, 1], n=None, axis=-1, norm=None) -> Array[complex128, 1]: ...
def fft(x: Array[complex128, 2], n=None, axis=-1, norm=None) -> Array[complex128, 2]: ...
def ifft(x: Array[complex128, 1], n=None, axis=-1, norm=None) -> Array[complex128, 1]: ...
def ifft(x: Array[complex128, 2], n=None, axis=-1, norm=None) -> Array[complex128, 2]: ...
def rfft(x: Array[f64, 1], n: int | None = None, *, norm=None) -> Array[complex128, 1]: ...
def irfft(x: Array[complex128, 1], n: int | None = None, *, norm=None) -> Array[f64, 1]: ...
def fftfreq(n: int, d: f64 = 1.0) -> Array[f64, 1]: ...
def rfftfreq(n: int, d: f64 = 1.0) -> Array[f64, 1]: ...
```

The module `fft` holds the discrete Fourier transform and its inverse, with NumPy's names and
its default scaling, `norm="backward"`. `fft` and `ifft` take real numbers too. The other scales,
`n`, `axis`, `fftshift` and the cosine and sine transforms are on [Cosine transforms, lengths and shifts](fourier-transforms.md):

- `fft(x)[k]` is the sum over `j` of `x[j] * exp(-2πi jk / n)`, not scaled.
- `ifft(x)` is the same sum with `+2πi`, divided by n, so `ifft(fft(x))` gives back `x` up to
  rounding.
- `rfft(x)` transforms real samples and keeps the first n // 2 + 1 frequencies, since the rest
  are their complex conjugates. `irfft(x, n)` turns such a half spectrum back into n real
  samples; `n` defaults to 2 * (len(x) - 1), so give it for an odd number of samples. It ignores
  the imaginary part of the first entry, and of the last for an even `n`, NaN and ∞ included.
- An input that holds NaN or ∞ has no transform. Every entry then comes out as ∞ or NaN, but which
  of the two, and in which part, follows from how the length is factored, in NumPy as here: NumPy
  gives `inf+0j` for `[inf, 0, ...]` at length 29 and `nan+nanj` at length 101. Baryon gives
  `inf+nanj` at length 3 and `nan+nanj` at 29. Test the input with `isfinite`, not the result.
- `fftfreq(n, d)` and `rfftfreq(n, d)` give each entry's frequency, in cycles per unit of `d`,
  the sample spacing. Each panics when `n` is below 1 or `d` is 0, where NumPy raises.

```python
from math import cos, pi
from fft import rfft, rfftfreq


def main():
    n = 64
    samples = Array.zeros(n)
    for j in range(n):
        samples[j] = cos(2.0 * pi * 5.0 * j / n)  # 5 cycles over the window
    spectrum = rfft(samples)
    frequencies = rfftfreq(n, 1.0 / n)
    strengths = abs(spectrum)
    peak = strengths.argmax()
    print(frequencies[peak], round(strengths[peak], 6))
```

prints

```text
5.0 32.0
```

Any length works. A power of two uses the radix-2 algorithm. A length whose prime factors are all 23
or less, such as 1000, 3072 or 10⁶, uses a mixed-radix algorithm, one pass for each factor, at most
about three times the time of a power of two near it. Any other length uses Bluestein's algorithm,
three power-of-two transforms of at least twice the length, so it costs about eight times as much.

From 65 536 points on a transform runs on every core, with the same bits on any number of them, and
holds two to three arrays the size of its result while it works. A power of two does so from 2¹⁸
points on, since up to there one core is as fast, and Bluestein's algorithm from 65 537. These are
times in milliseconds of `fft`, beside NumPy's, which uses one core, on a 2.3 GHz Xeon:

| Points | One core | Four cores | NumPy |
| ---: | ---: | ---: | ---: |
| 1024 | 0.008 | 0.008 | 0.009 |
| 65 536 | 1.1 | 1.1 | 1.1 |
| 2²⁰ | 35 to 42 | 20 | 22 |
| 10⁶ | 51 | 21 | 15 |
| 1 000 003, a prime | 310 | 170 | 140 |
| 2²² | 200 | 100 | 130 |

`rfft` and `irfft` cost what `fft` costs, where NumPy's cost about half of its `fft`. The twiddle
factors come from `cos` and `sin` for each angle in one eighth of the circle, never from repeated
multiplication, and the rest are those mirrored, so the error stays within a few units in the last
place of the largest entry, as NumPy's does. Bluestein's
algorithm scales an input above 2⁵⁰⁰ by a power of two, so values up to the largest `f64` work.

Differences from NumPy: `rfft` and `irfft` take a vector and have no `axis`; an empty input panics, where NumPy raises `ValueError`.

## `fft.fft2` and the other two-dimensional transforms

```python
def fft2(x: Array[complex128, 2], s=None, axes=(-2, -1), norm=None) -> Array[complex128, 2]: ...
def ifft2(x: Array[complex128, 2], s=None, axes=(-2, -1), norm=None) -> Array[complex128, 2]: ...
def rfft2(x: Array[f64, 2], s=None, axes=(-2, -1), norm=None) -> Array[complex128, 2]: ...
def irfft2(x: Array[complex128, 2], s=None, axes=(-2, -1), norm=None) -> Array[f64, 2]: ...
```

The transforms of a matrix, such as an image or a field on a grid, with NumPy's names and
scaling; `fft2` and `ifft2` take real numbers too, and [the page on
lengths](fourier-transforms.md#the-transforms-of-a-matrix) has `s`, `axes` and `norm`. `fft2(x)` is `fft` of each row, then of each column of the result; `ifft2` inverts it,
divided by the number of entries. `rfft2(x)` transforms a real m × n array and keeps n // 2 + 1
columns, the rest being complex conjugates; `irfft2(x, s)` turns it back into a real array of
shape `s`, which defaults to `x`'s rows and 2 * (columns - 1) columns, as for `irfft`. Each side can have any length, a power
of two being the cheapest; an m × n transform costs about m n (log m + log n) operations, runs on
every core and holds two more arrays of the size of `x` meanwhile. The result has the same bits on
any number of cores, those of `fft` on each line. From 64 lines up it is far faster than a loop
that calls `fft` on each row and column, whose tables it computes only once.

```python
from math import cos, pi
from fft import irfft2, rfft2


def main():
    n = 8
    image = Array.zeros((n, n))
    for i in range(n):
        for j in range(n):
            image[i, j] = cos(2.0 * pi * (2 * i + 3 * j) / n)  # a wave 2 rows, 3 columns per window
    spectrum = rfft2(image)
    peak = (0, 0)
    for k in range(spectrum.shape[0]):
        for m in range(spectrum.shape[1]):
            if abs(spectrum[k, m]) > abs(spectrum[peak[0], peak[1]]):
                peak = (k, m)
    print(peak, round(abs(spectrum[peak[0], peak[1]]), 6))
    back = irfft2(spectrum)
    print(round(abs(back[5, 1] - image[5, 1]), 12))
```

prints

```text
(2, 3) 32.0
0.0
```

Differences from NumPy: no `axes` or `norm` argument. For three or four dimensions, use
[`fftn` and `ifftn`](#fftfftn-and-fftifftn).

## `fft.fftn` and `fft.ifftn`

```python
def fftn(x: Array[complex128, 1]) -> Array[complex128, 1]: ...
def fftn(x: Array[complex128, 2]) -> Array[complex128, 2]: ...
def fftn(x: Array[complex128, 3]) -> Array[complex128, 3]: ...
def fftn(x: Array[complex128, 4]) -> Array[complex128, 4]: ...
def ifftn(x: Array[complex128, 1]) -> Array[complex128, 1]: ...
def ifftn(x: Array[complex128, 2]) -> Array[complex128, 2]: ...
def ifftn(x: Array[complex128, 3]) -> Array[complex128, 3]: ...
def ifftn(x: Array[complex128, 4]) -> Array[complex128, 4]: ...
```

The transform over every axis of an array, such as a field on a three-dimensional grid, as
NumPy's `fftn` and `ifftn`. There is one overload for each rank from 1 to 4
([decision 0067](../decisions/0067-library-overloading.md)), and the call picks the one that
fits: for a vector `fftn` is `fft`, and for a matrix it is `fft2`. The transform runs along the
last axis first, then each axis before it, as NumPy's does, so `fftn(x)[k]` is the sum of every
`x[j]` times `exp(-2πi j·k / n)` along each axis. `ifftn` inverts it, divided by the number of
entries, so `ifftn(fftn(x))` is `x` up to rounding.

Each side can have any length, with the costs `fft` gives a side. N entries cost about
N log N operations and one copy of `x`; each line along an axis is copied into a contiguous
vector before it is transformed, so a transform along the first axis reads memory in order too.

Differences from NumPy: ranks 1 to 4 only, where NumPy takes any rank, and `x` must be
`complex128`, where NumPy also takes a real array, so real samples go into a complex array
first. No `s`, `axes` or `norm` argument. An empty array panics, where NumPy raises `ValueError`.

## Files under `fft`

`fft` is the public file `<std>/fft.byn`, which defines the one- and two-dimensional transforms
and re-exports the other names from internal files, as `linalg` does
([decision 0062](../decisions/0062-standard-library-reexports.md)). A program cannot import the
internal files. A panic inside a transform names the file it is in.

| File | Holds |
| --- | --- |
| `fft` | `fft`, `ifft`, `rfft`, `irfft`, `fftfreq`, `rfftfreq`, `fft2`, `ifft2`, `rfft2` and `irfft2` |
| `fft_axes` | `fftn` and `ifftn`, one overload for each rank from 1 to 4 |
| `fft_cosine` | `dct`, `idct`, `dst` and `idst`, and their forms for both axes of a matrix |
| `fft_shift` | `fftshift`, `ifftshift`, `next_fast_len` and `prev_fast_len` |
| `fft_engine` | The transform of one vector, radix-2, mixed-radix or Bluestein's by its length |
| `fft_lines` | The transforms of a matrix's rows and columns, 32 lines at a time on every core, with the bits `fft_engine` gives each line; a line alone goes to `fft_long` |
| `fft_passes` | The passes that transform many lines at once, which `fft_lines` and `fft_long` share |
| `fft_long` | The transform of one long vector in two steps on every core, with the bits of `fft_engine`, which it calls for a short one |
| `fft_powers` | The transform of a power of two, in blocks that fit the processor's cache, and the twiddle factors |
| `fft_real` | What `rfft` and `irfft` do around the complex transform |

