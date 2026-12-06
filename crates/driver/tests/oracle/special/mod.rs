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
pub(super) const KNOWN_EDGES: &[KnownMismatch] = &[
    KnownMismatch {
        case: "psi(-5e-324)",
        roadmap: "1.9.504",
        summary: "psi/digamma return NaN instead of inf on tiny negative subnormals",
    },
    KnownMismatch {
        case: "psi(-1e-315)",
        roadmap: "1.9.504",
        summary: "psi/digamma return NaN instead of inf on tiny negative subnormals",
    },
    KnownMismatch {
        case: "digamma(-5e-324)",
        roadmap: "1.9.504",
        summary: "psi/digamma return NaN instead of inf on tiny negative subnormals",
    },
    KnownMismatch {
        case: "digamma(-1e-315)",
        roadmap: "1.9.504",
        summary: "psi/digamma return NaN instead of inf on tiny negative subnormals",
    },
    KnownMismatch {
        case: "y0(5e-324)",
        roadmap: "1.9.505",
        summary: "y0 loses precision or overflows to -inf via log(0.5 * x) on subnormals",
    },
    KnownMismatch {
        case: "y0(1e-315)",
        roadmap: "1.9.505",
        summary: "y0 loses precision or overflows to -inf via log(0.5 * x) on subnormals",
    },
    KnownMismatch {
        case: "y1(5e-324)",
        roadmap: "1.9.506",
        summary: "y1(5e-324) returns NaN from log(0.5 * x) * j1(x) instead of -inf",
    },
    KnownMismatch {
        case: "jn(3.0,5e-324)",
        roadmap: "1.9.507",
        summary: "jn(3, 5e-324) returns NaN from Miller recurrence 2*k/x overflow",
    },
    KnownMismatch {
        case: "jv(0.5,5e-324)",
        roadmap: "1.9.508",
        summary: "jv/iv/jve/ive(0.5, 5e-324) underflow to 0.0 via pow(x / 2.0, nu)",
    },
    KnownMismatch {
        case: "iv(0.5,5e-324)",
        roadmap: "1.9.508",
        summary: "jv/iv/jve/ive(0.5, 5e-324) underflow to 0.0 via pow(x / 2.0, nu)",
    },
    KnownMismatch {
        case: "jve(0.5,5e-324)",
        roadmap: "1.9.508",
        summary: "jv/iv/jve/ive(0.5, 5e-324) underflow to 0.0 via pow(x / 2.0, nu)",
    },
    KnownMismatch {
        case: "ive(0.5,5e-324)",
        roadmap: "1.9.508",
        summary: "jv/iv/jve/ive(0.5, 5e-324) underflow to 0.0 via pow(x / 2.0, nu)",
    },
    KnownMismatch {
        case: "spherical_in(1,-inf,deriv=True)",
        roadmap: "1.9.509",
        summary: "spherical_in(n, -inf, derivative=True) has inverted parity for n >= 1",
    },
    KnownMismatch {
        case: "spherical_in(2,-inf,deriv=True)",
        roadmap: "1.9.509",
        summary: "spherical_in(n, -inf, derivative=True) has inverted parity for n >= 1",
    },
    KnownMismatch {
        case: "zeta(-5e-324)",
        roadmap: "1.9.510",
        summary: "zeta/zetac fail on tiny negative subnormals (0.0 or -inf instead of -0.5/-1.5)",
    },
    KnownMismatch {
        case: "zeta(-1e-315)",
        roadmap: "1.9.510",
        summary: "zeta/zetac fail on tiny negative subnormals (0.0 or -inf instead of -0.5/-1.5)",
    },
    KnownMismatch {
        case: "zeta(-2.225e-308)",
        roadmap: "1.9.510",
        summary: "zeta/zetac fail on tiny negative subnormals (0.0 or -inf instead of -0.5/-1.5)",
    },
    KnownMismatch {
        case: "zetac(-5e-324)",
        roadmap: "1.9.510",
        summary: "zeta/zetac fail on tiny negative subnormals (0.0 or -inf instead of -0.5/-1.5)",
    },
    KnownMismatch {
        case: "zetac(-1e-315)",
        roadmap: "1.9.510",
        summary: "zeta/zetac fail on tiny negative subnormals (0.0 or -inf instead of -0.5/-1.5)",
    },
    KnownMismatch {
        case: "zetac(-2.225e-308)",
        roadmap: "1.9.510",
        summary: "zeta/zetac fail on tiny negative subnormals (0.0 or -inf instead of -0.5/-1.5)",
    },
    KnownMismatch {
        case: "kolmogorov(5e-324)",
        roadmap: "1.9.511",
        summary: "kolmogorov returns NaN instead of 1.0 on tiny positive subnormals",
    },
    KnownMismatch {
        case: "kolmogorov(1e-315)",
        roadmap: "1.9.511",
        summary: "kolmogorov returns NaN instead of 1.0 on tiny positive subnormals",
    },
    KnownMismatch {
        case: "eval_genlaguerre(0.0,0.5,nan)",
        roadmap: "1.9.512",
        summary: "eval_genlaguerre(0, alpha, nan) returns 1.0 instead of NaN",
    },
];
