//! Differential oracle tests for the standard library's `special` module (`docs/agent-lanes.md`).
//!
//! Each submodule compiles and executes a Baryon package against pre-computed fixtures in
//! `crates/driver/tests/oracle/fixtures/special/` (generated offline from `SciPy` 1.18.1 and
//! `mpmath` 1.4.1) and verifies every case outcome via [`crate::known::assert_oracle_results`].

mod apis;
mod complex;
mod edges;
mod identities;

use crate::known::KnownMismatch;
use std::path::Path;

/// Returns the directory holding the pre-computed `special` oracle fixtures.
pub(super) fn fixtures_dir() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/oracle/fixtures/special"
    ))
}

/// Parses `text` as an `f64`, returning an explanatory `String` error on failure.
///
/// # Errors
///
/// Returns `Err` if `text` is not a valid `f64` literal (including `nan`, `inf`, `-inf`, `-0.0`).
pub(super) fn parse_f64(text: &str) -> Result<f64, String> {
    text.parse::<f64>()
        .map_err(|error| format!("failed to parse float `{text}`: {error}"))
}

/// Returns the spacing (1 ULP) between adjacent `f64` values at `magnitude`.
pub(super) fn ulp(magnitude: f64) -> f64 {
    let x = magnitude.abs();
    if x < f64::MIN_POSITIVE {
        return f64::from_bits(1);
    }
    f64::from_bits(x.to_bits() + 1) - x
}

/// Checks `got` against `want` using ULP error relative to `scale` for finite non-zero targets,
/// exact bit-equality for infinities (and optionally signed zeros), and `NaN` for `NaN`.
///
/// # Errors
///
/// Returns a descriptive mismatch message if `got` diverges from `want` beyond `tol_ulp`.
pub(super) fn check_f64(
    got: f64,
    want: f64,
    scale: f64,
    tol_ulp: f64,
    check_zero_sign: bool,
) -> Result<(), String> {
    if want.is_nan() {
        return if got.is_nan() {
            Ok(())
        } else {
            Err(format!("expected NaN, got {got}"))
        };
    }
    if want.is_infinite() {
        return if got.to_bits() == want.to_bits() {
            Ok(())
        } else {
            Err(format!("expected {want}, got {got}"))
        };
    }
    if want == 0.0 {
        if check_zero_sign {
            return if got.to_bits() == want.to_bits() {
                Ok(())
            } else {
                Err(format!(
                    "expected {want:?} (bits {:#018x}), got {got:?} (bits {:#018x})",
                    want.to_bits(),
                    got.to_bits()
                ))
            };
        }
        if scale <= f64::MIN_POSITIVE {
            return if got == 0.0 {
                Ok(())
            } else {
                Err(format!("expected 0.0, got {got}"))
            };
        }
    }
    let unit = ulp(scale.abs().max(want.abs()));
    let error = (got - want).abs() / unit;
    if !error.is_finite() || error > tol_ulp {
        return Err(format!(
            "expected {want:?} (scale {scale:?}), got {got:?} ({error:.2} ULP > {tol_ulp})"
        ));
    }
    Ok(())
}

/// Known differential mismatches discovered in `special::edges`.
pub(super) const KNOWN_EDGES: &[KnownMismatch] = &[];
