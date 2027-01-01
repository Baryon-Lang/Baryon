# Hypergeometric and wave functions

Functions of the [`special` module](special-functions.md): the hypergeometric functions, the
parabolic cylinder functions, the Mathieu functions and the spheroidal wave functions.
[What works and what is coming](status.md) says which parts the compiler builds into programs yet.

## Hypergeometric functions

| Function | Result | SciPy |
| --- | --- | --- |
| `hyp0f1(b, x)` | The confluent hypergeometric limit function ₀F₁(; b; x) = Σ xᵏ/((b)ₖ k!) | `scipy.special.hyp0f1` |
| `hyp1f1(a, b, x)` | Kummer's function M(a, b, x) = ₁F₁(a; b; x) = Σ (a)ₖ xᵏ/((b)ₖ k!) | `scipy.special.hyp1f1` |
| `hyperu(a, b, x)` | Tricomi's function U(a, b, x), the solution of Kummer's equation that behaves as x⁻ᵃ for large x | `scipy.special.hyperu` |
| `hyp2f1(a, b, c, x)` | Gauss's hypergeometric function F(a, b; c; x) = ₂F₁(a, b; c; x) = Σ (a)ₖ (b)ₖ xᵏ/((c)ₖ k!) | `scipy.special.hyp2f1` |

(b)ₖ = b (b + 1) ⋯ (b + k − 1) is the rising factorial. M and U solve Kummer's equation
x w″ + (b − x) w′ − a w = 0, which describes the hydrogen atom's radial wave functions, the
Coulomb wave functions and the quantum harmonic oscillator; ₀F₁ is a Bessel function in another
form. Gauss's F solves x(1 − x) w″ + (c − (a + b + 1)x) w′ − ab w = 0, and holds most of the
elementary functions and the orthogonal polynomials as special cases: log(1 + x) is
x F(1, 1; 2; −x). All four take real `f64` arguments; U needs x at least 0, and F is real only
up to x = 1, past which it is a polynomial or complex.

```python
from special import hyp0f1, hyp1f1, hyp2f1, hyperu


def main():
    print(hyp0f1(1.5, -2.25))       # 0.04704000268662247, sin(3)/3
    print(hyp1f1(1.0, 2.0, 1.0))    # 1.7182818284590455, e − 1
    print(hyperu(1.0, 1.0, 1.0))    # 0.5963473623231939, e E₁(1)
    print(hyp2f1(1.0, 1.0, 2.0, -3.0))  # 0.46209812037329684, log(4)/3
```

**How they work.** No one method holds over the whole plane of a, b and x, so each value takes
the first of several that keeps its digits:

- ₀F₁ is its series where the terms barely cancel, which is always for b and x above 0, and
  elsewhere the Bessel function it equals, Γ(b) (√x)^{1−b} I_{b−1}(2√x) above 0 and the same
  with J below (DLMF 10.39.9 and 10.16.9). The argument 2√|x| is carried as two `f64`s, and
  the part δ rounding would drop is put back along the Bessel function's slope: e^δ for I, and
  for J a turn, J cos δ + J′ sin δ, which keeps J's size where δ is not small.
- M is its series where the terms barely cancel; the same series in double-double arithmetic
  (`math.f64x2`) where they cancel by less than 10¹⁴; the asymptotic expansion for large |x|
  (DLMF 13.7.2), where the term it drops is below e⁻⁴⁰ of the one it keeps; and, for a below 0
  and x above 0, the recurrences: b is raised above x, a is taken down its recurrence, which is
  stable there, and b brought back down by its own (DLMF 13.3.1 and 13.3.2), which is stable
  down to the lower of a and −x. A negative x is sent to a positive one by Kummer's
  transformation M(a, b, x) = eˣ M(b − a, b, −x): at once for b above 0 and at least a, where
  the new series' terms are all positive, and otherwise where M's own series cancels. eˣ and M
  are each carried as an `f64` and a power of 2, since M can be past the `f64` range and eˣ 0
  where their product is neither: `hyp1f1(-5.5, -599.25, -1498.125)` is 9.8473437919688.
- For a lower parameter below 0, the terms of M and F shrink and then grow again once the
  parameter plus the term's number passes 0, past the first terms and even past the largest
  `f64`. Those late terms are summed under a power of 2, each to about 32 digits with the
  sum's roundings kept, and added to the `f64` or the double-double series; a sum past the
  range whose terms cancel by less than 10³ is ∞ with its sign.
- U is its asymptotic expansion for large x (DLMF 13.7.3); the polynomial it is for a whole a at
  most 0 (DLMF 13.2.7); for a at least 1, its integral 1/Γ(a) ∫₀^∞ t^{a−1} (1 + t)^{b−a−1}
  e^{−xt} dt (DLMF 13.4.4) by double-exponential quadrature centred on the integrand's peak, or,
  below x = 1e-8 with b from 1, where that peak is too far out for its nodes, by the trapezoidal
  rule in log t, exact there since the integrand falls fast at both ends; for a whole b, the
  series with a logarithm (DLMF 13.2.9); otherwise two of Kummer's M (DLMF 13.2.42); and last
  the same integral through x^{1−b} U(a − b + 1, 2 − b, x), or the recurrence in a run down from
  two values by quadrature.
- F is the series of whichever of four equal forms cancels least: F itself, Euler's (1 − x)^{c−a−b}
  F(c − a, c − b; c; x), and Pfaff's two in x/(x − 1) (DLMF 15.8.1), in `f64` or double-double. The
  first that barely cancels is taken; below 0 Pfaff's are tried first. Near x = 1, and far below 0
  through Pfaff's form, it is a series in 1 − x (DLMF 15.8.4), which has two parts that grow as 1/ε
  where c − a − b is ε from a whole number: there the parts are joined term by term, and at ε = 0
  the series with a logarithm (DLMF 15.8.10) takes over, whose four ψ are carried from term to term
  by ψ(y + 1) = ψ(y) + 1/y. Below −2 the series in 1/x (DLMF 15.8.2)
  goes first; from −2 to −1, where it would need up to thousands of terms, only when Pfaff's
  cancel too far. A polynomial is summed in x, 1 − x or 1/x, whichever cancels least. Each derived
  parameter, such as a − b + 1, is kept as an exact sum of two `f64`s, so a factor (a − b + 1 + k)
  near 0 keeps its digits.

**Accuracy.** A small change in a parameter can move these functions far, so each case is
measured against the largest of |f| and |t ∂f/∂t| for each argument t: the error that rounding
the arguments to `f64` alone would make, which no method can beat. The tests reach parameters
from −300 to 1,000 for ₀F₁, from −150 to 150 for M and U and from −20 to 20 for F, and
arguments to ±3e4.

| Function | Tested where | Worst | Cases SciPy misses by more than 64 ULP |
| --- | --- | --- | --- |
| `hyp0f1` | b from −300 | 13 ULP | 39 of 398, some by giving ∞ |
| `hyp1f1` | \|a\| up to 100, \|x\| up to 1,000 | 55 ULP | 37 of 1,204 |
| `hyperu` | a from −35 | 385 ULP | 194 of 803, some by giving ∞ |
| `hyp2f1` | \|a\|, \|b\|, \|c\| up to 20 | 103 ULP | 143 of 1,243 |

U's worst cases, from 64 to 385 ULP, are at b below about −30 with |a| below 1, where the series
it is summed from cancel by up to 64 times. Outside the tested ranges these can lose digits:

- ₀F₁ overflows to ∞ for b below about −300 where x is large, since I_{b−1} does. Below
  x = −1e36 it keeps its size but loses digits as δ²/2√|x|, where δ, the rounding of 2√|x|,
  passes 1: 7e-13 at −1e40, and no digits from about −1e64.
- M misses 64 ULP by 2 to 8 times for a from 10⁶ to 1.7 × 10⁷ with b near ½ and x near −1:
  `hyp1f1(1000000.5, 0.5, -1.5)` is 6.7e-11 off. Larger parameters are on the roadmap
  (3.18.18).
- M loses digits where |a| is above 100 and x is below about −380, and can give NaN for x
  below −1,000. For b within 0.01 of 0 and x below −30 it can be off by about 1,000 ULP.
- M for a below 0, x above 0 and b below both a and −x is NaN where its series cancels by
  10¹⁴ or more and the expansion does not hold: the recurrence in b loses every digit there.
- U with a below −35 and x below 1, or beside one of its zeros, is off by up to 5e-12 of its
  value, since Kummer's two M, each a little off, cancel in part.
- F holds over most of the range to |a|, |b|, |c| of 50, but where all its forms cancel there,
  usually with c − a − b or b − a near a whole number, it can lose its digits or give NaN: 10 of
  1,200 trial cases, half with parameters to 50 and half to 10, did, all with a parameter above
  25. SciPy misses 149 of the same cases.

### At the ends

- ₀F₁: a b of 0 or a negative whole number is a pole, NaN as SciPy gives; an infinite b gives 1.
  At x = ∞ the value is ∞ with the sign of Γ(b), and at x = −∞, where the function oscillates
  as |x|^{1/4 − b/2}, 0 for b above ½ and NaN otherwise, where SciPy gives NaN. Where the value
  overflows this gives ∞, where SciPy gives 0: `hyp0f1(1.0, 1e6)`.
- M: a b of 0 or a negative whole number is ∞, as SciPy gives, unless a is a negative whole
  number no further from 0, where the series is a polynomial that stops first. An infinite b
  gives 1 and an infinite a NaN. At x = ±∞ this gives the limit, ∞ or 0 with its sign, where
  SciPy gives NaN or, for `hyp1f1(2.0, 3.0, inf)`, does not return. Where the value is past the
  `f64` range it gives ∞ with its sign: `hyp1f1(2.95, -700.3, 1126.0)` is −∞, for −3.1e945.
- U: a negative x, or an infinite a or b, is NaN, as SciPy gives. At x = 0, Γ(1 − b)/Γ(a − b + 1)
  for b below 1 and ∞ from 1 up, as SciPy gives, except for a whole a at most 0, where U is a
  polynomial and this gives its value: `hyperu(-2.0, 3.0, 0.0)` is 12, where SciPy gives ∞. At
  x = ∞ this gives the limit, 0 for a above 0 and ∞ below, where SciPy gives NaN.
- F: past x = 1 this gives the value where F is real, as SciPy gives: where a or b is a whole
  number at most 0, a polynomial, and where c − a or c − b is one and c − a − b is whole, as
  `hyp2f1(1.0, -3.5, -3.5, 1.5)`, which is 1/(1 − x), −2. Elsewhere F is complex there, and this
  gives NaN where SciPy gives ±∞. At x = 1 it is Γ(c)Γ(c − a − b)/(Γ(c − a)Γ(c − b)) for
  c − a − b above 0 and ∞
  otherwise, as SciPy gives. A c of 0 or a negative whole number is ∞ unless a or b ends the
  series first, as SciPy gives. An infinite c gives 1, and an infinite a or b NaN. At x = ±∞ a
  polynomial gives ∞ with the sign of its last term, and F gives 0 at −∞ for a and b above 0,
  where SciPy gives NaN. Where F is exactly 0, as `hyp2f1(-0.5, 1.5, 0.5, 0.5)`, it is 0.0.

## Parabolic cylinder functions

| Function | Result | SciPy |
| --- | --- | --- |
| `pbdv(v, x)` | Weber's function D_v(x) and its derivative D_v′(x), as a tuple | `scipy.special.pbdv` |
| `pbvv(v, x)` | The second solution V_v(x), V(a, x) of DLMF 12.2 with a = −v − ½, and its derivative V_v′(x), as a tuple | `scipy.special.pbvv` |
| `pbwa(a, x)` | W(a, x) of DLMF 12.14, a solution of w″ + (x²/4 − a) w = 0, and its derivative W′(a, x), as a tuple, for \|a\| up to 5 and \|x\| up to 10 | `scipy.special.pbwa` |

Both solve w″ − (x²/4 + a) w = 0, the equation of the quantum harmonic oscillator and of
waves near a parabolic boundary. D_v decays as x grows and V_v grows; at a whole v = n,
D_n(x) is e^(−x²/4) Heₙ(x), the oscillator's n-th state. W(a, x) solves the equation with the
sign of x²/4 turned, w″ + (x²/4 − a) w = 0, which describes a wave meeting a parabolic barrier
of height a: it oscillates where x²/4 is above a and grows or decays where it is below. Each
tuple holds the value first and the derivative second, in SciPy's order.

```python
from special import pbdv, pbvv, pbwa


def main():
    d, slope = pbdv(1.0, 2.0)
    print(d)                    # 0.7357588823428847, 2/e
    print(slope)                # -0.36787944117144233, −1/e
    print(pbvv(0.5, 1.0)[0])    # 0.22003508652565454
    print(pbwa(1.0, 0.5)[0])    # 0.4679105355315861
```

**How they work.** From x of 0 up, D_v(x) is 2^(v/2) e^(−x²/4) U(−v/2, ½, x²/2), Tricomi's
function of `hyperu` (DLMF 12.7.14). For a whole v = n from 0 up and x to 75 it is
e^(−x²/4) Heₙ(x) instead, with the Hermite polynomial from its recurrence
Heₖ₊₁ = x Heₖ − k Heₖ₋₁, since past the turning point `hyperu` loses digits there from n of
about 130. V_v(x) is V(a, 0) u₁ + V′(a, 0) u₂ (DLMF 12.4.2), with
u₁ and u₂ the even and odd solutions in `hyp1f1` (DLMF 12.7.12 and 12.7.13). Past x = 37, where
e^(x²/2) in u₁ and u₂ overflows, V_v is its asymptotic expansion (DLMF 12.9.2), and so it is
nearer 0 where the ₁F₁ in u₁ and u₂ pass the largest `f64` beside a tiny Gaussian, as for v
below about −19 with x from 33. Below 0 both
come from the same two at |x| (DLMF 12.2.15 and 12.2.18), with Γ's reflection formula folded
in so that no pole is reached at a whole v: D_v(−x) = cos(πv) D_v(x) + π/Γ(−v) V_v(x) and
V_v(−x) = −sin(πv)/Γ(1 + v) D_v(x) − cos(πv) V_v(x). The derivatives come from the
recurrences D_v′ = x/2 D_v − D_{v+1} and V_v′ = V_{v−1} − x/2 V_v (DLMF 12.8.3 and 12.8.9).
For v within 0.01 of 0, v + 1 rounds v away and D_{v+1} holds terms in proportion to v, so
D_v′ is v D_{v−1} − x/2 D_v there (DLMF 12.8.2), which has v as a factor.

Below order −170 and above 160, to ±10,000, where `hyperu` and the ₁F₁ lose their digits, the
equation w″ = (x²/4 + a) w with a = −v − ½ is followed along x by short Taylor series, a step for
each radian of the phase: V_v outward from its values at 0, and D_v inward from far out, where any
start falls onto it, to 0, whose value gives the factor. A call takes 0.1 ms at order 400 and
2 ms at 10,000.

e^(−x²/4) is taken with x² carried as two `f64`s, so that it is rounded once. Past x of about
54, where it underflows alone, it is applied in steps of e^(−600), so D_v keeps a value as small
as 10⁻³⁰⁰.

W(a, ±x) is 2^(−3/4) (√(G₁/G₃) y₁(x) ∓ √(2G₃/G₁) y₂(x)) (DLMF 12.14.4 to 12.14.9), with y₁
and y₂ the even and odd solutions of its power series and G₁ = |Γ(¼ + ia/2)|,
G₃ = |Γ(¾ + ia/2)|. Where a and x are both above 0, W can be 10¹⁵ times smaller than the two
parts, so the series and the Γ ratio are carried in `f64x2`, about 30 digits, and the parts
are subtracted there. The Γ ratio moves both Γ up by 24 and uses the expansion of
log Γ(u + ½) − log Γ(u) in odd powers of 1/u, whose coefficients come from Bernoulli
polynomials. That costs about 8 µs a call, three times SciPy's.

**Accuracy.** As for the hypergeometric functions, each case is measured against the largest of
|f|, |v ∂f/∂v| and |x ∂f/∂x|, the error that rounding v and x alone would make. The tests reach
orders and arguments from −60 to 60. The worst is 10 ULP. SciPy misses 289 of the 1,750 cases
by more than 64 ULP, some by 10²⁷⁰ times the value or by giving NaN. Sweeps against 300-digit
values reach orders from −170 to 160 with |x| up to 100 by the same measure. Outside that range
of orders 1,500 random values to order 10,000 were compared with Arb: each is within a tenth of
what one rounding of v and x moves it by, and past order 10,000 both give NaN at a finite x. SciPy
loses more there: in a sample of 600 values with |x| up to 45, 224 are more than 1e-8 off or not
finite. Inside the range of −170 to 160
two derivatives are current limits. The one from `pbdv` within about 1e-9 of a whole
order can be about 1e-8 off, since D_{v+1} cancels against x/2 D_v there: `pbdv(3.9999999967,
-8.19)` is 3.8e-8 off. The one from `pbvv` within a factor of about 1.6 of the largest `f64`
can be ∞ where it still fits, as `pbvv(53.0, -60.9)`, −∞ for −1.03e308. `pbwa` rounds
as mpmath does at all 600 of its cases, a from −5 to 5 and x from −10 to 10. SciPy gives NaN
past |x| = 5, and within it misses 58 of 390 cases by more than 64 ULP, by 20,104 ULP at worst,
where it keeps 11 digits of the value.

### At the ends

- At x = ∞, D_v and its derivative are 0 and V_v and its derivative ∞. At x = −∞, D_v is ∞
  with the sign of 1/Γ(−v), or 0 at a whole v from 0 up, and V_v is ∞ with the sign of
  −cos(πv), or 0 where v is a half-odd number; each derivative has the opposite sign. SciPy
  gives NaN at both ends.
- A NaN or an infinite v gives NaN in both places, as SciPy gives, and so does an order past
  10,000 in size at a finite x (see Accuracy).
- `pbwa` gives NaN for |a| above 5 or |x| above 10, its domain, where SciPy gives NaN past 5
  for both. Past |x| = 10 its power series would need more than 30 digits; the asymptotic
  expansions that would take over are not built.
- Where the value passes the largest `f64` it is ∞, and where it falls below the smallest it is
  0: `pbdv(1.0, 100.0)` is 0, the value being 2e-1084.

## Mathieu functions

| Function | Result | SciPy |
| --- | --- | --- |
| `mathieu_a(m, q)` | The characteristic value a_m(q) of the even function ce_m, for a whole m from 0 up | `scipy.special.mathieu_a` |
| `mathieu_b(m, q)` | The characteristic value b_m(q) of the odd function se_m, for a whole m from 1 up | `scipy.special.mathieu_b` |
| `mathieu_cem(m, q, x)` | ce_m(x, q) and its derivative, as a tuple, with x in degrees | `scipy.special.mathieu_cem` |
| `mathieu_sem(m, q, x)` | se_m(x, q) and its derivative, as a tuple, with x in degrees | `scipy.special.mathieu_sem` |

Mathieu's equation y″ + (a − 2q cos 2x) y = 0 (DLMF 28.2) describes waves in an elliptic
membrane or waveguide, a pendulum whose pivot is shaken, and the motion of an ion in a Paul
trap. Its solutions of period π or 2π exist only for the characteristic values of a, one for
each order m: a_m(q) for the even solution ce_m and b_m(q) for the odd solution se_m. At q = 0
they are cos mx and sin mx, and a_m and b_m are m². The angle x is in degrees and the
derivative per radian, as SciPy has them.

```python
from special import mathieu_a, mathieu_cem


def main():
    print(mathieu_a(2.0, 1.5))    # 4.746779468115387
    value, slope = mathieu_cem(2.0, 1.5, 30.0)
    print(value)                  # 0.7944735999023059
    print(slope)                  # -1.1494447465718143
```

**How they work.** ce_m and se_m are Fourier series in cos kx or sin kx, with k running over the
even or the odd numbers as m does. Their coefficients satisfy a three-term recurrence (DLMF
28.4.5 to 28.4.8), so a characteristic value is an eigenvalue of a symmetric tridiagonal matrix,
one matrix for each parity of m and kind, and the coefficients are its eigenvector. Bisection
on the count of eigenvalues below a point finds the eigenvalue of rank m to within ¼, and
Rayleigh quotient iteration finishes it. A twisted factorization of the matrix less the value
gives the coefficients, as LAPACK's MRRR does, each step dividing by a pivot that is not small.
They are scaled as SciPy scales them, so that the square of each function integrates to π over a
period.

The sign follows DLMF 28.2.29: ce_m(0) and se_m′(0) are above 0. For q above 0 the functions
gather about x = 90° and are exponentially small at 0, so a sum for ce_m(0) cancels to nothing.
There the sign is set at 90° instead, where the sum is largest and the count of zeros between
0° and 90° fixes it for every q.

**Accuracy.** mpmath has no Mathieu functions, so the reference values are the same eigenvalues
and eigenvectors found at 60 digits (the script is in the fixtures' README). The characteristic
values are measured against the larger of |a| and |q ∂a/∂q|, and the functions against the
largest of |f|, |q ∂f/∂q|, |x ∂f/∂x| and the sum of the sizes of their Fourier terms. Where a
function is exponentially small, away from where it gathers, those terms cancel, and the
function keeps the precision of the largest. The tests reach orders to 40 and q from −1,000 to
1,000. The worst error is 1 ULP for the characteristic values and 7 for the functions. SciPy
misses 34 of the 1,254 cases by more than 64 ULP, and gives `mathieu_a(22, -265.6)` as 92.3
where it is 569.5. A call costs about 7 µs, against SciPy's 1 µs, most of it in the bisection.

### Radial functions and coefficients

| Function | Result | SciPy |
| --- | --- | --- |
| `mathieu_modcem1(m, q, z)` | The even radial function of the first kind, Mc⁽¹⁾_m(z, q), and its derivative in z, as a tuple | `scipy.special.mathieu_modcem1` |
| `mathieu_modcem2(m, q, z)` | The even radial function of the second kind, Mc⁽²⁾_m(z, q), and its derivative | `scipy.special.mathieu_modcem2` |
| `mathieu_modsem1(m, q, z)` | The odd radial function of the first kind, Ms⁽¹⁾_m(z, q), and its derivative | `scipy.special.mathieu_modsem1` |
| `mathieu_modsem2(m, q, z)` | The odd radial function of the second kind, Ms⁽²⁾_m(z, q), and its derivative | `scipy.special.mathieu_modsem2` |
| `mathieu_even_coef(m, q)` | The Fourier coefficients of ce_m, A₀, A₂, … or A₁, A₃, …, as an `Array[f64, 1]` as long as SciPy's | `scipy.special.mathieu_even_coef` |
| `mathieu_odd_coef(m, q)` | The Fourier coefficients of se_m, B₂, B₄, … or B₁, B₃, … | `scipy.special.mathieu_odd_coef` |

The radial functions solve the modified equation w″ − (a − 2q cosh 2z) w = 0 (DLMF 28.20),
which Mathieu's equation becomes at x = iz, with the same characteristic value. In an elliptic
membrane they carry the wave from the centre outward, as the angular functions carry it around:
Mc⁽¹⁾ and Ms⁽¹⁾ are regular at the focal line z = 0, like the Bessel function J, and Mc⁽²⁾ and
Ms⁽²⁾ are the second solutions, like Y. They are given for q above 0 only, as SciPy gives them.

```python
from special import mathieu_even_coef, mathieu_modcem1


def main() -> Raises[None, ValueError]:
    value, slope = mathieu_modcem1(2.0, 1.5, 0.7)
    print(value)                             # 0.5011385205497332
    print(mathieu_even_coef(2.0, 1.5)[1])    # 0.9061913477138984
```

**How they work.** Each radial function is a sum, over the angular function's Fourier
coefficients, of products of Bessel functions of h e^(−z) and h e^z, with h = √q (DLMF 28.24.1
to 28.24.4). The products are centred on the largest coefficient, as DLMF advises, so that
the terms do not cancel there. J comes from `jn` at each order and Y from the upward
recurrence, which is stable for Y. The coefficient functions return the same coefficients
`mathieu_cem` and `mathieu_sem` sum, as many as SciPy returns.

**Accuracy.** The reference values are the same sums at 60 digits, over the 60-digit
coefficients, with mpmath's Bessel functions. Each is measured against the largest of |f|,
|q ∂f/∂q|, |z ∂f/∂z| and the sum of the sizes of its Bessel products, and a coefficient against
the largest coefficient. The tests reach orders to 12, q from 0.001 to 200 and z from −1 to 3.
The worst error is 16 ULP, for `mathieu_modsem1` near z = 0, where the rounding of h e^(∓z)
moves the two products of each term apart; the coefficients are within 3 ULP. SciPy misses 124
of the 894 cases by more than 64 ULP, and gives `mathieu_modsem1(10, 0.00135, 0.362)` as
−1.4e-10 where it is 4.5e-23. A call costs about 15 µs, against SciPy's 5 µs.

### At the ends

- An order that is not a whole number, or below 0 for `mathieu_a`, `mathieu_cem` and the
  `modcem` functions or below 1 for the others, gives NaN, as SciPy gives. So do a NaN argument
  and an infinite x.
- The radial functions give NaN for q at most 0, as SciPy gives. For z below 0 the first kind
  follows its parity, Mc⁽¹⁾ even and Ms⁽¹⁾ odd, and the second kind is the same series, as in
  SciPy.
- `mathieu_even_coef` and `mathieu_odd_coef` raise `ValueError` for an order their kind does
  not allow and for q below 0, as SciPy does.

## Spheroidal wave functions

| Function | Result | SciPy |
| --- | --- | --- |
| `pro_cv(m, n, c)` | The prolate characteristic value λ_mn(c), for whole m and n with 0 ≤ m ≤ n | `scipy.special.pro_cv` |
| `obl_cv(m, n, c)` | The oblate characteristic value λ_mn(c) | `scipy.special.obl_cv` |
| `pro_cv_seq(m, n, c)` | λ_mm(c), λ_m(m+1)(c), …, λ_mn(c), as an `Array[f64, 1]` | `scipy.special.pro_cv_seq` |
| `obl_cv_seq(m, n, c)` | The oblate λ_mm(c), …, λ_mn(c) | `scipy.special.obl_cv_seq` |
| `pro_ang1(m, n, c, x)` | The prolate angular function S_mn(c, x) and its derivative in x, as a tuple, for −1 < x < 1 | `scipy.special.pro_ang1` |
| `obl_ang1(m, n, c, x)` | The oblate angular function and its derivative | `scipy.special.obl_ang1` |
| `pro_ang1_cv(m, n, c, cv, x)` | `pro_ang1` with the characteristic value given, so that it is not found again for each x | `scipy.special.pro_ang1_cv` |
| `obl_ang1_cv(m, n, c, cv, x)` | `obl_ang1` with the characteristic value given | `scipy.special.obl_ang1_cv` |
| `pro_rad1(m, n, c, x)` | The prolate radial function of the first kind R⁽¹⁾_mn(c, x) and its derivative in x, for x > 1 and c > 0 | `scipy.special.pro_rad1` |
| `pro_rad2(m, n, c, x)` | The prolate radial function of the second kind R⁽²⁾_mn(c, x) and its derivative | `scipy.special.pro_rad2` |
| `obl_rad1(m, n, c, x)` | The oblate radial function of the first kind and its derivative, for x ≥ 0 and c > 0 | `scipy.special.obl_rad1` |
| `obl_rad2(m, n, c, x)` | The oblate radial function of the second kind and its derivative | `scipy.special.obl_rad2` |
| `pro_rad1_cv`, `pro_rad2_cv`, `obl_rad1_cv`, `obl_rad2_cv` `(m, n, c, cv, x)` | The radial functions with the characteristic value given | `scipy.special.pro_rad1_cv` and the rest |

The wave equation separates in prolate spheroidal coordinates, which fit a cigar, an elongated
nucleus or a pair of charges, and in oblate ones, which fit a disc or a flattened planet. The
angular part is the spheroidal wave equation ((1 − x²) w′)′ + (λ − γ²x² − m²/(1 − x²)) w = 0
(DLMF 30.2.1), with γ² = c² for prolate spheroids and −c² for oblate ones, and c half the focal
distance times the wavenumber. Its solutions finite at x = ±1 exist only for the characteristic
values λ_mn(c), one for each whole n ≥ m. At c = 0 they are the associated Legendre functions
P^m_n(x) and λ is n(n + 1). As in SciPy, P^m_n has no Condon–Shortley phase (−1)^m, so it is
`lpmv(m, n, x)` times (−1)^m.

```python
from special import obl_cv, pro_ang1, pro_cv


def main():
    print(pro_cv(1.0, 2.0, 2.5))    # 8.53103224320361
    print(obl_cv(1.0, 2.0, 2.5))    # 3.1669885590311315
    value, slope = pro_ang1(1.0, 2.0, 2.5, 0.3)
    print(value)                    # 0.8264370864845382
    print(slope)                    # 2.2715029151580763
```

**How they work.** Each angular function is a series Σ d_r P^m_{m+r}(x), with r running over
the even or the odd numbers as n − m does, and its coefficients satisfy a three-term recurrence
(DLMF 30.8, Flammer's 3.1.4). Scaled, the recurrence is a symmetric tridiagonal matrix, and the
characteristic value is its eigenvalue of rank (n − m)/2 among those of the same parity, found
as the Mathieu values are: bisection to within ¼, Rayleigh quotient iteration, and a twisted
factorization for the coefficients. The functions are scaled as Flammer scales them, and SciPy
after him: S_mn(c, 0) = P^m_n(0) when n − m is even and S′_mn(c, 0) = P^m_n′(0) when it is
odd.

That scaling needs the series at 0, and for oblate functions at large c the series cancels
there: they gather near x = ±1 and are exponentially small at 0, so the sum loses a factor of
10¹⁸ at c = 60. Baryon finds the scale instead at a point x₀ where the Legendre series does not
cancel, and carries it back to 0 with the power series of the solution about 0, which grows
from 0 to x₀ without cancelling. SciPy sums at 0.

An oblate function at a large c is exponentially smaller near x = 0 than near ±1, and a prolate
one the other way, so the Legendre series cancels there too. Where its terms add to more than 16
times its sum the value comes from the power series about 0, or for a prolate function near ±1 from
the equation followed inward from x = 1. SciPy gives 7e20 for
`obl_ang1(3, 6, 86.77322082981846, -0.41821850923327375)`, whose value is 1.2e15.

**Accuracy.** mpmath has no spheroidal functions, so the reference values are the same
eigenvalues and coefficients found at 60 digits, with the precision raised wherever the sum at 0
cancels, scaled by that sum (the script is in the fixtures' README). The characteristic values
are measured against the larger of |λ| and |c ∂λ/∂c|, and the functions against the largest of
|S|, |c ∂S/∂c|, |x ∂S/∂x| and the sum of the sizes of their Legendre terms. The tests reach
orders to 30, n − m to 40, c to 250 and x near ±1. The worst error is 8 ULP for the functions
and 22 for the characteristic values: λ is an eigenvalue of a matrix with entries as large as
c²/2, and for prolate c above about 100, where λ is near c(2(n − m) + 1), about c²/(2λ)
ULP are lost, in SciPy as here. Of the 930 cases, SciPy misses 384 by more than 64 ULP: 156
because it takes a c below 0 as 0, 154 angular functions, some by 10⁴⁰ times, and 74 at c
above 170, where it crashes the program. A call costs about 5 µs, against SciPy's 10 µs.

### At the ends

- An m or n that is not a whole number, an m below 0, an n below m, or an n more than 198
  above m gives NaN, as SciPy gives. So does a c that is not finite, and an x outside
  −1 < x < 1.
- λ depends on c², so a c below 0 gives what |c| gives. SciPy takes such a c as 0 and gives
  the Legendre function.
- `pro_cv_seq` and `obl_cv_seq` give an empty array for n below m and raise `ValueError` when
  m or n is not a whole number, m is below 0, n − m is above 199 or c is not finite. SciPy gives
  values for an m below 0, which no function has, and nothing at all for a c that is NaN.
- The `_cv` forms take the characteristic value as given. For any value other than the one
  `pro_cv` or `obl_cv` returns, the result belongs to no solution and differs from SciPy's.
- The tests reach c = 250. For larger c the oblate scale is found nearer and nearer x = ±1,
  and the error it is expected to leave grows; where that passes 10⁴ ULP, from c of about 300
  for n − m near 20 and about 720 for small n − m, the oblate angular functions give NaN.
  There the functions near ±1 approach the largest `f64` in any case: 3e425 at
  `obl_ang1(1, 3, 1000, 0.999)`. The prolate functions are scaled at 0 for every c.

### Radial functions

The radial part of the same separation is the radial spheroidal equation, with ξ the radial
coordinate: ξ > 1 for prolate spheroids, where ((ξ² − 1) R′)′ − (λ − c²ξ² + m²/(ξ² − 1)) R = 0,
and ξ ≥ 0 for oblate ones, where ((ξ² + 1) R′)′ − (λ − c²ξ² − m²/(ξ² + 1)) R = 0. λ is the same
characteristic value. The first kind R⁽¹⁾ is the solution that behaves like the spherical Bessel
function j_n(cξ) far out, and the second kind R⁽²⁾ the one that behaves like y_n(cξ), so that
R⁽¹⁾ + i R⁽²⁾ is an outgoing wave, the one a scattering problem matches at the surface ξ = ξ₀.

```python
from special import obl_rad2, pro_rad1


def main():
    value, slope = pro_rad1(1.0, 2.0, 2.5, 1.5)
    print(value)    # 0.31149518137922233
    print(slope)    # 0.07075345545840264
    value, slope = obl_rad2(1.0, 2.0, 2.5, 0.5)
    print(value)    # -0.5863137687362597
    print(slope)    # 0.859163447108363
```

**How they work.** The textbook form is a series of spherical Bessel functions over the angular
coefficients d_r, divided by the sum Σ d_r (r + 2m)!/r! (DLMF 30.11.3). For prolate spheroids
that sum cancels by about e^c, so that no digit is left past c = 40. Baryon follows the equation
instead. The first kind is known up to a factor at its inner end: for prolate spheroids
(ξ² − 1)^(m/2) times a power series in ξ − 1, for oblate ones even or odd in ξ. Taylor steps, each
at most half the distance to the nearest singular point (ξ = ±1, or ±i for oblate spheroids) and
three radians of the phase, carry it outward. Far out both kinds have one amplitude and one phase,
series in 1/ξ²: they give the first kind its factor and the second its value, which is then
carried inward. In those directions neither falls against the other, so rounding does not grow.
The module documentation of `special_spheroidal_radial` has the formulas. A call takes about
20 µs.

**Accuracy.** The reference values are the same series and steps at 60 digits (the script is in
the fixtures' README). Each case is measured against the largest of |R|, |c ∂R/∂c|, |ξ ∂R/∂ξ|,
the modulus √(R⁽¹⁾² + R⁽²⁾²) the two kinds oscillate under, the sum of the sizes of the Bessel
terms, and |R| times the cancellation of the normalizing sum. The tests reach orders to 22, c
from 0.01 to 50, prolate ξ from 1 + 10⁻⁶ and oblate ξ from 0, both to 30.

Every case is within 128 ULP. Past those arguments, 500 random values with orders to 120 and c to
400 agree with Arb to 3e-12, and 2,600 pairs of both kinds with orders to 150 and c to 2,000 meet
the Wronskian R⁽¹⁾ R⁽²⁾′ − R⁽¹⁾′ R⁽²⁾ = 1/(c(ξ² ∓ 1)) to 1e-13. Of the
604 cases with values, SciPy misses 150 by more than 128
ULP: 122 for `obl_rad2`, 24 for `pro_rad2` and 4 for `obl_rad1`. Its second kinds near the spheroid
are often wrong in the leading digit: `obl_rad2(1, 2, 2.5, 0.5)` is −0.249 against −0.586, and
`pro_rad2(1, 2, 2.5, 1.05)` is −1.545 against −1.597.

### At the ends of the radial functions

- The m, n and characteristic value are checked as for the angular functions. A c that is not
  above 0, or not finite, gives NaN. So does a prolate ξ at most 1 or an
  oblate ξ below 0.
- At ξ = ∞ both kinds and their derivatives are 0.
- A second kind past the largest `f64`, as next to ξ = 1 or at a small c, is ±∞.
