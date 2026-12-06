//! Differential oracle test suites (`docs/agent-lanes.md`, roadmap `3.100`).
//!
//! Cargo builds `crates/driver/tests/oracle/` as the standalone integration test target
//! `oracle`, running compiled Baryon programs against pre-computed reference outputs from
//! trusted scientific Python libraries (`NumPy`, `SciPy`, `mpmath`, `h5py`, `pyarrow`).
//!
//! CI runs without Python; generator scripts and pinned library versions live beside each suite's
//! committed fixtures under `crates/driver/tests/oracle/fixtures/`. Any genuine bug uncovered
//! against an oracle is recorded in the suite's `KNOWN` table alongside a `1.9.500`–`1.9.999`
//! roadmap bug row rather than being skipped or loosened.

mod harness;
mod interpolate;
mod known;
