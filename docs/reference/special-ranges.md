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
| `jv`, `yv`, `iv`, `ive`, `jve`, `yve` | Orders to ±3,500, x from 1e-300 to 1e10; orders past 2²⁴ give the limit 0 or ±∞ | NaN near the turning point at an order past 2²⁴ |
| `kv`, `kve`, `kn`, `kvp`, `spherical_kn` | Orders to 1.2e7, x to 1e7 and past 3e15 | About 5e-10 off at orders from 1.2e7 to 1.5e7 past x = 1e6. `spherical_kn` gives ∞ within a factor of 2.7 of the largest `f64` |
| `spherical_jn`, `spherical_yn`, `spherical_in` | Orders to 2,000, x to 2,500 | `spherical_in` gives ∞, and `spherical_yn` −∞, within a factor of 30 of the largest `f64`, as SciPy does: −∞ at `spherical_yn(1617, 817.76)`, whose value is −1.0e307 |
| `jvp`, `yvp`, `ivp`, `kvp` | Derivative order to 120 | ±∞ or NaN where the derivative is within 2ⁿ of the largest `f64`, from n of about 140; from n = 2, NaN for Y at an x from 1e-8 up where two terms of the sum overflow with opposite signs, as SciPy gives; with x between 0.4 and 1 times v and n above a tenth to a quarter of v, J and Y can lose digits, 4e-6 at `jvp(134.9, 105.0, 34)`, as in SciPy; NaN past n = 10,000 |
| `j0`, `j1`, `y0`, `y1`, `i0`, `i1`, `i0e`, `i1e`, `k0`, `k1`, `k0e`, `k1e` | Any x | |
| `jn`, `yn` | Order to 30, \|x\| to 60 | Not tested further |
| The Bessel functions of a `complex128` | Orders −18 to 100, \|z\| to 300 | Not tested further; NaN for orders past 1.2e7 where \|z\| is below their square |
| `struve`, `modstruve` | Orders −60 to 170, any x | From order 170 up the power is formed by its exponent: to about 1,000 ULP (2e-13) off to order 1,000, 3,000 (6e-13) to 3,500 and 5,000 (1.1e-12) to 10,000, and about 1e-11 at an order of 1e6; at orders from −60 to −2,000 both within 5.4e-12, not tested past −4,000 |
| `ber`, `bei`, `berp`, `beip`, `ker`, `kei`, `kerp`, `keip`, `kelvin` | Any x | |
| `airy`, `airye` | x from −1e11 to 1e210 | Digits lost slowly below −1e11, 1e-11 of the envelope at −1e14, and NaN below −1e20 |

## Hypergeometric functions

Roadmap 3.18.24, with 3.18.18 for large parameters.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `hyp0f1` | b from −20,000 to 1,000, x from −2.4e4 to 3e4 | NaN past a parameter of 1.7e7 |
| `hyp1f1` | \|a\| and \|b\| to 150, x from −1,000 to 1,000; a negative b that is not whole down to −3,000 with x from 0.25 to 2.5 times −b, and to about 700 ULP (1e-13) with x from −2.5 to −0.25 times −b, 1e-10 with b past −2,000; b next to 0 | Where a is above 100 and x below −380 it can be 4e-11 off. A whole a from −900 to −2,000 at a small x is 2e-12 to 1e-11 off, as SciPy is; an a past 1e7 with a small b and x can be 2.4e-10 off, as at `hyp1f1(10000000.5, 0.5, -1.5)`, where SciPy keeps 1.3e-12. A b within 1e-11 of a negative whole number with x below 0 can be 1e-8 off, and 4e-4 at `hyp1f1(48.00000000006358, -105.99999999999685, -450.52154382969644)`, where SciPy is 1e-4 off. A b within 1e-13 of 0 with x below −300 can lose all its digits, as SciPy does: `hyp1f1(64.0, 1.05e-17, -376.6)` gives 1.6e-75 where the value is 1.9e-70. A b from 1e6 up, with x below it and (\|a\| + 2)² max(n, n²) below 1e-8 b for n = \|x/(b − x)\|, keeps 1e-14 at any size; elsewhere past b of about 1e6 b − a rounds a, 5e-10 off at `hyp1f1(-0.0019, 7.1e7, -4.8e8)`, where SciPy is 1.3e-7 off. NaN past x − b of 1.7e7, and for a below 0, x above 0 and b below both a and −x where its series cancels by 10¹⁴ or more. A b above 0 with a − b of 2 or 3 gives NaN where the value is 0, at x from about −1e230 down, as `hyp1f1(3.5, 1.5, -1e250)`, as SciPy does (roadmap 3.18.36) |
| `hyperu` | a from −150 to 150, b from −150 to 150, x from 1e-300 to 3e4; b − a − 1 a whole number to 400. Beside a zero of the function, and with a below −35 at an x below 1, it is off by up to 5e-12 of the value. Where a is within about 1e-6 of a negative whole number and b far above 1, one rounding of a moves the value by far more than that, and the result is within that change: 1.5e-6 off at `hyperu(-69.000000001, 131.70702496517526, 4.650280526263116)` | Below a = −150 the sweeps, to −400, found the same digits, but a whole a with a whole b at most 0 and a tiny x can give NaN, as `hyperu(-284.0, -2.0, 3.2e-162)`, −5.9e89. With b past 150 a value within a factor of 100 of the largest `f64` can be ∞, as `hyperu(7.28, 373.28, 21.28)`, 1.3e306; with a tiny a and b near 3 such a value can be NaN, as `hyperu(1.96e-9, 3.197, 3.44e-144)`, 3.05e306, and past b of 150 a value past the largest `f64` can be NaN, as `hyperu(0.8268, 252.83, 1.307)`, 5e465. A b of 1e-100 or less in size gives ∞ from x = 1e-20 down, where `hyperu(0.5, 1e-300, 1e-20)` is 1.128; a b within 1e-6 below 1 at a tiny x can be 1e-5 to 1e-9 off, 5e-7 at `hyperu(46.5, 0.999999998778, 1.02e-238)`. SciPy is right on these. Inside the range, a whole a below 0 with a whole b at most 0 can be 3e-11 off where the terms cancel, as `hyperu(-35.0, -1.0, 50.0)`, where SciPy keeps no digit |
| `hyp2f1` | \|a\|, \|b\| and \|c\| to 20, x from −1e4 to 1, to 5,000 ULP (7e-13) with x from 0.9 to 1; a c that is not whole down to −30,000 with x from −0.9 to 0.9, to 200 ULP; whole negative a, b and c to −30 with c ≤ a or c ≤ b, x from −10 to 11, to 16 ULP, also just past 1, where SciPy can lose every digit | Past parameters of 20 it gives NaN where every form cancels, usually with c − a − b or b − a near a whole number or c next to a negative one, and can lose digits: 42 of 1,500 trial cases with parameters to 60 gave NaN, and none a value more than 1e-9 off. Inside the range, an a (or b) within 1e-10 of 0 with x from −1.5 down can lose digits where SciPy keeps them: 5e-11 off at `hyp2f1(1e-12, 1.0, 1.5, -5.0)`, 6e-8 at 1e-14, 0.7% at 1e-16. With a, b and c all within 1e-4 of negative whole numbers and x past 0.9 it can be 1.6e-7 off, as at `hyp2f1(-6.00003761890263, -9.999999998792205, -20.000000005425754, 0.9825034054609482)` |

## Parabolic cylinder, Mathieu and spheroidal wave functions

Roadmap 3.18.25, with 3.18.21 for `pbdv` and `pbvv` at large orders.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `pbdv`, `pbvv` | Orders −170 to 160, \|x\| to 100; 0 or ±∞ at any larger \|x\| | NaN at a finite x outside those orders. The derivative within 1e-9 of a whole order is up to 1e-6 off |
| `pbwa` | a from −6 to 5.5, \|x\| to 5 | NaN past \|x\| = 5 |
| `mathieu_a`, `mathieu_b`, `mathieu_cem`, `mathieu_sem` | Order to 39, q from −810 to 195 | Not tested further; NaN past \|q\| = 2⁴⁶ |
| `mathieu_modcem1`, `mathieu_modcem2`, `mathieu_modsem1`, `mathieu_modsem2` | Order to 12, q to 188 | Not tested further |
| The spheroidal functions (`pro_` and `obl_`) | c to 195 for the prolate and to 250 for the oblate functions, the tests' orders | Not tested past c = 250; NaN past \|c\| = 1e5 |

## Orthogonal polynomials and Legendre functions

Roadmap 3.18.26.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `eval_legendre`, `eval_chebyt`, `eval_chebyu`, `eval_gegenbauer`, `eval_jacobi`, `eval_genlaguerre` | Degree to 2,000, x to ±1e300; `eval_gegenbauer` at α above −0.5 | NaN past degree 1e9. `eval_gegenbauer` at α from −0.5 to 0 with x next to ±1, where it hands over to the Jacobi form, is about 2e-13 off, 2e-10 at worst. `eval_gegenbauer` at α below −0.5 can lose all its digits, and give −∞ or NaN at a huge x, as SciPy can. `eval_genlaguerre` at α of −1 or within 1e-6 below it is NaN, as in SciPy. Past degree 1,000 with x within 1e-5 of ±1, `eval_jacobi`, `eval_legendre`, `eval_chebyt` and `eval_chebyu` are 2e-12 to 8e-11 off, within what one ULP of x moves the value |
| `eval_hermite`, `eval_hermitenorm` | Degree to 400, any x | NaN past degree 1e9 |
| `eval_laguerre` | Degree to 1,000, any x | NaN past degree 1e9 |
| `lpmv` | Orders 0 to 200 at a degree up to 120 above the order; negative orders to −150 at a degree up to 80 above; x from −0.95 to 0.95, and the tests' cases up to ±1 | NaN past degree 1e9, for \|x\| above 1, for a degree that is not whole and for a negative order below −degree, as SciPy gives |
| `sph_harm_y` | Degree to 500 | From degree 500 to 8,000 to about 2e-11 of the value, 2e-10 at worst; NaN past degree 1e9 |
| `roots_` functions | 150 nodes, 400 for `roots_hermite`, `roots_hermitenorm` and `roots_laguerre`; Gegenbauer and Jacobi weights at α to 171 | Not tested further |

## Incomplete functions and distributions

Roadmap 3.18.27.

| Function | Accurate where | Outside |
| --- | --- | --- |
| `gammainc`, `gammaincc`, `gammaincinv`, `gammainccinv` | a to 1e16 near x = a, a to 1e4 elsewhere | |
| `pdtr`, `pdtrc`, `pdtri`, `chdtr`, `chdtrc`, `chdtri`, `gdtr`, `gdtrc` | As `gammainc` | |
| `betainc`, `betaincc`, `betaincinv`, `betainccinv` | Shapes from 0.01 to 1e15 with the other shape from 2, or both large, their sum past the largest `f64` included; with both shapes from 2 to 1,000, to 250 ULP (6e-14) instead of the accuracy table's 32, and `betainc` and `betaincc` the same with one shape from 0.01 to 1,000 and the other to 1e15 | The inverses are 1e-12 to 8e-12 off where one shape is far larger than the other. A shape from 1e-6 to 0.01 with the other 30 or more is 2e-12 to 1e-10 off, where SciPy keeps 1e-15; below 1e-6 the series for the small tail keeps it to about 6e-12, as `betaincc(4.2e-19, 8.13, 0.614)`. The inverses with both shapes at most 3e-6 are right to 2e-11, and to 1e-14 below 1e-8 |
| `bdtr`, `bdtrc`, `bdtri`, `nbdtr`, `nbdtrc`, `nbdtri`, `fdtr`, `fdtrc`, `fdtri`, `stdtr`, `stdtrit` | As `betainc`; `stdtr` to 3e-11 from 1e4 to 2e6 degrees of freedom | As `betainc` |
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
