//! Exact IEEE-754 bit verifiers and `mpmath` differential checks for `stats` (`median`,
//! `quantile`, `percentile`, `average`, `histogram`, `cov`, `corrcoef`) and array reduction
//! methods (`mean`, `var`, `std`).

use super::{
    decode_f32_raw, decode_f64s, decode_i64s, parse_baryon_shape, parse_json_shape, split_ok,
};
use serde_json::Value;

/// Verifies that two `f64` slices are bit-for-bit identical in IEEE-754 (NaNs match NaNs).
///
/// # Errors
///
/// Returns an error on length mismatch, NaN mismatch, or any differing 64-bit representation.
pub(crate) fn check_f64_bits(got: &[f64], exp: &[f64], label: &str) -> Result<(), String> {
    if got.len() != exp.len() {
        return Err(format!(
            "{label}: length mismatch (got {}, exp {})",
            got.len(),
            exp.len()
        ));
    }
    for (idx, (&g, &e)) in got.iter().zip(exp).enumerate() {
        if e.is_nan() && g.is_nan() {
            continue;
        }
        if g.to_bits() != e.to_bits() {
            return Err(format!(
                "{label}[{idx}]: bit diff got {g:?} ({:#018x}), exp {e:?} ({:#018x})",
                g.to_bits(),
                e.to_bits()
            ));
        }
    }
    Ok(())
}

/// Verifies that two `f32` slices are bit-for-bit identical in IEEE-754 (NaNs match NaNs).
///
/// # Errors
///
/// Returns an error on length mismatch, NaN mismatch, or any differing 32-bit representation.
pub(crate) fn check_f32_bits(got: &[f32], exp: &[f32], label: &str) -> Result<(), String> {
    if got.len() != exp.len() {
        return Err(format!(
            "{label}: length mismatch (got {}, exp {})",
            got.len(),
            exp.len()
        ));
    }
    for (idx, (&g, &e)) in got.iter().zip(exp).enumerate() {
        if e.is_nan() && g.is_nan() {
            continue;
        }
        if g.to_bits() != e.to_bits() {
            return Err(format!(
                "{label}[{idx}]: bit diff got {g:?} ({:#010x}), exp {e:?} ({:#010x})",
                g.to_bits(),
                e.to_bits()
            ));
        }
    }
    Ok(())
}

/// Verifies a scalar `f64` case (`median`, `quantile`, `percentile`, `average`) bit for bit.
///
/// # Errors
///
/// Returns an error if the output payload is malformed or differs in any IEEE-754 bit.
pub(crate) fn verify_scalar_f64(case: &Value, payload: &str, label: &str) -> Result<(), String> {
    let parts = split_ok(payload, 1)?;
    let got = decode_f64s(parts[0])?;
    let exp_hex = case["expected_hex"]
        .as_str()
        .ok_or("missing expected_hex")?;
    let exp = decode_f64s(exp_hex)?;
    check_f64_bits(&got, &exp, label)
}

/// Verifies `histogram(a, bins)` counts (`i64`) and edges (`f64`) bit for bit against `NumPy`.
///
/// # Errors
///
/// Returns an error if `NumPy` expected success/failure disagrees, shapes disagree, counts differ,
/// or any edge differs in IEEE-754 bits.
pub(crate) fn verify_histogram(case: &Value, payload: &str) -> Result<(), String> {
    let expect_ok = case["expect_ok"].as_bool().unwrap_or(true);
    if !expect_ok {
        return Err("histogram case expected failure in NumPy".to_owned());
    }
    let parts = split_ok(payload, 4)?;
    let bins = usize::try_from(case["bins"].as_u64().ok_or("missing bins")?)
        .map_err(|err| err.to_string())?;
    if parse_baryon_shape(parts[0])? != [bins] || parse_baryon_shape(parts[2])? != [bins + 1] {
        return Err(format!(
            "histogram shape mismatch: `{}` `{}` for bins={bins}",
            parts[0], parts[2]
        ));
    }
    let got_counts = decode_i64s(parts[1])?;
    let exp_counts = decode_i64s(case["counts_hex"].as_str().ok_or("missing counts_hex")?)?;
    if got_counts != exp_counts {
        return Err(format!(
            "histogram counts mismatch: got {got_counts:?}, exp {exp_counts:?}"
        ));
    }
    let got_edges = decode_f64s(parts[3])?;
    let exp_edges = decode_f64s(case["edges_hex"].as_str().ok_or("missing edges_hex")?)?;
    check_f64_bits(&got_edges, &exp_edges, "histogram.edges")
}

/// Compares a `2 x 2` covariance or correlation matrix against a reference slice within
/// relative tolerance, preserving NaN and signed-infinity parity.
///
/// # Errors
///
/// Returns an error on NaN/infinity mismatch or relative error exceeding `rel_tol`.
fn check_matrix_2x2(
    got: &[f64],
    exp: &[f64],
    rel_tol: f64,
    label: &str,
    check_unit_bounds: bool,
) -> Result<(), String> {
    if got.len() != 4 || exp.len() != 4 {
        return Err(format!("{label}: expected 4 entries"));
    }
    for idx in 0..4 {
        let (g, e) = (got[idx], exp[idx]);
        if check_unit_bounds && g.is_finite() && !(-1.0..=1.0).contains(&g) {
            return Err(format!("{label}[{idx}] = {g} outside [-1, 1]"));
        }
        if e.is_nan() {
            if !g.is_nan() {
                return Err(format!("{label}[{idx}]: expected NaN, got {g}"));
            }
            continue;
        }
        if e.is_infinite() {
            if !g.is_infinite() || g.signum() != e.signum() {
                return Err(format!("{label}[{idx}]: expected {e}, got {g}"));
            }
            continue;
        }
        if !g.is_finite() {
            return Err(format!("{label}[{idx}]: expected finite {e}, got {g}"));
        }
        if e == 0.0 {
            if g != 0.0 {
                return Err(format!("{label}[{idx}]: expected 0.0, got {g}"));
            }
            continue;
        }
        let rel = (g - e).abs() / e.abs();
        if rel > rel_tol {
            return Err(format!(
                "{label}[{idx}]: got {g}, exp {e}, rel err {rel:.3e} > tol {rel_tol:.3e}"
            ));
        }
    }
    Ok(())
}

/// Verifies `cov(x, y)` and `corrcoef(x, y)` against `NumPy` (to 14+ significant digits) and
/// optional 50-digit `mpmath` values.
///
/// # Errors
///
/// Returns an error if shapes are not `[2, 2]`, `corrcoef` leaves `[-1, 1]`, or entries diverge
/// beyond BLAS/pairwise tolerance.
pub(crate) fn verify_cov_corr(case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 4)?;
    if parse_baryon_shape(parts[0])? != [2, 2] || parse_baryon_shape(parts[2])? != [2, 2] {
        return Err(format!(
            "cov/corr shape mismatch: `{}` `{}`",
            parts[0], parts[2]
        ));
    }
    let got_cov = decode_f64s(parts[1])?;
    let got_corr = decode_f64s(parts[3])?;
    let np_cov = decode_f64s(case["cov_np_hex"].as_str().ok_or("missing cov_np_hex")?)?;
    let np_corr = decode_f64s(case["corr_np_hex"].as_str().ok_or("missing corr_np_hex")?)?;
    check_matrix_2x2(&got_cov, &np_cov, 1e-13, "cov vs numpy", false)?;
    check_matrix_2x2(&got_corr, &np_corr, 1e-13, "corrcoef vs numpy", true)?;
    if let Some(mp_cov_hex) = case["cov_mp_hex"].as_str() {
        let mp_cov = decode_f64s(mp_cov_hex)?;
        check_matrix_2x2(&got_cov, &mp_cov, 1e-12, "cov vs mpmath", false)?;
    }
    if let Some(mp_corr_hex) = case["corr_mp_hex"].as_str() {
        let mp_corr = decode_f64s(mp_corr_hex)?;
        check_matrix_2x2(&got_corr, &mp_corr, 1e-12, "corrcoef vs mpmath", true)?;
    }
    Ok(())
}

/// Verifies an array reduction (`mean`, `var`, `std`) for exact shape and exact `NumPy` IEEE-754
/// bit equality (`f64` or `f32`), plus optional `mpmath` 50-digit check.
///
/// # Errors
///
/// Returns an error on shape mismatch, any IEEE-754 bit mismatch vs `NumPy`, or `mpmath` drift.
pub(crate) fn verify_reduction(case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 2)?;
    let got_shape = parse_baryon_shape(parts[0])?;
    let exp_shape = parse_json_shape(&case["expected_shape"])?;
    if got_shape != exp_shape {
        return Err(format!(
            "reduction shape mismatch: got {got_shape:?}, exp {exp_shape:?}"
        ));
    }
    let out_dt = case["out_dtype"].as_str().ok_or("missing out_dtype")?;
    let exp_hex = case["expected_hex"]
        .as_str()
        .ok_or("missing expected_hex")?;
    let cid = case["id"].as_str().unwrap_or("unknown");
    if out_dt == "f32" {
        let got = decode_f32_raw(parts[1])?;
        let exp = decode_f32_raw(exp_hex)?;
        check_f32_bits(&got, &exp, cid)?;
    } else {
        let got = decode_f64s(parts[1])?;
        let exp = decode_f64s(exp_hex)?;
        check_f64_bits(&got, &exp, cid)?;
        if let Some(mp_hex) = case["mp_hex"].as_str() {
            let mp = decode_f64s(mp_hex)?;
            let rel_tol = 1e-12;
            let (g, m) = (got[0], mp[0]);
            if m.is_finite() && g.is_finite() && m != 0.0 {
                let rel = (g - m).abs() / m.abs();
                if rel > rel_tol {
                    return Err(format!("{cid}: mpmath rel err {rel:.3e} > {rel_tol:.3e}"));
                }
            }
        }
    }
    Ok(())
}
