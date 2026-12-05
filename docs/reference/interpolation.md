# Interpolation

The `interpolate` module is SciPy's `scipy.interpolate` written in Baryon, with SciPy's names
([decision 0054](../decisions/0054-scipy-module-names.md),
[decision 0069](../decisions/0069-interpolate-api.md)). It holds `CubicSpline`, the twice
continuously differentiable cubic through given points; `PchipInterpolator` and
`Akima1DInterpolator`, cubics that take each point's slope from the nearby data; and `PPoly`, the
piecewise polynomial each of them is (roadmap 3.21.2); and `BSpline`, a spline held as a sum
of B-splines, with `make_interp_spline`, which builds one of any degree through given points,
and `make_lsq_spline` and `make_smoothing_spline`, which fit one to noisy data (roadmap
3.21.3); and FITPACK's `splrep` and `splev`, which fit a smoothing spline with as few knots as
the data allow and evaluate it, with the same fit as an object in `UnivariateSpline`,
`InterpolatedUnivariateSpline` and `LSQUnivariateSpline` (roadmap 3.21.4); and
`RegularGridInterpolator` and `interpn`, which interpolate data on a 2-D grid (roadmap 3.21.5).
NumPy's linear interpolation is [`Array.interp`](arrays.md#interpolation).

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
| `splrep(x, y, w=None, xb=None, xe=None, k=3, task=0, s=None, t=None)` | FITPACK's smoothing spline as a tuple `(t, c, k)`, a function | `scipy.interpolate.splrep` |
| `splev(x, tck, der=0, ext=0)` | The value of a `(t, c, k)` spline or of a derivative, a function | `scipy.interpolate.splev` |
| `UnivariateSpline(x, y, w=None, bbox=[], k=3, s=None, ext=0, check_finite=False)` | FITPACK's smoothing spline as an object | `scipy.interpolate.UnivariateSpline` |
| `InterpolatedUnivariateSpline(x, y, w=None, bbox=[], k=3, ext=0, check_finite=False)` | FITPACK's interpolating spline, `s = 0` | `scipy.interpolate.InterpolatedUnivariateSpline` |
| `LSQUnivariateSpline(x, y, t, w=None, bbox=[], k=3, ext=0, check_finite=False)` | FITPACK's least-squares spline on given interior knots | `scipy.interpolate.LSQUnivariateSpline` |
| [`RegularGridInterpolator(points, values, method="linear", bounds_error=True, fill_value=nan)`](#regulargridinterpolator-and-interpn) | The interpolant on a 2-D grid, called on one point `(x, y)` | `scipy.interpolate.RegularGridInterpolator` |
| `interpn(points, values, xi, method="linear", bounds_error=True, fill_value=nan)` | The same interpolant at one point, a function | `scipy.interpolate.interpn` |

An interpolator is built by calling its class with the data, as in SciPy: its
[`__init__`](types.md#__init__) computes every coefficient, so the program never sees a half-built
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

A spline is a `PPoly` of order 4. It embeds one ([embedded structs](types.md#embedded-structs)),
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
| `p(t, nu=0, extrapolate=None)` | The polynomial's `nu`-th derivative at `t` |
| `p.derivative(nu=1)` | The `nu`-th derivative, a `PPoly` of order `k - nu` |
| `p.antiderivative(nu=1)` | The `nu`-th antiderivative, a `PPoly` of order `k + nu`, zero at `x[0]` and continuous |
| `p.integrate(a, b, extrapolate=None)` | The integral from `a` to `b`, negative when `b < a` |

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
them in about `k * k` operations, so a call costs that plus a walk along the knots. Where
`PPoly` holds every polynomial's coefficients, a `BSpline` holds one number a knot, and moving
one coefficient changes the curve over only `k + 1` intervals.

`BSpline(t, c, k)` copies `t` and `c`, both `Array[f64, 1]`. `t` must not decrease, and have at
least `2 * k + 2` knots, all finite, with `t[k] < t[n]`; `c` must have at least `n` entries.
Its fields are `t`, `c`, `k` and `extrapolate`, and its methods are `PPoly`'s:

| Method | Result |
| --- | --- |
| `spl(x, nu=0, extrapolate=None)` | The spline's `nu`-th derivative at `x`; 0 for `nu > k` |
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

## `splrep` and `splev`

`splrep(x, y)` fits a spline of degree `k` with Dierckx's `curfit` from FITPACK and returns it
as a tuple `tck = (t, c, k)`: the knots, the B-spline coefficients and the degree. `splev(x,
tck)` evaluates it, and `splev(x, tck, der)` its `der`-th derivative. The smoothing factor `s`
bounds the weighted residual: the spline is the one with the fewest knots for which

```text
sum((w[i] * (y[i] - S(x[i])))**2) <= s
```

holds, smoothed as little as that allows. `curfit` adds knots where the residual is largest
until the bound holds, then fixes the knots and solves for the spline with exactly that
residual. Without weights `s` defaults to 0, which interpolates, with a knot at almost every
point. With weights it defaults to `m - sqrt(2 * m)` for `m` points, which suits weights of
one over each point's standard deviation. A larger `s` gives fewer knots and a smoother
spline; an `s` the least-squares polynomial of degree `k` already meets gives that polynomial.
With `t`, the inner knots are given and `splrep` returns the weighted least-squares spline on
them, as `make_lsq_spline` does with FITPACK's arithmetic.

```python
from interpolate import splev, splrep


def main():
    # Fifty readings of a decaying signal, each with an error of about 0.05.
    x: Array[f64, 1] = Array.zeros(50)
    y: Array[f64, 1] = Array.zeros(50)
    w: Array[f64, 1] = Array.zeros(50)
    for i in range(50):
        x[i] = 0.2 * f64(i)
        y[i] = 3.0 / (1.0 + x[i]) + (0.04 if i % 3 == 0 else -0.03)
        w[i] = 1.0 / 0.05
    tck = splrep(x, y, w)
    print(f"{len(tck[0])} knots; value at 2.5: {splev(2.5, tck):.4f}")
    print(f"slope at 2.5: {splev(2.5, tck, 1):.4f}")
```

`c` is as long as `t`, its last `k + 1` entries 0, as in SciPy. `splev`'s `ext` says what a
point outside `[t[k], t[n]]` gives: 0 extrapolates the end piece, 1 gives 0, 2 panics, and 3
gives the value at the nearest end, though with a derivative 3 extrapolates, as FITPACK's
`splder` does. NaN gives NaN, except with `der == k`, where FITPACK lands on the last piece and
gives its constant. The fit costs about `k * k * len(x)` operations for each set of knots
tried, and the knots, coefficients and values have SciPy's bits. Read the parts of a `tck` as
`tck[0]`, `tck[1]` and `tck[2]`, which keeps it whole. Unpacking it with `t, c, k = tck` moves
it, and a tuple has no `copy` yet, so to keep the knots past a later `splev(x, tck)`, copy the
part: `t = tck[0].copy()`.

## `UnivariateSpline`

`UnivariateSpline(x, y)` makes the fit `splrep` makes and keeps it with its data, as SciPy's
class does. A call `spl(x)` gives its value, `spl(x, nu)` its `nu`-th derivative, and
`spl(x, nu, ext)` overrides its `ext` for that call. Its methods:

| Method | Gives |
| --- | --- |
| `get_knots()` | The knots from `t[k]` to `t[n - k - 1]`: the ends of the interval and the interior knots |
| `get_coeffs()` | The `n - k - 1` B-spline coefficients |
| `get_residual()` | The weighted sum of squared residuals, `sum((w[i] * (y[i] - spl(x[i])))**2)` |
| `integral(a, b)` | The integral from `a` to `b`, with the spline taken as 0 outside its knots |
| `set_smoothing_factor(s)` | Nothing: it fits the spline again with the smoothing factor `s` |

The smoothing factor `s` defaults to `len(x)`, not `splrep`'s `m - sqrt(2 * m)`: with weights of
one over each point's standard deviation, the expected residual is about `len(x)`. `s = 0`
interpolates. `bbox` is `[]` for `[x[0], x[-1]]`, or two values. `ext` is what a point outside
the knots gives, as in `splev`: 0 extrapolates, 1 gives 0, 2 panics and 3 gives the end value.
`InterpolatedUnivariateSpline(x, y)` is the fit with `s = 0`, through every point, and
`LSQUnivariateSpline(x, y, t)` is the weighted least-squares spline on the interior knots `t`.
Each of the three is its own type, with the same methods, which live in the `FitpackSpline`
each one embeds.

```python
from interpolate import UnivariateSpline


def main():
    # A light curve: brightness every 0.1 days, with measurement noise of about 0.02.
    t: Array[f64, 1] = Array.zeros(60)
    flux: Array[f64, 1] = Array.zeros(60)
    for i in range(60):
        t[i] = 0.1 * f64(i)
        flux[i] = 1.0 - 0.3 / (1.0 + (t[i] - 3.0) ** 2) + (0.02 if i % 4 == 0 else -0.01)
    curve = UnivariateSpline(t, flux, Array.ones(60) / 0.02)
    print(f"{len(curve.get_knots())} knots, residual {curve.get_residual():.1f}")
    print(f"flux at day 3: {curve(3.0):.4f}, slope at day 2: {curve(2.0, 1):.4f}")
    curve.set_smoothing_factor(20.0)
    print(f"closer fit: {len(curve.get_knots())} knots, flux at day 3: {curve(3.0):.4f}")
```

The fit starts with room for `max(len(x) // 2, 2 * k + 2)` knots, and fits again with room for
`len(x) + k + 1` when that is not enough, as SciPy does. Knots, coefficients, residuals, values
and integrals have SciPy's bits.

## `RegularGridInterpolator` and `interpn`

`RegularGridInterpolator((x, y), values)` interpolates data on a rectilinear grid: the points
`(x[i], y[j])` for two axes `x` and `y`, each strictly ascending or strictly descending, evenly
spaced or not. `values[i, j]` is the data at `(x[i], y[j])`, so `values` has shape
`(len(x), len(y))`. A call on one point, `rgi((px, py))`, gives one `f64`. `interpn(points,
values, xi)` builds the interpolator and calls it once; build a `RegularGridInterpolator` when
there are many points to query, since each `interpn` copies the values.

| `method` | What a point gives |
| --- | --- |
| `"linear"`, the default | The bilinear interpolant: the four corners of the point's cell, each weighted by how near the point is to it |
| `"nearest"` | The value at the nearest grid point; a point exactly halfway between two takes the lower one |

A call can pass its own `method`, `rgi((px, py), "nearest")`, for that one point. A point
outside the grid panics while `bounds_error=True`, the default. With `bounds_error=False` it
gives `fill_value`, NaN by default, or with `fill_value=None` the nearest cell's interpolant
carried on past the edge. A NaN coordinate gives NaN, or panics while `bounds_error=True`, as
in SciPy. An axis of one point is allowed: the interpolant is then a line along the other axis,
or one value.

```python
from interpolate import RegularGridInterpolator


def main():
    # Air temperature, in kelvin, at three heights (km) and four latitudes (degrees).
    height = Array([0.0, 1.0, 3.0])
    latitude = Array([0.0, 30.0, 60.0, 90.0])
    kelvin: Array[f64, 2] = Array.zeros((3, 4))
    for i in range(3):
        for j in range(4):
            kelvin[i, j] = 300.0 - 6.5 * height[i] - 0.5 * latitude[j]
    grid = (height, latitude)
    temperature = RegularGridInterpolator(grid, kelvin)
    print(f"at 2 km, 45 degrees: {temperature((2.0, 45.0)):.2f} K")
    print(f"nearest grid point: {temperature((2.0, 45.0), 'nearest'):.2f} K")
```

`points` is a tuple of two arrays, and building the tuple moves the arrays into it. Keep the
tuple in a variable, as `grid` above, to build several interpolators from it, or build it
from copies, `(x.copy(), y.copy())`, to go on using `x` and `y`. The interpolator holds its own
copy of the grid, ascending, as `rgi.grid`, and of the values, reversed along any descending
axis, as `rgi.values`, as SciPy's does.

Grids of three or more dimensions wait for functions generic over an array's rank
([decision 0069](../decisions/0069-interpolate-api.md) point 4). The spline methods,
`"slinear"`, `"cubic"`, `"quintic"` and `"pchip"`, and `interpn`'s `"splinef2d"`, are not built
yet, and panic saying so. Values and indices have SciPy's bits.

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
- for `splrep`, lengths that differ, `k` outside 1 to 5, no more points than `k`, `task=-1`
  without `t`, and FITPACK's "Error on input data": `x` decreasing, `xb` above `x[0]` or `xe`
  below `x[-1]`, or a negative `s`. Knots `t` that do not suit the points give SciPy's
  "An error occurred";
- for `splev`, `der` outside 0 to `k`, `ext` outside 0 to 3, fewer coefficients than
  `len(t) - k - 1`, or a point outside the spline with `ext=2`;
- for `UnivariateSpline` and its two siblings, `x` decreasing (or not strictly increasing with
  `s = 0`, and always for `InterpolatedUnivariateSpline`), lengths that differ, a `bbox` of
  other than two values, `k` outside 1 to 5, no more points than `k`, a negative `s`, an
  `ext` outside 0 to 3, NaN or infinity with `check_finite=True`, and for
  `LSQUnivariateSpline` interior knots that do not increase strictly or that FITPACK's `fpchec`
  rejects;
- for `RegularGridInterpolator` and `interpn`, an unknown `method`, an axis that is neither
  strictly ascending nor strictly descending, an axis whose length differs from `values`' along
  it, or a point outside the grid while `bounds_error=True`. An axis with no points panics too,
  where SciPy raises `IndexError` or reads past the end of the axis.

`splrep` and `splev` panic with SciPy's message where SciPy raises `TypeError` too.

## Differences from SciPy

- `RegularGridInterpolator` and `interpn` take a 2-D grid, and a call takes one point `(x, y)`
  and gives an `f64`, where SciPy gives an array of shape `(1,)`. Their `method`,
  `bounds_error` and `fill_value` may be passed by position, and SciPy's `solver`,
  `solver_args` and `nu` are not built yet.
- A call takes one `f64` and gives one `f64`. SciPy also takes an array and gives an array, and
  gives a 0-d array for one number. Calling on an array waits for functions that apply element
  by element (idea I.61).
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
- SciPy's `PPoly.solve`, `roots`, `extend`, `from_spline` and `from_bernstein_basis` are not
  built yet.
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
- `splrep`'s `task=1`, which refits from the previous call's knots, is not built yet, and
  panics; nor are `full_output`, `per` or `quiet`. Where SciPy warns that the fit is not the one
  asked for (FITPACK's `ier` of 1, 2 or 3: the knots ran out, or the search for the residual
  `s` failed or took more than 20 steps), Baryon returns the same spline without a warning.
- Where FITPACK rejects the input to `UnivariateSpline` or `InterpolatedUnivariateSpline` (its
  `ier` of 10), such as a `bbox` that does not cover `x`, Baryon panics with the first line of
  SciPy's warning, "Error on entry, no approximation returned.". SciPy warns and returns a
  spline whose knots are all 0. `LSQUnivariateSpline`'s `fpchec` panic likewise carries only
  the first line of SciPy's message. Where FITPACK's fit is not the one asked for (its `ier` of
  1, 2 or 3), the spline is SciPy's, without SciPy's warning.
- `UnivariateSpline`'s `derivative`, `antiderivative`, `derivatives` and `roots` are not built
  yet. `ext` is a number, not SciPy's names such as `"const"`, and `bbox` is a `list[f64]`,
  empty or of two values, so one end cannot be left as `None` on its own.
- `splev` takes a tuple `(t, c, k)`, not a `BSpline`, and `ext` as a number, not SciPy's names
  such as `"extrapolate"`. `splint`, `sproot`, `spalde`, `splder`, `splantider` and `insert`
  are not built yet.
