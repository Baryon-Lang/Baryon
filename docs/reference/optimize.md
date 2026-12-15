# Root finding and curve fitting

The `optimize` module is SciPy's `scipy.optimize` written in Baryon, with SciPy's names and calls
([decision 0071](../decisions/0071-optimize-api.md), roadmap 3.20). The bracketing root finders
`newton`, `root_scalar` and `minimize_scalar` (roadmap 3.20.1), `curve_fit` and
`least_squares` by Trust Region Reflective with bounds (roadmap 3.20.6) and Levenberg-Marquardt
(roadmap 3.20.2), and `minimize` by Nelder-Mead (roadmap 3.20.3) and L-BFGS-B with box bounds on
both (roadmap 3.20.7) are built. SLSQP comes next.

| Name | Method | SciPy |
| --- | --- | --- |
| `brentq(f, a, b, args=(), xtol=2e-12, rtol=8.881784197001252e-16, maxiter=100, full_output=False, disp=True)` | Brent's method: inverse quadratic interpolation, and bisection where that steps too far | `scipy.optimize.brentq` |
| `brenth(f, a, b, ...)` | Brent's method with hyperbolic extrapolation (Bus and Dekker) | `scipy.optimize.brenth` |
| `ridder(f, a, b, ...)` | Ridders' method: an exponential fit through the ends and the midpoint | `scipy.optimize.ridder` |
| `bisect(f, a, b, ...)` | Bisection: the bracket halves every iteration | `scipy.optimize.bisect` |
| `RootResults` | What `full_output=True` adds: `root`, `iterations`, `function_calls`, `converged`, `flag` and `method` | `scipy.optimize.RootResults` |

Each finds a root of `f(x, *args)` between `a` and `b`, where `f(a)` and `f(b)` have opposite
signs. `f` is a module-level function that takes an `f64` first and returns an `f64`, as every
function passed to the library is ([decision 0026](../decisions/0026-functions-as-arguments.md)).
The search stops when the bracket is shorter than about `xtol + rtol × |x|`, or after `maxiter`
iterations. All four take the same arguments, and give the root SciPy 1.18 gives, to the last
bit, after the same number of iterations and calls of `f`: they are SciPy's C, step for step.

```python
from optimize import brentq, ridder


def cubic(x: f64) -> f64:
    return x * x * x - 2.0 * x - 5.0


def main() -> Raises[None, ValueError | RuntimeError]:
    print(brentq(cubic, 2.0, 3.0))  # 2.094551481542327
    root, info = ridder(cubic, 2.0, 3.0, full_output=True)
    print(root, info.iterations, info.function_calls, info.converged)  # 2.094551481543327 6 14 True
    try:
        brentq(cubic, 3.0, 4.0)
    except ValueError as error:
        print(error.message)  # f(a) and f(b) must have different signs
```

Brent's methods are the usual choice: they converge as fast as the secant method on a smooth
function, and never slower than bisection. Bisection takes about 40 calls of `f` for the
default tolerances on a bracket of length 1; `brentq` usually takes under ten.

## `full_output`

Left out or `False`, a call gives the root, an `f64`. Written as `True`, it gives
`(root, RootResults)`. The two are overloads of one name, told apart by the literal
([decision 0067](../decisions/0067-library-overloading.md), amendment of 2026-12-05), so
`full_output` must be written as a literal, and its `True` form must be passed by keyword:

```text
error: the `full_output` of `brentq` must be written as a literal
  --> main.byn:13:46
   |
13 |     print(brentq(line, 0.5, 2.0, full_output=full))
   |                                              ^^^^ not a literal
   = note: `full_output` takes False, True
```

`RootResults` is a struct with SciPy's fields, read as attributes. `flag` is `"converged"` or
`"convergence error"`.

## Failures

The finders raise where SciPy raises for the search itself (decision 0071 point 4):

| What happened | Error | Message |
| --- | --- | --- |
| `f(a)` and `f(b)` have the same sign | `ValueError` | `f(a) and f(b) must have different signs` |
| `f` returned NaN | `ValueError` | `The function value at x=0.0 is NaN; solver cannot continue.` |
| `maxiter` iterations ran out, with `disp=True` | `RuntimeError` | `Failed to converge after 100 iterations.` |

With `disp=False`, running out of iterations gives the last estimate instead, and
`RootResults.converged` is false. Every call therefore has
`Raises[..., ValueError | RuntimeError]`. A tolerance or limit no search can use, `xtol <= 0`,
`rtol` below 4 ε (8.88e-16) or `maxiter < 0`, is a mistake in the program: it panics with
SciPy's message, where SciPy raises `ValueError`
([decision 0065](../decisions/0065-integrate-api.md) point 3).

## Fitting curves

`curve_fit(f, xdata, ydata, p0)` finds the parameters `popt` that make `f(xdata, popt)` closest
to `ydata` in the least-squares sense, starting from the guess `p0`, and gives them with their
estimated covariance `pcov`. The parameters' standard errors are the square roots of `pcov`'s
diagonal. The fit is MINPACK's `lmdif`, the Levenberg-Marquardt method with a forward-difference
Jacobian, step for step as SciPy 1.18 runs it, so `popt` has SciPy's bits.

The model takes the points and the parameters as arrays and gives one value for each point
([decision 0071](../decisions/0071-optimize-api.md) point 2). Where SciPy writes
`def f(x, a, b)`, Baryon writes `p[0]` for `a` and `p[1]` for `b`:

```python
from optimize import curve_fit


def line(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x + p[1]


def main() -> Raises[None, RuntimeError]:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([1.1, 2.9, 5.2, 7.1, 8.8])
    popt, pcov = curve_fit(line, x, y, Array([1.0, 1.0]))
    print(popt[0], popt[1])  # 1.9600000000000002 1.0999999999999994
    print(pcov[0, 0] ** 0.5)  # 0.05537749248375412, the standard error of the slope
```

| Argument | Meaning | Default |
| --- | --- | --- |
| `sigma` | The uncertainty of each `ydata` value: each residual is divided by it | `None` |
| `absolute_sigma` | `True` leaves `pcov` as it comes from `sigma`; `False` scales it by the reduced chi-square, the sum of squared residuals over `len(ydata) - len(p0)` | `False` |
| `method` | Only `"lm"` is built | `"lm"` |
| `ftol`, `xtol`, `gtol` | Stop when the sum of squares, the parameters or the gradient's cosine change by less than these | `1.49012e-8`, `1.49012e-8`, `0.0` |
| `maxfev` | The most calls of `f`; 0 means `200 × (len(p0) + 1)` | `0` |
| `epsfcn`, `factor` | The relative step of the finite differences, and the first trust region's size | `2.220446049250313e-16`, `100.0` |

`method` and the tolerances after it are keyword-only. A fit that stops before converging,
because it ran out of calls or a tolerance is too small to reach, raises `RuntimeError` with
SciPy's message, `Optimal parameters not found: ...`. A `pcov` that cannot be estimated, because
the Jacobian is singular or there are no more points than parameters, is all infinities, as
SciPy's is. A `sigma` whose length differs from `ydata`'s, or more parameters than points,
panics with SciPy's message.

`pcov` agrees with SciPy's to about 15 digits rather than to the bit: SciPy multiplies the
inverted factor with OpenBLAS, whose sums are ordered differently.

## Least squares

`least_squares(fun, x0)` finds the parameters `x` that minimize half the sum of squared residuals
`fun(x, *args)` (or a robust loss function of them) subject to optional box `bounds=(lb, ub)`.
It defaults to Trust Region Reflective (`method="trf"`, roadmap 3.20.6), matching SciPy 1.18,
with bounds-aware two-point finite differences or an analytic `jac(x, *args)`. Passing
`method="lm"` selects MINPACK's unbounded `lmder` Levenberg-Marquardt solver (roadmap 3.20.2),
whose `x`, `cost`, `nfev`, `status` and `jac` match SciPy to the last bit on arithmetic residuals.

```python
import math
from optimize import least_squares


def rosen(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([10.0 * (x[1] - x[0] * x[0]), 1.0 - x[0]])


def main() -> Raises[None, ValueError]:
    bounds = (Array([-math.inf, 1.5]), Array([math.inf, math.inf]))
    fit = least_squares(rosen, Array([2.0, 2.0]), bounds=bounds)
    print(fit.x[0], fit.x[1], fit.active_mask[1], fit.nfev, fit.success)
    # 1.2243707490044007 1.500000000000023 -1 9 True
```

`method="lm"` runs unbounded problems without `jac`, `bounds`, `x_scale` or `loss`, taking
constants through `args`:

```python
from optimize import least_squares


def saturation(p: Array[f64, 1], t: Array[f64, 1], y: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * t / (p[1] + t) - y


def main() -> Raises[None, ValueError]:
    t = Array([0.5, 1.0, 2.0, 4.0, 8.0])
    y = Array([0.9, 1.4, 2.1, 2.4, 2.8])
    fit = least_squares(saturation, Array([1.0, 1.0]), method="lm", args=(t, y))
    print(fit.x[0], fit.x[1], fit.nfev, fit.success)  # 3.22673929430652 1.241317446185543 7 True
```

| Argument | Meaning | Default |
| --- | --- | --- |
| `method` | `"trf"` (default) or `"lm"` (`"dogbox"` not built) | `"trf"` |
| `bounds` | `(lb, ub)` arrays (`-inf`/`inf`, length-1 broadcast), TRF only | `None` |
| `jac` | Analytic `jac(x, *args) -> Array[f64, 2]`, TRF only | 2-point FD |
| `ftol`, `xtol`, `gtol` | Stop tolerances (TRF allows `None` if one >= ε) | `1e-8` |
| `x_scale` | Positive finite scale vector (length 1 or `n`), TRF only | `None` |
| `loss` | `"linear"`, `"soft_l1"`, `"huber"`, `"cauchy"` or `"arctan"` | `"linear"` |
| `f_scale` | Soft residual margin for robust `loss` (must be > 0), TRF only | `1.0` |
| `diff_step` | Relative step for 2-pt FD (without `jac`); None uses √ε | `None` |
| `tr_solver` | Trust-region subproblem solver (`"exact"` only), TRF only | `"exact"` |
| `max_nfev` | Max `fun` evaluations (excluding FD); None means `100 × len(x0)` | `None` |
| `args` | Constants passed to `fun` (and `jac`) after the parameters | `()` |

All but `fun` and `x0` are keyword-only. The result, a `LeastSquaresResult`, has SciPy's fields:
`x`, `cost`, `fun`, `jac`, `grad`, `optimality`, `active_mask`, `nfev`, `njev`, `status`,
`message` and `success`. A fit that runs out of calls is not an error, as in SciPy: `status` 0
and `success` false mean `max_nfev` ran out. Non-finite residuals at `x0` or an `linalg.svd`
convergence failure (such as a non-finite Jacobian) raise `ValueError`; invalid `bounds`
(`lb >= ub`, shape mismatch, out-of-bounds or NaN `x0`), invalid `x_scale`, bad tolerances,
`max_nfev` below 1, non-positive/non-finite `f_scale`, a wrong `jac` shape, or `m < n` under
`"lm"` panic with SciPy's message.

## Newton's method and the secant method

`newton(func, x0)` finds a root of `func(x, *args)` near the starting point `x0`, without a
bracket. It gives SciPy 1.18's root to the last bit, after the same number of iterations and
calls of `func`. Which method runs depends on the derivatives given, as in SciPy:

| Call | Method | Calls an iteration |
| --- | --- | --- |
| `newton(func, x0)` | The secant method, from `x0` and `x1`, or a point 1e-4 beyond `x0` | 1 |
| `newton(func, x0, fprime=d)` | Newton's method, with `d` the derivative of `func` | 2 |
| `newton(func, x0, fprime=d, fprime2=d2)` | Halley's method, with the second derivative too | 3 |

The three are overloads of one name, told apart by `fprime` and `fprime2`, which must be passed
by keyword ([overloads](overloads.md)). Each takes `args=()`, `tol=1.48e-8`, `maxiter=50`,
`rtol=0.0`, `full_output=False` and `disp=True`; the secant method also takes `x1`. The search
stops when two iterates are within `tol + rtol × |x|`.

```python
from optimize import newton


def cubic(x: f64) -> f64:
    return x * x * x - 2.0 * x - 5.0


def slope(x: f64) -> f64:
    return 3.0 * x * x - 2.0


def main() -> Raises[None, RuntimeError]:
    print(newton(cubic, 2.0))  # 2.094551481542326
    root, info = newton(cubic, 2.0, fprime=slope, full_output=True)
    print(root, info.iterations, info.function_calls, info.method)  # 2.0945514815423265 4 8 newton
```

A search that fails raises `RuntimeError` with SciPy's message, such as `Derivative was zero.
Failed to converge after 1 iterations, value is 0.0.`, or, with `disp=False`, gives its last
estimate. `tol <= 0`, `maxiter < 1` and an `x1` equal to `x0` panic with SciPy's messages.

## One entry for every method

`root_scalar(f, args=(), method=...)` reaches each root finder above through one name, as SciPy's
`scipy.optimize.root_scalar` does, and always gives a `RootResults`. The method is written as a
literal, and it decides which other arguments the call takes; each method's options are keyword
arguments with that method's defaults ([decision 0071](../decisions/0071-optimize-api.md),
amendment for card 87):

| `method` | Also takes | Defaults |
| --- | --- | --- |
| `"bisect"`, `"brentq"`, `"brenth"`, `"ridder"` | `bracket=(a, b)` | `xtol=2e-12`, `rtol=8.881784197001252e-16`, `maxiter=100` |
| `"secant"` | `x0=`, and `x1=` or a point 1e-4 beyond `x0` | `xtol=1.48e-8`, `rtol=0.0`, `maxiter=50` |
| `"newton"` | `x0=`, and `fprime=`, or a derivative by two-point differences | the same |
| `"halley"` | `x0=`, `fprime=` and `fprime2=` | the same |

Everything after `args` is keyword-only. The results have SciPy 1.18's bits, iteration and call
counts, `flag` and `method`. Without `fprime`, `"newton"` finds each derivative as SciPy's
`approx_derivative` does, `(f(x + h) - f(x)) / ((x + h) - x)` with `h = √ε × max(1, |x|)`, and
counts it as one call of `f` though it makes two, as SciPy does.

```python
from optimize import root_scalar


def cubic(x: f64) -> f64:
    return x * x * x - 2.0 * x - 5.0


def slope(x: f64) -> f64:
    return 3.0 * x * x - 2.0


def main() -> Raises[None, ValueError]:
    found = root_scalar(cubic, method="brentq", bracket=(2.0, 3.0))
    # 2.094551481542327 7 8 True
    print(found.root, found.iterations, found.function_calls, found.converged)
    found = root_scalar(cubic, method="newton", x0=2.0, fprime=slope)
    print(found.root, found.function_calls, found.method)  # 2.0945514815423265 8 newton
    found = root_scalar(cubic, method="newton", x0=2.0)
    print(found.root, found.function_calls)  # 2.0945514815423265 8
```

As in SciPy, a search that runs out of iterations is not an error: `converged` is false and
`flag` is `"convergence error"`. A bracket whose ends give values of the same sign raises
`ValueError`. A method that is not built, such as `"toms748"`, is a compile error.

## Minimizing a function of one variable

`minimize_scalar(fun)` finds a minimum of `fun(x, *args)`, as SciPy's
`scipy.optimize.minimize_scalar` does, and gives SciPy 1.18's `x`, `fun`, `nit`, `nfev`,
`success`, `message` and `status`, to the last bit. The method is written as a literal, and each
method's options are keyword arguments with that method's defaults
([decision 0071](../decisions/0071-optimize-api.md), amendment for card 87):

| `method` | Takes | Options |
| --- | --- | --- |
| `"brent"`, the default without `bounds` | `bracket`, positional or by keyword | `xtol=1.48e-8`, relative; `maxiter=500` |
| `"golden"` | `bracket` | `xtol=√ε`, relative; `maxiter=5000` |
| `"bounded"`, the default with `bounds` | `bounds=(a, b)` | `xatol=1e-5`, absolute; `maxiter=500` calls of `fun` |

`bracket` is a list of two or three points. With three, `[a, b, c]`, the middle one must give a
lower value than both ends. With two, or None, the search first walks downhill from them, or
from 0 and 1, until the value rises again, as SciPy's `bracket` does. `tol` sets `xtol` or
`xatol` when they are not given. Everything after `bracket` is keyword-only.

```python
from optimize import minimize_scalar


def well(x: f64) -> f64:
    return (x - 2.0) * (x - 2.0) * (x * x + 1.0) + x


def main() -> Raises[None, ValueError | RuntimeError]:
    found = minimize_scalar(well)
    # 1.8846461769894916 1.9452159378146034 15 True
    print(found.x, found.fun, found.nfev, found.success)
    found = minimize_scalar(well, bounds=(0.0, 1.5))
    print(found.x, found.nfev, found.message)  # 1.499994473977962 26 Solution found.
```

The result is a `MinimizeScalarResult`. As in SciPy, a search that runs out of iterations is
not an error: `success` is false and `message` says why. So is a walk that ends without a
bracket, at the lowest of its last three points. A walk still going after 1,000 steps, as on a
line, raises `RuntimeError`; three points that do not bracket a minimum raise `ValueError`. A
negative `xtol`, a `bracket` of another length or out of order, and `bounds` that are not
finite or out of order panic with SciPy's messages.

## Minimizing a function of several variables

`minimize` minimizes a scalar function `fun(x, *args)` where `x` is an `Array[f64, 1]`. Because
SciPy's default BFGS and most other methods are not built yet, `method` must be passed by
keyword as a string literal: `"Nelder-Mead"` (or `"nelder-mead"`) or `"L-BFGS-B"` (or
`"l-bfgs-b"`). Options are keyword arguments with SciPy's names and defaults, where SciPy takes
`options={...}` ([decision 0071](../decisions/0071-optimize-api.md), amendment for card 87).

Both methods accept `bounds` as `None` or a `(lb, ub)` pair of `Array[f64, 1]` bounds with
`-inf` and `inf` for unbounded coordinates (matching `least_squares` and SciPy's `Bounds`).
Either bound array may have length 1, in which case it broadcasts to `len(x0)`.

### Nelder-Mead (`method="Nelder-Mead"`)

`minimize(fun, x0, args=(), *, method="Nelder-Mead", ...)` uses N + 1 points that reflect,
expand, contract and shrink downhill without derivatives. It follows SciPy 1.18.1 step for step,
including `bounds` clamping of `x0`, `initial_simplex` and trial points, so `x`, `fun`, `nit`,
`nfev` and the final simplex match SciPy's bits:

| Option | Meaning | Default |
| --- | --- | --- |
| `bounds` | Lower and upper box bounds `(lb, ub)` (length `len(x0)` or `1`) | `None` |
| `xatol`, `fatol` | Stop when simplex step <= `xatol` and value spread <= `fatol` | `tol`, or `1e-4` |
| `maxiter`, `maxfev` | Most iterations and calls to `fun`; with one given, the other is unlimited | `200 * len(x0)` each |
| `adaptive` | Scale simplex step factors to dimension (Gao and Han) | `False` |
| `initial_simplex` | The N + 1 starting points as rows of an `Array[f64, 2]` | `x0` and 5 % coordinate steps |

```python
from optimize import minimize


def rosen(p: Array[f64, 1]) -> f64:
    return (1.0 - p[0]) * (1.0 - p[0]) + 100.0 * (p[1] - p[0] * p[0]) * (p[1] - p[0] * p[0])


def main():
    found = minimize(rosen, Array([-1.2, 1.0]), method="Nelder-Mead", xatol=1e-8, fatol=1e-8)
    print(found.x[0], found.x[1], found.nit, found.nfev, found.success)
    # 0.9999999991878143 0.9999999984419192 117 219 True

    bounded = minimize(
        rosen,
        Array([-1.2, 1.0]),
        method="Nelder-Mead",
        bounds=(Array([-2.0, -2.0]), Array([0.7, 2.0])),
    )
    print(bounded.x[0], bounded.x[1], bounded.nit, bounded.nfev, bounded.success)
    # 0.6999999999999997 0.48997564328228294 79 144 True
```

The result is a `MinimizeResult` with SciPy's fields `x`, `fun`, `nit`, `nfev`, `status`,
`success` and `message`; SciPy's `final_simplex` pair is two fields, `final_simplex` and
`final_values`. As in SciPy, running out of calls or iterations is not an error: `status` is 1 or
2 and `success` is false. An `initial_simplex` of the wrong shape or invalid `bounds` (shape
mismatch or `lb > ub`) panics with SciPy's message.

### L-BFGS-B (`method="L-BFGS-B"`)

`minimize(fun, x0, args=(), *, method="L-BFGS-B", ...)` solves smooth box-constrained problems
using limited-memory BFGS with generalized Cauchy points, subspace minimization and a
More-Thuente line search, following SciPy 1.18.1's L-BFGS-B algorithm. It provides two keyword
overloads:

1. Without `jac`: estimates gradients using SciPy 1.18.1's bounds-aware 2-point forward finite
   differences with step `eps`.
2. With `jac=grad`: calls `grad(x, *args) -> Array[f64, 1]` for analytic gradients.

| Option | Meaning | Default |
| --- | --- | --- |
| `bounds` | Lower and upper box bounds `(lb, ub)` (length `len(x0)` or `1`) | `None` |
| `tol` | Sets `ftol` and `gtol` when those options keep their defaults | `None` |
| `maxcor` | Number of limited-memory BFGS vector pairs stored | `10` |
| `ftol` | Relative function-change stopping tolerance | `2.220446049250313e-09` |
| `gtol` | Infinity-norm stopping tolerance on the projected gradient | `1e-5` |
| `eps` | Step size for 2-point forward finite differences when `jac` is omitted | `1e-8` |
| `maxfun`, `maxiter` | Maximum function evaluations and outer iterations | `15000` each |
| `maxls` | Maximum line-search trial steps per iteration | `20` |

Both L-BFGS-B overloads return `Raises[LbfgsbResult, ValueError]`. Invalid `bounds` (mismatched
shapes or `lb > ub`) or `maxls <= 0` raise `ValueError`. `LbfgsbResult` has fields `x`, `fun`,
`jac`, `nit`, `nfev`, `njev`, `status`, `message` and `success` (`hess_inv` is omitted). When
every coordinate is fixed by bounds (`lb[i] == ub[i]` everywhere), `minimize` evaluates `fun`
once without running iterations and returns `x = lb.copy()`, `jac` filled with `nan`, `nit = 0`,
`nfev = 1`, `njev = 0`, `status = 0`, `message = "All independent variables were fixed by bounds."`
and `success = True`.

```python
from optimize import minimize


def rosen(p: Array[f64, 1]) -> f64:
    return (1.0 - p[0]) * (1.0 - p[0]) + 100.0 * (p[1] - p[0] * p[0]) * (p[1] - p[0] * p[0])


def rosen_grad(p: Array[f64, 1]) -> Array[f64, 1]:
    g0 = -400.0 * p[0] * (p[1] - p[0] * p[0]) - 2.0 * (1.0 - p[0])
    g1 = 200.0 * (p[1] - p[0] * p[0])
    return Array([g0, g1])


def main() -> Raises[None, ValueError]:
    bounds = (Array([-2.0, -2.0]), Array([0.7, 2.0]))
    fd = minimize(rosen, Array([-1.2, 1.0]), method="L-BFGS-B", bounds=bounds)
    print(fd.x[0], fd.x[1], fd.nit, fd.nfev, fd.njev, fd.success)
    # 0.7 0.48999999500051755 28 120 40 True

    exact = minimize(rosen, Array([-1.2, 1.0]), method="L-BFGS-B", bounds=bounds, jac=rosen_grad)
    print(exact.x[0], exact.x[1], exact.nit, exact.nfev, exact.njev, exact.success)
    # 0.7 0.48999999999999994 28 40 40 True
```

## Differences from SciPy

- `full_output` must be a literal, and `full_output=True` must be passed by keyword.
- Bad tolerances panic where SciPy raises `ValueError`.
- `RootResults` has attributes but is not a dict.
- With `full_output=True`, a call whose bracket end is a root gives `iterations` 0, where SciPy
  gives whatever its C left in an unset variable.
- `curve_fit`'s model takes its parameters as one array, `f(x, p)`, not spread, `f(x, a, b)`,
  and `p0` must be given, since the array does not say how many parameters there are.
- `curve_fit` takes `xdata`, `ydata` and `sigma` as one-dimensional `f64` arrays: no
  two-dimensional `xdata`, covariance matrix `sigma` or scalar `sigma`. It has no `bounds`,
  `jac`, `check_finite`, `nan_policy`, `full_output` or `diag`, and `method` is `"lm"` only.
- `curve_fit` gives a `pcov` of infinities without SciPy's `OptimizeWarning`.
- `least_squares` supports `method="trf"` (default) and `method="lm"`; `"dogbox"`, finite-difference
  `jac` strings (`"2-point"`, `"3-point"`), `x_scale="jac"`, `tr_solver="lsmr"`, `jac_sparsity`,
  `kwargs`, `callback` and `verbose` are not built. `bounds` takes a `(lb, ub)` pair of 1-D arrays
  (with `-inf`/`inf` and length-1 broadcast rather than scalars or a `Bounds` object), and
  `x_scale` takes an `Array[f64, 1]` (length 1 or `n`) or `None`. Invalid `bounds`, `x_scale`,
  tolerances, `max_nfev`, `f_scale`, or `jac` shape panic with SciPy's messages, while non-finite
  `f0` or `linalg.svd` failure raise `ValueError`. Its result is a `LeastSquaresResult` struct
  instead of an `OptimizeResult` dict.
- For `method="lm"`, `grad` and `optimality` are summed in a different order than OpenBLAS sums
  them, so where the gradient nearly cancels they agree to fewer digits. For `method="trf"`,
  Baryon's `linalg.svd` uses Jacobi SVD rather than LAPACK divide-and-conquer, producing exact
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
- `minimize` requires `method` to be passed by keyword as a literal (`"Nelder-Mead"`,
  `"nelder-mead"`, `"L-BFGS-B"`, or `"l-bfgs-b"`); SciPy's default BFGS and other methods are
  not built yet. Options are keyword arguments rather than an `options` dict, and `callback`,
  `return_all`, `disp`, `iprint` and `jac=True` (a single callable returning `(fun, jac)`) are
  not built.
- Both `"Nelder-Mead"` and `"L-BFGS-B"` take `bounds` as a `(lb, ub)` pair of 1D arrays with
  `-inf` and `inf` for unbounded coordinates (and length-1 broadcast), rather than SciPy
  `minimize`'s list of pairs or `Bounds` object. Invalid `bounds` panic in `"Nelder-Mead"` and
  raise `ValueError` in `"L-BFGS-B"`.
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
- `toms748` and the rest of `scipy.optimize` (such as `SLSQP`) are not built yet (roadmap
  3.20.4 and 3.20.5).
