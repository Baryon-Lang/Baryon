//! Differential oracle test suites (`docs/agent-lanes.md`, roadmap `3.100`).
//!
//! Each module tests a Baryon standard-library surface by compiling and running real Baryon
//! programs against pre-computed reference fixtures and manifests produced by Python scientific
//! libraries. Discrepancies are tracked explicitly via [`known::KnownMismatch`].

mod harness;
mod known;
mod netcdf;
