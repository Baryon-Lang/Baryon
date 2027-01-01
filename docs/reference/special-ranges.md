# Where the special functions are accurate

Each function of the `special` module has a stated range of orders, degrees, parameters and
arguments. Inside it, the function meets the tolerance in the
[accuracy table](special-functions.md#accuracy): a value outside that tolerance there is a bug.
Outside it, the function still returns, never hangs or crashes, and gives one of three things:
the value to the looser precision the last column states, the limit the column names (0 where the
value has underflowed, ±∞ where it has overflowed or at a pole), or NaN.

Every tolerance holds beyond the rounding of the arguments. Where a change of 1 ULP in an
argument moves the true value by more than the tolerance, as for a Bessel function at an order
of 3,000 or a polynomial of degree 2,000 next to x = ±1, the result is within that change: an
argument carries no more digits than an `f64` holds, so no implementation can do better.

A range is where the tests and the pre-release sweeps against mpmath found every value right, not
a proof. The sweeps drew arguments at random over each range, a few hundred to a few thousand a
function, and also tried the ends: ±∞, NaN, ±1e300, the subnormal numbers and the largest `int`.
A build test, `crates/driver/tests/build/special_ranges.rs` with its two neighbours, checks both
ends of every range at the promised tolerance on every change, so a change that narrows one fails
CI. Work to widen a range is planned on the roadmap, one row for each family below.

The ranges hold for every argument whose value fits an `f64`. Where the true value is past the
largest `f64`, about 1.8e308, the result is ±∞ with the value's sign, and where it is below the
smallest, about 5e-324, it is 0, unless the last column says otherwise. Where a range gives
"any", every finite argument is inside it.

## Gamma, beta and their relatives

Roadmap 3.18.22.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `gamma`, `rgamma`, `gammasgn`, `gammaln`, `loggamma`, `psi`, `digamma` | Any x, and any complex z for `loggamma` | |
| `polygamma` | Order 0 to 3,000, any x | Not tested past order 3,000 |
| `beta`, `betaln` | Any a and b, whole or not, above 0 or below; `beta` with an argument above 200, to about 300 ULP (4.3e-14) instead of the accuracy table's figure where the logarithm is small. At a negative argument that is not whole, `beta` is off by up to 2e-13 where the value it is reflected to, B(1 − a, a + b) and the like, is below 1e-290, and `betaln` by up to 10 ULP where a and b nearly cancel. At a large negative argument SciPy loses digits: it is 7e-12 off at `beta(-5000.5, 5002.25)` | |
| `poch` | Any z and m, tested for z from −1e6 to 1e16 | |
| `binom`, `comb` | n to ±1e7, whole or not, except a whole n below 0; k to ±1e15, next to a pole or not, with n past ±2,000 tested for values from 1e-300 to 1e300 | At a whole n below 0, NaN, as SciPy gives, also where k is whole and the limit is finite, as `binom(-397.0, -569.0)`, 6.8e149 |
| `factorial`, `perm` | n to 993 | |

## Error functions and everyday helpers

Roadmap 3.18.29.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `erf`, `erfc`, `erfcx`, `erfinv`, `erfcinv`, `ndtr`, `ndtri`, `log_ndtr`, `dawsn`, `owens_t` | Any argument | |
| `wofz` | The upper half plane, and below it down to Im z = −3 | Not tested further below the axis, where w grows as 2 exp(−z²) and each part overflows on its own, as SciPy's does |
| `expit`, `log_expit`, `logit`, `xlogy`, `xlog1py`, `entr`, `rel_entr`, `kl_div` | Any argument | |
| `zeta`, `zetac` | Any x | |
| Hurwitz `zeta(x, q)` | x above 1 to 1e4, q to 1e300 | NaN for x below 1, as SciPy gives, and for q below −1e6; a value below 1e-290 up to 5e-10 off, as its terms are among the subnormal numbers |
| `exp1`, `expi`, `expn`, `shichi`, `sici`, `spence`, `fresnel` | `expn` to order 1e5, x from 0.001 to 630; `sici` to 1e15; `spence` from 1e-300 to 1e300; `fresnel` at any x; the others from 1e-300 to where the value overflows | Not tested further |
| `lambertw` | Branches −1,000 to 1,000, any z | Not tested on further branches |

## Bessel, Struve, Kelvin and Airy functions

Roadmap 3.18.23.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `jv`, `yv`, `iv`, `ive`, `jve`, `yve` | Orders to ±20,000, x from 1e-300 to 1e10; any larger order to within one rounding of x and v, which is about 1e-16 times the order | J and Y lose digits slowly as their recurrences grow longer, 8e-11 at v = x = 1.3e7, to order 2²⁴; past it they are NaN from x of about 1e15, where the rounding of x is a turn of the wave |
| `kv`, `kve`, `kn`, `kvp`, `spherical_kn` | Orders to 1.2e7, x to 1e7 and past 3e15; past order 2²⁴ to within one rounding of x and v, which is about 1e-16 times the order | About 5e-10 off at orders from 1.2e7 to 1.5e7 past x = 1e6. `spherical_kn` gives ∞ within a factor of 2.7 of the largest `f64` |
| `spherical_jn`, `spherical_yn`, `spherical_in` | Orders to 2,000, x to 2,500 | `spherical_in` gives ∞, and `spherical_yn` −∞, within a factor of 30 of the largest `f64`, as SciPy does: −∞ at `spherical_yn(1617, 817.76)`, whose value is −1.0e307 |
| `jvp`, `yvp`, `ivp`, `kvp` | Derivative order to 120 | ±∞ or NaN where the derivative is within 2ⁿ of the largest `f64`, from n of about 140; from n = 2, NaN for Y at an x from 1e-8 up where two terms of the sum overflow with opposite signs, as SciPy gives; with x between 0.4 and 1 times v and n above a tenth to a quarter of v, J and Y can lose digits, 4e-6 at `jvp(134.9, 105.0, 34)`, as in SciPy; NaN past n = 10,000 |
| `j0`, `j1`, `y0`, `y1`, `i0`, `i1`, `i0e`, `i1e`, `k0`, `k1`, `k0e`, `k1e` | Any x | |
| `jn`, `yn` | Order to 30, \|x\| to 60 | Not tested further |
| The Bessel functions of a `complex128` | Orders −18 to 100, \|z\| to 300 | Not tested further; NaN for orders past 1.2e7 where \|z\| is below their square |
| `struve`, `modstruve` | Orders −60 to 170, any x | From order 170 up the power is formed by its exponent: to about 1,000 ULP (2e-13) off to order 1,000, 3,000 (6e-13) to 3,500 and 5,000 (1.1e-12) to 10,000, and about 1e-11 at an order of 1e6; at orders from −60 to −20,000 both within 5.4e-12 beyond the rounding of their arguments |
| `ber`, `bei`, `berp`, `beip`, `ker`, `kei`, `kerp`, `keip`, `kelvin` | Any x | |
| `airy`, `airye` | x from −1e11 to 1e210 | Digits lost slowly below −1e11, 1e-11 of the envelope at −1e14, and NaN below −1e20 |

## Hypergeometric functions

Roadmap 3.18.24, with 3.18.18 for large parameters.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `hyp0f1` | b from −20,000 to 1,000, x from −2.4e4 to 3e4 | Past a b of 1e7 in size it keeps 2e-13 wherever its value fits an `f64` (roadmap 3.18.18). NaN for a b below −1.7e7 with x past b²/100 in size |
| `hyp1f1` | \|a\| and \|b\| to 150, x from −1,000 to 1,000; a negative b that is not whole down to −3,000 with x from 0.25 to 2.5 times −b, and to about 700 ULP (1e-13) with x from −2.5 to −0.25 times −b, 1e-10 with b past −2,000; b next to 0 | Of 5,000 random values with a and b to 1,000 and x from −1,000 to 1,000, one is NaN and the others keep 1e-13 beyond the rounding of their arguments, or 4e-11 next to a zero of the function. To 12,000 about 1 in 400 is NaN, where a is above 0 and b below it, or a below 0 with x below 0, and no method holds; the others keep 1e-9, and the worst found is 1.2e-8 off, at `hyp1f1(9196.368021200158, 0.5894466520013085, -0.12457124243945829)`. An a past 1e7 with a small b and x can be 2.4e-10 off, as at `hyp1f1(10000000.5, 0.5, -1.5)`, where SciPy keeps 1.3e-12. Next to a b of 0 or a negative whole number the digits of b − n are all there are: 1,500 values within 1e-11 of each are right to that. A b from 1e6 up, with x below it and (\|a\| + 2)² max(n, n²) below 1e-8 b for n = \|x/(b − x)\|, keeps 1e-14 at any size; and for b from 1e4 up with a below it and x below −100, or past the series' reach above 0, it is an integral at any size: 1,500 random values to 1e12 keep 2e-13 beyond the rounding of their arguments (roadmap 3.18.18). NaN for a huge a with b below it where the series cancels by 10¹⁴, as at `hyp1f1(1e9, 2.5, -1e-6)`; for a b below 0 past x − b of 1.7e7; and for a below 0, x above 0 and b below both a and −x where its series cancels by 10¹⁴ or more. A b above 0 with a − b of 2 or 3 gives NaN where the value is 0, at x from about −1e230 down, as `hyp1f1(3.5, 1.5, -1e250)`, as SciPy does (roadmap 3.18.36) |
| `hyperu` | a from −150 to 150, b from −150 to 150, x from 1e-300 to 3e4; b − a − 1 a whole number to 400. Beside a zero of the function, and with a below −35 at an x below 1, it is off by up to 5e-12 of the value. Where a is within about 1e-6 of a negative whole number and b far above 1, one rounding of a moves the value by far more than that, and the result is within that change: 1.5e-6 off at `hyperu(-69.000000001, 131.70702496517526, 4.650280526263116)` | Below a = −150 the sweeps, to −400, found the same digits, and so did b to ±5,000 with a from −1 to 1. A parameter past 1.7e7, or a b below −300, is taken by an integral at any size, to 2e-13 beyond the rounding of the arguments in 1,200 random values (roadmap 3.18.18); NaN there for a below 0.3 where a − b + 1 is too. Inside the range, a whole a below 0 with a whole b at most 0 can be 3e-11 off where the terms cancel, as `hyperu(-35.0, -1.0, 50.0)`, where SciPy keeps no digit |
| `hyp2f1` | \|a\|, \|b\| and \|c\| to 20, x from −1e4 to 1, to 5,000 ULP (7e-13) with x from 0.9 to 1; a c that is not whole down to −30,000 with x from −0.9 to 0.9, to 200 ULP; whole negative a, b and c to −30 with c ≤ a or c ≤ b, x from −10 to 11, to 16 ULP, also just past 1, where SciPy can lose every digit | With a c from 100 up and x below −2 it is right at any size, for a and b to ±1,000: 3,000 random values with c to 1e10 and x to −1e10 keep 2e-13 beyond the rounding of their arguments (roadmap 3.18.18), but where a and b are both below about −300 it gives NaN for ±∞. Elsewhere past parameters of 20 it gives NaN where every form cancels: 1% of random values with parameters to 120, more with a negative c, and about 5% with a huge a and a tiny x. The other values are right to 1e-11 beyond the rounding of their arguments to 120, and to 6e-9 past that. With a or b a whole number below 0, a polynomial, they nearly always are right to the last digits at any size: where every series cancels, the recurrence between the polynomials holds |

## Parabolic cylinder, Mathieu and spheroidal wave functions

Roadmap 3.18.25, with 3.18.21 for `pbdv` and `pbvv` at large orders.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `pbdv`, `pbvv` | Orders −170 to 160, \|x\| to 100; orders to ±10,000 to within a tenth of what one rounding of v and x moves the value by, which is 5e-13 in all at order 4,000; 0 or ±∞ at any larger \|x\| | NaN at a finite x past order 10,000. The derivative within 1e-9 of a whole order is up to 1e-6 off |
| `pbwa` | a from −5 to 5, \|x\| to 10 | NaN past them |
| `mathieu_a`, `mathieu_b`, `mathieu_cem`, `mathieu_sem` | Order to 150, \|q\| to 3,000: `mathieu_cem` and `mathieu_sem` to 5e-15 of their largest value over x, which is about 1 | Where they are far smaller than that their digits are fewer, and a value below 5e-15 can have none: `mathieu_sem(4.0, 2569.331416481891, -9.10897519476029)` is 6.7e-17 for -2.0e-33. Not tested further; NaN past \|q\| = 2⁴⁶ |
| `mathieu_modcem1`, `mathieu_modcem2`, `mathieu_modsem1`, `mathieu_modsem2` | Order to 150, q to 3,000 | With z next to 0 at an order from 80 and a q above 1,000, up to 8e-10 off. Not tested further |
| The spheroidal functions (`pro_` and `obl_`) | Orders to 120 with c to 400, to 3e-12; the radial ones meet their Wronskian to 1e-13 at orders to 150 with c to 2,000 | The oblate angular ones are NaN from c of about 300 to 720, as n − m is. Not tested further; NaN past \|c\| = 1e5 |

## Orthogonal polynomials and Legendre functions

Roadmap 3.18.26.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `eval_legendre`, `eval_chebyt`, `eval_chebyu`, `eval_gegenbauer`, `eval_jacobi`, `eval_genlaguerre` | Degree to 2,000, x to ±1e300; `eval_gegenbauer` at α above −0.5; to degree 30,000, and the first three to 10,000,000, to within what one rounding of x moves the value | One value takes a step for each degree, 5 s at 1e9; NaN past that. `eval_gegenbauer` at α from −0.5 to 0 with x next to ±1, where it hands over to the Jacobi form, is about 2e-13 off, 2e-10 at worst. `eval_gegenbauer` at α below −0.5 keeps its digits too, except within about 0.1 of −1, −1.5, −2 and so on past a degree of −2α, where the polynomial is 0 or far smaller than its terms: there it can lose all of them, and give −∞ or NaN at a huge x, as SciPy can. `eval_genlaguerre` at α of −1 or within 1e-6 below it is NaN, as in SciPy. Past degree 1,000 with x within 1e-5 of ±1, `eval_jacobi`, `eval_legendre`, `eval_chebyt` and `eval_chebyu` are 2e-12 to 8e-11 off, within what one ULP of x moves the value |
| `eval_hermite`, `eval_hermitenorm` | Degree to 2,000, any x | NaN past degree 1e9 |
| `eval_laguerre` | Degree to 30,000, any x | NaN past degree 1e9 |
| `lpmv` | Orders to ±5,000 at any degree to 10,000, x from −1 to 1 | NaN past degree 1e9, for \|x\| above 1, for a degree that is not whole and for a negative order below −degree, as SciPy gives |
| `sph_harm_y` | Degree to 500 | From degree 500 to 8,000 to about 2e-11 of the value, 2e-10 at worst; NaN past degree 1e9 |
| `roots_` functions | 150 nodes, 400 for `roots_hermite`, `roots_hermitenorm` and `roots_laguerre`; Gegenbauer and Jacobi weights at α to 171 | Not tested further |

## Incomplete functions and distributions

Roadmap 3.18.27.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `gammainc`, `gammaincc`, `gammaincinv`, `gammainccinv` | a to 1e16 near x = a, a to 1e4 elsewhere | |
| `pdtr`, `pdtrc`, `pdtri`, `chdtr`, `chdtrc`, `chdtri`, `gdtr`, `gdtrc` | As `gammainc` | |
| `betainc`, `betaincc`, `betaincinv`, `betainccinv` | Shapes from 1e-14 to 1e15, any with any, their sum past the largest `f64` included: `betainc` and `betaincc` to 100 ULP (2.2e-14) for each unit of the result's logarithm, counted as at least one. The inverses to 2e-13 where the shapes are 0.002 or more | Where the shape at the root's end is smaller still, one rounding of y moves the root by about 1e-16 of it over the shape, and the result is within a few times that. A root below 1e-308 has the few digits an `f64` has there |
| `bdtr`, `bdtrc`, `bdtri`, `nbdtr`, `nbdtrc`, `nbdtri`, `fdtr`, `fdtrc`, `fdtri`, `stdtr`, `stdtrit` | As `betainc`. `stdtrit` and `fdtri` keep their digits in tails so heavy that the beta function's variable is below the smallest `f64`, as `stdtrit(0.5, 1e-100)`, which is −1.03e199 | As `betainc` |
| `kolmogorov`, `kolmogi`, `smirnov`, `smirnovi` | Any argument; n from 1 to 1.6e7 for `smirnov` | |

## Elliptic integrals and functions

Roadmap 3.18.28.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `ellipk`, `ellipe` | m below 1 | NaN above 1, as SciPy gives |
| `ellipkm1` | Any p from 0 | |
| `ellipkinc`, `ellipeinc` | \|φ\| to 1e15, m from −1e300 to 1 | Not tested further |
| `ellipj` | \|u\| to 1e16, m from 0 to 1 | NaN for m below 0, as SciPy gives; not tested past \|u\| = 1e16, where neighbouring `f64`s are more than a radian apart |
| `elliprc`, `elliprd`, `elliprf` | Any arguments, a negative y for `elliprc` included | |
| `elliprg` | Arguments from 1e-320 to 1e308 | |
| `elliprj` | Arguments from 1e-300 to 1e300; to about 150 ULP (1.6e-14) instead of the accuracy table's 8 where arguments from 1e157 meet ones below 1e-190, where SciPy gives NaN | |
