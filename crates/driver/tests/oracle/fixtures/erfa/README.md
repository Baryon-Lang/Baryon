# `erfa` oracle fixtures

Pre-computed differential oracle fixtures for [`erfa`](../../../../library/erfa.byn), comparing
Baryon directly against `pyerfa` (`2.0.1.5`) and `numpy` (`2.5.5`).

CI does not install Python or `pyerfa`. The `oracle` target compiles and runs Baryon programs via
`baryon build` and verifies every output against these committed fixtures.

## Pinned versions and regeneration

- `pyerfa==2.0.1.5`
- `numpy==2.5.5`

From `crates/driver/tests/oracle/fixtures/erfa/`, regenerate the tranche 1 fixtures deterministically
with:

```sh
PYTHONDONTWRITEBYTECODE=1 uv run --with pyerfa==2.0.1.5 --with numpy==2.5.5 \
    python3 generate_tranche1.py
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

## Platform accuracy and documented differences

Per [`docs/reference/erfa.md`](../../../../../../docs/reference/erfa.md):

- **Linux (glibc)**: every floating-point result matches Linux x86_64 glibc `pyerfa` `2.0.1.5`
  bit for bit (`f64::to_bits()`).
- **macOS / non-Linux**: Apple `libm` may round `sin`, `cos`, and `atan2` by 1–2 ULP differently,
  so non-Linux targets allow `1e-14 * expected.abs().max(1.0)`.
- **Zero-initialized `Astrom` fields**: C ERFA leaves `eraASTROM.phi` unwritten in `apco`/`apco13`/
  `apio`, space fields unwritten in `apio`, and terrestrial fields unwritten in `apcs`/`apcg`/`apci`/
  `apci13` (so `pyerfa`'s `np.empty` returns heap bytes there). Baryon safely zeroes every unused
  field to `0.0`, which the oracle suite asserts explicitly.
- **Silent positive warnings**: ERFA positive statuses (plus `cal2jd`'s remapped bad-day status)
  issue `ErfaWarning` in `pyerfa` and return silently in Baryon with the exact ERFA outputs.
- **Baryon-own helpers**: `fairhead()` and `dtdb_with(table, ...)` read Fairhead & Bretagnon's
  787-term table once (`len == 2361`) and match `pyerfa.dtdb` bit for bit.
