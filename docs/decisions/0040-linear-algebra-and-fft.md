# 0040. `linalg` and `fft` follow NumPy and are written in Baryon

Status: Accepted, amended 2026-11-11
Date: 2026-11-11
Roadmap: 3.10

## Context

Roadmap 3.10 adds linear algebra and fast Fourier transforms. The chief designer settled the split
on 2026-11-10: matrix multiply, solve, LU, Cholesky, QR, symmetric eigenvalues and the FFT are
written natively, in Baryon and its runtime, and tested against NumPy and SciPy; LAPACK is used
underneath only for general eigenvalues and the singular value decomposition; and the system
BLAS, or Accelerate on macOS, is an opt-in for peak matrix-multiply speed. Users see only
Baryon. The design plan names the modules `linalg` and `fft`.

That leaves the questions every user of the modules meets, and that are hard to change once
programs depend on them:

1. What the functions are called and what they return.
2. What happens when a matrix cannot be solved or factored: a singular matrix in `solve`, a
   matrix that is not positive definite in `cholesky`.
3. Which element types they take.
4. What a result is tested against, and whether it is reproducible.
5. Where the code lives.
6. How LAPACK and the opt-in BLAS reach a program.

## Decision

The chief designer accepted this on 2026-11-11: a singular matrix raises `LinAlgError`, as NumPy does, and the record as written.

### Names: NumPy's, then SciPy's

The modules are `linalg` and `fft`, and each function has NumPy's name, arguments and result:
`linalg.solve(a, b)`, `linalg.inv(a)`, `linalg.det(a)`, `linalg.cholesky(a)`, `linalg.qr(a)`,
`linalg.eigh(a)`, `linalg.eigvalsh(a)`, `linalg.eig(a)`, `linalg.svd(a)`, `linalg.norm(x)`;
`fft.fft(x)`, `fft.ifft(x)`, `fft.rfft(x)`, `fft.irfft(x)`, `fft.fftfreq(n, d)`. A function
NumPy lacks takes SciPy's name from `scipy.linalg`: `linalg.lu_factor(a)` and
`linalg.lu_solve(lu, piv, b)`. Porting `np.linalg.solve(a, b)` means writing
`linalg.solve(a, b)`. A function that returns several arrays returns a tuple of them, as NumPy
does: `q, r = linalg.qr(a)`, `w, v = linalg.eigh(a)`.

Where a function differs from NumPy, its reference entry says so in a "Differences from NumPy"
line. `linalg.lu_solve` takes the factors as two arguments, `lu` and `piv`, where SciPy takes the
tuple `(lu, piv)`.

### Failures: shapes panic, singular matrices raise `LinAlgError`

Shapes that do not fit, such as a matrix that is not square or a right-hand side of the wrong
length, are bugs, and panic, as mismatched shapes in whole-array arithmetic do. The message says
what does not fit, such as `solve needs b as long as a has rows`; it can name the lengths,
since a failed `assert` prints the value of its message (roadmap 1.7.44).

A matrix the algorithm cannot handle is an expected failure: a stiffness matrix with a loose
node, a covariance matrix that rounding made indefinite. It raises `linalg.LinAlgError`, as
NumPy raises `numpy.linalg.LinAlgError`, with NumPy's message:

```python
class LinAlgError(Exception):
    """A matrix that a linear algebra function cannot solve or factor."""

    message: str  # NumPy's text, such as "Singular matrix"
```

So `solve` is `def solve(a: Array[f64, 2], b: Array[f64, 1]) -> Raises[Array[f64, 1],
LinAlgError]`, and a caller handles the error or lists it in its own `Raises`, as for
`ValueError` from `float(text)` ([decision 0037](0037-reading-numbers-from-text.md)). `solve`,
`inv` and `lu_factor` raise it when a pivot is exactly zero, as LAPACK's `getrf` reports and NumPy
raises; a matrix that is merely ill-conditioned gives a result, as in NumPy. `det` of a singular
matrix is `0.0`, not an error. `cholesky` raises it when a diagonal entry is not positive. `eigh`,
`eig` and `svd` raise it when the iteration does not converge.

### Element types: `f64` first

The first slices take `f64` matrices and vectors, and `fft` takes `f64` or `complex128` arrays and
returns `complex128`. `f32`, `complex64` and `complex128` matrices follow once library functions
can be generic over float types. NumPy converts integer arrays to `float64`; here an integer array
is a type error that suggests converting it, since every conversion is a call
([decision 0014](0014-number-conversions-are-calls.md)).

### Results: checked against NumPy, reproducible everywhere

Each function is tested against results recorded from NumPy and SciPy, to a tolerance stated in
its test and scaled by the matrix's condition number: the last bits differ, because LAPACK's
blocked algorithms add in their own order. Eigenvectors and singular vectors are compared up to
sign, which NumPy does not fix either. `fft` matches NumPy's pocketfft to within a few units in
the last place relative to the largest magnitude.

The native code fixes its order of operations, so a Baryon result has the same bits on every
machine and every run, as `sum` and `dot` do.

### Code: Baryon library files

`linalg` and `fft` are standard-library files written in Baryon, `<std>/linalg.byn` and
`<std>/fft.byn`, shipped in the compiler as [decision 0038](0038-standard-library-in-baryon.md)
describes. They are ordinary Baryon: loops over arrays, compiled with the program, inlined and
vectorized like its own code. Where they are slower than Fortran, the gap is a gap in the compiler,
and goes to roadmap 3.1 to 3.3, not around them. The matrix product stays the operator `@`.

### `eig` and `svd`: native too, LAPACK only if evidence asks

Amended (see the end of this record): `eig` and `svd` are written in Baryon like the rest of
`linalg`, not called from LAPACK. `eig` balances, reduces to Hessenberg form and runs the shifted
double QR iteration (EISPACK's `balanc`, `orthes` and `hqr2`); `svd` uses one-sided Jacobi
rotations. Both are tested against results recorded from NumPy on matrices chosen to break them.
No program needs LAPACK installed. If a case turns up that the native code gets wrong and LAPACK
gets right, LAPACK's `dgeev` and `dgesdd` can replace them behind the same functions, linked only
into a program that calls them.

### BLAS: an opt-in

The opt-in BLAS is the build option `--blas`: `baryon build --blas` and `baryon run --blas` make
`@` of `f64` and `f32` matrices call `cblas_dgemm` and `cblas_sgemm` from OpenBLAS on Linux and
Accelerate on macOS. Without it, `@` is compiled code with a fixed order. The opt-in gives up the
same-bits guarantee, as NumPy does, and its reference entry says so.

## Alternatives

- **Panic on a singular matrix.** Shorter to call: `x = linalg.solve(a, b)` with no `Raises`. But
  a singular matrix often comes from data, not from a bug, and a panic cannot be caught, so a
  sweep over many systems would die at the first bad one. NumPy users expect `LinAlgError`.
- **`numpy.linalg` as the module path.** Ports would change less, but Baryon is not NumPy, and the
  design plan's `linalg` and `fft` read as Baryon's own.
- **Everything in the Rust runtime.** Faster to write the first time, but it would hide the
  compiler's speed gaps behind hand-tuned Rust, and the chief designer asked for true Baryon.
- **LAPACK for everything.** Fastest to ship, but it is the wrapped C library the chief designer
  ruled out, it needs LAPACK installed for every program that solves a system, and its results vary
  by machine.

## Consequences

- Every function costs one Baryon file section and its tests, with no new compiler code, until a
  function needs something the language cannot express yet.
- A caller of `solve`, `inv`, `cholesky` and the decompositions writes `Raises[..., LinAlgError]` or
  a `try`, as for any fallible call.
- No program needs LAPACK installed, `eig` and `svd` included.
- `--blas` is the first build option after `--release`.

## Amendment, 2026-11-11: `eig` and `svd` in Baryon

The chief designer accepted this amendment on 2026-11-11.

The first version of this record called LAPACK's `dgeev` and `dgesdd` for `eig` and `svd`. Calling
them needs compiler plumbing that does not exist yet (built-ins in `mir`, a foreign call in the
runtime, linking a library only when a program calls it) and LAPACK on every Linux machine and CI
runner that builds such a program. The native versions took one pull request with no compiler
change, and match NumPy on the hard cases the tests list: Jordan blocks, badly scaled and graded
matrices, nearly repeated and complex conjugate eigenvalues, companion matrices, zero and
rank-deficient matrices. They are slower than LAPACK on large matrices, about ten times for an
`svd` of 300 × 300, a gap for roadmap 3.1 to 3.3 to close as for the rest of `linalg`.

## Amendment, 2026-11-14: how `--blas` links on Linux

The chief designer chose dynamic linking on 2026-11-14 (roadmap 3.10.2).

On Linux, a program built with `--blas` is linked with `-lopenblas`, the shared library. It adds
nothing to the program's size, but the machine that runs the program needs OpenBLAS's shared
library (the `libopenblas0` package); without it the program does not start, and the system's
loader names `libopenblas.so.0`. The other option, linking `libopenblas.a` into the program, made
every program about 27 MB larger, because OpenBLAS carries kernels for every processor. The
machine that builds needs `libopenblas-dev`; a build without it stops with an error that says how
to install it, and never falls back to compiled loops, since the flag asked for BLAS. macOS links
Accelerate, which is part of the system. A program built without `--blas` refers to no BLAS
library: the runtime receives `cblas_dgemm` or `cblas_sgemm` only as an address that the compiled
program passes in.

## Note, 2026-12-24: one kernel for `@` in the runtime

`@` of two `f32` or `f64` matrices, large enough to gain from it, is now multiplied by a kernel in
the Rust runtime instead of a compiled loop nest (roadmap 3.10.15). The kernel is written for the
widest registers the processor has, and is chosen when the program runs. Baryon code cannot make
that choice yet: it is compiled once, for every processor of its kind.

No result changes. Each entry adds its products in the order the loops used, and rounds each
product and each sum, without a fused multiply-add. That instruction rounds once for both and not
every processor has it, so it would tie the bits to the machine. Leaving it out costs time on
1000 × 1000 matrices: 43 ms instead of 30 with AVX-512, and 67 instead of 62 with AVX2.

Everything else in `linalg` stays in Baryon, as this record decided.
