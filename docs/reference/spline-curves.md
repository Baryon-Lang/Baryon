# Smooth curves and the zeros of a spline

`splprep` draws a smooth curve through points of a plane or of space. Beside it stand the functions
that read what a spline says: where it crosses a height, its integral and its derivatives. And
`make_splrep` fits a smoothing spline as a [`BSpline`](interpolation.md#bspline). Names, arguments
and results are SciPy's (roadmap 3.21.10).

## `splprep`: a curve through points

A function has one `y` for each `x`; a curve may turn back over itself. So each coordinate is a
spline of its own over a parameter `u`, which runs from 0 at the first point to 1 at the last.

```python
from interpolate import splev, splprep


def main():
    # The corners of a path, as a hand has clicked them.
    x = Array([0.0, 1.0, 2.5, 4.0, 4.5, 3.0])
    y = Array([0.0, 1.5, 1.0, 2.0, 3.5, 4.0])
    tck, u = splprep([x, y], s=0)
    print(u)
    path = splev(Array.linspace(0.1, 0.9, 5), tck)
    print(path[0])
    print(path[1])
    slope = splev(Array([0.5]), tck, der=1)
    print(slope[0][0], slope[1][0])
```

```text
[0.         0.21592797 0.40530932 0.62123729 0.81061864 1.        ]
[0.30233041 1.64409887 3.22361299 4.3621675  4.12582671]
[1.28754728 1.24831754 1.21882279 2.64680702 3.95448392]
7.196586245590514 4.520441799199953
```

`splprep([x, y])` gives `(tck, u)`: the curve, and the value of `u` at each point. `splev` takes any
values of `u` and gives one array for each coordinate, or with `der=1` the direction of the curve.
The list takes the arrays, so write `[x.copy(), y.copy()]` for ones you use again.

| Argument | Meaning |
| --- | --- |
| `x` | A list of the coordinates, one array for each, up to ten |
| `s` | How far the curve may stay from the points: the sum of squared distances. 0 goes through them all. The default, `m - sqrt(2 * m)` for `m` points, suits weights of one over each error, so give `s` when you give no `w` |
| `w` | A weight for each point |
| `u`, `ub`, `ue` | Your own parameter, such as the time of each point, and where the curve starts and ends. Otherwise `u` is the distance along straight lines between the points |
| `k` | The degree, 1 to 5; 3 is the default |
| `t` with `task=-1` | The knots, which `splprep` otherwise chooses |

Two points in a row at the same place give "Error on input data", as in SciPy: leave one out.

## Where a spline takes a value

`roots()` gives where a `CubicSpline`, `PchipInterpolator`, `Akima1DInterpolator` or `PPoly` is 0,
and `solve(y)` where it is `y`. The zeros of the derivative are the highest and lowest points.

```python
from interpolate import CubicSpline, PchipInterpolator


def main():
    # The height of a ball over the ground, in metres, at six times in seconds.
    t = Array([0.0, 0.4, 0.8, 1.2, 1.6, 2.0])
    height = Array([1.0, 3.2, 3.9, 3.0, 0.6, -3.4])
    path = CubicSpline(t, height)
    print(path.roots(extrapolate=False))
    print(path.solve(3.0, extrapolate=False))
    print(path.derivative().roots(extrapolate=False))
```

```text
[1.67233699]
[0.34913225 1.2       ]
[0.77458593]
```

By default both also look past the ends of the data where the spline extrapolates;
`extrapolate=False` keeps to the data. A `PPoly` that jumps over the value at a breakpoint gives the
breakpoint, unless `discontinuity=False`. A stretch that is `y` throughout gives its start and then
NaN. SciPy finds the zeros of a piece as eigenvalues of a matrix, and gives a zero on a breakpoint
once or twice, as rounding has it. Baryon brackets each zero between two turning points and gives it
once.

## Reading a `tck`

These take the tuple that [`splrep`](fitpack-splines.md#splrep-and-splev) gives:

```python
from interpolate import spalde, splint, splrep, sproot
from math import sin


def main():
    x = Array.linspace(0.5, 10.5, 21)
    tck = splrep(x, sin(x))
    print(splint(1.0, 3.0, tck))
    print(sproot(tck))
    print(spalde(1.0, tck))
```

```text
1.530044887289104
[3.14161594 6.28317518 9.42470593]
[ 0.84147098  0.53504884 -0.82408578 -0.40750542]
```

| Call | Gives |
| --- | --- |
| `splint(a, b, tck)` | The integral from `a` to `b`, with the spline 0 outside its knots |
| `sproot(tck, mest=10)` | The zeros of a cubic spline, at most `mest` of them; `CubicSpline.roots()` has no such limit |
| `spalde(x, tck)` | The value and every derivative at one `x` |

## `make_splrep` and `generate_knots`

`make_splrep(x, y, s=s)` gives the smooth function that stays within `s` of the points, the sum of
squared distances, with few knots. For readings with an error of about `e` each, `m * e**2` is a
good first `s`. `generate_knots` shows the sets of knots it tries, from none inside to enough:

```python
from interpolate import generate_knots, make_splrep
from math import exp, sin


def main():
    # Fifty readings, each with an error of about 0.05.
    x = Array.linspace(0.0, 9.0, 50)
    y = exp(-0.2 * x) * sin(2.0 * x) + 0.07 * sin(97.0 * x)
    s = 50 * 0.05**2
    for knots in generate_knots(x, y, s=s):
        print(knots[3:-3])
    curve = make_splrep(x, y, s=s)
    print(curve(4.0), exp(-0.8) * sin(8.0))
```

```text
[0. 9.]
[0.         4.59183673 9.        ]
[0.         2.3877551  3.48979592 4.59183673 9.        ]
[0.         2.3877551  3.48979592 4.59183673 6.79591837 9.        ]
[0.         2.3877551  3.48979592 4.04081633 4.59183673 6.79591837
 9.        ]
[0.         2.3877551  3.48979592 4.04081633 4.59183673 5.69387755
 6.79591837 9.        ]
[0.         1.28571429 2.3877551  3.48979592 4.04081633 4.59183673
 5.69387755 6.79591837 9.        ]
[0.         0.73469388 1.28571429 2.3877551  3.48979592 4.04081633
 4.59183673 5.69387755 6.79591837 7.89795918 9.        ]
0.4488095123222953 0.44454731609611475
```

`s=0`, the default, goes through every point, as `make_interp_spline` does. `make_splrep` also takes
weights `w`, the ends `xb` and `xe`, the degree `k`, the knots `t` in full, and `nest`, the most
knots it may use. Where `t` or `nest` leaves too few knots to come within `s`, the result is the
closest spline on them, as `splrep` gives; SciPy's `make_splrep` then gives one further from the
points. `splrep` with the same `s` can choose other knots, in SciPy too: it estimates
where the next knot helps, and `make_splrep` fits again to see.

## Agreement with SciPy

Curves, knots, coefficients, integrals and zeros agree with SciPy 1.18.1 to 13 digits in the tests.

What SciPy has and Baryon does not yet:

- closed curves, `per=1` in `splprep` and `bc_type="periodic"` in `make_splrep` and
  `generate_knots`;
- `make_splprep`, which gives a curve as one `BSpline`: use `splprep`;
- `task=1` and `full_output`, and the warning where the fit is not the one asked for;
- `splint`, `sproot` and `spalde` of a curve: hand them one coordinate, `(tck[0], tck[1][0], 3)`.

`generate_knots` gives a list, where SciPy gives the sets one at a time. Input that does not fit is
a mistake in the program, so it panics with SciPy's message, as
[elsewhere in the module](interpolation.md#input-that-does-not-fit).
