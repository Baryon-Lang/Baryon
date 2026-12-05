# Oracle differential test suites

This directory holds the `oracle` Cargo integration test target for Baryon
([agent lanes](../../../../docs/agent-lanes.md), [roadmap `3.100`](../../../../ROADMAP.md)).
Each suite compiles and runs real Baryon programs via `baryon build` and verifies their outputs
and written files against pre-computed answers from reference scientific Python libraries
(`NumPy`, `SciPy`, `mpmath`, `pyarrow`, `h5py`, `netCDF4`, `astropy.io.fits`).

## Layout

- `main.rs`: root of the `oracle` integration test target.
- `harness.rs`: shared scratch-package builder, runtime archive builder, and runner helpers.
- `known.rs`: shared `KNOWN` mismatch table verification (`KnownMismatch` and
  `assert_oracle_results`).
- `fft_stats/`: differential tests for Baryon's
  [`fft`](../../../../docs/reference/linear-algebra.md#fft) and
  [`stats`](../../../../docs/reference/statistics.md) modules and array reduction methods
  ([`mean`, `var`, `std`](../../../../docs/reference/array-methods.md#means-and-variances))
  against `numpy.fft`, `scipy.fft`, `numpy`, and `mpmath` (roadmap `3.100.8`).
- `fixtures/<suite>/`: committed pre-computed fixtures, version-pinned Python generator scripts
  (`generate.py`), and a suite `README.md` recording the exact Python and library versions used.

## Fixture and generator policy

CI does not install or run Python. All oracle reference inputs and expected answers are
pre-computed locally using version-pinned `uv run --with ...` commands documented in each
`fixtures/<suite>/README.md` and committed directly into `fixtures/<suite>/`. Generator scripts
must remain deterministic so regenerating fixtures reproduces identical results.

## `KNOWN` mismatch table rules

Oracle tests never hide, weaken, or skip a genuine discrepancy against a reference library:

1. Intentional documented differences (recorded in the reference docs or decision records) are
   asserted explicitly as documented behavior.
2. Every genuine compiler, runtime, or library mismatch discovered against an oracle is added to
   the suite's `KNOWN` slice (`KnownMismatch { case, roadmap, summary }`) and tracked in
   [`ROADMAP.md`](../../../../ROADMAP.md) as a `Planned` bug row in Neon's range
   (`1.9.500`–`1.9.999`).
3. `assert_oracle_results` keeps CI green while any `KNOWN` case still fails, and fails with a
   reminder to delete the `KNOWN` entry once a fix lands and the case begins passing.

## Running

Run the entire oracle target:

```sh
cargo test --package driver --test oracle
```

Run a single suite (for example `fft_stats`):

```sh
cargo test --package driver --test oracle fft_stats
```
