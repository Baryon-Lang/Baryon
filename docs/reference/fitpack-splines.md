# FITPACK splines

FITPACK is Paul Dierckx's Fortran library of smoothing splines, which SciPy carries translated to
C. The `interpolate` module ports the parts of it SciPy's one-dimensional spline interface uses
(roadmap 3.21.4) — `splrep`, `splev`, `UnivariateSpline`, `InterpolatedUnivariateSpline` and
`LSQUnivariateSpline` — and the rectangular-grid interpolator `RectBivariateSpline`
(roadmap 3.21.7). They follow SciPy 1.18's `dfitpack.c` operation for operation, so knots,
coefficients and values have SciPy's bits on Linux x86_64. The rest of the module, and the
conventions every interpolator shares, are in [Interpolation](interpolation.md). Curves through
points, and the integral and zeros of a `tck`, are in [Smooth curves](spline-curves.md).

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
it, so to keep the knots past a later `splev(x, tck)`, copy the part, `t = tck[0].copy()`, or
unpack a copy, `t, c, k = tck.copy()`.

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
| `derivatives(x)` | The value and the derivatives of order 1 to `k` at `x`, `k + 1` numbers |
| `roots()` | The zeros of a cubic spline, in increasing order, as a `list[f64]` |
| `derivative(n=1)` | The `n`-th derivative, a `UnivariateSpline` of degree `k - n` with two knots fewer for each order |
| `antiderivative(n=1)` | The `n`-th antiderivative, a `UnivariateSpline` of degree `k + n`, zero at `t[k]` |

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

`derivatives` takes an `x` inside the knots, and panics outside them, as SciPy raises. A NaN
`x` is not outside them, by FITPACK's test, so it gives what SciPy gives: NaN for the value and
each derivative but the `k`-th, which is constant between two knots and comes from the last
interval, `[nan nan nan 0.33333333]` for the spline in SciPy's own example. `roots`
works only for `k = 3`, as in SciPy: on each knot interval it solves the cubic there by
Cardano's formula, then takes one Newton step. A stretch where the spline is 0 throughout gives
no zeros, and a zero exactly on a knot can be missed or found once. At most
`3 * (len(t) - 7)` zeros are kept.

`derivative` and `antiderivative` come from FITPACK's `splder` and `splantider`, with SciPy's
bits, and give a `UnivariateSpline` whatever the class they start from. A negative `n` turns one
into the other. A derivative of a spline with `ext=3` gets `ext=1`, as in SciPy, so it is 0
past the ends rather than constant; an antiderivative keeps the spline's `ext`. The new spline
has no data: its `get_residual` is NaN, and `set_smoothing_factor` panics on it. Its last
`__init__` parameter, `_tck`, is how the two methods build it without a fit; it is internal,
and a program should not pass it.

```python
from interpolate import UnivariateSpline


def main():
    # Distance from velocity: the antiderivative of a smoothed velocity curve, in metres.
    t: Array[f64, 1] = Array.zeros(40)
    v: Array[f64, 1] = Array.zeros(40)
    for i in range(40):
        t[i] = 0.25 * f64(i)
        v[i] = 2.0 * t[i] + (0.1 if i % 3 == 0 else -0.05)
    velocity = UnivariateSpline(t, v, s=0.5)
    distance = velocity.antiderivative()
    acceleration = velocity.derivative()
    print(f"distance after 8 s: {distance(8.0):.2f} m")
    print(f"acceleration at 4 s: {acceleration(4.0):.2f} m/s^2")
```

The fit starts with room for `max(len(x) // 2, 2 * k + 2)` knots, and fits again with room for
`len(x) + k + 1` when that is not enough, as SciPy does. Knots, coefficients, residuals, values
and integrals have SciPy's bits.

## `RectBivariateSpline`

`RectBivariateSpline(x, y, z, bbox=[], kx=3, ky=3, s=0.0, maxit=20)` fits an interpolating
(`s = 0`) tensor-product B-spline of degrees `kx` and `ky` in `1..5` over the rectangular mesh
`(x, y)` with `z[i, j] = f(x[i], y[j])` (`ij`/matrix indexing), via FITPACK's `regrid` /
`fpgrre` (roadmap 3.21.7). It stores `tck = (tx, ty, c)`, `degrees = (kx, ky)` and `fp = 0.0`.

| Method | Gives |
| --- | --- |
| `rbs(x, y, dx=0, dy=0, grid=True)` | Value or `(dx, dy)` partial derivative at `(x, y)`; on two arrays that never go down, at every `(x[i], y[j])`, an `Array[f64, 2]` |
| `rbs.ev(xi, yi, dx=0, dy=0)` | Overloaded evaluation on scalar `(f64, f64)`, 1-D arrays, or 2-D arrays with NumPy broadcasting |
| `get_knots()` | Full knot vectors `(tx, ty)` including `k + 1` boundary knots at each end |
| `get_coeffs()` | Flattened row-major B-spline coefficients `c` of length `len(x) * len(y)` |
| `get_residual()` | Weighted sum of squared residuals (`0.0` for `s = 0`) |
| `integral(xa, xb, ya, yb)` | Definite double integral over `[xa, xb] x [ya, yb]`, clamped to `[xb_k, xe_k] x [yb_k, ye_k]` |

Consistent with SciPy 1.18.1's `dfitpack.c::fpbisp` implementation (even though SciPy's Python
docstring mentions extrapolation), evaluation coordinates outside `[tx[kx], tx[nx - kx - 1]]` or
`[ty[ky], ty[ny - ky - 1]]` are clamped to the domain boundary, both for values and for partial
derivatives. When an explicit `bbox = [xb, xe, yb, ye]` is wider than the data grid, points
between the data limits and `bbox` evaluate the boundary polynomial piece before clamping at
`bbox`.

A grid costs `(kx + 1) * (ky + 1)` multiply-adds a value. Many points between two knots are found
together, and from 20,000 values on the cores share the rows: 2,000 by 2,000 points take 8 ms on
four cores and 23 on one, built with `--release`, where SciPy takes 32. The bits are SciPy's either
way.

```python
from math import cos, sin
from interpolate import RectBivariateSpline


def main():
    x = Array([0.0, 0.5, 1.3, 2.1, 3.0, 4.0])
    y = Array([0.0, 0.8, 1.9, 3.1, 4.2, 5.0])
    z: Array[f64, 2] = Array.zeros((6, 6))
    for i in range(6):
        for j in range(6):
            z[i, j] = sin(x[i]) * cos(0.5 * y[j]) + 0.2 * x[i] * y[j]
    rbs = RectBivariateSpline(x, y, z)
    print(f"z(1.2, 2.3) = {rbs(1.2, 2.3):.6f}, dz/dy = {rbs(1.2, 2.3, dx=0, dy=1):.6f}")
    slice_vals = rbs.ev(Array([1.2]), Array([0.5, 2.5, 4.5]))
    print(slice_vals[0], slice_vals[1], slice_vals[2])
    print(f"integral = {rbs.integral(0.5, 3.0, 1.0, 4.0):.6f}")
```

## Input that does not fit

Input that does not fit is a mistake in the program, so it panics with SciPy's message where
SciPy raises `ValueError` or `TypeError`
([decision 0069](../decisions/0069-interpolate-api.md) point 5):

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
  rejects; `derivatives` at an `x` outside the knots, `roots` of a spline that is not cubic,
  and `derivative(n)` with `n > k`. `set_smoothing_factor` on a spline made by `derivative` or
  `antiderivative` panics with "a spline made by derivative or antiderivative has no data to
  fit", where SciPy raises `ValueError` with "m must be > k" on its empty data;
- for `RectBivariateSpline`, `x` or `y` not strictly increasing (or containing NaN), `z.shape`
  not equal to `(len(x), len(y))`, `bbox` of length other than 0 or 4, `s < 0` or NaN, `s > 0`
  (`"smoothing s > 0 is not built yet"`), `len(x) <= kx` or `len(y) <= ky`, `kx` or `ky` outside
  1 to 5 or `bbox` not covering `(x, y)` (`"Error on entry, no approximation returned."`),
  non-broadcastable `ev` shapes, and invalid nonzero `(dx, dy)` (`dx < 0`, `dy < 0`,
  `dx >= kx` or `dy >= ky`, giving `"Error code returned by parder: 10"` on `grid=True` and
  `"Error code returned by pardeu: 10"` on `ev` / `grid=False`).

## Differences from SciPy

- A call takes one `f64` or an `Array[f64, 1]`, as for
  [every interpolator](interpolation.md#differences-from-scipy).
- `RectBivariateSpline` called on two arrays gives the grid of their points. With `grid=False`,
  where SciPy gives an array of another rank, it panics: use `rbs.ev(x, y, dx=0, dy=0)`.
- `RectBivariateSpline` builds interpolating splines (`s = 0.0`) only and panics with
  `"smoothing s > 0 is not built yet"` when `s > 0.0`; `bbox` takes `list[f64]` (`[]` or four
  floats) without per-element `None`, and `partial_derivative` is deferred (`ROADMAP.md` idea
  I.513).
- `RectBivariateSpline` clamps evaluation coordinates outside the knot bounds to the boundary,
  matching SciPy 1.18.1's `dfitpack.c::fpbisp` (where SciPy's docstring says points are
  extrapolated).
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
- `get_residual` of a spline made by `derivative` or `antiderivative` is NaN, where SciPy
  returns `None`, so the method keeps the type `f64`. Such a spline is built through the
  internal `__init__` parameter `_tck`, where SciPy uses a private class method. Its `integral`
  works for a degree above 5, where SciPy 1.18's FITPACK `splint` crashes the interpreter.
- When a spline has more zeros than `roots` keeps, Baryon returns the first ones found,
  unsorted, as SciPy does, without SciPy's warning. A zero comes through `pow`, `cos` or
  `atan2`, which Baryon [rounds correctly](array-functions.md#correct-rounding), so its last bit
  can differ from an ordinary SciPy's.
- `ext` is a number, not SciPy's names such as `"const"`, and `bbox` is a `list[f64]`,
  empty or of two values, so one end cannot be left as `None` on its own.
- `splev` takes a tuple `(t, c, k)`, not a `BSpline`, and `ext` as a number, not SciPy's names
  such as `"extrapolate"`. `splint`, `sproot`, `spalde`, `splder`, `splantider` and `insert`
  are not built yet.

