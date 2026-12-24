# Smooth surfaces through scattered points

`bisplrep` fits a smooth surface to values at points that lie anywhere in a plane, and `bisplev`
reads it. `SmoothBivariateSpline` is the same fit as an object, and `LSQBivariateSpline` takes the
knots from you. Names, arguments and results are SciPy's (roadmap 3.21.11).

Pick by what the points are:

- readings with an error, where the surface should pass near them: this page;
- exact values that the surface must meet:
  [`griddata` or `RBFInterpolator`](scattered-interpolation.md);
- values on a rectangular grid: [`RectBivariateSpline`](fitpack-splines.md#rectbivariatespline).

## `bisplrep` and `bisplev`

`bisplrep(x, y, z, s=s)` gives the tuple `(tx, ty, c, kx, ky)`: the knots along `x` and along `y`,
the coefficients and the two degrees.

```python
from interpolate import bisplev, bisplrep
from math import exp


def surface(x: f64, y: f64) -> f64:
    return (x + y) * exp(-6.0 * (x * x + y * y))


def main():
    # The surface at 400 points spread over a square, in no order.
    i = Array.linspace(1.0, 400.0, 400)
    x = 2.0 * ((i * 0.7548776662466927) % 1.0) - 1.0
    y = 2.0 * ((i * 0.5698402909980532) % 1.0) - 1.0
    z = (x + y) * exp(-6.0 * (x * x + y * y))
    tck = bisplrep(x, y, z, s=0.001)
    print(f"{len(tck[0])} knots along x and {len(tck[1])} along y")
    # One point, a grid of points, and the slope along x.
    print(f"{bisplev(0.2, 0.1, tck):.4f} for {surface(0.2, 0.1):.4f}")
    print(bisplev(Array([-0.5, 0.0, 0.5]), Array([0.0, 0.3]), tck))
    print(f"{bisplev(0.0, 0.0, tck, dx=1):.3f}")
```

```text
15 knots along x and 14 along y
0.2200 for 0.2222
[[-1.14381667e-01 -2.65719843e-02]
 [ 1.51342329e-04  1.72932759e-01]
 [ 1.12787801e-01  1.05075448e-01]]
1.004
```

`s` is how far the surface may stay from the points: the sum of the squared distances, each times
its weight squared. A small `s` follows every reading, a large one gives a plain cubic. For readings
with an error of about `e`, start from `s = m * e**2`, or give the weights `w = 1 / e` and leave `s`
at its default, `m - sqrt(2 * m)` for `m` points. `s=0` asks for a surface through every point,
which is slow and can swing between them.

| Argument of `bisplrep` | What it is |
| --- | --- |
| `x`, `y`, `z` | The points and their values, three arrays of the same length or three matrices of the same shape |
| `w=None` | A weight above 0 for each point; one for all by default |
| `xb`, `xe`, `yb`, `ye` | The rectangle the surface covers; that of the points by default |
| `kx=3`, `ky=3` | The degrees, 1 to 5 |
| `s=None` | How far the surface may stay from the points |
| `task=0`, `tx=None`, `ty=None` | With `task=-1`, the surface on the whole knot vectors `tx` and `ty` |
| `eps=1e-16` | Below what part of the largest a pivot counts as 0, where the points do not settle every coefficient |
| `nxest=None`, `nyest=None` | The most knots along each axis |

`bisplev(x, y, tck, dx=0, dy=0)` takes one point and gives one number, or two rising arrays and
gives a matrix with a row for each `x`. `dx` and `dy` ask for a partial derivative. Outside the
rectangle the surface keeps its value at the edge.

## `SmoothBivariateSpline` and `LSQBivariateSpline`

```python
from interpolate import LSQBivariateSpline, SmoothBivariateSpline
from math import cos, sin


def main():
    # Three hundred readings, each with an error of about 0.02.
    i = Array.linspace(1.0, 300.0, 300)
    x = (i * 0.7548776662466927) % 1.0
    y = (i * 0.5698402909980532) % 1.0
    z = sin(3.0 * x) * cos(2.0 * y) + 0.028 * sin(191.0 * x + 77.0 * y)
    smooth = SmoothBivariateSpline(x, y, z, s=300 * 0.02**2)
    print(f"{smooth(0.5, 0.5):.3f} for {sin(1.5) * cos(1.0):.3f}")
    print(smooth.ev(Array([0.1, 0.9]), Array([0.2, 0.8])))
    print(f"{smooth.integral(0.0, 1.0, 0.0, 1.0):.4f}")
    print(f"{smooth.get_residual():.4f}")
    # The same with knots of your own.
    fixed = LSQBivariateSpline(x, y, z, Array([0.5]), Array([0.5]))
    print(f"{fixed(0.5, 0.5):.3f}, residual {fixed.get_residual():.4f}")
```

```text
0.534 for 0.539
[ 0.27884075 -0.01185502]
0.3017
0.1200
0.540, residual 0.1162
```

`SmoothBivariateSpline(x, y, z, w=None, bbox=[], kx=3, ky=3, s=None, eps=1e-16)` takes
`s = m` by default. `LSQBivariateSpline(x, y, z, tx, ty, w=None, bbox=[], kx=3, ky=3, eps=1e-16)`
takes the knots inside the rectangle, without those at its ends. Without `bbox` the rectangle is
that of the points. SciPy's `LSQBivariateSpline` takes a larger one where 0 or a knot lies outside
the points, and its surface then differs a little: give `bbox` in both to compare them. Both have:

| Call | What it gives |
| --- | --- |
| `spl(x, y, dx=0, dy=0)` | The surface at one point, or on a grid as `bisplev` does |
| `spl.ev(xi, yi, dx=0, dy=0)` | The surface at one point, or at points in pairs |
| `spl.integral(xa, xb, ya, yb)` | The integral over a rectangle |
| `spl.get_knots()`, `spl.get_coeffs()` | The knots along `x` and `y`, and the coefficients |
| `spl.get_residual()` | The weighted sum of squared distances to the points |

Look at `get_residual()` after a smoothing fit. When it is well above `s`, the fit ran out of knots
or could not place another, and gives the closest surface it found.

## Cost and agreement with SciPy

Knots, coefficients, values and integrals agree with SciPy 1.18.1 to 11 digits or more in the tests,
also where a corner of the rectangle has no points and many surfaces fit equally well. The time
grows with the number of points and with the cube of the number of knots along the shorter side. A
surface through 5,000 points with 31 by 39 knots takes 0.8 s, where SciPy takes 0.9 to 1.5 s.

What differs:

- `bisplev` gives a matrix for two arrays also when one of them has one value, where SciPy drops
  that dimension.
- `spl(x, y)` of two numbers is one number, where SciPy gives a matrix of one value.
- `bbox` is `[]` or four numbers, without `None` in it.
- `task=1` and `full_output` are not built, and there is no warning where the fit is not the one
  asked for: `get_residual()` tells.
- Input that does not fit is a mistake in the program, so it panics with SciPy's message, as
  [elsewhere in the module](interpolation.md#input-that-does-not-fit).
