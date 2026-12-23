# Interpolation (`interpolate` and `Array.interp`) oracle fixtures

These pre-computed JSON reference manifests were generated on Linux x86-64 using:

- Python `3.12.16`
- `numpy 2.5.5`
- `scipy 1.18.1`
- `mpmath 1.4.1`

CI does not run Python; it compiles and runs Baryon programs against these committed fixtures.
Scope covers `3.21.1`–`3.21.4`, `3.21.6`, and `3.21.7` (`Array.interp`, `CubicSpline`,
`PchipInterpolator`, `Akima1DInterpolator`, `PPoly`, `BSpline`, `make_interp_spline`,
`make_lsq_spline`, `make_smoothing_spline`, `interp1d`, `splrep`, `splev`, `UnivariateSpline`,
`LSQUnivariateSpline`, `InterpolatedUnivariateSpline`, and `RectBivariateSpline`), excluding
`3.21.5` (`RegularGridInterpolator` and `interpn`).

## Regenerating

From this directory (`crates/driver/tests/oracle/fixtures/interpolate/`), run:

```sh
PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 --with scipy==1.18.1 --with mpmath==1.4.1 \
    python3 generate.py
```

## Files

- `generate.py`: deterministic generator script (`mpmath` working precision `50` digits for
  exact polynomial and integral checks).
- `array_interp.json`: `numpy.interp` outputs (`hex` IEEE-754 little-endian bytes) for unsorted
  queries, duplicate `xp`, boundary points, `left=` / `right=`, `period=` wraparound (positive,
  negative, infinite, duplicate wrapped points, single sample), `NaN`/`Inf`, empty `x`, and
  `ValueError` messages.
- `cubic_ppoly.json`: `CubicSpline` (all four `bc_type`s, minimal `n=2,3,4`, skewed knots,
  periodic `extrapolate` modes and multi-period integration, `derivative`/`antiderivative`
  chains), `PchipInterpolator`, `Akima1DInterpolator` (`akima` and `makima`), `PPoly` (orders
  `1, 2, 3, 5`, repeated breakpoints, `integrate` out-of-range), `mpmath` checks, and error cases.
- `bsplines.json`: `BSpline` (`k=0..5`, repeated interior knots, non-clamped knots, `nu > k+1`,
  `NaN`, `integrate`), `make_interp_spline` (`k=0..5`, minimal point counts, skewed knots,
  `bc_type=`, custom `t=`, periodic full and Woodbury systems), `make_lsq_spline` (`qr` and
  `norm-eq`, repeated `x`, minimal `m=k+1`, weights), `make_smoothing_spline` (GCV and explicit
  `lam=`, `n=5` and `n=20`), and error cases.
- `interp1d.json`: `scipy.interpolate.interp1d` outputs (`arrays` and `panics`) across string
  kinds (`"linear"`, `"nearest"`, `"nearest-up"`, `"previous"`, `"next"`, `"zero"`, `"slinear"`,
  `"quadratic"`, `"cubic"`), integer spline orders, `assume_sorted`, `bounds_error`, scalar /
  `(below, above)` / `"extrapolate"` `fill_value`, duplicate `x`, `NaN`/`Inf`, and error cases.
- `fitpack.json`: `splrep`/`splev` (`k=1..5`, `s=0`, small/large `s`, weighted default `s`,
  explicit/empty `t=`, wider `xb`/`xe`, duplicate `x`, `ier=3`, `NaN` across `der`/`ext`),
  `UnivariateSpline` (`set_smoothing_factor`, `derivatives`, `roots`, `derivative` /
  `antiderivative`, `integral`), `InterpolatedUnivariateSpline`, `LSQUnivariateSpline`, and
  error cases.
- `rect_bivariate.json`: `RectBivariateSpline` (`s=0`, all 25 `(kx, ky)` pairs in `1..5` on `8x6`
  and minimal `(kx+1)x(ky+1)` grids, wider `bbox=`, `__call__`, `ev` 1-D/2-D/broadcasting,
  clamping/`Inf`/`NaN`, `dx`/`dy` derivatives, `integral`, and error cases). Recorded with NumPy
  running on Baryon's correctly rounded functions, as
  [`rounded/README.md`](../../../fixtures/rounded/README.md) shows (roadmap 3.31.3).

## Platform and OpenBLAS note

The Linux x86-64 generator host supports AVX2/FMA without AVX-512, so OpenBLAS selects non-FMA
small-`n` `daxpy`/`dpbtf2` kernels while Baryon matches AVX-512 FMA rounding (`dgbtf2`/`dpbtf2`).
As a result, well-conditioned `make_lsq_spline(..., method="qr")` cases match bit-for-bit, while
ill-conditioned `norm-eq` (`cond(A^T A) ~ 1e3`) and large-`lam` smoothing systems (`lam = 1e5,
1e6`, `cond` up to `2.8e9`) use condition-scaled tolerances verified against 50-digit `mpmath`.

