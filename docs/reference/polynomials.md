# Polynomials as objects

`Polynomial` of the [`interpolate`](interpolation.md) module is one polynomial with its arithmetic,
NumPy's `numpy.polynomial.Polynomial` (roadmap 1.14.84). It is called like a function, and it can be
added, multiplied, divided, differentiated, integrated, solved and fitted to points.

```python
from interpolate import Polynomial
from linalg import LinAlgError


def main() -> Raises[None, LinAlgError]:
    # The height of a ball in metres: 2 + 15 t - 4.9 t**2.
    height = Polynomial([2, 15, -4.9])
    speed = height.deriv()
    print(height)
    print(f"{height(1.0):.2f} m high and {speed(1.0):.2f} m/s fast after 1 s")
    print(f"back on the ground after {height.roots().real.max():.2f} s")
    print(height(Array([0.0, 1.0, 2.0])))
```

```text
2.0 + 15.0·x - 4.9·x²
12.10 m high and 5.20 m/s fast after 1 s
back on the ground after 3.19 s
[ 2.  12.1 12.4]
```

Coefficients go from the lowest power up, the other way round from `Array.polyfit`,
`Array.polyval` and `Array.roots` ([Fitting a polynomial](array-functions.md#fitting-a-polynomial)),
which keep the older order of `np.polyfit`. Turn an array round with `p[::-1].copy()`.

Use a `Polynomial` where you calculate with the polynomial itself, and for every fit to years,
wavelengths or other numbers far from 0. `Array.polyval` is enough to evaluate coefficients once.

## Fitting, and why `coef` surprises

`Polynomial.fit(x, y, deg)` moves the points onto -1 to 1 before it fits. Powers of 2015 differ by
so little from one year to the next that the fit would lose its digits; powers of numbers from -1
to 1 don't. So **`coef` of a fit belongs to the moved points, and not to `x`**. `convert()` gives
the polynomial whose `coef` are those of the powers of `x`:

```python
from interpolate import Polynomial
from linalg import LinAlgError


def main() -> Raises[None, LinAlgError]:
    year = Array([2000.0, 2005.0, 2010.0, 2015.0, 2020.0])
    level = Array([10.0, 25.0, 40.0, 55.0, 70.0])
    line = Polynomial.fit(year, level, 1)
    print("moved years: ", line.coef.round(6), line.domain)
    print("years:       ", line.convert().coef.round(6))
    print("np.polyfit's:", Array.polyfit(year, level, 1).round(6))
    print(f"level in 2012: {line(2012.0):.1f}")
```

```text
moved years:  [40. 30.] (2000.0, 2020.0)
years:        [-5.99e+03  3.00e+00]
np.polyfit's: [ 3.00e+00 -5.99e+03]
level in 2012: 46.0
```

The level rises by 3 a year. The 30 in `line.coef` is the rise over half the range, ten years. The
fit itself needs no `convert()`: `line(2012.0)` moves 2012 as it moved the points. Keep the fitted
polynomial for values, and convert only to read or publish the coefficients, since high powers of
large numbers cancel and cost digits.

Every polynomial holds the two ranges: `domain`, where the points are, and `window`, where they are
moved to. Both are -1 to 1 for `Polynomial([1, 2, 3])`, so nothing moves, and `mapparms()` gives
the `offset` and `scale` of `offset + scale * x`.

## What it offers

| Name | What it does |
| --- | --- |
| `Polynomial(coef, domain=None, window=None)` | From a list or an `Array[f64, 1]`, lowest power first |
| `Polynomial.fit(x, y, deg, domain=None, rcond=None, *, w=None, window=None)` | The least squares fit; `w` multiplies each miss, as in `Array.polyfit` |
| `p(x)` | The value at a number, a complex number, or each element of an array of one or two dimensions |
| `p(q)` | The polynomial of a polynomial |
| `p + q`, `p - q`, `p * q`, `p // q`, `p % q`, `p ** 3`, `-p` | Arithmetic; `+`, `-` and `*` take a number on either side, and `p / 2.0` divides by one |
| `p == q` | Whether coefficients, domain and window are the same |
| `p.deriv(m=1)`, `p.integ(m=1, k=0.0, lbnd=None)` | The derivative, and the integral that is `k` at `lbnd` |
| `p.roots()` | Where it is 0, as complex numbers; `.real` of them where you know they are real |
| `p.convert(domain=None, window=None)` | The same polynomial for other ranges, those of the powers of `x` unless given |
| `p.coef`, `p.domain`, `p.window`, `p.mapparms()`, `p.degree()`, `len(p)` | What it holds |
| `p.trim(tol=0.0)`, `p.copy()`, `p.linspace(n=100, domain=None)` | Without small coefficients at the end; a copy; points to plot |

Two polynomials combine only when their domains and windows are the same, and the program stops
otherwise: coefficients of differently moved points can't be added. `convert()` both first.

A `Callable` parameter takes a function of the module and not a struct. Give the other function a
parameter of the type `Polynomial`, or pass a `def` that calls it.

## Cost

A call costs one multiply-add a coefficient. On one core of a 2.1 GHz Xeon, in release builds,
against NumPy 2.5.3:

| | Baryon | NumPy |
| --- | --- | --- |
| A cubic at one number | 2 ns | 1.8 µs |
| A cubic at 1,000 numbers | 1.0 µs | 11.9 µs |
| A cubic at a million numbers | 4.6 ms | 12.0 ms |
| Degree 8 at 10,000 complex numbers | 107 µs | 132 µs |
| The product of degrees 3 and 8 | 0.09 µs | 9.8 µs |
| The roots of degree 8 | 9.4 µs | 23 µs |
| A cubic fitted to 1,000 points | 16 µs | 66 µs |

Long arrays are shared among the cores, from 65,536 multiply-adds on, and the values don't depend
on how many cores there are.

## Differences from NumPy

- Values, sums, derivatives and integrals have NumPy's bits. Products and compositions, fits and
  roots agree to rounding: NumPy can add the terms of a product in another order.
- The coefficients are real. `roots()` always gives complex numbers, sorted by real part, where
  NumPy gives floats if every root is real.
- `domain` and `window` are tuples, `(0.0, 4.0)`, not arrays or lists.
- `integ` takes one constant, used for the first integral, not a list.
- `fit` takes one degree and has no `full`; weights are given by name. The warning for points that
  don't settle every coefficient is that of `Array.polyfit`.
- Coefficients aren't unpacked, `b, a = p`: write `p.coef[0]` and `p.coef[1]`. `divmod` takes
  numbers only: write `p // q` and `p % q`.
- `repr(p)` shows the call with every digit, and `symbol` can't be changed from `x`.
- Different domains, a divisor of 0, an empty list and a negative order stop the program with a
  message, where NumPy raises an exception.
- `Chebyshev`, `Legendre` and the other series are not built, nor `basis`, `cast`, `fromroots`,
  `cutdeg` and `truncate`. For a fit in Chebyshev's or Legendre's polynomials there are
  [`Chebyshev1D` and `Legendre1D`](astrobaryon-modeling.md#polynomials).
- `np.poly1d` counts from the highest power: `Polynomial(c[::-1].copy())` is the same polynomial.
