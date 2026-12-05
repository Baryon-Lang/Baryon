//! Differential oracle test suite (`crates/driver/tests/oracle/`, `docs/agent-lanes.md`).
//!
//! Each submodule compiles and runs Baryon programs via [`harness`] against pre-computed,
//! version-pinned reference fixtures and verifies all case outcomes with [`known`].

mod harness;
mod known;
mod parquet;
