//! Oracle differential test target (`crates/driver/tests/oracle/`, `docs/agent-lanes.md`).
//!
//! Compiles and runs Baryon programs via `baryon build` against pre-computed reference fixtures
//! generated from trusted libraries (`NumPy`, `SciPy`, `mpmath`, `pyarrow`, `h5py`, `netCDF4`,
//! `astropy.io.fits`, and `pyerfa`). Discrepancies awaiting fixes in Claude's lane are recorded in
//! each suite's `KNOWN` slice and verified through [`known::assert_oracle_results`].

mod arrays;
mod erfa;
mod fft_stats;
mod fits;
mod harness;
mod hdf5;
mod integrate;
mod interpolate;
mod known;
mod linalg;
mod netcdf;
mod optimize;
mod parquet;
mod special;
