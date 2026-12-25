# Fixed points, slopes by differences and rising fits

Four functions of the [`optimize`](optimize.md) module (roadmap 3.20.21), under SciPy's names:

| Name | What it does |
| --- | --- |
| `fixed_point(func, x0, args=(), xtol=1e-8, maxiter=500, method="del2")` | Finds an `x` that `func` gives back: `func(x) == x` |
| `approx_fprime(xk, f, epsilon=1.4901161193847656e-08)` | The gradient of `f` at `xk` by differences |
| `check_grad(func, grad, x0, *, epsilon=1.4901161193847656e-08)` | How far a gradient written by hand is from that |
| `isotonic_regression(y, *, weights=None, increasing=True)` | The closest values to `y` that never go down |

```python
from math import cos

from optimize import approx_fprime, check_grad, fixed_point, isotonic_regression


def height(x: Array[f64, 1]) -> f64:
    """A hill's height at a place."""
    return x[0] * x[0] * x[1] - 3.0 * cos(x[1])


def slope(x: Array[f64, 1]) -> Array[f64, 1]:
    """Its slope, written by hand, with a sign wrong."""
    return Array([2.0 * x[0] * x[1], x[0] * x[0] - 3.0 * x[1]])


def main() -> Raises[None, ValueError | RuntimeError]:
    print(f"cos x is x at {fixed_point(cos, 1.0):.10f}")

    place = Array([1.0, 2.0])
    by_differences = approx_fprime(place, height)
    print(f"slope {by_differences[0]:.5f} {by_differences[1]:.5f}")
    print(f"off by {check_grad(height, slope, place):.4f}")

    # A dose and its response, which can only rise.
    fit = isotonic_regression(Array([1.0, 3.0, 2.0, 4.0, 3.5, 6.0]))
    print(fit.x, fit.blocks)
```

```text
cos x is x at 0.7390851332
slope 4.00000 3.72789
off by 8.7279
[1.   2.5  2.5  3.75 3.75 6.  ] [0 1 3 5 6]
```

## `fixed_point`

`x0` is a number, or an array for a function from arrays to arrays of the same length, which takes
no `args`. "del2" calls `func` twice a step and jumps to where the two calls point (Steffensen's
method with Aitken's Δ²); it converges fast from a near start and can leave from a far one.
"iteration" only calls `func` again and again: slow, but sure where the slope of `func` is below 1 in
size. After `maxiter` steps without rest it raises `RuntimeError`.

## `approx_fprime` and `check_grad`

A forward difference has about half the digits of `f`. `epsilon` is one step, or an array with one
for each coordinate. For an `f` that gives an array the answer is the Jacobian, a row for each value.

Run `check_grad` once on a gradient written by hand before giving it to
[`minimize`](optimize-methods.md): a right one gives about 1e-7 of its size or less, a wrong one,
as in the example, about its size.

## `isotonic_regression`

Use it for a response that can only rise with its cause, such as an effect with a dose, whose noisy
readings go up and down. It returns `x`, the fitted values, in blocks of equal ones; `weights`, the
weight of each block; and `blocks`, where each block starts, with the length of `y` at the end.
`increasing=False` fits values that never go up. It takes a few operations an element.

## Differences from SciPy

The results have SciPy's bits. What differs is the calls:

- `approx_fprime` and `check_grad` take no arguments to pass on to `f`; write a function that holds
  them. `check_grad` has no `direction="random"`.
- `fixed_point` passes `args` on to a function of a number only.
- Tolerances and limits no search can use, a weight that is not above 0 and an empty `y` panic, where
  SciPy raises `ValueError`, or for the empty `y` `IndexError`
  ([decision 0071](../decisions/0071-optimize-api.md)).
- `toms748` is not built: `brentq` finds the same root.
