# Root finding

The `optimize` module is SciPy's `scipy.optimize` written in Baryon, with SciPy's names and calls
([decision 0071](../decisions/0071-optimize-api.md), roadmap 3.20). The bracketing root finders
are built (roadmap 3.20.1). `newton`, `root_scalar`, `minimize_scalar`, `least_squares`,
`curve_fit` and `minimize` come next, in that order.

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

## Differences from SciPy

- `full_output` must be a literal, and `full_output=True` must be passed by keyword.
- Bad tolerances panic where SciPy raises `ValueError`.
- `RootResults` has attributes but is not a dict.
- With `full_output=True`, a call whose bracket end is a root gives `iterations` 0, where SciPy
  gives whatever its C left in an unset variable.
- `toms748`, `newton`, `root_scalar` and the rest of `scipy.optimize` are not built yet
  (roadmap 3.20.1 to 3.20.5).
