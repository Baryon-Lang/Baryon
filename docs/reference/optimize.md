# Root finding and curve fitting

The `optimize` module is SciPy's `scipy.optimize` written in Baryon, with SciPy's names and calls
([decision 0071](../decisions/0071-optimize-api.md), roadmap 3.20). The bracketing root finders
`newton`, `root_scalar` and `minimize_scalar` (roadmap 3.20.1), `curve_fit` and
`least_squares` by Trust Region Reflective with bounds (roadmap 3.20.6) and Levenberg-Marquardt
(roadmap 3.20.2), and `minimize` by Nelder-Mead (roadmap 3.20.3) and L-BFGS-B with box bounds on
both (roadmap 3.20.7) are here. `minimize` by BFGS, conjugate gradients and Newton-CG, `root` for
systems of equations and `linear_sum_assignment` are on
[Gradients, equations and assignment](optimize-methods.md), `linprog` and `milp` on
[Linear programs](optimize-programs.md), and `differential_evolution` and its like on
[Searches of a whole box](optimize-global.md). `toms748`, `fixed_point`, `approx_fprime`,
`check_grad` and `isotonic_regression` are on
[TOMS 748, fixed points, slopes by differences and rising fits](optimize-tools.md).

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

`curve_fit(f, xdata, ydata, p0)` finds the parameters `popt` that make the model `f` closest
to `ydata` in the least-squares sense, starting from the guess `p0`, and gives them with their
estimated covariance `pcov`. The parameters' standard errors are the square roots of `pcov`'s
diagonal. The fit is MINPACK's `lmdif`, the Levenberg-Marquardt method with a forward-difference
Jacobian, step for step as SciPy 1.18 runs it, so `popt` has SciPy's bits.

The model takes the points as an array, then each parameter as an `f64`, and gives one value for
each point, as in SciPy:

```python
from optimize import curve_fit


def line(x: Array[f64, 1], slope: f64, height: f64) -> Array[f64, 1]:
    return slope * x + height


def main() -> Raises[None, RuntimeError]:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([1.1, 2.9, 5.2, 7.1, 8.8])
    popt, pcov = curve_fit(line, x, y)
    slope, height = popt
    print(slope, height)  # 1.9600000000000002 1.0999999999999994
    print(pcov[0, 0] ** 0.5)  # 0.05537749248375412, the standard error of the slope
```

The search starts from 1 for each parameter unless `p0` gives a first guess, which a model with
exponentials or sines usually needs: `p0=[2.5, 1]`, a list as in SciPy, or an array. A list that a
variable holds must be of floats. A model may be a `lambda`,
`curve_fit(lambda x, a, b: a * x + b, x, y, p0=[2.5, 1])`. For a model of a single parameter `p0` is
a number, as SciPy allows, `curve_fit(lambda x, a: a * x, x, y, p0=2.0)`; an array there says that
the model takes an array.

This form is for one to six parameters. A model with more, or one whose number of parameters is
not fixed, takes them all as one array, and then `p0` must be given, since it says how many there
are ([decision 0071](../decisions/0071-optimize-api.md) point 2). Both forms take the same steps to
the same numbers:

```python
def line(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x + p[1]


popt, pcov = curve_fit(line, x, y, Array([1.0, 1.0]))
```

| Argument | Meaning | Default |
| --- | --- | --- |
| `p0` | The first guess, one value for each parameter, a list or an array; needed, as an array, when the model takes one | 1 for each |
| `sigma` | The uncertainty of each `ydata` value: each residual is divided by it | `None` |
| `absolute_sigma` | `True` leaves `pcov` as it comes from `sigma`; `False` scales it by the reduced chi-square, the sum of squared residuals over `len(ydata) - len(p0)` | `False` |
| `method` | Only `"lm"` is built | `"lm"` |
| `ftol`, `xtol`, `gtol` | Stop when the sum of squares, the parameters or the gradient's cosine change by less than these | `1.49012e-8`, `1.49012e-8`, `0.0` |
| `maxfev` | The most calls of `f`; 0 or less means `200 × (len(p0) + 1)` | `0` |
| `epsfcn`, `factor` | The relative step of the finite differences, and the first trust region's size | `2.220446049250313e-16`, `100.0` |

`method` and the tolerances after it are keyword-only. A fit that stops before converging,
because it ran out of calls or a tolerance is too small to reach, raises `RuntimeError` with
SciPy's message, `Optimal parameters not found: ...`. A `pcov` that cannot be estimated, because
the Jacobian is singular or there are no more points than parameters, is all infinities, as
SciPy's is. A `sigma` whose length differs from `ydata`'s, more parameters than points, or a NaN
or infinite `xdata` or `ydata` panics with SciPy's message, so leave such points out first.

`pcov` is SciPy's to the bit where OpenBLAS runs its SkylakeX kernel, as it does on a recent
Intel or AMD processor: SciPy inverts the factor and multiplies it by its transpose in OpenBLAS,
and Baryon takes the same fused multiply-adds in the same order. OpenBLAS's older Haswell kernel
can give a different last bit.

### With bounds

`curve_fit(f, xdata, ydata, bounds=(lower, upper))` keeps each parameter between two values (roadmap
3.20.17). An array of one element is a bound for every parameter, `inf` is none, and for a
model of a single parameter the two are numbers, `bounds=(0.0, 5.0)`. The first
guess `p0` can be left out where one of the bounds has an element for each parameter: the search
then starts in the middle of the bounds, or 1 inside a single one, as in SciPy. A model
with a number for each parameter also says how many there are, so it needs neither.

```python
from math import exp, inf
from optimize import curve_fit


def decay(t: Array[f64, 1], height: f64, time: f64, floor: f64) -> Array[f64, 1]:
    return height * exp(-t / time) + floor


def main() -> Raises[None, RuntimeError | ValueError]:
    t = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
    seen = Array([3.1, 2.0, 1.5, 1.2, 0.8, 0.9])
    lower, upper = Array([0.0, 0.1, 0.0]), Array([inf, 10.0, 0.5])
    popt, pcov = curve_fit(decay, t, seen, bounds=(lower, upper))
    print(popt.round(4))  # [2.5523 2.1444 0.5   ]
```

The steps are those of `least_squares` with `method="trf"`, and take its `ftol`, `xtol`, `gtol`
(1e-8 each), `x_scale`, `loss`, `f_scale` and `max_nfev`. The covariance is SciPy's, from the
singular values of the Jacobian; where a parameter ends on a bound, as `floor` does here, `pcov` does
not know of the bound, so its error there means little. Running out of calls raises
`RuntimeError`, a model that is not finite at the start `ValueError`, and bounds that are not in
order or leave out `p0` panic, with SciPy's messages.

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
| `diff_step` | Relative step for 2-pt FD (without `jac`); None uses √ε; must be finite for `"lm"` | `None` |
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
`"lm"` panic with SciPy's message, as does a `fun` whose residuals change length between calls.
A fit of no parameters under `"lm"` gives `status` -1, MINPACK's "Improper input parameters".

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

`root_scalar(f, args=(), *, method=...)` reaches each root finder above through one name, as SciPy's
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
finite or out of order panic with SciPy's messages. So do a NaN tolerance, for every method,
and `bounds` so far apart that their distance overflows `f64`, where SciPy would report a
search that never ran, or `inf`, as a success (roadmap 1.9.1080). A negative tolerance for
`"golden"` or `"bounded"` runs to `maxiter` and reports failure, as in SciPy.

## Minimizing a function of several variables

`minimize` minimizes a scalar function `fun(x, *args)` where `x` is an `Array[f64, 1]`. Without
`method` it uses BFGS, which with the other methods for a smooth function is on [Gradients,
equations and assignment](optimize-methods.md). This section has the two that take bounds,
`method="Nelder-Mead"` and `method="L-BFGS-B"`. Options are keyword arguments with SciPy's names and
defaults, where SciPy takes `options={...}` ([decision 0071](../decisions/0071-optimize-api.md),
amendment for card 87).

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

Signature, error-handling, and measured numerical accuracy differences against SciPy 1.18.1
(including `least_squares(method="trf")` and `minimize(method="L-BFGS-B")`) are listed in
[Differences from `scipy.optimize`](optimize-differences.md).
