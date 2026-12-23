# `erfa` oracle fixtures

Pre-computed differential oracle fixtures for [`erfa`](../../../../library/erfa.byn), comparing
Baryon directly against `pyerfa` (`2.0.1.5`) and `numpy` (`2.5.5`).

CI does not install Python or `pyerfa`. The `oracle` target compiles and runs Baryon programs via
`baryon build` and verifies every output against these committed fixtures.

## Pinned versions and regeneration

- `pyerfa==2.0.1.5`
- `numpy==2.5.5`

From `crates/driver/tests/oracle/fixtures/erfa/`, regenerate the tranche 1 and tranche 2 fixtures
deterministically with:

```sh
PYTHONDONTWRITEBYTECODE=1 uv run --with pyerfa==2.0.1.5 --with numpy==2.5.5 \
    python3 generate_tranche1.py
PYTHONDONTWRITEBYTECODE=1 uv run --with pyerfa==2.0.1.5 --with numpy==2.5.5 \
    python3 generate_tranche2.py
```

## Tranche 1 files (`roadmap 3.31.1`)

- `generate_tranche1.py`: deterministic generator (`numpy.random.default_rng(20261213)`) covering
  all 125 tranche 1 routines (`123` ERFA 2.0.1 routines plus Baryon's `fairhead` and `dtdb_with`)
  and all 30 ERFA constants across random inputs, extreme dates, leap-second edges, poles, zero
  vectors, `±π` boundaries, geodetic edge regimes, negative-status `ErfaError` cases, and
  silent positive-status warnings.
- `tranche1_inputs.bin`: contiguous little-endian IEEE-754 `f64` input values (`<f8`).
- `tranche1_ints.bin`: contiguous little-endian signed 64-bit integer input values (`<i8`).
- `tranche1.json`: manifest of reference constants, case descriptors, and IEEE-754 hex / integer /
  error-message expectations (`2,145` cases + `30` constants).

## Tranche 2 files (`roadmap 3.31.2`)

- `generate_tranche2.py`: deterministic generator (`numpy.random.default_rng(20261214)`) covering
  all 124 tranche 2 routines (plus `LdBody`) across random inputs, extreme dates, poles, zero
  vectors and matrices, `±π`/`±2π` boundaries, antipodal/90° gnomonic projections, catalogue frames,
  long-term precession over ±500,000 years, IAU 1976/1980/2000/2006 models, CIO/CIP/Earth rotation,
  multi-body deflection, `plan94` across all 8 planets, sexagesimal carries/signs, rounded calendar
  carries, negative-status `ErfaError` cases, and silent positive-status warnings.
- `tranche2_inputs.bin`: contiguous little-endian IEEE-754 `f64` input values (`<f8`, `9,003` values).
- `tranche2_ints.bin`: contiguous little-endian signed 64-bit integer input values (`<i8`, `185` values).
- `tranche2.json`: manifest of case descriptors and IEEE-754 hex / integer / error-message
  expectations (`2,143` cases across all `124` routines).

## Platform accuracy and documented differences

Per [`docs/reference/erfa.md`](../../../../../../docs/reference/erfa.md) and
[`docs/reference/erfa-further-routines.md`](../../../../../../docs/reference/erfa-further-routines.md):

- **Linux**: every floating-point result matches `pyerfa` `2.0.1.5` bit for bit
  (`f64::to_bits()`), recorded with `pyerfa` and NumPy running on Baryon's correctly rounded
  functions. Set the two variables [`rounded/README.md`](../../../fixtures/rounded/README.md) gives
  before regenerating (roadmap 3.31.3).
- **macOS / non-Linux**: Apple `libm` may round `sin`, `cos`, and `atan2` by 1–2 ULP differently,
  so non-Linux targets allow `1e-14 * expected.abs().max(1.0)`.
- **`tpors` and `tporv` unuseful solutions**: ERFA returns a solution count (`0`, `1`, or `2`) and
  leaves uninitialized numbers in unuseful outputs, while `pyerfa` `2.0.1.5` raises `KeyError`
  whenever the count is non-zero. Baryon returns `NaN` for unuseful solution slots (`0` -> all
  `NaN`, `1` -> second solution `NaN`); the generator reads `erfa.ufunc.tpors` and
  `erfa.ufunc.tporv` and fills unuseful slots with `NaN` to match Baryon's specification.
- **Zero-initialized `Astrom` fields**: C ERFA leaves `eraASTROM.phi` unwritten in `apco`/`apco13`/
  `apio`/`apio13`, space fields unwritten in `apio`/`apio13`, and terrestrial fields unwritten in
  `apcs`/`apcs13`/`apcg`/`apcg13`/`apci`/`apci13` (so `pyerfa`'s `np.empty` returns heap bytes
  there). Baryon safely zeroes every unused field to `0.0`, which the oracle suite asserts
  explicitly.
- **Silent positive warnings**: ERFA positive statuses (tranche 1, plus `cal2jd`'s remapped bad-day
  status; in tranche 2 `tpxes`, `tpxev`, `jdcalf`, `af2a`, `tf2a`, `tf2d`, `plan94`, `apio13`,
  `atco13`, `atio13`, `atoc13`, `atoi13`) issue `ErfaWarning` in `pyerfa` and return silently in
  Baryon with the exact ERFA outputs.
- **Baryon-own helpers**: `fairhead()` and `dtdb_with(table, ...)` read Fairhead & Bretagnon's
  787-term table once (`len == 2361`) and match `pyerfa.dtdb` bit for bit.
