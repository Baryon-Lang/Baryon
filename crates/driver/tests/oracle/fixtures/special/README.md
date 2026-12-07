# `special` oracle fixtures

Pre-computed differential oracle fixtures for [`special`](../../../../library/special.byn),
comparing Baryon directly against `scipy.special` and `mpmath`.

## Pinned versions and regeneration

- `numpy==2.5.5`
- `scipy==1.18.1`
- `mpmath==1.4.1`

Regenerate all fixture files from this directory without modifying any environment globally:

```sh
uv run --with numpy==2.5.5 --with scipy==1.18.1 --with mpmath==1.4.1 python3 generate.py
```

## Fixture files

- `apis.txt`: untested public APIs and keyword arguments (`kelvin`, `comb`, `perm`, `factorial`,
  `logsumexp`, `softmax`, `lambertw` branch cuts and `tol`, `mathieu_even_coef`,
  `mathieu_odd_coef`, `pro_cv_seq`, `obl_cv_seq`, and Gauss quadrature moment exactness).
- `complex.txt`: all 12 complex Bessel/Hankel functions and complex `loggamma` across `0±0j`,
  negative real axis cuts, invalid arguments, scaled overflow boundaries, and algorithmic seams,
  with both `mpmath` (60 dps) and `scipy.special` reference values.
- `identities.txt`: well-conditioned `SciPy` comparisons for Mathieu and spheroidal functions
  plus algorithm-independent Wronskians, parity, `q=0`/`c=0` reductions, and ODE checks.
- `edges.txt`: direct `scipy.special` sweep across all real families for `NaN`, `±inf`, `+0.0` vs
  `-0.0`, subnormals, integer/half-integer poles and zeros, `jvp`/`yvp`/`ivp`/`kvp` derivative
  orders `0..4`, and piecewise cutoff seams.

## Documented intentional differences from `SciPy`

Per [`docs/reference/special-functions.md`](../../../../../../docs/reference/special-functions.md),
Baryon intentionally differs from `SciPy` 1.18.1 in specific edge regimes where `SciPy` returns
inaccurate, premature-underflow, or `NaN` results:

- `rgamma` on negative subnormals (`-1e-320`) and `171.62..178` returns true finite values where
  `SciPy` returns `-0.0` / `0.0`.
- `erfc` (`>= 26.64`), `ndtr` (`<= -37.68`), and `gammaincc` (`~1e-314`) remain finite into
  subnormals where `SciPy` prematurely underflows to `0.0`.
- `j0`, `j1`, `jn`, `y0`, `y1`, `i0`, `i1`, `jv`, `yv`, `jve`, `yve`, `ive`, `kve`, `airy`,
  `airye`, `kelvin` (`ker`/`kei` at `inf`), `struve`, `modstruve`, `hyp0f1`, `hyp1f1`, `hyperu`,
  `hyp2f1`, `pbdv`, `pbvv`, `pbwa` (`5 < |x| <= 10`) return true limits or wider domain values
  where `SciPy` returns `NaN` or wrong values.
- `comb`, `perm`, `factorial` with `exact=True` take `f64`, floor non-integers, and return `f64`.
- `softmax(Array([]))` and `pro_cv_seq`/`obl_cv_seq` with `n < m` return empty arrays where `SciPy`
  raises `ValueError`.
- `lambertw` near `-1/e` uses the branch-point series where `SciPy`'s Halley loop loses digits or
  returns `NaN`.
- `hankel2(0.0, 0j)` returns `nan+nanj` (matching all Hankel functions at `0j` in the reference),
  where `SciPy` returns `nan+infj`.
- `pro_rad1`/`pro_rad2` return `NaN` where the normalizing sum cancels past `1e8`.
