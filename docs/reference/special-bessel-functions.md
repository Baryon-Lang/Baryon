# Bessel, Airy, Kelvin and Struve functions

Functions of the [`special` module](special-functions.md): Bessel functions of whole, real
and complex argument, and the Airy, Kelvin and Struve functions.
[What works and what is coming](status.md) says which parts the compiler builds into programs yet.

## Bessel functions of whole order

| Function | Result | SciPy |
| --- | --- | --- |
| `j0(x)`, `j1(x)`, `jn(n, x)` | Bessel functions of the first kind, Jₙ(x) | `scipy.special.j0`, `j1`, `jn` |
| `y0(x)`, `y1(x)`, `yn(n, x)` | Bessel functions of the second kind, Yₙ(x), for x > 0 | `scipy.special.y0`, `y1`, `yn` |
| `i0(x)`, `i1(x)` | Modified Bessel functions of the first kind, Iₙ(x) | `scipy.special.i0`, `i1` |
| `i0e(x)`, `i1e(x)` | Iₙ(x) e^−\|x\|, finite where Iₙ overflows | `scipy.special.i0e`, `i1e` |
| `k0(x)`, `k1(x)`, `kn(n, x)` | Modified Bessel functions of the second kind, Kₙ(x), for x > 0 | `scipy.special.k0`, `k1`, `kn` |
| `k0e(x)`, `k1e(x)` | Kₙ(x) eˣ, finite where Kₙ underflows | `scipy.special.k0e`, `k1e` |
| `jn_zeros(n, nt)`, `yn_zeros(n, nt)` | The first `nt` zeros above 0 of Jₙ and Yₙ, an array | `scipy.special.jn_zeros`, `yn_zeros` |
| `jnp_zeros(n, nt)`, `ynp_zeros(n, nt)` | The same of their derivatives | `scipy.special.jnp_zeros`, `ynp_zeros` |

The order `n` of `jn`, `yn` and `kn` is an `int`. The Bessel functions of any real order,
`jv`, `yv`, `iv` and `kv`, are in [the next section](#bessel-functions-of-real-order).

```python
from special import j0, jn


def main():
    # The first zero of J₀, rounded to f64: the true value there is -6.1e-17.
    print(j0(2.404825557695773))    # -4.163336342344337e-17
    print(jn(5, 2.0))               # 0.007039629755871685
```

How each is computed:

- **J₀ and J₁** are polynomials in x² fitted with mpmath up to |x| = 5, one below 2 and one above
  (roadmap 3.18.40). From 5 up, Hankel's form √(2/(πx)) (P cos χ − Q sin χ), with P and xQ fitted
  rational functions of 1/x² and the phase formed from `cos(x)` and `sin(x)` of the exact argument.
- **Y₀ and Y₁** use their logarithmic series up to 2 and Hankel's form from 5 up. Between,
  Miller's backward recurrence Jₖ₋₁ = (2k/x) Jₖ − Jₖ₊₁ runs down from an order about
  x/2 + 15 + √x, where the starting guess no longer matters, the ladder is scaled so that
  J₀ + 2 Σ J₂ₖ = 1, and Neumann's series sums it.
- **`jn`** recurs upward from J₀ and J₁ while the order is below |x|, where that is stable, and
  runs Miller's recurrence above. **`yn`** and **`kn`** recur upward from orders 0 and 1, which
  is stable for Y and K at every order.
- **I₀ and I₁** sum their power series, all of whose terms are positive, below 20, and their
  asymptotic series above; `i0` and `i1` are the scaled functions times e^|x|.
- **K₀ and K₁** up to 1 are their logarithm times I₀ or I₁ plus a rest, each a fitted polynomial
  in x². Above 1, √x eˣ Kₙ(x) is 1.25 plus a fitted ratio of polynomials in 1/x, small because the
  limit far out is √(π/2) = 1.2533 (roadmap 3.18.47).

- **The zeros** are found one after another: a walk in steps of 1, which no two of them fit into,
  and then Newton's method. A thousand zeros take about 7 ms (roadmap 3.23.4).

### Accuracy near zeros

J and Y oscillate, and near each zero no formula keeps the value's relative precision: it is
the small difference of two terms of the size of the envelope √(2/(πx)). Away from 0 they are
tested to a few ULP of the larger of the value and the envelope, which is what SciPy reaches
too. Close to 0, J₀, J₁ and their series are relative.

### At the ends

`y0`, `y1`, `yn`, `k0`, `k1` and `kn` are −∞ or ∞ at 0 and NaN below 0, as SciPy gives. At
infinity each function gives its limit, 0 for J and Y and ∞ for I, where SciPy 1.18 gives NaN
for `j0`, `j1`, `jn`, `y0`, `i0` and `i1`. At a subnormal x, `k0` and `k0e` are
−log(x/2) − γ, the whole value there, where SciPy 1.18 is less accurate: ∞ at 5e-324, where
the value is 744.556, and 725.43023581524 at 1e-315 against the true 725.43023581030.

## Bessel functions of real order

| Function | Result | SciPy |
| --- | --- | --- |
| `jv(v, x)`, `yv(v, x)` | Bessel functions of the first and second kinds, Jᵥ(x) and Yᵥ(x), of any real order | `scipy.special.jv`, `yv` |
| `iv(v, x)`, `kv(v, x)` | Modified Bessel functions Iᵥ(x) and Kᵥ(x) | `scipy.special.iv`, `kv` |
| `jve(v, x)`, `yve(v, x)` | Jᵥ(x) e^(−\|Im x\|) and the same for Y: for a real x, `jv` and `yv` | `scipy.special.jve`, `yve` |
| `ive(v, x)`, `kve(v, x)` | Iᵥ(x) e^(−\|x\|) and Kᵥ(x) eˣ, finite where I overflows or K underflows | `scipy.special.ive`, `kve` |
| `jvp(v, x, n=1)`, `yvp`, `ivp`, `kvp` | The n-th derivative with respect to x | `scipy.special.jvp`, `yvp`, `ivp`, `kvp` |
| `spherical_jn(n, x, derivative=False)`, `spherical_yn` | Spherical Bessel functions jₙ(x) = √(π/(2x)) Jₙ₊½(x) and yₙ(x), or their derivatives | `scipy.special.spherical_jn`, `spherical_yn` |
| `spherical_in(n, x, derivative=False)`, `spherical_kn` | Modified spherical Bessel functions iₙ(x) and kₙ(x), or their derivatives | `scipy.special.spherical_in`, `spherical_kn` |

The order `v` is an `f64` of either sign; the spherical functions' `n` is an `int`. The argument
is a real `f64` here; [the same names of a complex argument](#bessel-functions-of-complex-argument)
are overloads of these.

```python
from special import jv, kv, spherical_jn


def main():
    print(jv(2.5, 3.0))             # 0.41271003220971597
    print(kv(0.5, 2.0))             # 0.11993777196806145, which is √(π/4) e⁻²
    print(spherical_jn(0, 1.0))     # 0.8414709848078965, which is sin(1)
```

**How they work.** For an order of 0 or more, by the methods of Temme and of Steed, ported from
Boost.Math's `bessel_jy.hpp` and `bessel_ik.hpp`
([its license](../../THIRD-PARTY-NOTICES.md#boostmaths-bessel-functions)). At an order μ within ½
of 0, Temme's series (below x = 2) or a continued fraction (above) gives Y or K, and the recurrence
carries it up to v. A second continued fraction gives Jᵥ₊₁/Jᵥ or Iᵥ₊₁/Iᵥ, and the Wronskian then
gives J or I. From x = 2 the fraction for Y needs Jμ₊₁/Jμ too, which the recurrence carries down
from v. K alone needs neither the second fraction nor the Wronskian (roadmap 3.18.40).
Three other methods take over where they are more accurate:

- Below x² = 6(v + 1) for J, and 100(v + 1) for I, the power series, which keeps each value's
  relative precision where the recurrences lose up to 20,000 ULP.
- From x = 30 and above v²/4, Hankel's asymptotic expansion, with its phase formed from cos x
  and sin x of the exact argument. For I and K the same holds above v².
- From x = 30 and above v, below v²/4, Hankel's expansion at the small order μ and μ + 1, then
  the recurrence up to v, which is stable for both J and Y while the order is below x. The
  continued fraction would take about x steps there and lose up to 100,000 ULP.
- Where Y and K overflow, from about Γ(v)(2/x)ᵛ = e⁶⁹⁰, and x² is below v + 1, the series of J
  and I is summed from its first term (x/2)ᵛ/Γ(v + 1), taken in Stirling's form where that
  power or 1/Γ leaves the range. Found beside an infinite Y, J came out as 0 · ∞. The spherical
  forms take their own first term xⁿ/(2n + 1)!! there, since √(π/(2x)) times a J that has
  underflowed is 0 where their value is not.
- Where a recurrence passes the `f64` range on the way to a value inside it, the value is
  carried under a power of 2. K at a large order is finite far past x = 745, where e⁻ˣ is 0:
  `kv(2200.0, 1450.5618125954138)` is 18775.796840586, so e⁻ˣ is applied last, as a fraction
  and a power of 2. I and J at a large order far above x fall below the smallest `f64` and
  are 0.

A negative order uses the reflection formulas J₋ᵥ = cos(vπ) Jᵥ − sin(vπ) Yᵥ,
Y₋ᵥ = sin(vπ) Jᵥ + cos(vπ) Yᵥ, I₋ᵥ = Iᵥ + (2/π) sin(vπ) Kᵥ and K₋ᵥ = Kᵥ, with a cosine and sine
of vπ that are exact at whole and half-whole orders. `jvp` and the other derivatives take the
method's own derivative for n = 1 and the sum 2⁻ⁿ Σ (−1)ᵏ C(n, k) Jᵥ₋ₙ₊₂ₖ (DLMF 10.6.7) above it,
as SciPy does, with each weight carrying its 2⁻ⁿ (rescaled by powers of 2 past n = 1,000), so
C(n, k) does not overflow. Where a term of the sum overflows, which happens where the derivative
is within 2ⁿ of the largest `f64` (from n = 180 at v = 1.5, x = 2.5, where the derivative is
about 1e258), the result is ±∞ or NaN, as in SciPy. For J and Y with x near v or above it, and
for all four at an order of 10,000 or more, Bessel's equation x² y″ + x y′ + (x² − v²) y = 0,
differentiated k times, gives each derivative from the four below it instead. Near x = v the
derivatives are far smaller than the function, and the terms of the sum cancel: at
`yvp(-1000.5, 1010.0, 12)` SciPy has 6 digits right and Baryon 14. At an order of millions each
term of the sum takes as many steps as its order, and the equation needs the function and its first
derivative alone. A term of `jvp` or `ivp` whose order
v − n + 2k is below 0 is reflected with the sine and cosine of vπ itself, since the
subtraction rounds away a v next to a whole number and Y and K are up to 1e30 times J and I
there; SciPy gives NaN for a v within 1e-9 of 0 at n = 20. The spherical functions are
√(π/(2x)) times J, Y, I or K of order n + ½, except that up to n = 50,
yₙ, and jₙ where x is above n, climb from orders 0 and 1, which are sines and cosines over x
(roadmap 3.18.47).

**Accuracy.** J and Y oscillate past the turning point x = |v|, so there they are tested
against the modulus √(J² + Y²), the envelope they oscillate under, and elsewhere against
themselves. The worst errors, about 100 ULP, come at orders above 200, where the recurrences run
for v steps; up to order 60 these are within about 60 ULP, and often closer to the true value than
SciPy: `jv(2.5, 3.0)` is correctly rounded here and 2 ULP off in SciPy, and `spherical_jn(2, 1.5)` 1
ULP here and 9 there. Each factor of those recurrences is formed afresh rather than carried down by
steps of 1/x, and 1/Γ(v + 1) is taken as (1/Γ(v))/v, since v + 1 can round and Γ is steep enough
there to turn that into v ψ(v) ULP.

The orders recorded in the tests reach 250, and the arguments 1e8. A larger order works, at a
cost of about v + x steps; above about 170 the power series gives way to the recurrence. Past
order 2²⁴, 1.7e7, the values come from expansions in powers of 1/v instead, at a fixed cost:
Olver's in Airy functions for J and Y (DLMF 10.20) and Debye's for I and K (DLMF 10.41). One
rounding of x moves the value by about v times as much there, 1e-7 of it at v = 1e9, and the
result is within that.
Past x = 1e6 at an order near 1.5e6, `kv` and the functions built on it keep about ten digits,
5e-11 off at worst, a current limit.

### At the ends

Each function gives its limit where SciPy 1.18 gives NaN or a wrong infinity:

- At x = 0 and a negative order v that is not whole, Jᵥ and Iᵥ are ±∞ with the sign of
  1/Γ(v + 1), the sign of their leading term. SciPy gives +∞ for `iv(-1.5, 0.0)`, where the
  limit is −∞, and NaN for `jve` and `ive`.
- `yv(v, 0.0)` is −∞ for v of 0 or more, and for a negative v it is −∞ times the sign of
  cos(vπ), and 0 when −v is half-whole, since Yᵥ is then ±J₋ᵥ. SciPy gives an infinity there.
  `yve` is `yv` at 0, where SciPy gives NaN.
- `ive` and `kve` stay finite for every finite x: `ive(0.0, 1e10)` is 3.99e-6, where SciPy
  gives NaN from about 1e10.
- At x = ∞, J, Y and the scaled functions are 0 and I is ∞, where SciPy gives NaN for J and Y
  of non-whole order. At an infinite order, `yv(inf, x)` is −∞ and `kv(±inf, x)` is ∞, where
  SciPy gives NaN; `jv(-inf, x)` and `iv(-inf, x)` are NaN, where SciPy gives 0, since the
  reflection formulas have no limit there.
- `spherical_yn(n, 0.0, True)` is ∞ for every n, where SciPy gives NaN from n = 1, and
  `spherical_in(n, inf, True)` is ∞, where SciPy gives NaN from n = 3.

As SciPy gives: NaN for a negative x unless v is whole, where Jᵥ(−x) = (−1)ᵛ Jᵥ(x) and the same
for I; NaN for Y and K of a negative x; and `kv(v, 0.0)` = ∞. The spherical functions of a
negative argument follow their parity, jₙ(−x) = (−1)ⁿ jₙ(x), yₙ(−x) = (−1)ⁿ⁺¹ yₙ(x) and
iₙ(−x) = (−1)ⁿ iₙ(x), and `spherical_kn` continues SciPy's closed form
(π/2) e⁻ˣ/x Σₖ (n + k)!/(k! (n − k)!) (2x)⁻ᵏ there, as −π iₙ(|x|) − (−1)ⁿ kₙ(|x|). They are
NaN for a negative n. A negative derivative order stops the program with SciPy's message,
where SciPy raises ValueError.

## Bessel functions of complex argument

| Function | Result | SciPy |
| --- | --- | --- |
| `jv(v, z)`, `yv(v, z)` | Jᵥ(z) and Yᵥ(z) of a `complex128` z, overloads of the real functions ([decision 0067](../decisions/0067-library-overloading.md)) | `scipy.special.jv`, `yv` of a complex argument |
| `iv(v, z)`, `kv(v, z)` | Iᵥ(z) and Kᵥ(z) | `scipy.special.iv`, `kv` |
| `jve(v, z)`, `yve(v, z)` | Jᵥ(z) e^(−\|Im z\|) and the same for Y | `scipy.special.jve`, `yve` |
| `ive(v, z)`, `kve(v, z)` | Iᵥ(z) e^(−\|Re z\|) and Kᵥ(z) eᶻ | `scipy.special.ive`, `kve` |
| `hankel1(v, z)`, `hankel2(v, z)` | The Hankel functions H⁽¹⁾ᵥ(z) = Jᵥ(z) + i Yᵥ(z) and H⁽²⁾ᵥ(z) = Jᵥ(z) − i Yᵥ(z) | `scipy.special.hankel1`, `hankel2` |
| `hankel1e(v, z)`, `hankel2e(v, z)` | H⁽¹⁾ᵥ(z) e^(−iz) and H⁽²⁾ᵥ(z) eⁱᶻ | `scipy.special.hankel1e`, `hankel2e` |

The order `v` is a real `f64` of either sign, and each returns a `complex128`. A call picks the
complex overload when its argument is a `complex128`; a float literal such as `3.0` picks the
real one, and the Hankel functions, which have no real overload, take it as complex.

```python
from special import hankel1, jv, kv


def main():
    z = complex(3.0, 1.0)
    print(jv(2.5, z))           # (0.5034283583875775+0.16193901353757242j)
    print(kv(0.0, complex(0.0, 2.0)))   # (-0.8016962318836947-0.3516868134783002j)
    print(hankel1(0.5, 3.0))    # (0.06500818287737586+0.45604882079463316j)
```

**How they work.** As Amos's algorithms, which SciPy uses, work: everything comes from
Iᵥ(w) e^−w and Kᵥ(w) eʷ at a w in the right half plane, by the method of the real functions
carried over to complex w. Temme's series (below |w| = 2) or a continued fraction (above) gives K
at an order within ½ of 0, the recurrence carries it up to v, and the Wronskian with a second
continued fraction, for Iᵥ₊₁/Iᵥ, gives I. Below |w|² = 6(v + 1) the power series gives I
instead, and from |w| = 30 and above v², Hankel's expansions give both, I with the second
exponential that matters near the imaginary axis. From |w| = 100,000 and above 2v, where the
continued fraction would take about |w| steps, two terms of Debye's expansions (DLMF 10.41.3 and
10.41.4) give both. The rest of the plane is reached by rotation:

- I and K of a z in the left half plane by I(w e^(±iπ)) = e^(±ivπ) I(w) and
  K(w e^(±iπ)) = e^(∓ivπ) K(w) ∓ iπ I(w), with w = −z;
- J from I, Jᵥ(z) = e^(±ivπ/2) Iᵥ(∓iz);
- the Hankel functions from K, H⁽¹⁾ᵥ(z) = (2/(πi)) e^(−ivπ/2) Kᵥ(−iz) and
  H⁽²⁾ᵥ(z) = −(2/(πi)) e^(ivπ/2) Kᵥ(iz);
- Y as −i(H⁽¹⁾ − J) above the real axis and i(H⁽²⁾ − J) below it, never as the difference of
  the two Hankel functions, which nearly cancel where Y is small beside them.

On the real axis J and Y come from the real functions' own method, and on either axis I and K of
a real argument too, so a part that is 0, such as the imaginary part of `jv(1.0, complex(-17.0,
0.0))`, is exactly 0. Each value is carried as a factor, a power of 2 and an exponent, joined
last, after a scaled form's factor comes off, so a value is right wherever it fits an `f64`, though
Iᵥ(w) e^−w or Kᵥ(w) eʷ does not: `iv(2000.0, complex(1500.0, 0.0))` is 2.4867603215546e129. A
negative order uses the reflection formulas of the real functions, with
H⁽¹⁾₋ᵥ = e^(ivπ) H⁽¹⁾ᵥ and H⁽²⁾₋ᵥ = e^(−ivπ) H⁽²⁾ᵥ.

**Accuracy.** Each part is tested against the larger of \|f(z)\| and \|z f′(z)\|, the error
that rounding the argument alone makes, at 2,376 values: 96 arguments from 10⁻³ to 300 in every
direction, on all four half axes, at orders from −20 to 100. The worst is 4 ULP, where SciPy's is
21. A further 6,200 values outside the tests, at 240 random arguments up to 3,000 in size and
orders up to ±120, gave at most 4 ULP too. At larger orders the error grows with the phase, about
v²/(2|z|) for a z far above v, whose rounding no method avoids: it stays below 1e-13 up to an order
of about 1,500 and below 1e-11 at 30,000. From an order of 1.2e7 only a z of more than twice the
order has a value, with ever fewer digits, 2e-5 off at order 1e12 and |z| = 1e13; nearer z is NaN.

### At the ends

As SciPy gives: NaN wherever the order or a part of z is infinite or NaN; at z = 0, Jᵥ and Iᵥ
are 1 at order 0 and 0 above it and at negative whole orders, and NaN at other negative orders;
`yv(v, 0j)` is −∞ for v of 0 or more, and Kᵥ, the Hankel functions and `yve` are NaN there. On
the negative real axis each function takes its value from above the cut, whatever the sign of
the zero imaginary part, as SciPy does. Where the value is past the range of `f64` it is an
infinity, where SciPy sometimes gives NaN instead.

## Airy functions

| Function | Result | SciPy |
| --- | --- | --- |
| `airy(x)` | The tuple (Ai(x), Ai′(x), Bi(x), Bi′(x)) of the Airy functions, the solutions of w″ = x w that fall and grow above 0 and oscillate below it | `scipy.special.airy` |
| `airye(x)` | The same scaled: Ai eᶻ, Ai′ eᶻ, Bi e⁻ᶻ and Bi′ e⁻ᶻ with ζ = ⅔ x^{3/2} above 0, finite where Ai underflows and Bi overflows; below 0 the scale is 1 | `scipy.special.airye` |

```python
from special import airy, airye


def main():
    ai, ai_slope, bi, bi_slope = airy(1.0)
    print(ai)                       # 0.13529241631288147
    ai, ai_slope, bi, bi_slope = airye(10.0)
    print(bi)                       # 0.3183401053367345, where Bi itself is 4.6e8
```

**How they work.** From x = −2 to 1, the Maclaurin series of Ai and Bi and their derivatives.
Elsewhere they are Bessel functions of order ⅓ and ⅔ at ζ = ⅔|x|^{3/2} (DLMF 9.6): Kᵥ and Iᵥ,
scaled, above 0, where every term has one sign, and Jᵥ and Yᵥ below it, from the methods of the
[Bessel functions of real order](#bessel-functions-of-real-order). ζ is formed as two `f64`s
and the part rounding would drop is put back, so the phase of the oscillation below 0 and the
exponent above it are as exact as x itself. Rounding ζ to one `f64` would lose up to ζ ULP: 1,900 at
x = −200.

**Accuracy.** Below 0 each value is tested against its envelope, √(Ai² + Bi²) for Ai and Bi and
√(Ai′² + Bi′²) for the derivatives, since it crosses zero; above 0 against itself. The worst
is 18 ULP; SciPy loses up to 394,000 ULP far below 0. Below x = −1e11 two `f64`s no longer hold the
whole phase: the error is 1e-11 of the envelope at −1e14 and 1 part in 100 near −1e20, from where
every value is NaN (roadmap 1.9.2206).

### At the ends

Where SciPy gives NaN, these give the limits and the true values:

- Bi and Bi′ are ∞ from x = 104, where they overflow, and Ai and Ai′ fall to 0; SciPy gives
  NaN for Bi and Bi′ from x = 103.9, and for all four past |x| = 1e8 or so.
- `airye` below 0 is `airy`, since ζ of a negative x is imaginary and the scale e^{−|Re ζ|} is 1;
  SciPy gives NaN for its first two values there.
- At x = ∞, `airy` is (0, 0, ∞, ∞) and `airye` (0, −∞, 0, ∞); at x = −∞, Ai and Bi are 0 and
  Ai′ and Bi′, which oscillate without bound, NaN. SciPy gives NaN at both.
- Past |x| = 1.5e205, where ζ overflows, `airye` above 0 is the first term of each asymptotic
  expansion, which is exact there.

## Kelvin functions

| Function | Result | SciPy |
| --- | --- | --- |
| `ber(x)`, `bei(x)` | The Kelvin functions ber x + i bei x = I₀(x e^{iπ/4}) | `scipy.special.ber`, `bei` |
| `ker(x)`, `kei(x)` | The Kelvin functions ker x + i kei x = K₀(x e^{iπ/4}) | `scipy.special.ker`, `kei` |
| `berp(x)`, `beip(x)`, `kerp(x)`, `keip(x)` | Their derivatives | `scipy.special.berp`, `beip`, `kerp`, `keip` |
| `kelvin(x)` | All eight at once, as four `complex128`: (ber + i bei, ker + i kei, ber′ + i bei′, ker′ + i kei′) | `scipy.special.kelvin` |

They describe, among other things, the current in a wire carrying alternating current, where
the skin effect pushes it to the surface.

```python
from special import ber, kelvin


def main():
    print(ber(2.0))                 # 0.7517341827138083
    be, ke, be_slope, ke_slope = kelvin(2.0)
    print(ke.imag)                  # -0.20240006776470443, which is kei(2.0)
```

**How they work.** They are modified Bessel functions of order 0 on the ray at 45°: up to
x = 2 their power series give I₀, I₁, K₀ and K₁ there, and above it a continued fraction
gives K₀ eᶻ and K₁ eᶻ, a second continued fraction gives I₁/I₀, and the Wronskian gives I₀ e⁻ᶻ,
all in complex arithmetic. The factor e^{±z} is applied last: its size in two halves, so a value
overflows only when it is too large itself, and its phase x/√2 carried as two `f64`s. The
power series alone would lose a factor of e^{0.3x} to cancellation.

**Accuracy.** Each part is tested against the size of the complex value it belongs to, since
each part crosses zero while the whole does not. The worst is 13 ULP; SciPy loses up to 4.4
million ULP of `ker` near x = 9.7, where its methods meet.

### At the ends

As SciPy gives: ber and bei are even and their derivatives odd, so a negative x takes the
value at |x|; ker and kei and their derivatives are NaN below 0; at 0 the values are 1, 0, ∞,
−π/4, 0, 0, −∞ and 0. From x = 1,004 ber, bei and their derivatives overflow to infinities with
the sign of their phase, and ker and kei fall to 0. From x = 2⁴⁵ that phase is reduced modulo
2π exactly, against 1/(2π√2) to 1,092 bits, so the signs stay right up to the largest `f64`.
At x = ∞, where SciPy gives NaN for all, ker, kei and their derivatives are 0, and ber, bei and
theirs, which oscillate without bound, NaN.

## Struve functions

| Function | Result | SciPy |
| --- | --- | --- |
| `struve(v, x)` | The Struve function Hᵥ(x), the solution of Bessel's equation with the right-hand side (x/2)^{v−1}/(√π Γ(v + ½)) that is small at 0 | `scipy.special.struve` |
| `modstruve(v, x)` | The modified Struve function Lᵥ(x) = −i e^{−ivπ/2} Hᵥ(ix) | `scipy.special.modstruve` |

They appear in the radiation of a vibrating piston and in the impedance of acoustic and
electromagnetic apertures.

```python
from special import modstruve, struve


def main():
    print(struve(0.0, 1.0))         # 0.5686566270482879
    print(modstruve(0.0, 1.0))      # 0.7102431859378907
```

**How they work.** Each has a power series (DLMF 11.2.1 and 11.2.2), used where its terms do
not cancel: always for L above order −3/2, whose terms are then all positive, and for H while x
is small. Elsewhere:

- H below its order, x < v, is the Bessel series √(x/(2π)) Σ (x/2)ᵏ/(k! (k + ½)) J_{k+v+½}(x)
  (DLMF 11.4.19), whose terms are all positive there. Its J come from Miller's algorithm, the
  recurrence run down from a high order, fixed by Neumann's sum, also of positive terms.
  Where x²/4 is above about 40 v it is instead the expansion
  (1/π) Σ Γ(k + ½) (x/2)^{v−2k−1}/Γ(v + ½ − k) (DLMF 11.6.1), also of positive terms there, in
  a few steps: at an order in the hundreds and up that is every H that is not tiny.
- H elsewhere is Yᵥ plus the Laplace integral 2(x/2)ᵛ/(√π Γ(v + ½)) ∫₀^∞ e^{−xt} (1 + t²)^{v−½} dt
  (DLMF 11.5.2), whose integrand is smooth and of one sign, by double-exponential quadrature.
- L from x = 40 and above its order is I₋ᵥ(x) plus its asymptotic series (DLMF 11.6.2). Below
  its order, where the first term of the power series underflows, it is Iᵥ(x) plus that series.
- L at an order of −10 or less with x below its size, where the power series cancels, is
  I₋ᵥ(x) − 2(x/2)ᵛ/(√π Γ(v + ½)) ∫₀^∞ sin(xt) (1 + t²)^{v−½} dt (DLMF 11.5.7). The integral is
  taken along a path through the saddle point of e^{ixt} (1 + t²)^{v−½}, where it does not
  oscillate, by the same quadrature.

1/Γ(v + 3/2) and the other gamma functions of a shifted order are taken at the exact sum, with
the rounding of v + 3/2 put back by a step of ψ: Γ is so steep that this rounding alone would
cost about v ψ(v) ULP.

**Accuracy.** Past the turning point x = |v|, H is tested against the larger of itself and the
modulus √(Jᵥ² + Yᵥ²), since there it is Y plus a smooth part and crosses zero; before it, and L
everywhere, against itself. The tests reach orders from −10 to 100 and arguments up to 1e9. The
worst is 57 ULP, near zeros of H at negative orders; SciPy loses up to 13,138 ULP. Past order
171, where 1/Γ(v + 3/2) leaves the `f64` range, the power-law part is formed by the exponent of
Stirling's form, which keeps about 1e-12 of the value to order 10,000.

### At the ends

- At x = 0 the value is the first term of the series: 0 above order −1, 2/π at −1, and below
  it an infinity with the sign of 1/Γ(v + 3/2), as SciPy gives. At the orders −3/2, −5/2 and so
  on that term is 0 and the function is ±J₋ᵥ(0) = 0, where SciPy gives ∞ or NaN.
- At a tiny x, from below 1e-150 and at an order past 1e300, H is the first term of its
  series, or 0, and where that term overflows at a negative order, H and L are its infinity:
  Miller's recurrence divides by x, and Steed's sum met 0 · ∞, both NaN. From x = 1e16 L is
  the infinity of I₋ᵥ, which it has outgrown long before.
- At x = ∞, H is 0 below order 1, 2/π at 1 and ∞ above, where SciPy gives ∞ for every order,
  and L is ∞, where SciPy gives NaN at order 0. SciPy's H also loses its precision past about
  x = 1e9: `struve(0.5, 1e10)` is 1e10 there, where the value is about 8e-6.
- As SciPy gives: a negative x is NaN unless v is whole, where Hᵥ(−x) = (−1)^{v+1} Hᵥ(x) and the
  same for L; at v = ∞ both are 0, and at v = −∞ H is NaN and L 0.
