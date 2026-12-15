# `optimize` oracle fixtures

These pre-computed JSON manifests were generated on Linux x86-64 using:

- Python `3.12.16`
- `numpy 2.5.5`
- `scipy 1.18.1`
- `mpmath 1.4.1`

CI does not install Python or `SciPy`. The `oracle` target compiles and runs Baryon programs via
`baryon build` and verifies them against these committed manifests.

## Scope

Covers `optimize` (`roadmap 3.20.1`–`3.20.3`, `3.20.6`, `3.20.7`):

- Scalar bracketing root finders: `brentq`, `brenth`, `ridder`, `bisect`, `RootResults`
- Open scalar root finders & dispatcher: `newton` (secant, Newton, Halley), `root_scalar`
- 1-D minimization: `minimize_scalar` (`"brent"`, `"golden"`, `"bounded"`, `MinimizeScalarResult`)
- Multivariate minimization: `minimize(..., method="Nelder-Mead" | "nelder-mead")` (bounded and
  unbounded, `MinimizeResult`), `minimize(..., method="L-BFGS-B" | "l-bfgs-b")` (`LbfgsbResult`)
- Nonlinear least squares & curve fitting: `least_squares(..., method="lm" | "trf")`,
  `LeastSquaresResult`, `curve_fit(..., method="lm")`

## Regenerating

From `crates/driver/tests/oracle/fixtures/optimize/`, run:

```sh
PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 --with scipy==1.18.1 \
    --with mpmath==1.4.1 python3 generate.py
```

## Manifests

- `brackets.json`: reversed brackets, exact endpoints, `-0.0` / `a == b` brackets, tiny/huge
  scales, negative roots, quintuple/Wilkinson/rational/step/infinite-endpoint brackets,
  `maxiter=0/1`, 3-arg `args`, transcendental `mpmath` (50-digit) roots, and `ValueError`/
  `RuntimeError` messages.
- `newton_scalar.json`: exact-root start, `x0 <= 0`, secant swap/noswap, Halley damping fallback,
  multiple roots, `rtol`/`tol`, zero derivative at iteration `0` and `> 0`, secant `q1 == q0`
  stagnation, all 7 `root_scalar` methods (including `method="newton"` without `fprime`), and
  transcendental `mpmath` checks.
- `minimize_scalar.json`: downhill bracket walks (left, right, 2-pt, reversed 3-pt), unbracketed
  flat/NaN recovery, `tol`/`xtol`/`xatol` precedence, negative `xtol`, degenerate `(2.0, 2.0)`
  bounds, `maxiter=0/1`, mid-search NaN, transcendental `mpmath` minima, and error messages.
- `nelder_mead.json`: 1-D, Beale, Booth, Matyas, Himmelblau, Rosenbrock, 4-D Powell/Wood, 5-D
  adaptive vs non-adaptive, verified shrink step & mid-shrink `maxfev` cutoff, `tol`/`xatol`/
  `fatol`, `maxiter`/`maxfev` exhaustion (`0`, `1`), `initial_simplex`, NaN vertex, bounded boxes,
  out-of-bounds `x0` and reflected `initial_simplex`, half-infinite, equal/broadcast/`NaN` bounds,
  `centroid_symmetry`, full `final_simplex` and `final_values`.
- `lbfgsb.json`: unconstrained and box-constrained Rosenbrock (2-D and 6-D with `maxcor` wrap),
  2-point forward FD vs analytic `jac`, `args=`, length-1 bounds broadcast, 3-D bowl, 1-D
  quadratic, 0-D empty `x0`, all-fixed and partial-fixed bounds, half-infinite and `NaN` bounds,
  `maxiter`/`maxfun`/`maxcor=0`/`ftol < 0`/`maxls=1` limits, `tol`/`gtol`/`eps`, non-smooth
  `ABNORMAL: ` restart/abort, `centroid_symmetry`, and `ValueError` validation messages.
- `least_squares_cf.json`: Moré-Garbow-Hillstrom suite (Freudenstein-Roth, Brown badly scaled,
  Beale, Powell singular, Wood, Kowalik-Osborne, Bard), `1e-120` / `1e120` scaling (`enorm`),
  all 5 `least_squares` statuses (`0..4`), `diff_step` edges, rank-deficient Jacobian, `curve_fit`
  non-trivial `qrfac` pivoting, `sigma` / `absolute_sigma`, `m == n`, exact-zero residual,
  singular Jacobian, transcendental models, and `ValueError`/`RuntimeError` cases.
- `trf.json`: Trust Region Reflective (`method="trf"` default) across bounded/unbounded/tight/
  broadcast boxes, active constraints (`active_mask`), `x0` on bound, Moré-Garbow-Hillstrom
  problems, underdetermined/rank-deficient/empty problems, `x_scale`, all 5 `loss` functions
  (`linear`, `soft_l1`, `huber`, `cauchy`, `arctan`) with FD and analytic `jac`, all 5 statuses
  (`0..4`) with `None` tolerances, Photutils 2-D Gaussian PSF fits, and `ValueError` edges.

## Documented differences and platform/BLAS notes

Per [`docs/reference/optimize.md`](../../../../../../docs/reference/optimize.md):

- **Exact bracket endpoints**: when `f(a) == 0` or `f(b) == 0`, Baryon sets
  `RootResults.iterations = 0`, avoiding `SciPy`'s uninitialized C integer.
- **L-BFGS-B all-fixed bounds**: when `lb == ub` on every coordinate, `SciPy` omits `status`,
  `nit`, and `jac` (yielding `None`); Baryon's typed `LbfgsbResult` reports `status=0`, `nit=0`,
  and `jac=Array.fill(n, nan)` alongside `fun=fun(lb)`, `nfev=1`, `njev=0`, and
  `message="All independent variables were fixed by bounds."`.
- **`least_squares` `grad`/`optimality` and `cost`**: `SciPy` computes `J.T.dot(f)` and `np.dot`
  via `OpenBLAS`, while `optimize_least_squares.byn` computes `cost` via sequential `math.fma`,
  producing 1–2 ULP differences on non-zero costs (`cost == 0.0` remains bit-exact; `cost` is
  checked within `1e-14`, `grad`/`optimality` within `1e-11`). For `method="trf"`, Baryon's
  `linalg.svd` uses Jacobi/Givens SVD rather than LAPACK divide-and-conquer, so singular vectors
  can round differently by a few ULPs on well-conditioned problems and choose another solution on
  ill-conditioned rank-deficient or flat problems.
- **`curve_fit` `pcov`**: `SciPy` forms `(R^-1)(R^-1)^T` through `OpenBLAS`, so `pcov` is
  checked to ~11–13 digits rather than raw bit equality.
- **Transcendental cases**: `sin`/`cos`/`exp`/`log` cases use platform-safe numerical tolerances
  (`1e-12`–`1e-10`) alongside 50-digit `mpmath` reference checks.
