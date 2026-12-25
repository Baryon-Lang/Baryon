# Known slopes, and one polynomial through every point

Two kinds of interpolator of the [`interpolate`](interpolation.md) module (roadmap 3.21.14), under
SciPy's names:

| Name | What it is |
| --- | --- |
| `CubicHermiteSpline(x, y, dydx, axis=0, extrapolate=None)` | The cubics through the points `(x[i], y[i])` with the slope `dydx[i]` at each |
| `BarycentricInterpolator(xi, yi=None, axis=0, *, wi=None)` | The one polynomial through every point, in the stable barycentric form |
| `KroghInterpolator(xi, yi, axis=0)` | The same polynomial from divided differences, which also takes derivatives |
| `barycentric_interpolate(xi, yi, x, axis=0, *, der=0)`, `krogh_interpolate(xi, yi, x, der=0, axis=0)`, `pchip_interpolate(xi, yi, x, der=0, axis=0)` | The value or the `der`-th derivative at `x` in one call |

Each takes one `f64` or an array for `x`, as [every interpolator does](interpolation.md).

```python
from math import cos, pi

from interpolate import BarycentricInterpolator, CubicHermiteSpline


def bell(x: f64) -> f64:
    return 1.0 / (1.0 + 25.0 * x * x)


def main():
    # A car's position and speed, read every two seconds.
    seconds = Array([0.0, 2.0, 4.0, 6.0])
    metres = Array([0.0, 14.0, 52.0, 88.0])
    speed = Array([0.0, 14.0, 22.0, 12.0])
    car = CubicHermiteSpline(seconds, metres, speed)
    print(f"at 3 s: {car(3.0):.2f} m, {car(3.0, 1):.2f} m/s, {car(3.0, 2):.2f} m/s2")

    # One polynomial through 21 points: evenly spaced ones, then Chebyshev's.
    even = Array.linspace(-1.0, 1.0, 21)
    crowded = Array([cos((2 * i + 1) * pi / 42) for i in range(21)])
    for places in [even, crowded]:
        curve = BarycentricInterpolator(places, Array([bell(x) for x in places]))
        print(f"{curve(0.95):.4f} for {bell(0.95):.4f}, slope {curve.derivative(0.5):.4f}")
```

```text
at 3 s: 31.00 m, 19.50 m/s, 4.00 m/s2
-39.9524 for 0.0424, slope -1.1795
0.0482 for 0.0424, slope -0.4602
```

## Known slopes

Use `CubicHermiteSpline` where you know the slope at each point as well as the value: speeds beside
positions, or the right side of a differential equation beside its solution. Without the slopes take
[`CubicSpline`](interpolation.md#cubicspline), which chooses the smoothest, or
[`PchipInterpolator`](interpolation.md#pchipinterpolator-and-akima1dinterpolator), which never
overshoots. It is a `PPoly`, so it has `derivative`, `antiderivative`, `integrate` and `roots`.

## One polynomial

A polynomial through `n` points has degree `n - 1`. Through evenly spaced points it swings far past
the data near the ends, as the example shows: −40 where the curve is 0.04. That is Runge's
phenomenon, and no way of computing the polynomial avoids it. Use one polynomial for:

- points you may choose, placed as Chebyshev's are, crowded towards the ends;
- a dozen points at most;
- a derivative of high order of smooth, exact data.

Take a [`CubicSpline`](interpolation.md#cubicspline) for the rest, and always for measurements.

`BarycentricInterpolator` is the one to choose. It keeps its digits with hundreds of points.
`set_yi(yi)` gives it new values at the same points, without the `n²` operations of its weights, and
`add_xi(xi, yi)` adds points. `KroghInterpolator` loses digits from about thirty points on, but it
takes derivatives: give a point several times in a row in `xi`, and its value, slope, second
derivative and so on in `yi`.

Both have `derivative(x, der=1)`, and `derivatives(x, der=None)`, whose row `k` is the `k`-th
derivative.

## Differences from SciPy

- The values have one dimension, so `axis` has no effect, and are not complex.
- `CubicHermiteSpline` and `KroghInterpolator` have SciPy's bits. `BarycentricInterpolator` agrees
  with SciPy to about 13 digits: SciPy multiplies the factors of its weights in a random order, so
  its own last digits change from run to run, and it has an `rng` argument to choose the order.
  Baryon's order is fixed and needs none.
- `der` is one number, not a list of them; `derivatives` gives several at once.
- `KroghInterpolator` gives no warning past thirty points, and its `c` has one dimension.
- `BarycentricInterpolator` without values panics when called, where SciPy fails with a
  `TypeError`.
- Bad input panics with SciPy's message, where SciPy raises `ValueError`
  ([decision 0069](../decisions/0069-interpolate-api.md) point 5).
- `lagrange` and `approximate_taylor_polynomial` are not built, since SciPy 1.18 deprecates both.
