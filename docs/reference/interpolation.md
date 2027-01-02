# Interpolation

The `interpolate` module is SciPy's `scipy.interpolate` written in Baryon, with SciPy's names
([decision 0054](../decisions/0054-scipy-module-names.md),
[decision 0069](../decisions/0069-interpolate-api.md)). It holds:

- `CubicSpline`, the twice continuously differentiable cubic through given points;
  `PchipInterpolator` and `Akima1DInterpolator`, cubics that take each point's slope from the
  nearby data; and `PPoly`, the piecewise polynomial each of them is (roadmap 3.21.2).
- `BSpline`, a spline held as a sum of B-splines, with `make_interp_spline`, which builds one of
  any degree through given points, and `make_lsq_spline` and `make_smoothing_spline`, which fit
  one to noisy data (roadmap 3.21.3).
- [`splprep` and `make_splrep`](spline-curves.md), a smooth curve through points, and where a
  spline takes a value (roadmap 3.21.10).
- [`bisplrep` and `SmoothBivariateSpline`](smooth-surfaces.md), a smooth surface near scattered
  readings (roadmap 3.21.11).
- [`CubicHermiteSpline`, `BarycentricInterpolator` and `KroghInterpolator`](interpolation-polynomials.md),
  the cubics through points with known slopes, and one polynomial through every point (roadmap
  3.21.14).
- [`Polynomial`](polynomials.md), one polynomial with its arithmetic, derivatives, roots and fits,
  from `numpy.polynomial` (roadmap 1.14.84).
- [FITPACK's `splrep` and `splev`](fitpack-splines.md), which fit a smoothing spline with as few
  knots as the data allow and evaluate it, with the same fit as an object in
  `UnivariateSpline`, `InterpolatedUnivariateSpline` and `LSQUnivariateSpline` (roadmap 3.21.4).
- [`RegularGridInterpolator` and `interpn`](grid-interpolation.md), which interpolate data on a
  2-D grid (roadmap 3.21.5).
- [`interp1d`](#interp1d), SciPy's legacy 1-D interpolator across linear, nearest, step and spline
  kinds (roadmap 3.21.6).
- [`RectBivariateSpline`](fitpack-splines.md#rectbivariatespline), FITPACK's bivariate B-spline
  interpolant on a rectangular grid (roadmap 3.21.7).
- [`griddata`](scattered-interpolation.md) and its relatives, which join scattered points by
  triangles; and [`RBFInterpolator`](scattered-interpolation.md), a smooth surface through points
  that lie anywhere (roadmap 3.21.8).

NumPy's linear interpolation is [`Array.interp`](array-functions.md#interpolation).

| Class | What it is | SciPy |
| --- | --- | --- |
| `CubicSpline(x, y, axis=0, bc_type="not-a-knot", extrapolate=None)` | The cubic spline through the points `(x[i], y[i])` | `scipy.interpolate.CubicSpline` |
| `PchipInterpolator(x, y, axis=0, extrapolate=None)` | The shape-preserving cubic through the points | `scipy.interpolate.PchipInterpolator` |
| `Akima1DInterpolator(x, y, axis=0, method="akima", extrapolate=None)` | Akima's cubic through the points, or the modified Akima cubic with `method="makima"` | `scipy.interpolate.Akima1DInterpolator` |
| `PPoly(c, x, extrapolate=None)` | A piecewise polynomial from its coefficients and breakpoints | `scipy.interpolate.PPoly` |
| `BSpline(t, c, k, extrapolate=True, axis=0)` | A spline of degree `k` from its knots and B-spline coefficients | `scipy.interpolate.BSpline` |
| `make_interp_spline(x, y, k=3, t=None, bc_type=None, axis=0, check_finite=True)` | The `BSpline` of degree `k` through the points, a function | `scipy.interpolate.make_interp_spline` |
| `make_lsq_spline(x, y, t, k=3, w=None, axis=0, check_finite=True, method="qr")` | The `BSpline` on the knots `t` closest to the points in least squares | `scipy.interpolate.make_lsq_spline` |
| `make_smoothing_spline(x, y, w=None, lam=None, axis=0)` | The cubic smoothing spline, its smoothness chosen by cross-validation | `scipy.interpolate.make_smoothing_spline` |
| [`splrep(x, y, w=None, xb=None, xe=None, k=3, task=0, s=None, t=None)`](fitpack-splines.md#splrep-and-splev) | FITPACK's smoothing spline as a tuple `(t, c, k)`, a function | `scipy.interpolate.splrep` |
| [`splev(x, tck, der=0, ext=0)`](fitpack-splines.md#splrep-and-splev) | The value of a `(t, c, k)` spline or of a derivative, a function | `scipy.interpolate.splev` |
| [`splprep(x, w=None, u=None, ub=None, ue=None, k=3, task=0, s=None, t=None, *, nest=None)`](spline-curves.md) | A smooth curve through points of a plane or of space, a function | `scipy.interpolate.splprep` |
| [`splint(a, b, tck)`, `sproot(tck, mest=10)`, `spalde(x, tck)`](spline-curves.md#reading-a-tck) | The integral, the zeros and the derivatives of a `(t, c, k)` spline | The same names |
| [`make_splrep(x, y, w=None, xb=None, xe=None, k=3, s=0, t=None, nest=None)`, `generate_knots`](spline-curves.md#make_splrep-and-generate_knots) | The smoothing spline as a `BSpline`, and the knots it tries | The same names |
| [`UnivariateSpline(x, y, w=None, bbox=[], k=3, s=None, ext=0, check_finite=False)`](fitpack-splines.md#univariatespline) | FITPACK's smoothing spline as an object | `scipy.interpolate.UnivariateSpline` |
| [`InterpolatedUnivariateSpline(x, y, w=None, bbox=[], k=3, ext=0, check_finite=False)`](fitpack-splines.md#univariatespline) | FITPACK's interpolating spline, `s = 0` | `scipy.interpolate.InterpolatedUnivariateSpline` |
| [`LSQUnivariateSpline(x, y, t, w=None, bbox=[], k=3, ext=0, check_finite=False)`](fitpack-splines.md#univariatespline) | FITPACK's least-squares spline on given interior knots | `scipy.interpolate.LSQUnivariateSpline` |
| [`RegularGridInterpolator(points, values, method="linear", bounds_error=True, fill_value=nan)`](grid-interpolation.md) | The interpolant on a 2-D grid, called on one point `(x, y)` or an array with a point a row | `scipy.interpolate.RegularGridInterpolator` |
| `interpn(points, values, xi, method="linear", bounds_error=True, fill_value=nan)` | The same interpolant at one point or an array of them, a function | `scipy.interpolate.interpn` |
| [`interp1d(x, y, kind="linear", axis=-1, copy=True, bounds_error=None, fill_value=nan, assume_sorted=False)`](#interp1d) | Legacy 1-D interpolator across linear, nearest, step and spline kinds | `scipy.interpolate.interp1d` |
| [`RectBivariateSpline(x, y, z, bbox=[], kx=3, ky=3, s=0.0, maxit=20)`](fitpack-splines.md#rectbivariatespline) | FITPACK's bivariate spline on a rectangular grid (`s = 0`) | `scipy.interpolate.RectBivariateSpline` |
| [`bisplrep(x, y, z, w=None, xb=None, xe=None, yb=None, ye=None, kx=3, ky=3, task=0, s=None, ...)`, `bisplev(x, y, tck, dx=0, dy=0)`](smooth-surfaces.md) | A smooth surface near scattered readings as a tuple, and its values, functions | The same names |
| [`SmoothBivariateSpline(x, y, z, w=None, bbox=[], kx=3, ky=3, s=None, eps=1e-16)`, `LSQBivariateSpline(x, y, z, tx, ty, ...)`](smooth-surfaces.md#smoothbivariatespline-and-lsqbivariatespline) | The same as objects, the second with your knots | The same names |
| [`griddata(points, values, xi, method="linear", fill_value=nan, rescale=False)`](scattered-interpolation.md#over-triangles) | Values between scattered points of a plane, by triangles, once | `scipy.interpolate.griddata` |
| [`LinearNDInterpolator`, `CloughTocher2DInterpolator`, `NearestNDInterpolator`](scattered-interpolation.md#over-triangles) | The same as objects to call again | The same names |
| [`RBFInterpolator(y, d, *, smoothing=0.0, kernel="thin_plate_spline", epsilon=None, degree=None)`](scattered-interpolation.md) | The interpolant through scattered points, called on an array of points | `scipy.interpolate.RBFInterpolator` |

An interpolator is built by calling its class with the data, as in SciPy: its
[`__init__`](structs.md#__init__) computes every coefficient, so the program never sees a half-built
one. It is then called on one `f64` to give one `f64`:

```python
from interpolate import CubicSpline


def main():
    # Height of a thrown ball, in metres, at five times, in seconds.
    t = Array([0.0, 0.5, 1.0, 1.5, 2.0])
    h = Array([1.5, 4.7, 5.4, 3.6, 0.7])
    ball = CubicSpline(t, h)
    print(f"height at 0.8 s: {ball(0.8):.3f} m")
    print(f"speed at 0.8 s: {ball(0.8, 1):.3f} m/s")
    print(f"mean height over 2 s: {ball.integrate(0.0, 2.0) / 2.0:.3f} m")
```

## Many points at once

An interpolator called on an `Array[f64, 1]` gives an array as long, with the value at each point.
The other arguments apply to every point: `cs(t, 1)` is the slope at each time.

```python
from interpolate import CubicSpline


def main():
    # Sunspot numbers by year, read at every month of eight years.
    year = Array([2000.0, 2002.0, 2004.0, 2006.0, 2008.0])
    count = Array([173.9, 163.6, 65.3, 24.7, 4.2])
    spots = CubicSpline(year, count)
    months = Array.linspace(2000.0, 2008.0, 97)
    monthly = spots(months)
    print(f"{len(monthly)} months, highest {monthly.max():.1f}, mean {monthly.mean():.1f}")
```

Each value has the bits a call on that point alone gives. Prefer the array: the search for a
point's interval starts from the point before, so points in order cost no search, a spline of
`splev` or `UnivariateSpline` finds a derivative's coefficients once, and from 1,025 points on
the work is shared among every core. A million points in order take a `CubicSpline` about 11 ms on
one core of a 2.3 GHz Xeon and 3.4 ms on four, and points in any order 49 and 14 ms; SciPy takes
6.6 and 44 ms, on one core whatever the machine has.

[`RegularGridInterpolator`](grid-interpolation.md) takes an array with a point a row, and
[`RectBivariateSpline`](fitpack-splines.md#rectbivariatespline) two arrays, the axes of a grid.

## Same bits as SciPy

Every coefficient, value, derivative and integral has the bits SciPy 1.18 gives on Linux x86_64,
so a test can compare with SciPy using `==`. The exceptions are
[three points with `"not-a-knot"`](#three-points) and
[periodic B-splines](#periodic-b-splines), which agree to the last bit or two.

## `CubicSpline`

`CubicSpline(x, y)` finds the slope at each point by solving a tridiagonal system, LAPACK's
`gtsv` as SciPy calls it, and then each interval's cubic from its two values and two slopes.
`x` must increase strictly, and `x` and `y` are `Array[f64, 1]`s of the same length, at least 2.
Building costs about 20 operations a point and four arrays of `len(x)` numbers.

`bc_type` names the conditions at the two ends:

| `bc_type` | At each end |
| --- | --- |
| `"not-a-knot"`, the default | The third derivative is continuous at the second and second-to-last points, so the first two intervals are one cubic, and so are the last two |
| `"clamped"` | The slope is 0 |
| `"natural"` | The second derivative is 0 |
| `"periodic"` | The slope and second derivative at the end match those at the start; `y[0]` must equal `y[-1]` |

Two points give the straight line through them, unless clamped or natural. `axis` is accepted
for SciPy's signature and has no effect, since `y` has one dimension.

A spline is a `PPoly` of order 4. It embeds one ([embedded structs](generics.md#embedded-structs)),
so its breakpoints `cs.x`, its coefficients `cs.c` and `PPoly`'s methods are the spline's own.

## `PchipInterpolator` and `Akima1DInterpolator`

These two are cubic Hermite interpolators: each interval's cubic is fixed by the values and
slopes at its two ends, and each point's slope comes from the data near it alone. Moving one
point changes the curve only near it, where a `CubicSpline` changes everywhere. Both are once
continuously differentiable, where a spline is twice.

- `PchipInterpolator` keeps the data's shape. Between two points the curve rises, falls or stays
  flat as they do, and it never overshoots a local maximum or minimum. Use it for data that must
  stay monotonic or positive, such as a cumulative count or a concentration. Each slope is
  Fritsch and Butland's weighted harmonic mean of the slopes either side, and 0 where they differ
  in sign or one is 0.
- `Akima1DInterpolator` follows the data closely without the swings a spline makes near an
  outlier. Each slope is a mean of the slopes either side, weighted by how much the slopes beyond
  them change. `method="makima"`, the modified Akima method, also weighs the size of the slopes,
  so it does not overshoot where the data is flat for a stretch.

Like SciPy, `Akima1DInterpolator` defaults to `extrapolate=False`, so a point outside `x` gives
NaN. `PchipInterpolator` extrapolates. Both are `PPoly`s of order 4, embedded as `CubicSpline`'s
is, and building one costs about 20 operations a point.

A spline evaluated at `inf` or `-inf`, where it extrapolates, is the limit of its end piece: the
highest term whose coefficient is not 0 decides, so a cubic whose leading coefficient is positive
gives `inf` at `inf`, and a piece that is a constant gives that constant. SciPy 1.18 gives NaN
there, because it computes `inf - inf` inside the piece.

```python
from interpolate import PchipInterpolator


def main():
    # Cumulative rainfall, in millimetres, by hour: it never goes down.
    hours = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    rain = Array([0.0, 0.0, 6.5, 7.0, 7.0])
    total = PchipInterpolator(hours, rain)
    print(f"by 1.5 h: {total(1.5):.3f} mm, rate at 1.5 h: {total(1.5, 1):.3f} mm/h")
```

## `PPoly`

`PPoly(c, x)` holds the breakpoints `x` and one polynomial for each interval between them.
Column `i` of `c`, an `Array[f64, 2]` of shape `(k, len(x) - 1)`, is the polynomial on
`[x[i], x[i + 1]]`, highest power first, in `s = t - x[i]`:

```text
p(t) = c[0, i] * s**(k - 1) + c[1, i] * s**(k - 2) + ... + c[k - 1, i]
```

`PPoly` copies `c` and `x`. Its methods, which `CubicSpline` shares:

| Method | Result |
| --- | --- |
| `p(t, nu=0, extrapolate=None)` | The polynomial's `nu`-th derivative at `t`, a number or an array |
| `p.derivative(nu=1)` | The `nu`-th derivative, a `PPoly` of order `k - nu` |
| `p.antiderivative(nu=1)` | The `nu`-th antiderivative, a `PPoly` of order `k + nu`, zero at `x[0]` and continuous |
| `p.integrate(a, b, extrapolate=None)` | The integral from `a` to `b`, negative when `b < a` |
| `p.solve(y=0.0, discontinuity=True, extrapolate=None)` | [Where the polynomial is `y`](spline-curves.md#where-a-spline-takes-a-value), in increasing order |
| `p.roots(discontinuity=True, extrapolate=None)` | Where it is 0 |

A point at a breakpoint belongs to the interval on its right, and the last breakpoint to the
last interval. A call costs a bisection of the breakpoints and `k` multiply-adds.

## `BSpline`

A B-spline of degree `k` on the knots `t[j] <= ... <= t[j + k + 1]` is a bump: a piecewise
polynomial of degree `k` that is positive between those knots and zero outside them. A
`BSpline` is a weighted sum of `n = len(t) - k - 1` of them, one for each run of `k + 2`
consecutive knots:

```text
S(x) = c[0] * B[0](x) + c[1] * B[1](x) + ... + c[n - 1] * B[n - 1](x)
```

The spline lives on `[t[k], t[n]]`; the `k` knots at each end beyond that only shape the end
pieces. At any `x` only `k + 1` of the B-splines are not zero, and de Boor's recursion finds
them in about `k * k` operations, so a call costs that plus a bisection of the knots. Where
`PPoly` holds every polynomial's coefficients, a `BSpline` holds one number a knot, and moving
one coefficient changes the curve over only `k + 1` intervals.

`BSpline(t, c, k)` copies `t` and `c`, both `Array[f64, 1]`. `t` must not decrease, and have at
least `2 * k + 2` knots, all finite, with `t[k] < t[n]`; `c` must have at least `n` entries.
Its fields are `t`, `c`, `k` and `extrapolate`, and its methods are `PPoly`'s:

| Method | Result |
| --- | --- |
| `spl(x, nu=0, extrapolate=None)` | The spline's `nu`-th derivative at `x`, a number or an array; 0 for `nu > k` |
| `spl.derivative(nu=1)` | The `nu`-th derivative, a `BSpline` of degree `k - nu` with two knots fewer for each order |
| `spl.antiderivative(nu=1)` | The `nu`-th antiderivative, a `BSpline` of degree `k + nu`, zero at `t[k]` |
| `spl.integrate(a, b, extrapolate=None)` | The integral from `a` to `b`, negative when `b < a` |

Without extrapolation, `integrate` takes the spline as zero outside `[t[k], t[n]]`, as SciPy
does through FITPACK's `splint`, where `PPoly.integrate` gives NaN. A derivative of a spline
whose inner knots repeat `k` times or more does not exist, and panics with SciPy's message.

```python
from interpolate import BSpline


def main():
    # A cubic on [0, 3] from six coefficients; the end knots repeat four times.
    t = Array([0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0])
    c = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
    spl = BSpline(t, c, 3)
    print(f"{spl(0.5):.6f} {spl(0.5, 1):.6f} {spl.integrate(0.0, 3.0):.6f}")
```

## `make_interp_spline`

`make_interp_spline(x, y, k)` gives the `BSpline` of degree `k` through the points
`(x[i], y[i])`: `k=0` is the step function, `k=1` the broken line, and `k=3`, the default, a
cubic spline. `x` must increase strictly. The knots are `t` when given, and are otherwise chosen
by `bc_type`:

| `bc_type` | Knots and end conditions |
| --- | --- |
| `None` or `"not-a-knot"`, the default | The points are the knots (their midpoints for even `k`), less the `k // 2` or so nearest each end; with `k=3` this is `CubicSpline`'s not-a-knot spline |
| `"clamped"` | Every point is a knot, and the first derivative is 0 at both ends |
| `"natural"` | Every point is a knot, and the second derivative is 0 at both ends |
| `"periodic"` | The spline and its first `k - 1` derivatives match at the two ends, and it [wraps around](#periodic-b-splines) outside `x`; `y[0]` must equal `y[-1]` |

`"clamped"` and `"natural"` add one condition at each end, which is what a cubic needs: with
`k=3` they give `CubicSpline`'s clamped and natural splines, and with another degree they
panic with SciPy's count of the conditions needed. The coefficients solve the collocation
system `S(x[i]) = y[i]`, a banded matrix with `k` diagonals each side, by LAPACK's `gbsv` with
OpenBLAS's rounding, so they have SciPy's bits. Building costs about `(3 * k + 1) * len(x)`
numbers and `k * k * len(x)` operations. `check_finite=False` skips the check for NaN and
infinity in `x`, `y` and `t`.

```python
from interpolate import make_interp_spline


def main():
    # Air temperature, in degrees Celsius, every three hours of one day.
    hour = Array([0.0, 3.0, 6.0, 9.0, 12.0, 15.0, 18.0, 21.0, 24.0])
    temp = Array([11.0, 9.5, 9.0, 13.5, 18.0, 19.5, 16.0, 13.0, 11.0])
    quintic = make_interp_spline(hour, temp, k=5)
    daily = make_interp_spline(hour, temp, bc_type="periodic")
    print(f"at 10:30: {quintic(10.5):.3f} C, warming at {quintic(10.5, 1):.3f} C/h")
    print(f"at 25:00, a day on: {daily(25.0):.3f} C")
```

### Periodic B-splines

A periodic spline's knots run past each end, spaced as the points at the other end are, so
the B-splines that leave on the right come back on the left. A call outside `[x[0], x[-1]]`
first moves the point into it by the period `x[-1] - x[0]`, and `integrate` counts whole periods
and then the remainder. SciPy solves this system by the Woodbury formula, a banded solve plus a
small dense one through OpenBLAS's matrix products, whose blocking Baryon does not copy, so a
periodic spline's coefficients can differ from SciPy's in the last bit or two. Its derivative
stays periodic; its antiderivative is not, and does not extrapolate.

## `make_lsq_spline`

`make_lsq_spline(x, y, t, k)` gives the `BSpline` of degree `k` on the knots `t` that comes
closest to the points: it minimizes `sum((w[i] * (S(x[i]) - y[i]))**2)`, with the weights `w`
all 1 when left out. With fewer knots than points the spline cannot pass through every point,
so it smooths them; the knots decide how much it can bend. The knots must not decrease, every
`x` must lie in `[t[k], t[n]]`, and some point must lie strictly inside each run `t[j]` to
`t[j + k + 1]` (the Schoenberg-Whitney conditions), or the fit is not unique.

`method="qr"`, the default, rotates the design matrix to a triangle row by row with Givens
rotations, as FITPACK does, and takes `x` in any non-decreasing order, repeats included.
`method="norm-eq"` solves the normal equations by a banded Cholesky factorization, a little
faster and a little less accurate, and needs `x` strictly increasing. Each costs about
`k * k * len(x)` operations. Both have SciPy's bits.

```python
from interpolate import make_lsq_spline


def main():
    # A day of noisy readings every half hour, fitted by a cubic with knots every four hours.
    hours: Array[f64, 1] = Array.zeros(49)
    load: Array[f64, 1] = Array.zeros(49)
    for i in range(49):
        hours[i] = 0.5 * f64(i)
        load[i] = 50.0 + 0.1 * (hours[i] - 12.0) ** 2 + (1.5 if i % 3 == 0 else -0.8)
    knots = Array([0.0, 0.0, 0.0, 0.0, 4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 24.0, 24.0, 24.0])
    trend = make_lsq_spline(hours, load, knots)
    print(f"trend at noon: {trend(12.0):.3f}, at 18:00: {trend(18.0):.3f}")
```

## `make_smoothing_spline`

`make_smoothing_spline(x, y)` gives the cubic spline `f` that minimizes

```text
sum(w[i] * (y[i] - f(x[i]))**2) + lam * integral of f''(u)**2 du
```

The first term pulls `f` toward the points and the second penalizes bending. `lam=0`
interpolates, and a large `lam` tends to the straight least-squares line. Left out, `lam` is
chosen by generalized cross-validation: SciPy's bounded Brent search finds the `lam` in
`[0, len(x)]` whose spline best predicts each point from the others. The weights are not
squared here, unlike `make_lsq_spline`'s. `x` must increase strictly and have at least five
points; the result has a knot at every point.

The spline solves a banded system of five diagonals, and the search solves it 20 to 40 times.
Every step, the search included, follows SciPy and LAPACK with OpenBLAS's rounding, so the
coefficients and the chosen `lam` have SciPy's bits. One step, a norm, goes through
OpenBLAS's `ddot`, whose kernel OpenBLAS picks by processor; Baryon copies the AVX-512 one, so
against SciPy on a processor without AVX-512 the chosen `lam` can differ within the search's
tolerance, `1e-5`.

```python
from interpolate import make_smoothing_spline


def main():
    x: Array[f64, 1] = Array.zeros(30)
    y: Array[f64, 1] = Array.zeros(30)
    for i in range(30):
        x[i] = 0.2 * f64(i)
        y[i] = x[i] * x[i] + (0.3 if i % 2 == 0 else -0.3)
    smooth = make_smoothing_spline(x, y)
    print(f"{smooth(2.5):.4f} {smooth(2.5, 1):.4f}")
```

## `interp1d`

`interp1d(x, y)` builds SciPy's legacy 1-D interpolator across linear, nearest, step and spline
kinds, called on one `f64` or an array of them as `f(x_new)`. It copies `x` and `y` and sorts them stably with
`x.argsort()` (placing `NaN` last) unless `assume_sorted=True`.

| `kind` | What it builds |
| --- | --- |
| `"linear"`, the default | Piecewise linear interpolation (NumPy's `interp` when not extrapolating; SciPy's `_call_linear` when extrapolating) |
| `"nearest"` / `"nearest-up"` | Nearest sample, rounding halfway ties down (`"nearest"`) or up (`"nearest-up"`), with `x[i + 1] / 2.0 + x[i] / 2.0` midpoints to avoid overflow |
| `"previous"` / `"next"` | Previous or next sample using `nextafter(x, -inf)` / `nextafter(x, inf)` shifted searches to match SciPy at exact knots, signed zeros and duplicate infinities |
| `"zero"`, `"slinear"`, `"quadratic"`, `"cubic"` | Interpolating B-spline of order 0, 1, 2 or 3 via `make_interp_spline` |
| `k: int` (`k >= 0`) | Interpolating B-spline of order `k` via `make_interp_spline` |

`fill_value` selects out-of-range behavior across six overloaded `__init__` signatures
([decision 0086](../decisions/0086-method-overloads.md)):

- `fill_value: f64 = nan`: returns `fill_value` on both sides when `bounds_error=False`.
- `*, fill_value: tuple[f64, f64]`: keyword-only `(below, above)` pair for `x_new < x[0]` and
  `x_new > x[-1]` when `bounds_error=False`.
- `*, fill_value: str`: keyword-only; only `"extrapolate"` is accepted. It sets
  `bounds_error=False` (panicking if `bounds_error=True` was passed). For `"previous"` it fills
  `(nan, y[-1])`; for `"next"` it fills `(y[0], nan)`; for every other kind it extrapolates from
  the end segment or spline.

`bounds_error` defaults to `True` unless `fill_value="extrapolate"`. `axis` and `copy` are
accepted for SciPy's signature: `y` is 1-D so `axis` has no effect, and data is always copied.
A `NaN` query is never treated as out of bounds. Non-spline kinds, `"zero"`, `"slinear"`, and
non-finite spline cases match SciPy 1.18.1 bit-for-bit; spline orders `k >= 2` use
`make_interp_spline`, so they follow its OpenBLAS `dgbsv` AVX-512 rounding (within a few ULPs on
non-AVX-512 hosts). For spline orders `k > 1`, `NaN` or infinite entries in `x` or `y` match
SciPy's `_call_nan_spline` behavior (returning `NaN` after bounds checks); an all-`NaN` `x`
panics.

```python
from interpolate import interp1d


def main():
    x = Array([2.0, 0.0, 3.0, 1.0, 4.0])
    y = Array([4.0, 0.0, 9.0, 1.0, 16.0])
    linear = interp1d(x, y, bounds_error=False, fill_value=(-1.0, 20.0))
    cubic = interp1d(x, y, kind="cubic", fill_value="extrapolate")
    print(f"linear: {linear(-0.5):.2f} {linear(1.5):.2f} {linear(5.0):.2f}")
    print(f"cubic: {cubic(-1.0):.2f} {cubic(1.5):.2f} {cubic(5.0):.2f}")
```

## Outside the breakpoints

With `extrapolate=True`, the default, a point before `x[0]` or after `x[-1]` is read from the
first or last polynomial. With `extrapolate=False` it gives NaN, and so does an integral with a
bound outside. A `CubicSpline` with `bc_type="periodic"` and no `extrapolate` wraps a point
outside around by the period `x[-1] - x[0]`, and integrates over whole periods. Passing
`extrapolate` to a call or to `integrate` overrides the interpolator's own choice for that one
call.

## Three points

Three points with `"not-a-knot"` at both ends make the two end conditions the same equation,
so SciPy fits the one parabola through the points by solving a 3 × 3 system with LAPACK. SciPy's
LAPACK is OpenBLAS, whose kernels round through fused multiply-adds. Baryon solves the system by
Gaussian elimination in [`linalg.solve`](linear-algebra.md)'s order, so these coefficients agree
with SciPy's to the last bit or two, not bit for bit.

## Input that does not fit

Input that does not fit is a mistake in the program, so it panics with SciPy's message where
SciPy raises `ValueError` ([decision 0069](../decisions/0069-interpolate-api.md) point 5):

- fewer than two points, or `x` and `y` of different lengths;
- a value in `x` or `y` that is NaN or infinite;
- an `x` that does not strictly increase;
- an unknown `bc_type`, or a `method` other than `"akima"` or `"makima"`;
- `bc_type="periodic"` with `y[0]` and `y[-1]` more than about `1e-15` apart;
- for `PPoly`, fewer than two breakpoints, `c` with no rows or with other than `len(x) - 1`
  columns, or breakpoints that go down;
- a negative `nu` in a call;
- for `BSpline`, a negative `k`, too few knots, knots that go down or are not finite, all of
  `t[k:n + 1]` equal, or fewer than `n` coefficients;
- for `make_interp_spline`, too few knots or knots that leave `x` uncovered, `t` with
  `bc_type="periodic"`, a `bc_type` the degree cannot take, `t` or `bc_type` with `k=0`, or a
  singular collocation matrix;
- for `make_lsq_spline`, fewer than `k + 1` points, a point outside `[t[k], t[n]]`, `x` out of
  order for its `method`, or an unknown `method`;
- for `make_smoothing_spline`, fewer than five points, `x` not strictly increasing, a weight
  that is not positive, a negative `lam`, or a cross-validation problem SciPy calls ill-posed;
- for `interp1d`, mismatched `x` and `y` lengths, empty arrays, an unsupported string `kind`
  (where SciPy raises `NotImplementedError`), a negative integer `kind`,
  `bounds_error=True` with `fill_value="extrapolate"`, any string `fill_value` other than
  `"extrapolate"`, an out-of-range query while `bounds_error=True`, too few points for a spline
  order, duplicate `x` in a spline kind, or an all-`NaN` `x` for spline order `k > 1`.

FITPACK's splines have [their own list](fitpack-splines.md#input-that-does-not-fit).

## Differences from SciPy

- A call takes one `f64`, and gives one `f64` where SciPy gives a 0-d array, or an
  `Array[f64, 1]`, and gives an array as long. SciPy also takes arrays of more dimensions:
  reshape them first, `cs(image.reshape((image.size,)))`.
- `y` has one dimension, so one spline interpolates one quantity.
- `bc_type` takes its four names. SciPy's `((order, value), (order, value))` form, which sets a
  first or second derivative at each end, waits for strings in unions.
- `PPoly` takes increasing breakpoints only. SciPy also takes decreasing ones.
- `extrapolate` is a `bool` or `None`. SciPy's `extrapolate="periodic"` comes only through
  `bc_type="periodic"`.
- A derivative or antiderivative of a `CubicSpline`, `PchipInterpolator` or
  `Akima1DInterpolator` is a `PPoly`, where SciPy gives one of the same class. Both evaluate the
  same way.
- `Akima1DInterpolator`'s `method` and `extrapolate` may also be passed by position. In SciPy
  they are keyword-only.
- SciPy's `PPoly.extend`, `from_spline` and `from_bernstein_basis` are not built yet.
- `BSpline` takes `c` of one dimension, so `axis` has no effect, and complex coefficients are
  not built. Its `extrapolate` is a `bool`; `"periodic"` comes only through
  `make_interp_spline(..., bc_type="periodic")`. A `c` longer than `len(t)` is cut to `len(t)`
  in a derivative or antiderivative, where SciPy fails to broadcast.
- SciPy's `BSpline.tck`, `basis_element`, `design_matrix`, `from_power_basis` and
  `insert_knot` are not built yet.
- `make_interp_spline` panics on a singular collocation matrix, where SciPy raises
  `LinAlgError`, and with one point and `k=0`, where SciPy builds a spline of one step.
- `make_lsq_spline`'s `method` and `make_smoothing_spline`'s `axis` may also be passed by
  position. In SciPy they are keyword-only. `make_smoothing_spline` takes one `lam`, not an
  array of them.
- `interp1d` takes 1-D `Array[f64, 1]` inputs (`axis` has no effect), always copies `x` and `y`
  (`copy=False` does not alias caller buffers), requires `tuple[f64, f64]` and `str` forms of
  `fill_value` to be passed by keyword so the six `__init__` overloads remain unambiguous, and
  panics eagerly in `__init__` with `"could not convert string to float: '<value>'"` for an
  invalid string `fill_value` (SciPy converts lazily on out-of-bounds calls and wraps the value
  in `np.str_(...)`).
- `RectBivariateSpline` takes `bbox: list[f64] = []` without per-element `None`, only supports
  interpolating fits (`s = 0.0`, panicking on `s > 0.0`), refuses `grid=False` on arrays, which
  is `ev(x, y)`, defers
  `partial_derivative` (idea I.513), and clamps out-of-domain points to the knot domain as
  SciPy's C `fpbisp` does. See [FITPACK splines](fitpack-splines.md#differences-from-scipy).
- FITPACK's splines have [their own differences](fitpack-splines.md#differences-from-scipy).
