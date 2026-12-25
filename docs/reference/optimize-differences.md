# Differences from `scipy.optimize`

Signature, error-handling, and measured numerical accuracy differences between Baryon's
[`optimize`](optimize.md) module and SciPy 1.18.1
([decision 0071](../decisions/0071-optimize-api.md)).

- `full_output` must be a literal, and `full_output=True` must be passed by keyword.
- Bad tolerances panic where SciPy raises `ValueError`.
- `RootResults` has attributes but is not a dict.
- With `full_output=True`, a call whose bracket end is a root gives `iterations` 0, where SciPy
  gives whatever its C left in an unset variable.
- `curve_fit` takes a model of separate parameters, `f(x, a, b)`, for up to six of them, each an
  `f64`. One with more takes them as one array, `f(x, p)`, and then needs `p0`, since the array does
  not say how many there are, unless `bounds` have an element for each. `p0` is a list,
  `p0=[10, 2, 0]`, or an array; for a model of one array, and for the two `bounds`, only an array.
  One of the wrong length panics, where SciPy raises `TypeError` when it calls the model. For a
  model of one parameter, `f(x, a)`, `p0` is a number, and so are the two `bounds`: `p0=1.0`, where
  SciPy also takes `p0=[1.0]`. The error for a list or an array there shows the number to write.
- `curve_fit` takes `xdata`, `ydata` and `sigma` as one-dimensional `f64` arrays: no
  two-dimensional `xdata`, covariance matrix `sigma` or scalar `sigma`. It has no `jac`,
  `check_finite`, `nan_policy`, `full_output` or `diag`. `method` is `"lm"` without `bounds` and
  `"trf"` with them, also where every bound is infinite, for which SciPy takes `"lm"`; there is no
  `"dogbox"`. A scalar bound is an array of one element, `Array([0.0])`.
  A NaN or infinite `xdata` or `ydata` panics with the message of the `ValueError` SciPy raises
  with its default `check_finite=True`.
- `curve_fit` gives a `pcov` of infinities without SciPy's `OptimizeWarning`.
- `least_squares` supports `method="trf"` (default) and `method="lm"`; `"dogbox"`, finite-difference
  `jac` strings (`"2-point"`, `"3-point"`), `x_scale="jac"`, `tr_solver="lsmr"`, `jac_sparsity`,
  `kwargs`, `callback` and `verbose` are not built. `bounds` takes a `(lb, ub)` pair of 1-D arrays
  (with `-inf`/`inf` and length-1 broadcast rather than scalars or a `Bounds` object), and
  `x_scale` takes an `Array[f64, 1]` (length 1 or `n`) or `None`. Invalid `bounds`, `x_scale`,
  tolerances, `max_nfev`, `f_scale`, or `jac` shape panic with SciPy's messages, while non-finite
  `f0` or `linalg.svd` failure raise `ValueError`. Its result is a `LeastSquaresResult` struct
  instead of an `OptimizeResult` dict.
- For `method="trf"`, a start on or next to bounds near the largest `f64` stays finite: where
  SciPy's midpoint `0.5 * (lb + ub)` or its shift off a bound overflows to an infinity, the
  midpoint is taken as `0.5 * lb + 0.5 * ub`, or the start stays on its bound.
  A singular value past about 5.6e51 no longer stalls: where `denom ** 3` in Moré's secular
  derivative overflows, the same term is formed without the cube, and the fit can end elsewhere:
  for residuals `x0 - 1`, `1e62 * (x1 - 2)` and `x0 + x1` under `loss="cauchy"`, Baryon reaches
  a cost of 1.0986 where SciPy reports success at its start, with a cost of 143.45. A scaled
  Jacobian whose singular value squared overflows `f64`, as with `x_scale=[1e300, 1e-300]`,
  still stalls at the start, as in SciPy.
  A robust loss that is not finite for finite residuals, from an `f_scale` whose square
  overflows or underflows to 0 or a residual over `f_scale` whose square overflows, raises
  `ValueError("The robust loss of the residuals is not finite.")`, where SciPy raises
  `OverflowError` or fails later in its SVD.
  Residuals that turn NaN or infinite after a finite start shrink the radius to a quarter of
  the step and try again, as in SciPy. When they stay so until the step is nothing, SciPy
  calls `fun` at `x` itself and may report success; Baryon stops at `x` with status -3 and
  `success=False`, under the message
  ``Stopped because no finite trial point near `x` gave finite residuals.``
  A trial point holding a NaN is called as in SciPy, so residuals that stay NaN there run out
  the evaluations with status 0, but finite residuals there, which SciPy would accept, stop
  Baryon at `x` with status -3 too. SciPy has no status -3.
- For `method="lm"`, `grad` and `optimality` are summed in a different order than OpenBLAS sums
  them, so where the gradient nearly cancels they agree to fewer digits. For `method="trf"`,
  Baryon's `linalg.svd` uses Jacobi SVD rather than LAPACK divide-and-conquer (from 1,000
  residuals on, of the small square factor of the Jacobian, roadmap 4.7.42, found a block of rows at
  a time from 8,192 residuals on, roadmap 4.2.14.19), producing exact
  bit matches on simple trajectories and small ULP differences where singular vectors round:
  - Bit-exact results: 18 of the 48 TRF oracle cases (empty/exact cases, unbounded and
    active-bound Rosenbrock including tight/broadcast boxes, `mgh_brown_bad_fd`, `mgh_beale`,
    `1e-120`/`1e120` scaling, `x_scale` broadcast and bounded analytic `jac`, and `diff_step`
    edges) match SciPy 1.18.1 to the bit across all fields and counts. Two more cases
    (`rosen_bounded_active_fd` and the bounded 7x7 Photutils 2-D Gaussian PSF fit with analytic
    `jac`) also match `x`, `fun`, `jac`, `active_mask`, `nfev`, `njev`, and `status` to the bit,
    differing only in `cost` (at most 1 ULP, `3.47e-18`) and `grad`/`optimality` (`<= 1.95e-16`).
  - Analytic `jac` with robust losses (`soft_l1`, `huber`, `cauchy`, `arctan`): all four match
    SciPy's `nfev`, `njev`, and `status`, agreeing within `2.77e-10` (`1.26e-10` relative) in `x`
    (`soft_l1`: 1 ULP / `5.55e-17`; `huber`: `2.10e-14`; `cauchy`: `5.63e-14`), `2.69e-10` in
    `fun`, `6.07e-9` (`9.48e-9` relative) in `jac`, `2.08e-17` in `cost`, and `1.56e-10` in
    `grad` and `optimality`.
  - Well-conditioned finite differences (no `jac`) and FD 2-D Gaussian PSF: across 19 cases,
    `x` agrees within `3.96e-8` (`2.07e-7` relative; FD PSF within `8.95e-11` / `2.99e-11`
    relative in `x` and `6.94e-17` in `cost`), `jac` within `1.19e-7` (`1.36e-6` relative),
    `fun` within `7.34e-8`, `cost` within `1.69e-7` (`<= 1.39e-13` except `xscale_vec`), and
    `grad`/`optimality` within `7.34e-7`, matching `status` on all 19 and `nfev`/`njev` on 18.
  - Ill-conditioned, extreme-scale, and flat-cliff cases: on `rank_deficient` and
    `underdetermined_m1_n2`, `x` agrees within `1.42e-7` (`fun` within `3.78e-12`, `cost` within
    `2.22e-16`). On `scale_med_giant` (`1e40` residual scale, `nfev=5`), `x` agrees within
    `7.74e-10` (`2.90e-10` relative) and `cost` within `1.97e-16` relative, stopping by `xtol`
    (`status=3`) rather than `4` with `1.49e71` gradient cancellation noise (`1e80` scale). On
    unbounded linear-loss exponential fits (`loss_linear_fd`, `loss_linear_jac`) sliding to
    `max_nfev=300` along a singular cliff, `cost` agrees within `9.24e-6` (`1.05e-6` relative)
    while `x` shifts up to `224` (`10.7%` relative) near `x[0] = -2200`.
- `newton`'s `fprime` and `fprime2` must be passed by keyword, and its `args` is its third
  parameter, where SciPy's third is `fprime`. `x0` is one `f64`: no array of starting points
  and no complex roots. With `disp=False` a failed search gives no `RuntimeWarning`.
- `root_scalar` needs `method` written as a literal, where SciPy picks one from the arguments
  given. Its `bracket` is a tuple of two `f64`s. `fprime=True` and `fprime2=True`, for an `f`
  that gives its derivatives too, and `options=` are not built. An `f` that gives NaN in a
  bracketing search raises `ValueError`, where SciPy's `root_scalar` gives a `RootResults` whose
  `flag` is the message and whose `iterations` is NaN.
- `minimize_scalar`'s `bracket` is a list, and its options are keyword arguments, not an
  `options` dict. `bounds` with `"brent"` or `"golden"` is a compile error, where SciPy raises
  `ValueError`; `tol` with `"bounded"` gives no `RuntimeWarning`, and `disp` and a callable
  `method` are not built. Its result is a struct named `MinimizeScalarResult`, whose `status`
  is None for `"brent"` and `"golden"`, where SciPy's `OptimizeResult` has no `status`.
- `minimize` takes `method` by keyword as a literal. What BFGS, CG, Newton-CG and `root` do
  differently is on [their page](optimize-methods.md#differences-from-scipy). Options are keyword
  arguments rather than an `options` dict, and `callback`, `return_all`, `disp`, `iprint` and
  `jac=True` (a single callable returning `(fun, jac)`) are not built.
- Both `"Nelder-Mead"` and `"L-BFGS-B"` take `bounds` as a `(lb, ub)` pair of 1D arrays with
  `-inf` and `inf` for unbounded coordinates (and length-1 broadcast), rather than SciPy
  `minimize`'s list of pairs or `Bounds` object. Invalid `bounds` panic in `"Nelder-Mead"` and
  raise `ValueError` in `"L-BFGS-B"`, which also raises it for a lower bound of `inf` or an
  upper bound of `-inf`, where SciPy fails with a `KeyError`, and for an `eps` that is NaN or
  infinite, where SciPy takes a NaN step and reports success at `x0`.
- `"L-BFGS-B"` reports failure on NaN, where SciPy may report success: status 3, which SciPy
  does not use, and `success=False`. From a trial point where the objective is NaN, such as one
  outside a logarithm's domain, the line search steps back as SciPy's does, and a run that then
  converges succeeds. From a point where the objective is finite but its slope infinite, such as a
  bound at the end of a square root's domain, it halves the interval it searches and goes on to the
  minimum, where SciPy may stop at that point and report success. It fails in four cases:

  | Case | `message` |
  | --- | --- |
  | The objective is NaN at `x0` | `ABNORMAL: THE FUNCTION VALUE IS NaN` |
  | The line search accepts a point where it is NaN | `ABNORMAL: THE FUNCTION VALUE IS NaN` |
  | A line-search step comes out NaN, as an infinite trial value makes it | `ABNORMAL: THE LINE SEARCH STEP IS NaN` |
  | A trial point holds a NaN, as a NaN gradient makes it | `ABNORMAL: A TRIAL POINT IS NaN` |

  A failed run gives the last finite point in `x`, with its value in `fun`; only a NaN at `x0`
  leaves `fun` NaN. SciPy may give the point where the objective was NaN. Where the search cannot
  step back, it ends with status 2 as in SciPy, whose `fun` is NaN there. An objective that truly
  falls to `-inf`, such as `-exp(x)`, still ends as in SciPy: status 0, `success=True` and `fun`
  of `-inf`, under `CONVERGENCE: RELATIVE REDUCTION OF F <= FACTR*EPSMCH`. Check `fun` as well as
  `success`.
- `"Nelder-Mead"` splits `final_simplex` into two fields, `final_simplex` and `final_values`,
  where SciPy's is a pair. Equal-valued simplex points preserve their order when sorted, where
  NumPy's `argsort` may swap them, so a function with simplex ties can take a different path.
- `"L-BFGS-B"` returns `LbfgsbResult` and omits `hess_inv`. When every coordinate is fixed by
  bounds (`lb == ub` everywhere), `jac` is filled with `nan`, matching SciPy's partially-fixed
  coordinate convention. Its linear algebra uses scalar IEEE-754 arithmetic rather than
  OpenBLAS kernels (`dnrm2`, `dpotrf`, `dtrtrs`), so trajectories can differ from SciPy's
  where roundoff shifts line-search or stopping decisions:
  - Bit-exact results: 19 of the 35 L-BFGS-B oracle cases (fixed, empty, 1-D, 3-D bowl,
    active-bound analytic-gradient Rosenbrock, and limit edge cases) match SciPy 1.18.1 to the
    bit across all fields and counts, as do bounded `"Nelder-Mead"` runs (except
    transcendental objectives whose `exp` calls differ at ULP, where the `centroid_symmetry`
    case agrees to `1e-10`).
  - Analytic gradients (`jac=`): runs agree with SciPy to within about `1e-12` in `x` (most
    within `1e-14` to `1e-15`), `1e-15` in `fun`, and `5e-11` in `jac`, with matching `nit`,
    `nfev`, and `njev`.
  - Finite differences (no `jac`): runs can stop up to about `1e-5` away in `x` and `2e-3` off
    in `jac` (within `2e-9` in `fun`), and their `nit`, `nfev`, and `njev` counts can differ
    from SciPy's.
  - Nonsmooth problems that stop as `ABNORMAL` can differ from SciPy by up to `1e-3` in `x`
    and `2e-3` in `jac` and `fun`, with differing iteration and call counts.
- `toms748` and the rest of `scipy.optimize` are not built yet (roadmap 3.20.5).
