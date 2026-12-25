# Helpers, integrals, elliptic functions and polynomials

Functions of the [`special` module](special-functions.md): everyday helpers, exponential
integrals, zeta and the dilogarithm, the Lambert W function, elliptic integrals and functions,
orthogonal polynomials and Gauss quadrature.
[What works and what is coming](status.md) says which parts the compiler builds into programs yet.

## Everyday helpers

| Function | Result | SciPy |
| --- | --- | --- |
| `expit(x)` | The logistic sigmoid 1 / (1 + e⁻ˣ) | `scipy.special.expit` |
| `log_expit(x)` | log(expit(x)), finite where `expit` underflows | `scipy.special.log_expit` |
| `logit(p)` | log(p / (1 − p)), the inverse of `expit` | `scipy.special.logit` |
| `xlogy(x, y)`, `xlog1py(x, y)` | x log y and x log(1 + y), 0 when `x` is 0 | `scipy.special.xlogy`, `xlog1py` |
| `entr(x)` | The entropy term −x log x | `scipy.special.entr` |
| `rel_entr(x, y)` | The relative entropy term x log(x / y) | `scipy.special.rel_entr` |
| `kl_div(x, y)` | The Kullback-Leibler term x log(x / y) − x + y | `scipy.special.kl_div` |
| `binom(n, k)` | The binomial coefficient for real `n` and `k` | `scipy.special.binom` |
| `comb(n, k, exact=False, repetition=False)` | The number of ways to choose `k` of `n` | `scipy.special.comb` |
| `perm(n, k, exact=False)` | The number of ordered choices, n! / (n − k)! | `scipy.special.perm` |
| `factorial(n, exact=False)` | n!, and Γ(n + 1) away from whole numbers | `scipy.special.factorial` |

```python
from special import comb, expit, kl_div


def main():
    print(expit(2.0))                       # 0.8807970779778823
    print(comb(10, 3))                      # 120.0
    print(kl_div(1.0, 1.000001))            # 4.999996665846502e-13
```

`expit`, `log_expit`, `logit`, `xlogy`, `xlog1py`, `entr`, `rel_entr`, `kl_div` and `binom` also
take `f64` arrays of any rank and apply to each element, as SciPy's do, broadcasting their two
arguments as `a + b` does, so `xlogy(x, y)` of an `Array[f64, 1]` and an `Array[f64, 2]` column
is an `Array[f64, 2]`. The call is part of the array expression it is in, with no array built
for it ([On arrays](array-functions.md#on-arrays)).

`kl_div` keeps its digits when `x` and `y` are close, where the result is about
(x − y)²/(2y) and the three terms of its formula cancel: it is formed from t = (x − y)/y, whose
numerator is exact there. `binom` multiplies its factors for a whole `k` below 1,000, so whole
results are exact up to 2⁵³ (for `n` below `k` the factors run down from `n`, so the product
never passes the result on the way), and otherwise corrects each argument of Γ for the
rounding of its sum. For `n` below 100 in size and a non-whole `k` of 1,000 or more in size,
it uses the reflection formula with a ratio of Γ functions, so the result keeps its digits where
n − k is far from 0. Where k + 1 or n − k + 1 is 0 or a negative whole number, the result is 0,
as in `binom(5.0, 7.0)`. A power that leaves the `f64` range on the way, such as k^(−n−1) at
`binom(99.5, 5000.0)`, is taken as the square of its root.

`exact=True` in `comb`, `perm` and `factorial` counts in integer arithmetic and returns the
count as an `f64`, where SciPy returns a Python `int` of any size: exact up to 2⁵³, and a count
past the `int` range, about 9.2e18, is an overflow like any other.

`logsumexp(a)` and `softmax(a)` take a rank-1 `Array[f64, 1]`, as `scipy.special.logsumexp` and
`softmax` do without their `axis`, `b` and `return_sign` keywords. Each takes the largest
element out first, so nothing overflows: `logsumexp(Array([1000.0, 1000.0]))` is
1000.6931471805599, where the plain formula would give ∞. `logsumexp` of an empty array is −∞.

## Exponential integrals, zeta and the dilogarithm

| Function | Result | SciPy |
| --- | --- | --- |
| `exp1(x)` | The exponential integral E₁(x) = ∫ₓ^∞ e⁻ᵗ / t dt | `scipy.special.exp1` |
| `expi(x)` | The exponential integral Ei(x), the principal value of ∫₋∞ˣ eᵗ / t dt | `scipy.special.expi` |
| `expn(n, x)` | The generalized exponential integral Eₙ(x) = ∫₁^∞ e^(−xt) / tⁿ dt, for a whole `n` | `scipy.special.expn` |
| `sici(x)` | The sine and cosine integrals, `(Si(x), Ci(x))` | `scipy.special.sici` |
| `shichi(x)` | The hyperbolic sine and cosine integrals, `(Shi(x), Chi(x))` | `scipy.special.shichi` |
| `fresnel(x)` | The Fresnel integrals, `(S(x), C(x))` in SciPy's order | `scipy.special.fresnel` |
| `zeta(x)`, `zeta(x, q)` | The Riemann zeta function ζ(x), or the Hurwitz zeta function ζ(x, q) | `scipy.special.zeta` |
| `zetac(x)` | ζ(x) − 1, with its own precision where ζ is near 1 | `scipy.special.zetac` |
| `spence(x)` | Spence's function ∫₁ˣ log t / (1 − t) dt, which is Li₂(1 − x) | `scipy.special.spence` |

```python
from special import exp1, fresnel, spence, zeta


def main():
    print(exp1(1.0))            # 0.2193839343955205
    s, c = fresnel(1.0)
    print(s, c)                 # 0.43825914739035476 0.7798934003768228
    print(zeta(2.0))            # 1.6449340668482264, which is π²/6
    print(spence(2.0))          # -0.8224670334241132
```

How each is computed:

- **E₁ and Eₙ** are power series up to 1 and e⁻ˣ times a continued fraction above, evaluated
  backwards from its tail so its rounding errors shrink. **Ei** is −E₁(−x) below 0, the series
  γ + log x + Σ xᵏ / (k k!) up to 40, all of whose terms are then positive, and its asymptotic
  series eˣ/x Σ k!/xᵏ above.
- **Si and Ci**, **Shi and Chi**, and **S and C** are fitted ratios of polynomials (roadmap
  3.18.47), each a part of the result beside a term that is exact or nearly so. Si and Ci up to 2,
  and Shi and Chi up to 4, are x, or γ + log x, plus a function of x²; S and C below 1.5 are x³ and
  x times a function of x⁴. Above, Si, Ci, S and C come from their auxiliary functions f and g, which
  fall smoothly, and the sine and cosine they multiply (DLMF 6.2.17 and 7.5.2). Shi and Chi are
  eˣ/(2x) times 1 and a function of 1/x up to 20, and both Ei(x)/2 from there, where E₁(x) no longer
  counts.
- **ζ(x)** from 0.01 up is one of four polynomials fitted with mpmath (roadmap 3.18.37): below 12
  the pole's own term 1/(x − 1) plus a polynomial, from 12 to 54 one plus the fourth power of a
  polynomial, and 1 from there. Below 0 it is the reflection formula, with log 2π carried as two
  `f64`s so that large negative arguments keep their digits, and within 0.01 of 0 a Taylor
  polynomial. ζ(x, q) is an Euler–Maclaurin sum
  from `q`, which stops summing powers directly once the rest is below 1e-17 of the sum.
  `zetac` from 2 to 12 is the fourth power of a fitted polynomial over x − 1 (roadmap 3.18.47), and
  above it sums from 2, so 1 is never subtracted from a number near 1.
- **Spence's function** is the dilogarithm Li₂(1 − x), summed as a series in −log(1 − y) from
  ½ to 2, where 1 − x is exact; below ½ and above 2, identities of the dilogarithm bring the
  argument into that range. So its zero at 1 keeps its relative precision.

All nine are held to 16 ULP of the mpmath value, at the 1,375 cases of
`integral_functions.txt`. Ei near its zero at 0.3725 and Chi near its zero at 0.5238 are held
to 16 ULP of 1, the size of the terms they are formed from, and Ci, which oscillates as
sin(x)/x does, to 16 ULP of the larger of its value and 1/x.

### At the ends

As SciPy gives: `exp1(0.0)` is ∞ and `exp1` of a negative argument NaN, where E₁ is complex;
`expn(n, 0.0)` is ∞ for `n` of 0 or 1 and 1/(n − 1) above; below 0, `Ci` and `Chi` are the real
parts SciPy gives, Ci(|x|) and Chi(|x|); `zeta(1.0)` is ∞, and the Hurwitz `zeta(x, q)` is NaN
for `x` below 1; `spence` is NaN below 0 and at ∞.

## The Lambert W function

| Function | Result | SciPy |
| --- | --- | --- |
| `lambertw(z, k=0, tol=1e-8)` | W_k(z), the solution w of w eʷ = z on branch `k`, a `complex128` | `scipy.special.lambertw` |

W turns up wherever an unknown sits both outside and inside an exponential: the time a
population with delayed growth takes to reach a size, the current through a diode and a
resistor in series, the Wien displacement constant. Every branch `k` is a whole number; branch
0 is the principal one. For real `z` from −1/e up, branch 0 is real and at least −1, and for
real `z` from −1/e to 0, branch −1 is real and at most −1; all other values are complex. A real
argument converts to `complex128`, and the value is always a `complex128`, as in SciPy: take
`.real` for a real branch.

```python
from special import lambertw


def main():
    w = lambertw(1.0)
    print(w.real)                         # 0.5671432904097838, the omega constant
    print(lambertw(-0.25, -1).real)       # -2.1532923641103494
    print(lambertw(complex(1.0, 2.0), 3)) # (-2.1072075066264553+18.27108543113687j)
```

The value is found as SciPy finds it: a first guess from a Padé approximant near 0, a series
near the branch point −1/e, or the asymptotic log z + 2πik − log(log z + 2πik) elsewhere, then
Halley's method until a step is at most `tol` times the value. Each step triples the number of
correct digits, so the value is within a few ULP when `tol` stops it.

Within 0.00184 of −1/e, on branch 0 and on branch −1 for real `z`, the iteration cannot reach
full precision: its residual w eʷ − z is a difference of two numbers near −1/e. There
`lambertw` sums 16 terms of the series in p = ±√(2e(z + 1/e)) instead, with z + 1/e computed
exactly, and keeps every digit. **This differs from SciPy**, whose iteration loses up to half
the digits there and, on branch −1 at 7e-10 above −1/e, gives −1.0000000060 where the answer is
−1.0000633.

On a branch other than 0, a `z` below 1e-290 in size makes eʷ as small, among the numbers that
hold fewer digits, or 0. There `lambertw` solves w + log w = log z + 2πik i by three steps of
Newton's method instead, so `lambertw(-5e-324, -1)` is −751.061559539879, where SciPy gives
−∞ and NaN.

`lambertw` is held to 8 ULP of |W| in each part, at the 1,050 cases of `lambertw.txt`:
branches −3 to 3 and 40, real arguments on both real branches from the branch point out to
1e300, and complex arguments from 1e-10 to 1e10 in size.

### At the ends

As SciPy gives: `lambertw(0.0)` is 0, and 0 on any other branch is −∞; NaN in either part
gives `z` back; an infinite real part gives `z` + 2πik i, with π more for −∞. Where 100 steps of
Halley's method do not settle, the value is NaN in both parts, where SciPy warns and gives NaN.

## Elliptic integrals and Jacobi's elliptic functions

| Function | Result | SciPy |
| --- | --- | --- |
| `ellipk(m)` | The complete elliptic integral of the first kind, K(m) = ∫₀^(π/2) dθ / √(1 − m sin²θ) | `scipy.special.ellipk` |
| `ellipkm1(p)` | K(1 − p), for `p` near 0 | `scipy.special.ellipkm1` |
| `ellipe(m)` | The complete elliptic integral of the second kind, E(m) = ∫₀^(π/2) √(1 − m sin²θ) dθ | `scipy.special.ellipe` |
| `ellipkinc(phi, m)` | The incomplete integral of the first kind, F(φ, m) = ∫₀^φ dθ / √(1 − m sin²θ) | `scipy.special.ellipkinc` |
| `ellipeinc(phi, m)` | The incomplete integral of the second kind, E(φ, m) = ∫₀^φ √(1 − m sin²θ) dθ | `scipy.special.ellipeinc` |
| `ellipj(u, m)` | Jacobi's elliptic functions `(sn, cn, dn, ph)`, ph being the amplitude φ with F(φ, m) = u | `scipy.special.ellipj` |
| `elliprf(x, y, z)` | Carlson's R_F(x, y, z) = ½ ∫₀^∞ dt / √((t + x)(t + y)(t + z)) | `scipy.special.elliprf` |
| `elliprd(x, y, z)` | Carlson's R_D(x, y, z) = (3/2) ∫₀^∞ dt / ((t + z) √((t + x)(t + y)(t + z))) | `scipy.special.elliprd` |
| `elliprj(x, y, z, p)` | Carlson's R_J(x, y, z, p) = (3/2) ∫₀^∞ dt / ((t + p) √((t + x)(t + y)(t + z))) | `scipy.special.elliprj` |
| `elliprc(x, y)` | Carlson's R_C(x, y) = R_F(x, y, y) | `scipy.special.elliprc` |
| `elliprg(x, y, z)` | Carlson's R_G(x, y, z), the mean of √(x sin²θ cos²φ + y sin²θ sin²φ + z cos²θ) over the sphere | `scipy.special.elliprg` |

The parameter is m = k², as in SciPy, not the modulus k. A pendulum swinging to angle θ₀ has
period 4√(L/g) K(sin²(θ₀/2)); an ellipse with semi-axes a ≥ b has perimeter 4a E(1 − b²/a²).

```python
from math import sin
from special import ellipe, ellipj, ellipk


def main():
    swing = 2.0                                    # radians, about 115 degrees
    print(4.0 * ellipk(sin(swing / 2.0) ** 2))     # 8.349752926918494, the period over √(L/g)
    print(4.0 * 3.0 * ellipe(1.0 - (2.0 / 3.0) ** 2))  # 15.865439589290586, the perimeter
    sn, cn, dn, ph = ellipj(0.5, 0.3)
    print(sn * sn + cn * cn)                       # 1.0
```

How each is computed:

- **Carlson's integrals** use Carlson's duplication theorem (Carlson 1995): each step moves the
  arguments four times closer together without changing the integral, and a fifth-order Taylor
  series finishes once they agree to about 1e-16. `elliprj` writes each step's 1 + e as
  2√p (p + λ)/d. The usual form subtracts two nearly equal numbers when `p` is far below the
  other arguments. That is where SciPy's `elliprj` loses 116 ULP; this one stays within 6.
  `elliprg` is ½[z R_F − (x − z)(y − z) R_D/3 + √(xy/z)] with z the middle argument, so the
  three terms never cancel. Where the largest argument is past 1e150 or below 1e-150, those
  products would leave the range, so all three are first scaled by a power of 4 that brings
  the largest near 1, and R_G by its square root. For `y` below 0, `elliprc` is Cauchy's
  principal value. For `p` below 0, so is `elliprj` (Carlson 1995, equation 4.3). Where an
  argument is past 1e100 or
  below 1e-100, `elliprj` first scales all four by a power of 2 that centres the largest and
  smallest on 1, which R_J follows exactly as λ^(−3/2). Arguments more than e^690 apart fit
  no single scale: for a positive `p` one duplication step, taken in their own units, pulls
  them within the root of that spread first, and the principal value splits each product it
  forms. A `p` more than 1e40 times every other argument takes R_J = 3 R_F/p, for either sign.
- **The complete integrals** K(m) and E(m) are P(p) − log(p) Q(p) in p = 1 − m, the form both
  take near m = 1, with polynomials P and Q of degree 9 for K and 10 for E fitted with mpmath.
  Below m = 0 they use K(m) = K(m/(m − 1))/√(1 − m) and E(m) = √(1 − m) E(m/(m − 1)), where
  1 − m/(m − 1) is 1/(1 − m). `ellipkm1` takes `p` directly, so K stays exact as `p` goes to
  1e-300.
- **The incomplete integrals** reduce φ to [−π/2, π/2] plus a multiple of π, which adds a
  multiple of 2K or 2E. F is sin φ R_F(cos²φ, Δ², 1), with Δ² = 1 − m sin²φ formed as
  cos²φ + (1 − m) sin²φ so it never cancels. For m from 0 up, E uses DLMF 19.25.10, whose
  terms all have one sign. The textbook form subtracts two large numbers near m = 1 and
  φ = π/2.
- **`ellipj`** takes the arithmetic-geometric mean of 1 and √(1 − m), then descending Landen
  steps back to the amplitude (Abramowitz and Stegun 16.4). It takes whole half periods 2K off
  `u` first, with K to about 32 digits, so a long run keeps its phase: at
  `ellipj(41795262.0, 0.172)` it holds every digit, where SciPy's sn is 6.6e-10 off. SciPy
  switches to rough approximations near m = 0 and m = 1, which lose up to 13 billion ULP at
  m = 1 − 4e-11.

The integrals are held to 8 ULP of the mpmath value, and `ellipj` to 16 ULP, at the 1,860 cases
of `elliptic_functions.txt`. Each of sn, cn and dn is measured against the larger of its value
and 1, since all three come from the sine and cosine of the amplitude.

Near x = y = −p with `p` far below z, the principal value of R_J is ill-conditioned: there
`elliprj(1e-90, 3.0, 1e-90, -1e-90)` is −30.1, while `elliprj(1e-90, 3.0, 2e-90, -1e-90)` is
1.2e89. The result there has the error that rounding the inputs alone causes, about 1e74 at
this point and 5e-13 relative at 1e-4, as SciPy's does (a current limit, roadmap 1.9.267).

### At the ends

As SciPy gives: `ellipk(1.0)` is ∞, `ellipe(1.0)` is 1, and both are NaN above 1. At m = −∞,
`ellipk` is 0 and `ellipe` is ∞. `ellipkinc` and `ellipeinc` are NaN for every `m` above 1,
even where m sin²φ is below 1 and the integral is real; that matches SciPy. They are ∞ with
the sign of φ when φ is infinite. `ellipj` is NaN in all four values for `m` outside [0, 1] or
an infinite `u`. Carlson's integrals are NaN for a negative argument, ∞ where two arguments are
0, and 0 where one is ∞. `elliprc(x, 0.0)` and `elliprj(x, y, z, 0.0)` are NaN, as SciPy
gives, although the integrals are infinite.

## Orthogonal polynomials and spherical harmonics

| Function | Result | Orthogonal on, with weight | SciPy |
| --- | --- | --- | --- |
| `eval_legendre(n, x)` | The Legendre polynomial Pₙ(x) | [−1, 1], 1 | `scipy.special.eval_legendre` |
| `eval_chebyt(n, x)` | The Chebyshev polynomial of the first kind Tₙ(x) = cos(n acos x) | [−1, 1], 1/√(1 − x²) | `scipy.special.eval_chebyt` |
| `eval_chebyu(n, x)` | The Chebyshev polynomial of the second kind Uₙ(x) | [−1, 1], √(1 − x²) | `scipy.special.eval_chebyu` |
| `eval_hermite(n, x)` | The physicists' Hermite polynomial Hₙ(x) | (−∞, ∞), e^(−x²) | `scipy.special.eval_hermite` |
| `eval_hermitenorm(n, x)` | The probabilists' Hermite polynomial Heₙ(x) | (−∞, ∞), e^(−x²/2) | `scipy.special.eval_hermitenorm` |
| `eval_laguerre(n, x)` | The Laguerre polynomial Lₙ(x) | [0, ∞), e⁻ˣ | `scipy.special.eval_laguerre` |
| `eval_genlaguerre(n, alpha, x)` | The generalized Laguerre polynomial Lₙ^(α)(x), for α above −1 | [0, ∞), xᵅ e⁻ˣ | `scipy.special.eval_genlaguerre` |
| `eval_jacobi(n, alpha, beta, x)` | The Jacobi polynomial Pₙ^(α,β)(x) | [−1, 1], (1 − x)ᵅ (1 + x)ᵝ | `scipy.special.eval_jacobi` |
| `eval_gegenbauer(n, alpha, x)` | The Gegenbauer polynomial Cₙ^(α)(x) | [−1, 1], (1 − x²)^(α − ½) | `scipy.special.eval_gegenbauer` |
| `lpmv(m, v, x)` | The associated Legendre function Pᵥᵐ(x), with the Condon–Shortley phase (−1)ᵐ | | `scipy.special.lpmv` |
| `sph_harm_y(n, m, theta, phi)` | The spherical harmonic Yₙᵐ(θ, φ), θ the polar angle, a `complex128` | The sphere | `scipy.special.sph_harm_y` |

The degree `n` of the `eval_` functions is an `int`. **This differs from SciPy**, which also
takes a float degree through the hypergeometric function; that comes with roadmap 3.18.8. For
the same reason `lpmv` takes a whole degree `v`, as an `f64`. For now it gives NaN when `v` is
not a whole number. `sph_harm_y` gives the value alone. SciPy's `diff_n` keyword, which adds
derivatives, is not built.

```python
from math import pi
from special import eval_hermite, eval_legendre, sph_harm_y


def main():
    print(eval_legendre(2, 0.5))         # -0.125, which is (3x² − 1)/2
    print(eval_hermite(4, 1.0))          # -20.0
    y = sph_harm_y(2, 1, pi / 3.0, 0.0)
    print(y.real)                        # -0.33452327177864466
```

Each is its three-term recurrence in the degree, run up from degrees 0 and 1. On each
polynomial's interval of orthogonality that recurrence is stable. Near one of the polynomial's
zeros, though, the value is a small difference of large terms, so the error is a few ULP of the
largest value the recurrence passes through, not of the value. The tests measure it that way,
allowing 8 ULP for each degree.

`eval_legendre` up to degree 160 on [−1, 1] carries k! Pₖ(x), whose recurrence has no division, and
divides once at the end (roadmap 3.18.43). From |x| = 0.7 up it carries k! (Pₖ(x) − Pₖ₋₁(x)) too,
which keeps the digits near ±1.

`sph_harm_y` carries the normalized functions √((2n + 1)/(4π) (n − m)!/(n + m)!) Pₙᵐ(cos θ)
through their own recurrence, starting from sinᵐθ and carried under a power of 2. No factorial
is ever formed, so degrees in the thousands neither overflow nor underflow before the value
does. `lpmv` runs the recurrence of Pᵥᵐ itself, as SciPy does, also carried under a power of 2,
so that a value past the `f64` range is ±∞ with its sign, where SciPy gives NaN; that happens
from orders of about 140. At a negative order the factors of (v − m)!/(v + m)! go into the
recurrence's start, so a value such as `lpmv(-100, 100.0, 0.0)`, 8.5e-189, keeps its digits
where the ratio alone underflows.

All eleven are held to their tolerances at the 1,487 cases of `orthogonal_polynomials.txt`.

### At the ends

As SciPy gives:

- `eval_legendre(-n - 1, x)` is Pₙ(x).
- `eval_chebyt(-n, x)` is Tₙ(x), and `eval_chebyu(-n, x)` is −Uₙ₋₂(x).
- `eval_hermite` and `eval_hermitenorm` are NaN for a negative degree. `eval_laguerre`,
  `eval_genlaguerre`, `eval_jacobi` and `eval_gegenbauer` are 0 there.
- `eval_genlaguerre` is NaN for α of −1 or below.
- `eval_gegenbauer` is 0 at α = 0, even at degree 0. For a negative α near ±1, where the
  recurrence would cancel, it sums the hypergeometric series in (1 − |x|)/2 while n (1 − |x|)/2
  is at most 1. Past that, at a large degree, digits are lost to cancellation, as SciPy's are.
- `eval_legendre` at x = ±∞ is ±∞ to the power n.
- Where a polynomial passes the `f64` range, outside its zeros or inside them, it is the
  infinity with its value's sign, where SciPy gives NaN: `eval_chebyu(28, 1.0e80)` and
  `eval_hermite(300, 0.0)` are ∞.
- `lpmv` is NaN for |x| above 1. For |m| above v, it is 0 when m is positive and NaN when m is
  negative.
- `sph_harm_y` is 0 for |m| above n. The polar angle θ runs from 0 to π; any other counts through
  cos θ alone, as in SciPy, so θ and −θ give one value.
- The `eval_` functions and `sph_harm_y` are NaN for a degree past 1e9, as `lpmv` is. **This
  differs from SciPy**, which runs its recurrence a step per degree, about a second for each
  billion, and does not return at the largest `int`.

## Gauss quadrature

An n-point Gauss rule turns an integral into a weighted sum, ∫ f(x) w(x) dx ≈ Σ wᵢ f(xᵢ), and is
exact when f is a polynomial of degree below 2n. Each function returns the nodes xᵢ, in
increasing order, and the weights wᵢ, as two `Array[f64, 1]` of length n. Integration
(roadmap 3.19) builds on them.

| Function | Integral | SciPy |
| --- | --- | --- |
| `roots_legendre(n)` | ∫₋₁¹ f(x) dx | `scipy.special.roots_legendre` |
| `roots_chebyt(n)` | ∫₋₁¹ f(x)/√(1 − x²) dx | `scipy.special.roots_chebyt` |
| `roots_chebyu(n)` | ∫₋₁¹ f(x) √(1 − x²) dx | `scipy.special.roots_chebyu` |
| `roots_hermite(n)` | ∫ f(x) e^(−x²) dx over the real line | `scipy.special.roots_hermite` |
| `roots_hermitenorm(n)` | ∫ f(x) e^(−x²/2) dx over the real line | `scipy.special.roots_hermitenorm` |
| `roots_laguerre(n)` | ∫₀^∞ f(x) e⁻ˣ dx | `scipy.special.roots_laguerre` |
| `roots_genlaguerre(n, alpha)` | ∫₀^∞ f(x) xᵅ e⁻ˣ dx, for α above −1 | `scipy.special.roots_genlaguerre` |
| `roots_jacobi(n, alpha, beta_)` | ∫₋₁¹ f(x) (1 − x)ᵅ (1 + x)ᵝ dx, for α and β above −1 | `scipy.special.roots_jacobi` |
| `roots_gegenbauer(n, alpha)` | ∫₋₁¹ f(x) (1 − x²)^(α − ½) dx, for α above −½ | `scipy.special.roots_gegenbauer` |

```python
from math import exp, pi, sqrt
from special import roots_hermite, roots_legendre


def main():
    x, w = roots_legendre(5)
    total = 0.0
    for i in range(5):
        total += w[i] * exp(x[i])
    print(total)                         # 2.3504023864628256, e − 1/e to 9 digits

    x, w = roots_hermite(3)
    moment = 0.0
    for i in range(3):
        moment += w[i] * x[i] ** 4
    print(moment, 3.0 * sqrt(pi) / 4.0)  # 1.329340388179137 1.329340388179137: exact
```

The third argument of `roots_jacobi` is named `beta_`, so that inside the function the name
`beta` still means the beta function. A call that passes it by position, as almost every call
does, reads as SciPy's. SciPy's `mu=True`, which also returns the integral of the weight, is
not built.

**How they work.** The nodes are the eigenvalues of the family's Jacobi matrix, the symmetric
tridiagonal matrix of its three-term recurrence (Golub and Welsch, 1969), found by
[`eigvalsh_tridiagonal`](banded-matrices.md) in about 25n² operations. Two steps of Newton's method
on the polynomial then sharpen each node, as SciPy does. Laguerre's polynomials are evaluated there
in the difference form SciPy's `eval_genlaguerre` uses, which keeps the relative precision of nodes
near 0.

Each weight is μ₀ / Σ qₖ(xᵢ)², where the qₖ are the orthonormal polynomials and μ₀ is the integral
of the weight function. That is a sum of positive terms, so even a weight of 1e-300 keeps its
relative precision. Where the qₖ would pass the range of `f64`, far out in the tail of a rule of a
few hundred nodes, the recurrence rescales itself by 2⁵⁰⁰, so a weight underflows to 0 only where
the true weight does. Rules for even weight functions have nodes exactly opposite in pairs and
weights equal in pairs, as SciPy makes them. Chebyshev's two rules have closed forms.

**Weights differ from SciPy's in the last digits.** SciPy rescales its weights so that they sum
to μ₀ exactly. These are left as computed, each to its own precision, so their sum can differ
from μ₀ in the last few digits (by 2.5e-13 of it for `roots_gegenbauer(150, -0.4)`), but each
weight is far closer to the true one: at 150 nodes SciPy's are off by up to 1.2 million ULP,
and these by under 3,000. A weight's error comes mostly from its node's
rounding to `f64`. Near the end of the interval a weight changes fast with its node, and the
outermost node of a large rule lies close to the end, so the allowance grows with n. The tests
hold the weights to 32 ULP for each node of the rule, and the nodes to 16 ULP.

**SciPy switches to an asymptotic formula for Hermite rules above 150 nodes.** These keep the
eigenvalue method at every size. It costs O(n²), about 0.1 s at
1,000 nodes. At 400 Hermite or Laguerre nodes, where SciPy's Laguerre rule is all NaN, these
match mpmath.

All nine are held to their tolerances at the 3,100 cases of `gauss_quadrature.txt`, from 1 to
400 nodes.

### At the ends

- A rule of fewer than 1 node, an α or β of `roots_jacobi` of −1 or below, an α of
  `roots_genlaguerre` below −1, or an α of `roots_gegenbauer` below −½ stops the program with
  SciPy's message, where SciPy raises ValueError.
- At exactly α = −1, `roots_genlaguerre` gives NaN nodes and weights, as SciPy gives. At exactly
  α = −½, `roots_gegenbauer` does too, except that the middle node of an odd rule is 0, as SciPy
  gives.
- `roots_gegenbauer` at α = 0 is `roots_chebyt`, as SciPy gives.
- The middle node of an odd `roots_chebyu` rule is exactly 0. SciPy gives 6.1e-17 there,
  cos(π/2) in `f64`.
