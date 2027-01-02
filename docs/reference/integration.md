# Numerical integration

The `integrate` module is SciPy's `scipy.integrate` written in Baryon
([decision 0054](../decisions/0054-scipy-module-names.md)), with SciPy's names. It holds
[`quad`](#quad-integrating-a-function), which integrates a function over a finite or infinite
interval (roadmap 3.19.4 and 3.19.5),
[`fixed_quad`](#fixed_quad-gauss-legendre-quadrature),
[`dblquad`](#dblquad-double-integrals) and [`tplquad`](#tplquad-triple-integrals) (roadmap
3.19.6; `nquad` is left out of 1.0.0 per issue #2161),
[`qmc_quad`](#qmc_quad-integrals-in-many-dimensions) for more variables (roadmap 3.19.17),
[`solve_ivp`](differential-equations.md#solve_ivp-solving-an-ode), which solves an ordinary
differential equation from its starting value (roadmap 3.19.7), [`odeint`](odeint.md), SciPy's
older way to do so (roadmap 3.19.12), and the fixed rules, which
integrate samples already taken at known points (roadmap 3.19.3).
[Integration](../guide/integration.md) in the guide works through them in physics programs, and
times them against SciPy:

| Function | Result | SciPy |
| --- | --- | --- |
| `trapezoid(y, x=None, dx=1.0, axis=-1)` | The integral of `y` by the trapezoidal rule, of a matrix along one axis | `scipy.integrate.trapezoid` |
| `cumulative_trapezoid(y, x=None, dx=1.0, *, initial=None)` | The running integral, one value per interval | `scipy.integrate.cumulative_trapezoid` |
| `simpson(y, x=None, dx=1.0)` | The integral of `y` by Simpson's rule | `scipy.integrate.simpson` |
| `romb(y, dx=1.0)` | The integral of `2**k + 1` evenly spaced samples by Romberg's method | `scipy.integrate.romb` |

Each takes the samples `y` as an `Array[f64, 1]`. They lie at the points `x`, also an `Array[f64,
1]`, or `dx` apart when `x` is not given; `romb` takes only `dx`. Each gives the bits SciPy 1.18
gives for the same samples: every sum adds in NumPy's pairwise order, through
[`a.sum()`](array-methods.md#the-order-sum-adds-in), and every other step rounds where SciPy's does,
so a test can compare a result with SciPy's using `==`.

```python
from integrate import simpson, trapezoid


def main():
    # Speed of a cart sampled every 0.5 s, in metres per second.
    v = Array([0.0, 1.2, 2.1, 2.7, 3.0])
    print(f"distance {trapezoid(v, dx=0.5):.3f} m by trapezoids")
    print(f"distance {simpson(v, dx=0.5):.3f} m by Simpson's rule")
```

Each reads its arrays once. `cumulative_trapezoid` stores its result, one `f64` per interval;
`romb` keeps `(k + 1)(k + 2) / 2` numbers for `2**k + 1` samples; the others store nothing.

## The rules

`trapezoid` adds `(x[i + 1] - x[i]) * (y[i + 1] + y[i]) / 2.0` for each interval. Fewer than two
samples give 0.0. Of a matrix, it gives one integral for each column with `axis=0`, and for each
row with `axis=1` or without `axis`; `x` is then as long as that axis:

```python
from integrate import trapezoid


def main() -> None:
    times = Array([0.0, 0.5, 2.0])
    signals = Array([[0.0, 1.0], [1.0, 1.0], [4.0, 1.0]])  # one column for each channel
    print(trapezoid(signals, times, axis=0))  # [4. 2.]
```

`trapezoid` also takes [quantities](astrobaryon-units.md), as NumPy's does with AstroPy's: the
result has the unit of `x`, or of `dx`, times that of `y`, and a plain number counts as having no
unit. The other rules take plain numbers alone for now.

```python
import astrobaryon.units as u
from integrate import trapezoid


def main() -> None:
    frequency = Array([1.0, 2.0, 4.0]) * u.THz
    flux = Array([3.0, 5.0, 4.0]) * u.erg / u.s / u.cm**2 / u.Hz
    total = trapezoid(flux, frequency)
    print(total)                             # 13.0 THz erg / (Hz s cm2)
    print(total.to(u.erg / u.s / u.cm**2))   # 13000000000000.002 erg / (s cm2)
```

`cumulative_trapezoid` gives the same intervals added one at a time, left to right, as NumPy's
`cumsum` adds: element `i` is the integral from the first sample to sample `i + 1`, so the result
is one shorter than `y`. With `initial=0.0` it starts with that 0.0 and is as long as `y`. SciPy
accepts no other `initial`.

`simpson` covers an odd number of samples with pairs of intervals, each pair fitted by a
parabola, and the spacing may vary from pair to pair. With an even number of samples, the pairs
cover all but the last interval, which Cartwright's correction adds from the last three samples,
as SciPy does since version 1.11. Two samples give the trapezoid and one gives 0.0.

`romb` takes trapezoid sums on halving steps and refines them by Richardson extrapolation. It
needs one plus a power of 2 samples. SciPy's `show=` table is not printed.

## Samples that do not fit

Samples that do not fit a rule are a mistake in the program, so they panic where SciPy raises
`ValueError`, as `linalg` does ([decision 0040](../decisions/0040-linear-algebra-and-fft.md)):
`x` of another length than `y`, an empty `y` for `simpson` or `cumulative_trapezoid`, an
`initial` other than 0.0, or a number of samples for `romb` that is not one plus a power of 2.

```text
panic: assertion failed: romb needs one plus a power of 2 samples
```

## `quad`: integrating a function

`quad(func, a, b, args=(), *, epsabs=1.49e-8, epsrel=1.49e-8, limit=50, points=None)` gives the
integral of `func` from `a` to `b` and an estimate of its absolute error, as the tuple
`(integral, error)`. It runs QUADPACK's QAGS, translated step for step from its Fortran, which
SciPy 1.18 runs too, so both the integral and the error have SciPy's bits.

QAGS applies the 21-point Gauss-Kronrod rule to the interval, then keeps halving the piece with
the largest error estimate until the total error is at most
max(`epsabs`, `epsrel` × |integral|), or `limit` pieces are used. When the halving converges
slowly, as near a singularity such as 1/√x at 0, Wynn's epsilon algorithm extrapolates the
sequence of estimates. `func` is never called at `a` or `b`, so an integrand that is infinite at
an end, such as 1/√x from 0, is fine.

`func` takes the point `x: f64` first and returns an `f64`. Extra parameters come after it and are
passed as the tuple `args`, one element per parameter, as in SciPy; they may be of any types,
through a [variadic type parameter](function-types.md#extra-arguments-for-a-callback). `func` is
inlined into `quad`, so the call costs nothing ([decision
0026](../decisions/0026-functions-as-arguments.md)).

```python
import math
from integrate import quad, IntegrationError


def gaussian(x: f64, mu: f64, sigma: f64) -> f64:
    z = (x - mu) / sigma
    return math.exp(-0.5 * z * z) / (sigma * math.sqrt(2.0 * math.pi))


def bump(x: f64) -> f64:
    return abs(x - 0.3)


def main() -> Raises[None, IntegrationError]:
    area, error = quad(gaussian, -1.0, 1.0, (0.0, 1.0))
    print(f"{area:.6f} +- {error:.1e}")        # 0.682689 +- 7.6e-15
    print(quad(bump, 0.0, 1.0, points=[0.3]))   # (0.29, 3.219646771412954e-15)
```

`points` lists places inside the interval where `func` is hard to integrate: a jump, a kink or
a singularity. QAGP, QAGS's variant, then starts from the pieces between them. Points outside
the interval, and repeats, are dropped, as SciPy drops them. There must be fewer points than
`limit`.

`a > b` integrates backwards and gives the negated integral; `a == b` gives `(0.0, 0.0)` without
calling `func`. `quad` calls `func` at most 21 × (2 × `limit` − 1) times and keeps 6 × `limit`
numbers.

### Infinite intervals

`a` may be `-inf` and `b` may be `inf`, from `math`. `quad` then runs QUADPACK's QAGI, as SciPy
does: it maps the infinite interval onto (0, 1] with x = `a` + (1 − t)/t, or the mirror image for
`-inf`, and applies the same halving with the 15-point Gauss-Kronrod rule to the mapped
integrand. On (−∞, ∞) each point t adds `func` at x and at −x. `limit=1` uses 15 points of
`func`, or 30 on the whole line, and each halving 30 more, or 60.

```python
from math import inf
from integrate import quad, IntegrationError


def lorentz(x: f64) -> f64:
    return 1.0 / (1.0 + x * x)


def main() -> Raises[None, IntegrationError]:
    print(quad(lorentz, 0.0, inf))     # (1.5707963267948966, 2.5777915205519274e-10)
    print(quad(lorentz, -inf, inf))    # (3.141592653589793, 5.155583041103855e-10)
```

`func` must fall off fast enough for the integral to exist; one that does not, such as 1/x,
raises `IntegrationError`. `points` cannot be used with an infinite limit: as in SciPy, the call
panics.

### Weight functions

`quad(func, a, b, ..., weight=name, wvar=value, maxp1=50, limlst=50)` integrates `func(x)`
times a weight function that a plain rule handles badly, with the QUADPACK routine built for
it, as SciPy's `weight=` does:

| `weight` | Integrand | `wvar` | Routine |
| --- | --- | --- | --- |
| `"cos"` | `func(x) cos(ω x)` | ω, an `f64` | QAWO, or QAWF to infinity |
| `"sin"` | `func(x) sin(ω x)` | ω, an `f64` | QAWO, or QAWF to infinity |
| `"cauchy"` | `func(x) / (x − c)`, its principal value | c, an `f64` | QAWC |
| `"alg"` | `func(x) (x − a)^α (b − x)^β` | (α, β), a `tuple[f64, f64]` | QAWS |
| `"alg-loga"` | the same times log(x − a) | (α, β) | QAWS |
| `"alg-logb"` | the same times log(b − x) | (α, β) | QAWS |
| `"alg-log"` | the same times log(x − a) log(b − x) | (α, β) | QAWS |

```python
import math
from math import inf
from integrate import quad, IntegrationError


def damped(x: f64) -> f64:
    return math.exp(-x)


def one(x: f64) -> f64:
    return 1.0


def main() -> Raises[None, IntegrationError]:
    # The Fourier cosine transform of exp(-x) at omega = 2: 1 / (1 + omega**2).
    print(quad(damped, 0.0, inf, weight="cos", wvar=2.0))  # (0.2, 8.859884863352894e-11)
    # The principal value of 1 / (x - 1) from 0 to 3: log(2).
    print(quad(one, 0.0, 3.0, weight="cauchy", wvar=1.0))  # (0.6931471805599452, 0.0)
    # 1 / sqrt(x (1 - x)) from 0 to 1: pi. Prints (3.141592653589794, 1.0125233984581428e-13).
    print(quad(one, 0.0, 1.0, weight="alg", wvar=(-0.5, -0.5)))
```

Each weight is an overload of `quad` whose `weight` parameter lists that weight as a literal
([decision 0067](../decisions/0067-library-overloading.md), amendment of 2026-12-05), so
`weight=` must be a literal, and `wvar=` must be written: the literal picks the routine, only
that routine is compiled, and `wvar`'s type is checked against it
([decision 0065](../decisions/0065-integrate-api.md), amendment of 2026-12-02). `weight`,
`wvar`, `maxp1` and `limlst` are keyword-only, as in every call above, because `wvar` has no
default and version 0 cannot put a parameter without one after `limit`. A weight held in a
variable, an unknown name, a missing `wvar=` or a `wvar` of the wrong type is a compile error:

```text
error: `"tan"` is not a `weight` that `quad` takes
  --> main.byn:10:47
   |
10 |     print(quad(bump, 0.0, 2.0, (1.0,), weight="tan", wvar=2.0))
   |                                               ^^^^^ not one of the listed values
   = note: `weight` takes "cos", "sin", "cauchy", "alg", "alg-loga", "alg-logb", "alg-log"
```

The integral and its error have SciPy's bits wherever SciPy gives a defined result. The routines
call `math.cos`, `math.sin`, `pow` and `math.log` for the weight, which Baryon [rounds
correctly](array-functions.md#correct-rounding), so a result is the same on every platform.

- **`"cos"` and `"sin"`** run QAWO on a finite interval: the modified Clenshaw-Curtis rule of
  degree 24 on pieces where ω times the half-length exceeds 2, against Chebyshev moments of
  cos and sin it computes once a level of halving, keeping at most `maxp1` levels, and the
  15-point Gauss-Kronrod rule on the rest. With `b = inf`, QAWF integrates cycle by cycle, each
  (2⌊|ω|⌋ + 1)π / |ω| long, to `epsabs` alone, and extrapolates the sum of at most `limlst`
  cycles; `epsabs` must be above 0. At ω = 0, the cosine is QAGI from `a` to `epsabs` alone,
  and the sine is 0. With `a = -inf`, it integrates `func(−x)` from −`b`, as
  SciPy does. From −∞ to ∞ panics.
- **`"cauchy"`** gives the principal value where c lies inside the interval, and the ordinary
  integral where it lies outside. c must not equal `a` or `b`, and must not be NaN, which
  SciPy takes and integrates to NaN (roadmap 1.9.1083).
- **The `"alg"` weights** take α and β above −1, so the integral exists, and let `func` be
  smooth while the weight is singular at the ends. A NaN α or β panics, where SciPy gives NaN.

`a > b` integrates over [`b`, `a`] and negates the result, as SciPy does; for the algebraic
weights the weight is then taken on [`b`, `a`]. `a == b` gives `(0.0, 0.0)`. `"cauchy"` and the
`"alg"` weights panic on an infinite limit. `maxp1` and `limlst` are SciPy's limits; `"cauchy"`
and the `"alg"` weights only check `maxp1`. Each routine keeps 5 or 6 × `limit` numbers, QAWO
25 × `maxp1` more, and calls `func` at most 25 times a piece.

`IntegrationError` and the panics carry SciPy's messages, as for the other routines below. QAWF
has three of its own:

| Failure | `message` begins |
| --- | --- |
| `limlst` cycles used | `The maximum number of cycles allowed has been achieved.` |
| The sum of the cycles does not converge | `The extrapolation table constructed for convergence` |
| A cycle failed | `Bad integrand behavior occurs within one or more of the cycles.` |

### When `quad` fails

Where SciPy warns with an `IntegrationWarning` and still returns a value, `quad` raises
`IntegrationError`, whose `message` is SciPy's text
([decision 0065](../decisions/0065-integrate-api.md) point 3). A large error estimate is easy to
miss, and a warning can be hidden by a filter. Each of QUADPACK's five failures raises it:

| Failure | `message` begins |
| --- | --- |
| `limit` pieces used | `The maximum number of subdivisions (50) has been achieved.` |
| Roundoff stops the tolerance being reached | `The occurrence of roundoff error is detected` |
| Very bad behavior somewhere in the interval | `Extremely bad integrand behavior occurs` |
| The extrapolation does not converge | `The algorithm does not converge.` |
| The integral is probably divergent | `The integral is probably divergent, or slowly convergent.` |

Note that `limit=1` always raises the first, even for an integrand the first rule integrates
exactly, as SciPy always warns.

Arguments that make no sense panic, where SciPy raises `ValueError` (decision 0065): `limit`
below 1, `epsabs <= 0` with `epsrel` below max(50 × 2.2e-16, 5e-29), a break point outside the
interval with too small a `limit`, or as many break points as `limit`.

```text
panic: assertion failed: Invalid 'limit' argument. There must be at least one subinterval
```

## `fixed_quad`: Gauss-Legendre quadrature

`fixed_quad(func, a, b, args=(), n=5)` integrates `func(x, *args)` from `a` to `b` with the
`n`-point Gauss-Legendre rule from `special.roots_legendre(n)`, returning a plain `f64` rather
than SciPy's `(value, None)` (issue #2161). It maps `y = (b - a) * (x + 1) / 2 + a` and sums
`weights * func(y, *args)` in NumPy's pairwise order via `Array.sum`, matching SciPy 1.18.1
within a few ULP (because `special.roots_legendre` agrees with SciPy's nodes and weights
within a few ULP).

```python
from integrate import fixed_quad


def eighth(x: f64) -> f64:
    return x ** 8


def main():
    print(fixed_quad(eighth, 0.0, 1.0, n=5))  # 0.11111111111111108
```

Panics when `n <= 0` (`"n must be a positive integer."`) or when `a` or `b` is infinite or NaN
(`"Gaussian quadrature is only available for finite limits."`).

## `dblquad`: double integrals

`dblquad(func, a, b, gfun, hfun, args=(), epsabs=1.49e-8, epsrel=1.49e-8)` integrates
`func(y, x, *args)` with `x` from `a` to `b` and `y` from `gfun(x)` to `hfun(x)`, returning
`(integral, error)` with SciPy 1.18.1's bits on Linux x86-64. Note SciPy's argument order:
`y` comes first and `x` second.

Finite, reversed (`a > b` or `gfun > hfun`), zero-width and infinite (`±inf`) limits are all
supported through QUADPACK's QAGS and QAGI, with `limit` fixed at 50 and `error` equal to the
largest error estimate across inner and outer calls. `IntegrationError` propagates from either
level; NaN limits or invalid tolerances panic.

`gfun` and `hfun` may each be a `Callable[[f64], f64]` or a constant `f64`. Because version 0
allows one variadic generic overload beside concrete ones
([decision 0067](../decisions/0067-library-overloading.md)), the all-callable overload takes
`args=` for extra arguments of any types, while the three overloads with a constant bound take
a two-argument integrand with no `args` and keyword-only `epsabs=` and `epsrel=` (so `args=`
can occupy the sixth position in a later 1.x release without breaking existing calls).

```python
from integrate import IntegrationError, dblquad


def xy2(y: f64, x: f64) -> f64:
    return x * y * y


def axy(y: f64, x: f64, a: f64) -> f64:
    return a * x * y


def lo(x: f64) -> f64:
    return x


def hi(x: f64) -> f64:
    return 2.0 - x


def main() -> Raises[None, IntegrationError]:
    # (0.6666666666666667, 7.401486830834377e-15)
    print(dblquad(xy2, 0.0, 2.0, 0.0, 1.0))
    # (1.0, 1.6653345369377348e-14)
    print(dblquad(axy, 0.0, 1.0, lo, hi, args=(3.0,)))
```

## `tplquad`: triple integrals

`tplquad(func, a, b, gfun, hfun, qfun, rfun, args=(), epsabs=1.49e-8, epsrel=1.49e-8)`
integrates `func(z, y, x, *args)` with `x` from `a` to `b`, `y` from `gfun(x)` to `hfun(x)` and
`z` from `qfun(x, y)` to `rfun(x, y)`, returning `(integral, error)` with SciPy 1.18.1's bits
on Linux x86-64. Note SciPy's argument order: `func` takes `(z, y, x, *args)` while `qfun` and
`rfun` take `(x, y)`.

All 16 combinations of callable and constant `f64` bounds are provided. As in `dblquad`, the
all-callable overload accepts `args=`, while the 15 overloads with any constant bound take a
three-argument integrand with no `args` and keyword-only `epsabs=` and `epsrel=`.

```python
from integrate import IntegrationError, tplquad


def xyz(z: f64, y: f64, x: f64) -> f64:
    return x * y * z


def top_y(x: f64) -> f64:
    return 1.0 - 2.0 * x


def top_z(x: f64, y: f64) -> f64:
    return 1.0 - x - 2.0 * y


def main() -> Raises[None, IntegrationError]:
    # (1.8750000000000002, 3.324644794257407e-14)
    print(tplquad(xyz, 1.0, 2.0, 2.0, 3.0, 0.0, 1.0))
    # (0.05416666666666667, 2.1774196738157757e-14)
    print(tplquad(xyz, 0.0, 1.0, 0.0, top_y, 0.0, top_z))
```

`nquad` is left out of 1.0.0 (issue #2161). For more variables there is
[`qmc_quad`](#qmc_quad-integrals-in-many-dimensions).

## `qmc_quad`: integrals in many dimensions

With more than three variables a rule that nests `quad` calls the function millions of times.
`qmc_quad(func, a, b, *, n_estimates=8, n_points=1024, qrng=None, log=False)` takes the mean of
`func` over [quasi-random points](quasi-random-points.md) instead, in any number of dimensions, for
three to six digits. `a` and `b` are arrays with a bound for each variable. `func` gets many points
at once, `x[0]` the first variable of each, and returns its value at each.

How many stars of a halo lie in a box of space and velocity is an integral over six variables:

```python
from integrate import qmc_quad
from math import exp, sqrt
from stats.qmc import Halton


def halo(x: Array[f64, 2]) -> Array[f64, 1]:
    """The density of stars at a place, `x[0]` to `x[2]`, and a velocity, `x[3]` to `x[5]`."""
    radius = sqrt(x[0] ** 2.0 + x[1] ** 2.0 + x[2] ** 2.0)
    speed2 = x[3] ** 2.0 + x[4] ** 2.0 + x[5] ** 2.0
    return exp(-radius - speed2 / 2.0)


def main() -> Raises[None, ValueError]:
    low, high = Array.fill(6, -3.0), Array.fill(6, 3.0)
    for n in [1024, 16384, 262144]:
        found = qmc_quad(halo, low, high, n_points=n, qrng=Halton(6, rng=1))
        print(f"{n:>6} points: {found.integral:.3f} +- {found.standard_error:.3f}")
```

```text
  1024 points: 273.826 +- 3.792
 16384 points: 274.782 +- 0.503
262144 points: 275.006 +- 0.065
```

The result has the `integral` and its `standard_error`, which comes from `n_estimates` independent
estimates, each over `n_points` points of its own. The true value is 275.007. For more digits
raise `n_points`: sixteen times the points make the error some eight times smaller here, where
random points would make it four times smaller.

- A function of one point, `func(x: Array[f64, 1]) -> f64`, may be easier to write and is as fast.
- `qrng` chooses the points: a `Halton`, as without it, a `Sobol` or a `LatinHypercube` of
  `stats.qmc`. One made with `rng=` gives the same integral each time, SciPy's to 13 digits.
- With `log=True` `func` returns the logarithm of its value, and the result holds the logarithms of
  the integral and its error. Take it for likelihoods, which are often too small for a float.

`func` runs in order, on one core; the points are made on every core. For the distance of two stars
in six dimensions, 8 estimates of 65,536 points take 39 ms on one core of a 2.1 GHz Xeon, and
335 ms in SciPy.

## `solve_ivp`: solving an ODE

[Solving differential equations](differential-equations.md) covers `solve_ivp`: its methods,
tolerances, output times, dense output and events.

## Validation

Beyond matching SciPy, `crates/driver/tests/build/integrate_validation.rs` checks the answers
against values computed by mpmath at 40 digits (roadmap 3.19.10). `quad` meets them on seven
integrals chosen to be hard: singular at an end, oscillating, and over infinite intervals. Each
value is within its own error estimate and within the default `epsrel`, 1.49e-8. `solve_ivp`
on the van der Pol oscillator with μ = 2, from (1, 0), is within 1e-5 of the true state at
t = 1, 5 and 10 with RK45 at `rtol=1e-6`, and within 1e-9 with DOP853 at `rtol=1e-10`.

## Differences from SciPy

- `trapezoid` takes a matrix and an `axis`; the samples of `cumulative_trapezoid`, `simpson` and
  `romb` are rank-1. Arrays of higher rank are not built yet.
- `x` must be an array; SciPy also takes a list.
- `quad` raises `IntegrationError` where SciPy warns, and panics where SciPy raises
  `ValueError`. The panic for too many break points leaves out the two numbers SciPy's message
  has.
- `quad`'s `full_output=` is not built: its third value would change the shape of every call
  (decision 0065).
- `quad`'s `weight=` must be a literal, and `wvar=` must be written (decision 0065, amendment of
  2026-12-02); both are keyword-only. `points=` beside a weight is a compile error, since the
  weighted overloads take no `points`, where SciPy ignores it with a warning. `wopts=`,
  SciPy's precomputed Chebyshev moments, is not built.
- `quad(f, a, inf, weight="cos", wvar=0.0)` integrates `f` from `a` to infinity, as QUADPACK's
  Fortran does, since cos(0 x) is 1. SciPy 1.18's C translation starts from 0 instead of `a`,
  so SciPy gives `quad(exp(-x), 2, inf, weight="cos", wvar=0)` as 1.0 where the integral is
  e⁻² ≈ 0.135 (card 76). The same holds from `-inf` to `b`.
- With `weight="cos"` or `"sin"` and `maxp1` smaller than the depth of halving, SciPy reads
  moments it never computed, so its result is undefined. Baryon uses the moments of the
  deepest level computed, and gives the result of a larger `maxp1`.
- `quad`'s `points` is a `list[f64]`; SciPy also takes an array or a tuple.
- `fixed_quad` takes a scalar integrand `f(x, *args) -> f64` and returns a plain `f64`, where
  SciPy takes a vectorized integrand and returns `(value, None)` (issue #2161). It also panics
  on NaN limits with `"Gaussian quadrature is only available for finite limits."`, where SciPy
  returns NaN.
- `dblquad` and `tplquad` accept `args=` only on their all-callable overload; overloads with
  constant `f64` bounds take no `args` and mark `epsabs=` and `epsrel=` keyword-only (decision
  0067 allows one generic overload beside concrete ones). To pass `args=` with constant bounds,
  wrap each constant bound in a function returning it.
- `dblquad` and `tplquad` raise `IntegrationError` immediately from the first failing inner
  or outer integral where SciPy warns and continues, and panic on NaN limits and on invalid
  tolerances even when `a == b`.
- `nquad` is not built in 1.0.0 (issue #2161).
- `qmc_quad` leaves `qrng` as it was, so a second call with the same one gives the same result;
  SciPy goes on with its next points. A box with no inside gives 0 without SciPy's warning. The
  logarithm of a negative integral raises `ValueError`, where SciPy's is a complex number.
- `solve_ivp` takes an `f64`, a `Fixed` or an `Array[f64, 1]` state; SciPy also takes a list.
  SciPy's other parameters, `vectorized=`, `jac_sparsity=` and an array `atol`, are not built yet
  (ideas I.64 and I.77), and `method=` takes `"RK45"`, `"DOP853"`, `"Radau"` and `"BDF"`, not
  `"RK23"` or `"LSODA"`. LSODA is behind [`odeint`](odeint.md).
- `jac=` takes a function. SciPy also takes a matrix, for a Jacobian that never changes: write a
  function that returns it. `jac=` is not taken with `events=` yet, and with a method that uses
  no Jacobian it is a compile error, where SciPy warns.
- `events=` takes one function returning every event's value, with `terminal=` and
  `direction=` lists on the call, where SciPy takes a list of functions with those attributes
  (card 73): version 0 holds no function in a list and no attribute on a function. `events`
  is passed by keyword. Each event's `y_events` has shape `(0, len(y0))` when it never occurs,
  where SciPy's is an empty array of shape `(0,)`.
- `sol(t)` takes one time. SciPy's `sol` also takes an array of times and returns an
  `Array[f64, 2]`; here call it once a time (idea I.79). `OdeSolution` has SciPy's `ts` but not its
  `interpolants`, `t_min`, `t_max` or `n_segments`.
- `method=` held in a variable raises `ValueError` with a message that lists only the methods
  built, where SciPy's lists every method it has.
- With `t_eval` and an empty `t_span`, `y` is an array of shape `(len(y0), 0)`, where SciPy
  gives an empty list.
- `solve_ivp` raises `rtol` to 2.2e-14 without SciPy's warning, and panics where SciPy raises
  `ValueError`.
