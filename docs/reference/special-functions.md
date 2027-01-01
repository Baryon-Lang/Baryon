# Special functions

The `special` module holds SciPy's special functions with `scipy.special`'s names, written in
Baryon (roadmap 3.18, [decision 0054](../decisions/0054-scipy-module-names.md)). A program
moved from Python changes `from scipy.special import` to `from special import` and nothing else.

```python
from special import gamma, gammaln, psi


def main():
    print(gamma(5.0))       # 24.0, which is 4!
    print(gammaln(171.5))   # 709.1431630309283, where gamma itself is about 1e308
    print(psi(1.0))         # -0.5772156649015329, minus Euler's constant
```

Every function takes `f64` arguments and returns an `f64`, except `lambertw`, `kelvin` and the
overloads of a `complex128` argument: [`loggamma`](special-gamma-functions.md#the-gamma-family) and
[the Bessel functions](special-bessel-functions.md#bessel-functions-of-complex-argument).

Those of numbers that return a number, two thirds of them, also take arrays, element by element, as
SciPy's do (roadmap 3.18.13): `j1(x)`, `gammaln(x)`, or `jv(2, x)`, where numbers and arrays mix
and broadcast. Such a call joins the expression it stands in, so `(2.0 * j1(x) / x) ** 2` is one
loop with no array in between ([decision 0073](../decisions/0073-elementwise-functions.md)):

```python
from special import j1


def airy_pattern(x: Array[f64, 1]) -> Array[f64, 1]:
    """The brightness of a star's image through a round opening, 1 at the middle."""
    return (2.0 * j1(x) / x) ** 2
```

A function that returns several numbers, such as `airy`, `sici` or `ellipj`, or has an argument with
a default, such as `factorial`, `comb`, `zeta` or `spherical_jn`, takes one number at a time:
`Array([factorial(n) for n in counts])`.

Nothing here calls SciPy, Cephes or the C library's `tgamma`, `lgamma` or `erf`. Each function
is built from the series and recurrences below and the elementary functions `exp`, `log`,
`pow`, `sin` and `cos`. [Special functions](../guide/special-functions.md) in the guide shows
them in programs, tabulates the changes a program moving from SciPy needs, and times 20 of them
against SciPy on 10 million arguments each.

## Accuracy

Each function is tested against values computed with mpmath to 50 digits, at a few hundred
arguments spread over its range, about 32,500 in all
([the fixtures](../../crates/driver/tests/fixtures/special/README.md)).
The error is counted in units in the last place (ULP): the gap between adjacent `f64` values at
the true result. One ULP is a relative error of about 1.1e-16 to 2.2e-16. The tolerances hold
inside each function's stated range of orders and arguments, which
[Where the special functions are accurate](special-ranges.md) lists with what each gives
outside it.

| Function | Tested to | Worst seen | SciPy 1.18's worst at the same arguments |
| --- | --- | --- | --- |
| `gamma` | 8 ULP | 4 ULP | 4 ULP |
| `rgamma` | 8 ULP | 3 ULP | 0 from 171.62 up, where the true value is still above 1e-311 |
| `gammaln` | 8 ULP of the larger of the result and 1 | 1 ULP | 2 ULP |
| `loggamma` of a `complex128`, each part | 32 ULP of the larger of \|log Γ(z)\| and \|z ψ(z)\| | 21 ULP at `loggamma(0.899 + 0.349j)` | 58 ULP; 4 ULP at `loggamma(3+0j)`, which Baryon gives exactly |
| `psi` | 8 ULP of the larger of the result and 1 | 3 ULP | 13 ULP |
| `polygamma` | 8 ULP | 6 ULP | 5 ULP |
| `beta` | 8 ULP plus 2 for each unit of the result's logarithm | 202 ULP at `beta(176.6, 301.9)`, about 3e-138 | 5,120 ULP |
| `betaln` | 8 ULP of the larger of the result and 1 | 2 ULP | 1.8 million ULP at `betaln(0.297, 561253.8)` |
| `poch` | 8 ULP | 6 ULP | 72,818 ULP |
| `erf` | 8 ULP | 1 ULP | 1 ULP |
| `erfc` | 8 ULP | 3 ULP | 3 ULP, and 486 at 24.93; 0 from 26.64 up, where the true value is still above 1e-310 |
| `erfcx` | 8 ULP | 1 ULP | 443 ULP at −25.8 |
| `erfinv`, `erfcinv` | 8 ULP | 3 ULP | 3 ULP |
| `ndtr` | 8 ULP | 2 ULP | 0 from −37.68 down, where the true value is still above 1e-310 |
| `ndtri` | 8 ULP | 1 ULP | 2 ULP |
| `log_ndtr` | 8 ULP | 2 ULP | 52 ULP at 9.76 |
| `dawsn` | 8 ULP | 4 ULP | 10 ULP |
| `wofz`, each part | 16 ULP of \|w(z)\| | 15 ULP near Im z = 1 | 62 ULP |
| `j0`, `j1` | 16 ULP of the larger of the value and its envelope | 4 ULP | 4 ULP |
| `y0`, `y1` | 16 ULP of the larger of the value and its envelope | 5 ULP | 17 ULP; 35 million at `y1(6.8e7)` |
| `jn` | 16 ULP of the larger of the value and its envelope | 6 ULP | 152 ULP at `jn(30, 0.0013)` |
| `yn` | 32 ULP of the larger of the value and its envelope | 18 ULP at order 30 | 12 ULP |
| `i0`, `i1`, `i0e`, `i1e` | 16 ULP | 8 ULP | 8 ULP |
| `k0`, `k1`, `k0e`, `k1e` | 16 ULP | 4 ULP | 4 ULP |
| `kn` | 16 ULP | 7 ULP | 67 ULP at `kn(30, 3.8)` |
| `jv`, `yv`, `iv`, `kv`, `hankel1`, `hankel2` and their scaled forms of a `complex128`, each part | 16 ULP of the larger of \|f(z)\| and \|z f′(z)\| | 4 ULP | 21 ULP at `kv(-0.5, -3.87 - 0.48j)` |
| `gammainc`, `gammaincc` | 16 ULP for each unit of the result's logarithm, over `a` below 1 | 465 ULP at a result of 4e-146 | 1,441 ULP; 0 at `gammaincc(401.5, 1695.6)`, where the true value is 8.7e-314 |
| `gammaincinv`, `gammainccinv` | The same | 8 ULP | 109 ULP |
| `betainc`, `betaincc` | 32 ULP for each unit of the result's logarithm, over `a` below 1 | 372 ULP at a result of 1e-237 | 566 ULP for `betainc`; `betaincc` within 1 ULP |
| `betaincinv`, `betainccinv` | The same | 35 ULP at `a` = 0.012 | 1,303 ULP at `betaincinv(280.7, 0.67, 4.5e-144)` |
| `bdtr`, `bdtrc`, `nbdtr`, `nbdtrc` | 32 ULP for each unit of the result's logarithm | 1,189 ULP at a result of 3e-202 | 16,462 ULP at a result of 0.0037 |
| `bdtri`, `nbdtri` | The same | 4 ULP | 3e16 ULP: `bdtri(45, 852, 7.4e-22)` gives 0.9999999999999999 where the answer is 0.159 |
| `pdtr`, `pdtrc`, `chdtr`, `chdtrc`, `gdtr`, `gdtrc` | The same | 1,099 ULP at a result of 1e-297 | 6,633 ULP; 0 at `pdtr(510, 1902.5)`, where the true value is 1.7e-315 |
| `pdtri`, `chdtri` | The same | 9 ULP | 25 ULP |
| `fdtr`, `fdtrc`, `fdtri` | The same | 138 ULP at a result of 1e-35 | 298 ULP |
| `stdtr`, `stdtrit` | The same | 657 ULP at a result of 2e-116 | 320 ULP for `stdtrit`, 190 for `stdtr` |
| `kolmogorov`, `kolmogi` | The same | 395 ULP at a result of 3e-224 | 1 ULP |
| `smirnov`, `smirnovi` | The same | 179 ULP for `smirnovi` at p = 0.9977, where `d` depends on 1 − p | 1 ULP |
| `owens_t` | The same | 34 ULP at a result of 5e-24 | 1 ULP |
| `expit`, `log_expit`, `logit`, `xlogy`, `xlog1py`, `entr`, `rel_entr` | 8 ULP | 2 ULP | 1 ULP |
| `kl_div` | 8 ULP | 4 ULP | 8.8 billion ULP at `kl_div(0.6515198, 0.6515264)`, where x − y cancels |
| `binom`, `comb` | 8 ULP plus 3 for each unit of the result's logarithm | 1,025 ULP at a result of 2e-211 | No correct digit next to a pole of Γ(n − k + 1) past n − k = −170, 33% off at `binom(-151.5685010340399, 112.43149896596013)`; NaN at many arguments |
| `perm`, `factorial` | 8 ULP | 4 ULP | 7 ULP |
| `ellipk`, `ellipkm1`, `ellipe` | 8 ULP | 2 ULP | 2 ULP |
| `ellipkinc`, `ellipeinc` | 8 ULP | 4 ULP | 4 ULP |
| `elliprc`, `elliprd`, `elliprf`, `elliprg` | 8 ULP | 4 ULP | 7 ULP |
| `elliprj` | 8 ULP | 6 ULP | 116 ULP where `p` is far below the other arguments |
| `ellipj` | 16 ULP, of the larger of the value and 1 for sn, cn and dn | 10 ULP of the amplitude at m = 1 − 6e-13 | 13 billion ULP of sn at m = 1 − 4e-11 |
| `jv`, `yv`, `jvp`, `yvp`, `spherical_jn`, `spherical_yn` | 256 ULP, of the modulus √(J² + Y²) past the turning point x = \|v\| | 106 ULP at `yv(214.4, 22.6)` | 4,723 ULP at `jv(57.7, 845.8)` |
| `iv`, `ive`, `kv`, `kve`, `ivp`, `kvp`, `spherical_in`, `spherical_kn` | 256 ULP | 96 ULP at `kv(234.1, 60.6)` | 442 ULP; NaN for `ive` and `kve` from about 1e10 |
| `airy`, `airye` | 64 ULP, of the envelope √(Ai² + Bi²) or √(Ai′² + Bi′²) below 0 | 36 ULP at x = −11.9 | 394,000 ULP at `airy(-8408.2)`; NaN from x = 103.9 for Bi and past about 1e8 for all |
| `ber`, `bei`, `ker`, `kei`, `berp`, `beip`, `kerp`, `keip`, `kelvin` | 32 ULP of the size of the complex value each is a part of | 13 ULP | 4.4 million ULP at `ker(9.70)` |
| `struve`, `modstruve` | 128 ULP, of the larger of H and the modulus √(J² + Y²) past the turning point x = \|v\| | 57 ULP at `struve(-1.56, 26.3)` | 13,138 ULP at `modstruve(0.28, 13.6)` |
| `hyp0f1` | 16 ULP, of the largest of \|f\| and \|t ∂f/∂t\| for each argument t | 13 ULP at `hyp0f1(-8.88, -162.2)` | 2,469 ULP at `hyp0f1(0.40, -35.7)`; NaN at `hyp0f1(-237.8, -965.8)`, where the value is 60.1 |
| `hyp1f1` | 64 ULP, of the same | 55 ULP at `hyp1f1(0.00037, -123.7, -115.2)` | 3e43 at `hyp1f1(0.00033, -92.95, -213.5)`, where the value is 0.99 |
| `hyperu` | 512 ULP, of the same | 385 ULP at `hyperu(0.017, -146.0, 0.0019)` | 3e-256 at `hyperu(143.0, -27.0, 2.42)`, where the value is 3e-284; NaN at `hyperu(84.8, -14.7, 1.04)` |
| `hyp2f1` | 128 ULP, of the same | 68 ULP at `hyp2f1(-13.0, -0.381, 0.0145, 0.995)` | 1.6e22 ULP at `hyp2f1(-18.000000001, 19.0, 1.445, 0.970)`, 3.6 million where the value is 0.035 |
| `pbdv`, `pbvv`, with their derivatives | 32 ULP, of the largest of \|f\|, \|v ∂f/∂v\| and \|x ∂f/∂x\| | 10 ULP at the derivative of `pbdv(1.62, 3.31)` | 2.4e270 ULP at the derivative of `pbvv(4.0, -9.32)`, where the value is 151,288; NaN at `pbdv(54.4, -47.3)` |
| `mathieu_a`, `mathieu_b` | 16 ULP, of the larger of \|a\| and \|q ∂a/∂q\| | 1 ULP | 4e15 ULP at `mathieu_a(22, -265.6)`, 92.3 where the value is 569.5 |
| `mathieu_cem`, `mathieu_sem`, with their derivatives | 16 ULP, of the largest of \|f\|, \|q ∂f/∂q\|, \|x ∂f/∂x\| and the sum of the sizes of the Fourier terms | 7 ULP at the derivative of `mathieu_cem(1, 125.9, -175.8)` | 1.8e15 ULP at `mathieu_cem(22, -265.6, 90)`, −1.5e-5 where the value is −1.64 |
| `pbwa`, with its derivative | 32 ULP, of the largest of \|f\|, \|a ∂f/∂a\| and \|x ∂f/∂x\| | 0 ULP: every case rounds as mpmath's value does | 20,104 ULP at `pbwa(3.50, 2.55)`; NaN past \|x\| = 5 |
| `pro_cv`, `obl_cv`, `pro_cv_seq`, `obl_cv_seq` | 64 ULP, of the larger of \|λ\| and \|c ∂λ/∂c\| | 22 ULP at `pro_cv(3, 3, 164.7)` | 34 ULP at c above 0; for c below 0 the value at c = 0 |
| `pro_ang1`, `obl_ang1` and their `_cv` forms, with their derivatives | 16 ULP, of the largest of \|S\|, \|c ∂S/∂c\|, \|x ∂S/∂x\| and the sum of the sizes of the Legendre terms | 8 ULP at `obl_ang1(4, 16, 7.53, 0.950)` | 2.5e40 ULP at `pro_ang1(2, 22, 158.7, -0.103)`, −2.9e27 where the value is −26.0; a crash at c above 170 |
| `pro_rad1`, `pro_rad2`, `obl_rad1`, `obl_rad2` and their `_cv` forms, with their derivatives | 128 ULP, of the largest of \|R\|, \|c ∂R/∂c\|, \|x ∂R/∂x\|, the modulus of the two kinds, the sum of the sizes of the Bessel terms and \|R\| times the normalizing sum's cancellation | 54 ULP at the derivative of `obl_rad2(7, 8, 30.6, 0)` | 1.6e23 ULP at the derivative of `obl_rad2(3, 14, 3.39, 0.984)`, −5.9e14 where the value is 1.9e6 |
| `eval_legendre`, `eval_chebyt`, `eval_chebyu`, `eval_laguerre`, `eval_genlaguerre`, `eval_jacobi`, `eval_gegenbauer` | 8 ULP for each degree, of the largest value the recurrence passes through | 29 ULP for `eval_gegenbauer` at degree 85 | 439 ULP for `eval_jacobi` at degree 85 |
| `eval_hermite`, `eval_hermitenorm` | The same | 156 ULP at degree 78 | 698 ULP for `eval_hermite` at degree 75 |
| `lpmv` | 64 ULP of the largest value the recurrence passes through | 24 ULP | 154 ULP |
| `sph_harm_y` | 8 ULP for each degree, of the largest value the recurrence passes through | 191 ULP at degree 46 | 148 ULP at the same arguments |
| `roots_legendre`, `roots_chebyt`, `roots_chebyu`, `roots_hermite`, `roots_hermitenorm`, `roots_laguerre`, `roots_genlaguerre`, `roots_jacobi`, `roots_gegenbauer`: nodes | 16 ULP | 7 ULP | 39 ULP for `roots_jacobi` at 150 nodes |
| The same: weights | 32 ULP for each node of the rule | 2,890 ULP for `roots_gegenbauer` at 150 nodes | 1.2 million ULP at the same arguments |
| `lambertw` | 8 ULP of the size of W, for each part | 4 ULP | 2.8e11 ULP: on branch −1 at 7e-10 above −1/e, SciPy's value is off by 6e-5 |

Where a function crosses zero, no formula keeps all of its relative precision there: the
result is a small difference of two numbers near 1. Those functions are held to a precision of
8 ULP of 1 instead, the precision of the terms they are formed from. `beta` above 171 is the
exponential of `betaln`, so each ULP of the logarithm's absolute error becomes its size in
relative error; a logarithm of −316 costs about 200 ULP.

Huge arguments return at once. A function whose method steps a recurrence once per unit of an
argument gives NaN where that would take more than 2²⁴ steps: `hyp0f1`, `hyp1f1`, `hyp2f1` and
`hyperu` with a parameter, or `hyp1f1` with x − b, past about 1.7e7, and the Mathieu functions with
|q| past 2⁴⁶. SciPy gives NaN there too from about 1e12, and between the two it gives a value where
Baryon gives NaN. A series whose terms cannot start to fall within those steps, as `hyp1f1(50.0,
60.0, 1e9)`, gives NaN at once; from an x of 1e5 (1 + a²)(1 + b²) up `hyp1f1` has the limit, ±∞.
`jv`, `yv`, `iv`, `kv` and their scaled forms at an order past 2²⁴ come from expansions in powers
of 1/v, where SciPy gives NaN. An infinite or zero shape makes the inverse distribution functions
NaN, as in SciPy, except `chdtri` at the ends 0 and 1. `mathieu_even_coef` raises `ValueError`
where SciPy's count of coefficients would pass 2²⁴; SciPy tries to allocate them.

`jvp`, `yvp`, `ivp` and `kvp` give ±∞ or NaN where the derivative is within 2ⁿ of the largest
`f64` though it fits, since a term of their sum overflows first: from n = 180 at v = 1.5 and
x = 2.5, where the derivative is about 1e258, and from n = 140 at x = 0.5. SciPy gives the same.
Past n = 10,000 they give NaN. `sph_harm_y` and the `eval_*` family take one step per degree, 3.5
seconds at their largest, 1e9, and give NaN past it.
An order or parameter whose fraction an `f64` cannot hold, past 2⁵² or so, is the nearest `f64`,
and the result is that number's: `poch(0.5, -1e19)` is ∞, `struve(-1e19, -1.5)` −0.0 and
`lpmv(4611686018427387904, -3.0, 1.0)` 0.0.

## The functions, by page

| Page | What it covers |
| --- | --- |
| [Gamma, error and distribution functions](special-gamma-functions.md) | The gamma family, the error functions, incomplete gamma and beta functions, distribution functions |
| [Bessel, Airy, Kelvin and Struve functions](special-bessel-functions.md) | Bessel functions of whole and real order and of complex argument, Airy, Kelvin and Struve functions |
| [Hypergeometric and wave functions](special-wave-functions.md) | Hypergeometric, parabolic cylinder, Mathieu and spheroidal wave functions |
| [Where the special functions are accurate](special-ranges.md) | Each function's stated range of orders, degrees and arguments, and what it gives outside |
| [Helpers, integrals, elliptic functions and polynomials](special-integrals-and-polynomials.md) | Everyday helpers, exponential integrals, zeta, the dilogarithm, Lambert W, elliptic integrals and functions, orthogonal polynomials, Gauss quadrature |

## Files under `special`

`special` is one public file, `<std>/special.byn`, that re-exports each function from an internal
file of its family, as `from special_gamma import gamma as gamma`
([decision 0062](../decisions/0062-standard-library-reexports.md)). A program cannot import the
internal files, and a program's own `special_gamma.byn` is never hidden by them. This table is
for those working on the library. A panic inside a function names the file it is in.

| File | Holds |
| --- | --- |
| `special_common` | The whole-number tests `is_integer` and `is_odd`, `floor_count`, which rounds a count down, `sinpi` and `cospi`, an odd Hermite polynomial's first term at a tiny x, `scaled_pair`, which carries a recurrence's two neighbouring values under a power of 2, and the constants more than one family uses |
| `special_gamma` | `gamma`, `rgamma`, `gammasgn`, `gammaln`, `psi`, `digamma`, `polygamma` and `factorial`, which `polygamma` uses |
| `special_gamma_fitted` | The fitted polynomials and ratios `special_gamma` is made of: 1/Γ near 1 and 2, and log Γ and ψ up to 160 and 128 |
| `special_hurwitz` | The Hurwitz zeta function, which `polygamma`, `zetac` and `zeta(x, q)` sum |
| `special_beta` | `beta`, `betaln` and `poch` |
| `special_beta_large` | the incomplete beta function near its mean with both shapes from 100 up |
| `special_beta_tiny` | the inverse of the incomplete beta function with both shapes at most 3e-6 |
| `special_error` | `erf`, `erfc`, `erfcx`, `ndtr`, `log_ndtr` and `dawsn` |
| `special_faddeeva` | `wofz`, the Faddeeva function, which `Voigt1D` calls |
| `special_ndtri` | `ndtri`, `erfinv` and `erfcinv`, and the three rational functions they are made of |
| `special_bessel_jy` | `j0`, `j1`, `jn`, `y0`, `y1` and `yn` |
| `special_bessel_ik` | `i0`, `i1`, `i0e`, `i1e`, `k0`, `k1`, `k0e`, `k1e` and `kn` |
| `special_bessel_far` | `hankel_ik`, I and K far beyond the order, and `first_term`, `series_factor` and `second_overflows`, the series of J and I where Y and K overflow, with `leading_jy`, `leading_ik`, `small_slopes` and `first_slope`, the leading terms and the derivatives there |
| `special_bessel_k` | `bessel_k`, K of real order by itself, and the series, continued fraction and recurrence that `special_bessel_steed` takes K from too |
| `special_bessel_uniform` | `far_order_jy` and `far_order_ik`, J, Y, I and K at an order past 2²⁴ by Olver's and Debye's expansions |
| `special_bessel_steed` | `bessel_jy` and `bessel_ik`, the methods behind the functions of real order: Boost.Math's, after Temme and Steed, the power series and Hankel's expansions |
| `special_bessel_real` | `jv`, `yv`, `iv`, `kv`, `jve`, `yve`, `ive` and `kve`, and the overloads of a complex argument |
| `special_bessel_derivatives` | `jvp`, `yvp`, `ivp` and `kvp` |
| `special_bessel_complex` | I e^−w and K eʷ of a complex w in the right half plane, the method behind the complex Bessel functions |
| `special_bessel_hankel` | `hankel1`, `hankel2`, `hankel1e` and `hankel2e`, and the complex J, Y, I and K behind the overloads in `special_bessel_real` |
| `special_bessel_zeros` | `jn_zeros`, `yn_zeros`, `jnp_zeros` and `ynp_zeros` |
| `special_bessel_spherical` | `spherical_jn`, `spherical_yn`, `spherical_in` and `spherical_kn` |
| `special_airy` | `airy` and `airye` |
| `special_kelvin` | `kelvin`, `ber`, `bei`, `ker`, `kei`, `berp`, `beip`, `kerp` and `keip` |
| `special_struve` | `struve` and `modstruve` |
| `special_hyp0f1` | `hyp0f1` |
| `special_hyp1f1` | `hyp1f1` |
| `special_hyp1f1_falling` | `hyp1f1` for `a` above 0, `b` below 0 and x up to −b, where it falls as `a` grows |
| `special_hyp1f1_far` | `hyp1f1` at infinity and where one term of its expansion is all of it |
| `special_hyp1f1_poles` | What `hyp1f1` needs next to the poles of the gamma function |
| `special_hyperu` | `hyperu` |
| `special_hyp2f1` | `hyp2f1` |
| `special_hyp2f1_ends` | Where `hyp2f1`'s series ends and what it leaves out past a pole of c, its values at x = ±∞, a power times a value, the ratio of two near gamma functions, and the product of two such ratios' factors next to poles |
| `special_hyp2f1_recurrence` | `hyp2f1`'s polynomials by the recurrence between them, where every series loses its digits |
| `special_hyp2f1_series` | `hyp2f1`'s series in `f64` and in double-double, its parameters as exact sums, and quotients of gamma functions |
| `special_parabolic` | `pbdv`, `pbvv` and `pbwa` |
| `special_parabolic_orders` | `pbdv` and `pbvv` below order −170 and above 160, followed along x |
| `special_incomplete_fractions` | The continued fractions of the incomplete gamma and beta functions |
| `special_incomplete_gamma` | `gammainc`, `gammaincc`, `gammaincinv` and `gammainccinv` |
| `special_incomplete_beta` | `betainc`, `betaincc`, `betaincinv` and `betainccinv` |
| `special_distributions` | `bdtr`, `bdtrc`, `bdtri`, `nbdtr`, `nbdtrc`, `nbdtri`, `pdtr`, `pdtrc`, `pdtri`, `chdtr`, `chdtrc`, `chdtri`, `fdtr`, `fdtrc`, `fdtri`, `gdtr`, `gdtrc`, `stdtr` and `stdtrit` |
| `special_kolmogorov` | `kolmogorov`, `kolmogi`, `smirnov`, `smirnovi` and `owens_t` |
| `special_loggamma` | `loggamma`, of a real and of a complex argument |
| `special_helpers` | `expit`, `log_expit`, `logit`, `xlogy`, `xlog1py`, `entr`, `rel_entr`, `kl_div`, `comb`, `perm`, `logsumexp` and `softmax` |
| `special_binom` | `binom` |
| `special_exact` | The exact counts of `factorial`, `comb` and `perm` with `exact=True` |
| `special_integrals` | `exp1`, `expi`, `expn`, `sici`, `shichi` and `fresnel` |
| `special_integrals_fitted` | The fitted ratios of polynomials that `sici`, `shichi` and `fresnel` are made of |
| `special_zeta` | `zeta`, `zetac` and `spence` |
| `special_lambertw` | `lambertw` |
| `special_mathieu` | `mathieu_a`, `mathieu_b`, `mathieu_cem` and `mathieu_sem` |
| `special_mathieu_radial` | `mathieu_modcem1`, `mathieu_modcem2`, `mathieu_modsem1`, `mathieu_modsem2`, `mathieu_even_coef` and `mathieu_odd_coef` |
| `special_spheroidal` | `pro_cv`, `obl_cv`, `pro_cv_seq`, `obl_cv_seq`, `pro_ang1`, `obl_ang1`, `pro_ang1_cv` and `obl_ang1_cv` |
| `special_spheroidal_radial` | `pro_rad1`, `pro_rad2`, `obl_rad1`, `obl_rad2` and their `_cv` forms |
| `special_spheroidal_steps` | The spheroidal equation followed from point to point by Taylor series, which both of them use |
| `special_legendre` | `eval_legendre`, `lpmv` and `sph_harm_y` |
| `special_orthogonal` | `eval_chebyt`, `eval_chebyu`, `eval_hermite`, `eval_hermitenorm`, `eval_laguerre`, `eval_genlaguerre`, `eval_jacobi` and `eval_gegenbauer` |
| `special_carlson` | `elliprc`, `elliprd`, `elliprf` and `elliprg`, and `carlson_rc`, `carlson_rf`, `carlson_rd` and `carlson_rg`, the same integrals without the checks of their arguments |
| `special_carlson_third` | `elliprj` |
| `special_elliptic` | `ellipk`, `ellipkm1`, `ellipe`, `ellipkinc`, `ellipeinc` and `ellipj` |
| `special_quadrature` | `roots_legendre`, `roots_chebyt`, `roots_chebyu`, `roots_hermite`, `roots_hermitenorm`, `roots_laguerre`, `roots_genlaguerre`, `roots_jacobi` and `roots_gegenbauer` |

A new function goes in the file of its family, and a name of `special` gets its line in
`special.byn`. A family file kept under about 500 lines is split again by responsibility.

## Coming

The rest of `scipy.special` comes in the sub-rows of roadmap 3.18, Bessel functions of a complex
argument (3.18.6) among them. The hypergeometric functions and Carlson's integrals of complex
arguments are not built.
See [What works and what is coming](status.md).
