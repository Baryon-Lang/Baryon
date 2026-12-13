# Oracle differential test suite

This directory holds the `oracle` Cargo integration test target (`crates/driver/tests/oracle/`,
owned by Gemini Neon per [Agent lanes](../../../../docs/agent-lanes.md)). Each suite builds
and runs Baryon programs via `baryon build` and compares their outputs against pre-computed
reference fixtures generated from trusted reference libraries (`NumPy`, `SciPy`, `mpmath`,
`pyarrow`, `h5py`, `netCDF4`, `astropy.io.fits`, and `pyerfa` `2.0.1.5`).

## Running the oracle tests

```sh
cargo test --package driver --test oracle
```

They also run automatically as part of `cargo xtask ci`.

## Layout

- `main.rs`: root of the `oracle` integration test target.
- `harness.rs`: shared scratch-package builder, `libruntime.a` builder, and `run_program` helper.
- `known.rs`: shared `KNOWN` mismatch table verification (`KnownMismatch` and
  `assert_oracle_results`).
- `<suite>/`: per-suite test modules (`arrays/`, `erfa/`, `fft_stats/`, `fits/`, `hdf5/`,
  `integrate/`, `interpolate/`, `linalg/`, `netcdf/`, `optimize/`, `parquet/`, `special/`).
- `fixtures/<suite>/`: committed pre-computed fixtures, version-pinned Python generator scripts
  (`generate.py` or `generate_tranche1.py`), and a fixture `README.md`.

## Fixture and generator policy

CI does **not** install Python or any external numerical or file-format library. All oracle
expected values are computed offline by deterministic, version-pinned Python generator scripts
using `uv run --with ...` and committed under `fixtures/<suite>/`. Every `fixtures/<suite>/README.md`
records the exact pinned package versions and command needed to regenerate the fixtures.

## `KNOWN` mismatch table policy

When an oracle check finds a genuine discrepancy against Baryon's specification and reference
library:

1. Never hide, loosen, or delete the failing case.
2. First check [`docs/reference/special-functions.md`](../../../../docs/reference/special-functions.md)
   (and the relevant module reference/decision records) to confirm whether Baryon intentionally
   documents a different value or domain. Intentional documented differences are tested against
   Baryon's documented specification and noted in the suite comments and fixture `README.md`.
3. Otherwise, record the failure in the suite's `KNOWN` slice (`KnownMismatch { case, roadmap,
   summary }`), add a `Planned` bug row in [`ROADMAP.md`](../../../../ROADMAP.md) under row `1.9`
   using Gemini Neon's bug-row range (`1.9.500`–`1.9.999`), and let `assert_oracle_results` keep
   CI green while failing as soon as a fix makes the case pass (reminding the fixer to remove the
   `KNOWN` entry).
