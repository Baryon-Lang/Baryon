# Gamma, error and distribution functions

Functions of the [`special` module](special-functions.md): the gamma family, the error
functions, the incomplete gamma and beta functions, and the distribution functions built on
them.
[What works and what is coming](status.md) says which parts the compiler builds into programs yet.

## The gamma family

| Function | Result | SciPy |
| --- | --- | --- |
| `gamma(x)` | Γ(x), which is (x − 1)! at whole numbers | `scipy.special.gamma` |
| `rgamma(x)` | 1/Γ(x), finite where Γ overflows | `scipy.special.rgamma` |
| `gammaln(x)` | log\|Γ(x)\| | `scipy.special.gammaln` |
| `loggamma(x)` | log Γ(x) for x ≥ 0, NaN below | `scipy.special.loggamma` of a real argument |
| `loggamma(z)` | The principal branch of log Γ(z) for a `complex128` z, an overload of the same name ([decision 0067](../decisions/0067-library-overloading.md)) | `scipy.special.loggamma` of a complex argument |
| `gammasgn(x)` | The sign of Γ(x), 1.0 or −1.0 | `scipy.special.gammasgn` |
| `psi(x)`, `digamma(x)` | ψ(x) = Γ′(x) / Γ(x) | `scipy.special.psi` |
| `polygamma(n, x)` | The `n`th derivative of ψ, with `n` an `int` | `scipy.special.polygamma` |
| `beta(a, b)` | B(a, b) = Γ(a) Γ(b) / Γ(a + b) | `scipy.special.beta` |
| `betaln(a, b)` | log\|B(a, b)\| | `scipy.special.betaln` |
| `poch(z, m)` | The rising factorial Γ(z + m) / Γ(z) | `scipy.special.poch` |

How each is computed:

- **`gamma`** from −0.5 to 2.5 is 1 over 1 plus a polynomial for 1/Γ(x) − 1 around 1 or 2, fitted
  with mpmath like every polynomial here (roadmap 3.18.39). From 2.5 to 24 the recurrence
  Γ(x + 1) = x Γ(x) brings the argument down into that range, and whole numbers up to 23 give
  the exact factorial. From 24 up it is Stirling's formula, with x raised to the power
  x/2 − 1/4 twice, so that neither power overflows before e^(−x) scales it down.
- **`gammaln`** from 0.5 to 2.5 is (x − 1)(x − 2) times a ratio of polynomials, so it keeps its
  relative precision near its zeros at 1 and 2. From there to 160 it is x − 2 or x times a
  number near the middle of the range plus such a ratio, in three pieces, and beyond, Stirling's
  formula, whose remainder is a polynomial of 6 terms in 1/x².
- **From −24 to 0**, 1/Γ(x) is the product x (x + 1) ⋯ z / Γ(1 + z), with z the distance from the
  nearest whole number. No factor is rounded, so nothing is lost next to a pole, and there is no
  sine to compute.
- **Below −24**, the reflection formula Γ(x) Γ(−x) = −π / (x sin(πx)). The sine is taken of x
  reduced modulo 2 first, so it is exact at whole and half numbers and keeps its precision far
  from 0, where `sin(pi * x)` loses every digit.
- **`psi`** from 1 to 3 is the distance from its zero at 1.4616, carried as two `f64`s, times a
  ratio of polynomials, so it keeps its relative precision there. From 3 to 128 it is a number
  plus such a ratio, in three pieces, and beyond, its asymptotic series. Below 1 the recurrence
  ψ(x + 1) = ψ(x) + 1/x reaches that range.
- **`polygamma`** is (−1)ⁿ⁺¹ n! ζ(n + 1, x), with the Hurwitz zeta function summed by the
  Euler–Maclaurin formula. At a negative x it is the reflection
  (−1)ⁿ ψ⁽ⁿ⁾(1 − x) − π dⁿ/dxⁿ cot(πx), with the cotangent's derivative a polynomial in
  cot πx that is exactly 0 at a half number for an even n. The Hurwitz sum there adds terms of
  both signs to a value up to 10⁴⁰ times smaller, so SciPy, which sums it, is 0.7% off at
  `polygamma(4, -1000.5)`. From order 162 the cotangent's term is at least n! 2ⁿ⁺¹, past the
  largest `f64`, so the value is its infinity, or at a half number and an even n the mirrored
  value alone. Where n!, ζ or their product leaves the range of `f64`, which SciPy does not
  handle, the value is formed from log n! and the logarithm of ζ(n + 1, x) xⁿ⁺¹, to about
  1e-13: `polygamma(171, 2.5)` is 4.4473019163477e240, where SciPy gives ∞. At a negative x
  within 1e-100 of 0 the value is the pole's own term, n!/|x|ⁿ⁺¹, since cot πx overflows
  there.
- **`poch` at a whole z of 0 or less** has Γ at a pole below and, for a whole m that leaves
  z + m at 0 or less, above too. Their ratio is (−1)ᵐ Γ(1 − z)/Γ(1 − z − m), so
  `poch(-96.0, 85.0)` is −96!/11!. For any other m the result is 0.
- **`poch` with a whole m below −64** is (−1)ᵐ/(1 − z)₋ₘ, a ratio with no pole near, so
  `poch(1e-15, -136.0)` is 1/136! though Γ(z + m) and Γ(z) are both next to poles. From −64 to
  −1 it is the product of the factors. Either way, where z + m is at a pole and z is not, it is
  +∞, as SciPy gives.
- **A function of a sum**, such as Γ(a + b) in `beta` or Γ(z + m) in `poch`, adds the error of
  rounding `a + b`, found exactly by Knuth's two-sum, times the derivative. Without it the
  rounding of the sum would cost up to ψ(a + b) (a + b) ULP. Next to a pole of Γ(z + m) that
  first-order correction is not enough, so there `poch` takes Γ(z + m) as
  π / (sin π(z + m) Γ(1 − z − m)) with the sine of the exact sum, and `binom` takes its sine
  the same way: a few ULP from the pole both keep their digits, where SciPy can lose a third
  of them, as `binom(84.67611995877738, 1028.6761199587775)`.
- **The complex `loggamma`** is the principal branch: the continuation of the real log Γ from
  the positive axis, cut along the negative axis, so its imaginary part grows past π instead of
  wrapping. It follows SciPy's method: Stirling's series past Re z = 7 or |Im z| = 7; Taylor
  series within 0.2 of 1 and 2, and within 0.5 of 1.5, which SciPy lacks; the reflection formula
  left of Re z = 0.1, plus the multiple of 2πi that keeps the branch; and the recurrence
  elsewhere. On the real axis it is `gammaln`, with −π⌈−x⌉ i on the cut from above and its
  negative from below, by the sign of the zero, as SciPy gives.
- **`beta`, `betaln` and `poch` below 0** use the reflection formula on the whole quotient of
  gammas, not on each: what is left is `beta` or `poch` at arguments above 0 times sines of exact
  arguments. The logarithms of Γ, a million each at −1e5, would cancel and take the digits with
  them: SciPy's `beta(-5000.5, 5002.25)` is 7e-12 off.
- **`betaln` and `poch` with large arguments** take the difference of two log-gamma values
  from Stirling's series directly, as a `log1p`, so `betaln(1.0, 1e300)` and `poch(1e10, 0.5)`
  keep their digits instead of subtracting two numbers near 700.

### Poles, zeros and infinities

At the points where Γ has a pole or the result has no limit, each function gives what SciPy
gives, so a program's NaNs and infinities land where they did:

| Call | Result |
| --- | --- |
| `gamma(0.0)`, `gamma(-0.0)` | `inf`, `-inf` |
| `gamma(-1.0)`, `gamma(-inf)` | `nan` |
| `gamma(172.0)` | `inf`: Γ overflows above 171.62 |
| `rgamma(-2.0)`, `rgamma(inf)`, `rgamma(-inf)` | `0.0` |
| `gammaln(0.0)`, `gammaln(-1.0)`, `gammaln(inf)` | `inf` |
| `gammaln(-inf)` | `-inf` |
| `loggamma(-0.5)` | `nan` |
| `loggamma(complex(-2.0, 0.0))`, `loggamma(complex(0.0, 0.0))`, a part infinite or NaN | `nan+nanj` |
| `gammasgn(-1.0)` | `nan` |
| `psi(0.0)`, `psi(-0.0)` | `-inf`, `inf` |
| `psi(-1.0)` | `nan` |
| `polygamma(n, 0.0)` | `inf` for odd `n`, `-inf` for even |
| `polygamma(-1, x)` | `nan` |
| `beta(0.0, 1.0)`, `beta(-1.0, 2.0)` | `inf` |
| `beta(-0.5, -0.5)`, `beta(-0.5, -1.5)` | `0.0` and `-0.0`: a + b is a pole of Γ |
| `beta(-1.0, -1.0)` | `-inf`, SciPy's limit along whole numbers |
| `poch(3.0, inf)` | `inf` |

Two differ from SciPy, because SciPy's answer is not the function's value:

- `rgamma(-1e-320)` is `-1e-320`, where SciPy gives `-0.0`.
- `rgamma(x)` from 171.62 to about 178 is the true value, above 1e-308, where SciPy gives 0.
- `rgamma(x)` from −170.65 to about −179.6, next to each negative whole number, is the true
  value, which fits an `f64` there, where SciPy gives ±∞: `rgamma(-172.0001)` is −2.1e307.

## The error functions

| Function | Result | SciPy |
| --- | --- | --- |
| `erf(x)` | The error function, (2/√π) ∫₀ˣ exp(−t²) dt | `scipy.special.erf` |
| `erfc(x)` | 1 − erf(x), with its full precision in the tail | `scipy.special.erfc` |
| `erfcx(x)` | exp(x²) erfc(x), finite where erfc underflows | `scipy.special.erfcx` |
| `erfinv(y)` | The `x` with erf(x) = y | `scipy.special.erfinv` |
| `erfcinv(q)` | The `x` with erfc(x) = q | `scipy.special.erfcinv` |
| `ndtr(x)` | The standard normal cumulative distribution, Φ(x) | `scipy.special.ndtr` |
| `ndtri(p)` | The `x` with Φ(x) = p | `scipy.special.ndtri` |
| `log_ndtr(x)` | log Φ(x), finite far into the lower tail | `scipy.special.log_ndtr` |
| `dawsn(x)` | Dawson's integral, exp(−x²) ∫₀ˣ exp(t²) dt | `scipy.special.dawsn` |
| `wofz(z)` | The Faddeeva function, w(z) = exp(−z²) erfc(−iz), of a `complex128` z, behind the Voigt profile | `scipy.special.wofz` |

```python
from special import erfc, ndtr, ndtri


def main():
    print(erfc(10.0))       # 2.0884875837625452e-45, where 1 - erf(10.0) is 0
    print(ndtr(1.96))       # 0.9750021048517795
    print(ndtri(0.975))     # 1.9599639845400538
```

How each is computed:

- **`erf` below 1** is x plus x times a polynomial in x² fitted with mpmath (roadmap 3.18.41), so it
  keeps its relative precision near 0. **From 1 to 6** it is 1 less the fourth power of another,
  which needs neither an exponential nor a division, and 1 from there.
- **`erfcx` from 0.5 up** is 1 over 2x plus a fitted correction, a ratio of polynomials in x below
  4 and x times one in 1/x² above. That sum is close to a straight line, so its rounding stays
  below an ULP.
- **`erfc` from 0.5 up** is exp(−x²) over the same sum. The square x² is carried as two `f64`s,
  its rounded value and the rounding error found by Dekker's method, so the rounding does not
  reach the exponential; a rounded square alone would cost 2x² ULP, about 1,400 at x = 26.
  Below 0 both `erf` and `erfc` use their symmetry.
- **`ndtr`** is erfc(−x/√2) / 2 with −x/√2 carried as two `f64`s in the same way, so the lower
  tail keeps its digits down to the underflow near −38.5.
- **`ndtri`** is one of three rational functions fitted with mpmath, each a correction to a term
  that is exact or nearly so, which keeps the result within 3 ULP without a refining step
  (roadmap 3.18.38). For q = p − ½ up to 0.45 in size it is 2q plus q times a function of q².
  Beyond, with p taken as 1 − p above ½, it is r = √(−2 log p) less a function of r, in two
  pieces split at r = 8, and what rounding lost in r is found with `fma` and put back.
- **`erfinv` and `erfcinv`** are `ndtri` over √2 by the same three functions, with p − ½ taken as
  y/2 and 1 − p as (1 − |y|)/2, or log p as log q − log 2, so that values near 0, near ±1 and for
  the smallest `q` keep their digits (roadmap 3.18.47).
- **`log_ndtr`** is log1p(−Φ(−x)) above 0, log Φ(x) down to −20, and log(erfcx(u) / 2) − u²
  with u = −x/√2 below, so it is finite where Φ underflows.
- **`dawsn`** is x times a fitted function of x² up to 3.25, and 1/(2x) and a small fitted
  correction in 1/x² beyond (roadmap 3.18.47).
- **`wofz`** in the upper half plane uses one of three methods, each where it is accurate: from
  |z| = 8 out, and from 6 where Im z is 1 or more, Laplace's continued fraction, 23 levels deep at
  |z| = 6 and fewer farther out; below Im z = 1, the Taylor series in iy about the real point x,
  from w(x) = exp(−x²) + (2i/√π) `dawsn(x)`, which stops at the term that changes nothing and
  keeps Re w's relative accuracy in the wings; elsewhere Weideman's rational approximation of 32 terms.
  Below the real axis it is 2 exp(−z²) − w(−z). It is Baryon's own, not a port of SciPy's Faddeeva
  package, so the two differ in their last bits.

At the ends of their ranges they give what SciPy gives: `erf(±inf)` is ±1, `erfc(inf)` 0,
`erfcx(-inf)` ∞, `erfinv(±1.0)` ±∞, `erfcinv(0.0)` ∞ and `erfcinv(2.0)` −∞, `ndtri(0.0)` −∞
and `ndtri(1.0)` ∞, `log_ndtr(-inf)` −∞, and NaN outside each function's domain.

## Incomplete gamma and beta functions

| Function | Result | SciPy |
| --- | --- | --- |
| `gammainc(a, x)` | The regularized lower incomplete gamma function, P(a, x) = γ(a, x) / Γ(a) | `scipy.special.gammainc` |
| `gammaincc(a, x)` | Its complement, Q(a, x) = 1 − P(a, x), with its own precision in the tail | `scipy.special.gammaincc` |
| `gammaincinv(a, p)`, `gammainccinv(a, q)` | The `x` with P(a, x) = p, or with Q(a, x) = q | `scipy.special.gammaincinv`, `gammainccinv` |
| `betainc(a, b, x)` | The regularized incomplete beta function, Iₓ(a, b) | `scipy.special.betainc` |
| `betaincc(a, b, x)` | Its complement, 1 − Iₓ(a, b), with its own precision in the tail | `scipy.special.betaincc` |
| `betaincinv(a, b, p)` | The `x` with Iₓ(a, b) = p | `scipy.special.betaincinv` |
| `betainccinv(a, b, q)` | The `x` with 1 − Iₓ(a, b) = q, with its own precision when `q` is tiny | `scipy.special.betainccinv` |

P(a, x) is the probability that a gamma variable with shape `a` and scale 1 is below `x`, and
Iₓ(a, b) that a beta variable with shapes `a` and `b` is. They are the distribution functions
of the chi-squared, Poisson, Student's t and F distributions (roadmap 3.18.12).

```python
from special import betainc, gammainc, gammaincc, gammaincinv


def main():
    print(gammainc(2.0, 1.0))           # 0.26424111765711533, which is 1 − 2/e
    print(gammaincc(100.0, 200.0))      # 1.843893649711569e-15, where 1 − P would be 0
    print(gammaincinv(2.0, 0.5))        # 1.6783469900166608, the median
    print(betainc(2.0, 3.0, 0.4))       # 0.5248000000000004
```

How each is computed:

- **P and Q** share a prefix xᵃ e⁻ˣ / Γ(a). Below x = a + 1, P is the series
  Σ xⁿ / ((a + 1)⋯(a + n)) times the prefix, four terms to a division; above, Q is Legendre's
  continued fraction, whose convergents are carried as numerator and denominator so that only the
  last step divides (roadmap 3.18.42). The other is 1 minus the one computed. For `a` below 1
  and `x`
  below 2, where P is near 1, both come from a series in which 1 − P has no cancellation.
  From a = 1e7 up, where the series and the fraction would need several √a steps near the
  mean, both come from Temme's uniform expansion (DLMF 8.12.3), ½ erfc(η √(a/2)) plus
  e^(−aη²/2)/√(2πa) (c₀(η) + c₁(η)/a), whose next term is below 1e-16 of the last.
- **Iₓ(a, b)** is the continued fraction of DiDonato and Morris (Algorithm 708, equation 9), carried
  the same way, times the prefix xᵃ (1 − x)ᵇ / B(a, b), below the mean
  (a + 1)/(a + b + 2); above it, the same fraction of the mirrored shapes
  gives the complement. For a shape below 1 with `x` close to its own end,
  where the value is near 1, a power series in `x` gives both the value and its complement.
  With one shape from 1e6 and the other below 2e-3 times it, its square at most 100 times it,
  the value is near Q(b, u) with u = −(a + (b − 1)/2) log x, for `a` the large shape: past
  u = b, DiDonato and Morris's BGRAT series in the incomplete gamma function gives Iₓ, and
  below, a series in `1 − x` whose terms are all positive gives the complement. The fractions
  cancel there: `betainc(1.0, 1e16, 2e-16)` was 1.6e-2 off before.
- With both shapes from 100 up and `x` within 0.03 of the smaller shape from the mean,
  measured as a − (a + b) x, the smaller of Iₓ and its complement is an expansion by Temme's
  method (DLMF 8.18(ii)): ½ erfc of the root of the exponent the prefix would have, less a
  series in 1/√(smaller shape) that corrects the normal distribution's shape. The distance from the
  mean is found exactly, with `fma`, where the prefix's logarithms each lose about 1e-16
  times a shape: `betainc(2.1e12, 1e15, x)` 0.7 deviations above the mean was 3.7e-8 off.
- For shapes from 10 up, the prefixes are formed from log r − (r − 1) with r the ratio of `x`
  to the peak, so no two large logarithms cancel near the peak; r − 1 itself comes from one
  difference, x b − a (1 − x), formed with `fma`, since r rounded near 1 and multiplied by a
  shape of 1e15 would leave the exponent 0.1 off.
- **The inverses** start from Wilson and Hilferty's normal approximation or from the
  leading power of the series, and refine by Halley's method on the logarithm of the smaller
  of the value and its complement, so a target of 1e-300 is reached as surely as 0.5. They stop at
  the step whose own error is below an ULP, after two or three values of P or Iₓ for most
  arguments (roadmap 3.18.48 and 3.18.52). `betaincinv` keeps a bracket and bisects whenever a step
  leaves it.

### Accuracy in the tails

Each value is an exponential of a sum of logarithms, such as a log x − x − log Γ(a), times a
series. A ULP of absolute error in a sum of size L becomes L ULP of relative error in its
exponential, so a value of 1e-146, whose logarithm is −336, is held to 16 × 337 ULP; SciPy
loses the same digits there. A shape `a` below 1 divides the tolerance by `a`: the inverses
raise their target to the power 1/a, which multiplies its relative error by 1/a.

### At the ends

As SciPy gives: `gammainc(a, 0.0)` is 0 and `gammainc(a, inf)` 1; `gammainc(0.0, x)` is 1 for `x`
above 0; `gammaincinv(a, 1.0)` and `gammainccinv(a, 0.0)` are ∞, and at `a` of 0 both inverses are
NaN for a target strictly between 0 and 1, which no `x` reaches; `betainc(a, b, 0.0)` is 0 and
`betainc(a, b, 1.0)` 1; `betainc(0.0, b, x)` is 1 and `betainc(a, 0.0, x)` 0 for `x` strictly
between 0 and 1. A negative shape, an `x` outside the domain or a target outside 0 to 1 gives NaN.

## Distribution functions

The distribution functions of seven distributions, each a change of variables into the
incomplete gamma or beta function, as SciPy's `scipy.stats` builds on them. Counts `k` and `n`
are rounded down to whole numbers, as SciPy does.

| Function | Result | Computed as |
| --- | --- | --- |
| `bdtr(k, n, p)`, `bdtrc(k, n, p)` | The probability of at most `k`, or more than `k`, successes in `n` trials that each succeed with probability `p` | I₁₋ₚ(n − k, k + 1) and Iₚ(k + 1, n − k) |
| `bdtri(k, n, y)` | The `p` with `bdtr(k, n, p)` = y | |
| `nbdtr(k, n, p)`, `nbdtrc(k, n, p)` | The probability of at most `k`, or more than `k`, failures before the `n`th success | Iₚ(n, k + 1) and its complement |
| `nbdtri(k, n, y)` | The `p` with `nbdtr(k, n, p)` = y | |
| `pdtr(k, m)`, `pdtrc(k, m)` | The probability of at most `k`, or more than `k`, events of a Poisson process with mean `m` | Q(k + 1, m) and P(k + 1, m) |
| `pdtri(k, y)` | The `m` with `pdtr(k, m)` = y | |
| `chdtr(v, x)`, `chdtrc(v, x)` | The chi-squared distribution with `v` degrees of freedom, and its complement | P(v/2, x/2) and Q(v/2, x/2) |
| `chdtri(v, y)` | The `x` with `chdtrc(v, x)` = y | |
| `fdtr(a, b, x)`, `fdtrc(a, b, x)` | The F distribution with `a` and `b` degrees of freedom, and its complement | I_w(a/2, b/2) with w = ax/(b + ax) |
| `fdtri(a, b, y)` | The `x` with `fdtr(a, b, x)` = y | |
| `gdtr(a, b, x)`, `gdtrc(a, b, x)` | The gamma distribution with rate `a` and shape `b`, and its complement | P(b, ax) and Q(b, ax) |
| `stdtr(df, t)` | Student's t distribution with `df` degrees of freedom | ½ I_w(df/2, ½) with w = df/(df + t²) below 0 |
| `stdtrit(df, p)` | The `t` with `stdtr(df, t)` = p | |
| `kolmogorov(y)`, `kolmogi(p)` | The limit, for large samples, of the probability that the Kolmogorov-Smirnov statistic √n Dₙ exceeds `y`, and its inverse | Theta series |
| `smirnov(n, d)`, `smirnovi(n, p)` | The probability that the one-sided statistic Dₙ⁺ of a sample of `n` is at least `d`, and its inverse | Birnbaum and Tingey's exact sum |
| `owens_t(h, a)` | Owen's T function, (1/2π) ∫₀ᵃ exp(−h²(1 + x²)/2) / (1 + x²) dx, the bivariate normal probability over a wedge | Gauss-Legendre quadrature |

Each SciPy name is `scipy.special`'s.

```python
from special import bdtr, chdtri, stdtrit


def main():
    print(bdtr(3, 10, 0.5))     # 0.17187500000000003, the chance of at most 3 heads in 10 tosses
    print(chdtri(3.0, 0.05))    # 7.814727903251178, the 5% critical value with 3 degrees
    print(stdtrit(3.0, 0.975))  # 3.1824463052837078, the two-sided 95% t value
```

Each complement is computed from its own side, never as 1 minus the function, so a p-value of
1e-200 keeps its digits. The variable that a distribution passes to the beta function is formed
with its complement beside it: for the F distribution, w = ax/(b + ax) and 1 − w = b/(b + ax),
each from one division. The inverses solve for whichever of w and 1 − w is smaller, so a large
F or t value keeps its precision too.

### At the ends

As SciPy gives: a probability outside 0 to 1, a negative count or `k` above `n` in `bdtr` gives
NaN; `bdtr(k, n, 0.0)` is 1 and `bdtrc(-1, n, p)` is 1; `pdtri(k, 0.0)` and `chdtri(v, 0.0)`
are ∞, also at an infinite `v`, where `chdtri(inf, 1.0)` is 0 and between the ends NaN;
`stdtr(inf, t)` is the normal distribution's `ndtr(t)`, and past |t| = 1e154, where t²
overflows, `stdtr` is the tail's leading term wᵃ/(a B(a, ½)), 0 or 1 at a large `df`. Two differ
from SciPy 1.18:
`pdtri(k, 1.0)` is 0, where SciPy gives NaN, since `pdtr(k, m)` is 1 only at m = 0; and
`stdtrit(df, 0.0)` is −∞, where SciPy gives ∞.

`kolmogorov` sums whichever of its two theta series falls fast: √(2π)/y Σ exp(−(2k − 1)²π²/(8y²))
for the distribution below 1, and 2 Σ (−1)ᵏ⁻¹ exp(−2k²y²) for the complement from 1 up. `smirnov` is
exact for every `n`, never an asymptotic formula: each of its n(1 − d) terms is a binomial
probability formed by Loader's saddle-point method. Up to 10⁵ terms each is added; past that the
256 at each end are, and the smooth middle is their integral with Gregory's end corrections,
within 2e-15 of the term-by-term sum and about 25,000 terms' work at any `n`. Where 2nd² passes
745, the probability is below exp(−2nd²), which has underflowed, so `smirnov` returns 0 at once.
Above n = 10¹⁵ `smirnov` and `smirnovi` give NaN, since n − j no longer holds its digits; SciPy
switches to an asymptotic series from n = 10⁶ and is off by 1.6e-8 there. `owens_t`
integrates over at most 12/h, where the integrand has fallen below exp(−72) of its peak, with 20
Gauss-Legendre points; above `a` = 1 it uses T(h, a) = ½(Q(h) + Q(ah)) − Q(h) Q(ah) − T(ah, 1/a),
with Q the normal tail.

SciPy is within a ULP on these five; the functions here meet the same rule as the others.
