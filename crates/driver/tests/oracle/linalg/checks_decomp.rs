//! Differential verifiers for `qr`, `svd`, and `svdvals`.

use super::checks::{
    C128, conj_transpose, diff_frob, dim_f64, frob_norm, identity_err, matmul, split_ok,
};
use super::{
    decode_typed_as_c128, dtype_eps, load_input_c128, parse_baryon_shape, parse_json_shape,
};
use serde_json::Value;

/// Verifies `qr(a)` shapes, upper-triangular `R`, real complex diagonal, `||Q R - A||_F`,
/// `||Q^H Q - I||_F`, and Householder sign/phase agreement with `NumPy`.
///
/// # Errors
///
/// Returns an error if shapes disagree, `R` has nonzero entries below the diagonal, `Q` is not
/// orthonormal, `Q R` fails to reconstruct `A`, or entries diverge from `NumPy` beyond bounds.
pub(crate) fn verify_qr(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 4)?;
    let orth_shape = parse_baryon_shape(parts[0])?;
    let tri_shape = parse_baryon_shape(parts[2])?;
    let want_orth_shape = parse_json_shape(&case["q_shape"])?;
    let want_tri_shape = parse_json_shape(&case["r_shape"])?;
    if orth_shape != want_orth_shape || tri_shape != want_tri_shape {
        return Err(format!(
            "qr shape mismatch: got ({orth_shape:?}, {tri_shape:?}), \
             exp ({want_orth_shape:?}, {want_tri_shape:?})"
        ));
    }
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let factor_q = decode_typed_as_c128(dtype, parts[1])?;
    let factor_r = decode_typed_as_c128(dtype, parts[3])?;
    if !factor_q
        .iter()
        .chain(factor_r.iter())
        .all(|z| z.is_finite())
    {
        return Err("qr produced non-finite entry".to_owned());
    }
    let (a_shape, matrix_a) = load_input_c128(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let (rows, cols) = (a_shape[0], a_shape[1]);
    let rank = rows.min(cols);
    for row in 0..rank {
        if dtype == "c128" && factor_r[row * cols + row].im != 0.0 {
            return Err(format!(
                "complex qr R[{row},{row}] has nonzero imag {}",
                factor_r[row * cols + row].im
            ));
        }
        for col in 0..row.min(cols) {
            let sub = factor_r[row * cols + col];
            if sub.re != 0.0 || sub.im != 0.0 {
                return Err(format!("qr R[{row},{col}] = ({}, {}) != 0", sub.re, sub.im));
            }
        }
    }
    let eps = dtype_eps(dtype);
    let norm_a = case["norm_a"].as_f64().ok_or("missing norm_a")?;
    let scale = dim_f64(rows.max(cols));
    let qr_prod = matmul(&factor_q, &factor_r, rows, rank, cols);
    let rec_err = diff_frob(&qr_prod, &matrix_a);
    let rec_tol = 200.0 * scale * eps * norm_a;
    if (norm_a == 0.0 && rec_err > 0.0) || (norm_a > 0.0 && rec_err > rec_tol) {
        return Err(format!("||Q R - A|| = {rec_err:.3e} > tol {rec_tol:.3e}"));
    }
    if rank > 0 {
        let qh = conj_transpose(&factor_q, rows, rank);
        let qhq = matmul(&qh, &factor_q, rank, rows, rank);
        let orth_err = identity_err(&qhq, rank);
        let orth_tol = 200.0 * scale * eps;
        if orth_err > orth_tol {
            return Err(format!(
                "||Q^H Q - I|| = {orth_err:.3e} > tol {orth_tol:.3e}"
            ));
        }
    }
    check_qr_entry_match(case, dtype, &factor_q, &factor_r, scale, eps, norm_a)
}

/// Checks Householder sign/phase match against `NumPy` for full-rank well-conditioned matrices.
///
/// # Errors
///
/// Returns an error if `Q` or `R` entries disagree with `NumPy` on well-conditioned full-rank
/// inputs where signs and phases are deterministic.
fn check_qr_entry_match(
    case: &Value,
    dtype: &str,
    factor_q: &[C128],
    factor_r: &[C128],
    scale: f64,
    eps: f64,
    norm_a: f64,
) -> Result<(), String> {
    let cid = case["id"].as_str().unwrap_or("");
    let cond = case["cond"].as_f64().unwrap_or(1.0);
    if cid.contains("rank_def") || cid.contains("zero") || norm_a == 0.0 || cond > 1e6 {
        return Ok(());
    }
    let q_ref = decode_typed_as_c128(dtype, case["q_hex"].as_str().ok_or("missing q_hex")?)?;
    let r_ref = decode_typed_as_c128(dtype, case["r_hex"].as_str().ok_or("missing r_hex")?)?;
    let orth_diff = diff_frob(factor_q, &q_ref);
    let orth_tol = 400.0 * scale * eps * frob_norm(&q_ref).max(1.0);
    if orth_diff > orth_tol {
        return Err(format!(
            "qr Q diff vs NumPy {orth_diff:.3e} > tol {orth_tol:.3e}"
        ));
    }
    let tri_diff = diff_frob(factor_r, &r_ref);
    let tri_tol = 400.0 * scale * eps * norm_a;
    if tri_diff > tri_tol {
        return Err(format!(
            "qr R diff vs NumPy {tri_diff:.3e} > tol {tri_tol:.3e}"
        ));
    }
    Ok(())
}

/// Verifies `svd` and `svdvals` against `NumPy`: shapes, descending singular values,
/// `||U S V^H - A||_F`, orthonormality of `U` and `Vh`, and `svdvals == s`.
///
/// # Errors
///
/// Returns an error if shapes disagree, singular values diverge or are unsorted, reconstruction
/// fails, `U`/`Vh` are not orthonormal, or `svdvals` differs from `svd`.
pub(crate) fn verify_svd(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 8)?;
    let left_shape = parse_baryon_shape(parts[0])?;
    let sigma_shape = parse_baryon_shape(parts[2])?;
    let right_shape = parse_baryon_shape(parts[4])?;
    let vals_shape = parse_baryon_shape(parts[6])?;
    let want_left = parse_json_shape(&case["u_shape"])?;
    let want_right = parse_json_shape(&case["vh_shape"])?;
    let rank = usize::try_from(case["s_len"].as_u64().ok_or("missing s_len")?)
        .map_err(|e| e.to_string())?;
    if left_shape != want_left
        || sigma_shape != [rank]
        || right_shape != want_right
        || vals_shape != [rank]
    {
        return Err(format!(
            "svd shape mismatch: got ({left_shape:?}, {sigma_shape:?}, \
             {right_shape:?}, {vals_shape:?})"
        ));
    }
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let left_u = decode_typed_as_c128(dtype, parts[1])?;
    let singular = decode_typed_as_c128(dtype, parts[3])?;
    let right_vh = decode_typed_as_c128(dtype, parts[5])?;
    let svdvals_got = decode_typed_as_c128(dtype, parts[7])?;
    if !left_u
        .iter()
        .chain(singular.iter())
        .chain(right_vh.iter())
        .chain(svdvals_got.iter())
        .all(|z| z.is_finite())
    {
        return Err("svd produced non-finite entry".to_owned());
    }
    let s_ref = decode_typed_as_c128(dtype, case["s_hex"].as_str().ok_or("missing s_hex")?)?;
    let (a_shape, matrix_a) = load_input_c128(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let (rows, cols) = (a_shape[0], a_shape[1]);
    let eps = dtype_eps(dtype);
    let max_dim = dim_f64(rows.max(cols));
    let max_s = case["max_s"].as_f64().ok_or("missing max_s")?;
    let s_tol = 400.0 * max_dim * eps * max_s;
    for idx in 0..rank {
        if singular[idx].re < 0.0 {
            return Err(format!(
                "negative singular value s[{idx}] = {}",
                singular[idx].re
            ));
        }
        if idx + 1 < rank && singular[idx].re < singular[idx + 1].re {
            return Err(format!(
                "singular values unsorted: {} < {}",
                singular[idx].re,
                singular[idx + 1].re
            ));
        }
        let s_err = (singular[idx].re - s_ref[idx].re).abs();
        if (max_s == 0.0 && s_err > 0.0) || (max_s > 0.0 && s_err > s_tol) {
            return Err(format!(
                "s[{idx}] mismatch: got {}, exp {}, err {s_err:.3e} > tol {s_tol:.3e}",
                singular[idx].re, s_ref[idx].re
            ));
        }
        if (singular[idx].re - svdvals_got[idx].re).abs() > 10.0 * eps * max_s.max(1e-300)
            && max_s > 0.0
        {
            return Err(format!(
                "svdvals != svd s[{idx}]: {} vs {}",
                svdvals_got[idx].re, singular[idx].re
            ));
        }
    }
    check_svd_matrices(
        &matrix_a,
        rows,
        cols,
        rank,
        &left_u,
        &left_shape,
        &singular,
        &right_vh,
        &right_shape,
        eps,
        case,
    )
}

/// Checks `||U S V^H - A||_F` and orthogonality of `U` and `Vh`.
///
/// # Errors
///
/// Returns an error if reconstruction or orthogonality error exceeds tolerance.
#[expect(
    clippy::too_many_arguments,
    reason = "matrix shapes and factors stay explicit"
)]
fn check_svd_matrices(
    matrix_a: &[C128],
    rows: usize,
    cols: usize,
    rank: usize,
    left_u: &[C128],
    left_shape: &[usize],
    singular: &[C128],
    right_vh: &[C128],
    right_shape: &[usize],
    eps: f64,
    case: &Value,
) -> Result<(), String> {
    let max_dim = dim_f64(rows.max(cols));
    let norm_a = case["norm_a"].as_f64().ok_or("missing norm_a")?;
    if rank > 0 {
        let mut scaled_u = vec![C128::ZERO; rows * rank];
        for row in 0..rows {
            for idx in 0..rank {
                scaled_u[row * rank + idx] = left_u[row * left_shape[1] + idx] * singular[idx];
            }
        }
        let mut thin_vh = vec![C128::ZERO; rank * cols];
        for idx in 0..rank {
            for col in 0..cols {
                thin_vh[idx * cols + col] = right_vh[idx * cols + col];
            }
        }
        let rec = matmul(&scaled_u, &thin_vh, rows, rank, cols);
        let rec_err = diff_frob(&rec, matrix_a);
        let rec_tol = 400.0 * max_dim * eps * norm_a;
        if (norm_a == 0.0 && rec_err > 0.0) || (norm_a > 0.0 && rec_err > rec_tol) {
            return Err(format!(
                "||U S V^H - A|| = {rec_err:.3e} > tol {rec_tol:.3e}"
            ));
        }
    }
    let orth_tol = 400.0 * max_dim * eps;
    if left_shape[1] > 0 && left_shape[0] > 0 {
        let left_h = conj_transpose(left_u, left_shape[0], left_shape[1]);
        let left_gram = matmul(&left_h, left_u, left_shape[1], left_shape[0], left_shape[1]);
        let left_err = identity_err(&left_gram, left_shape[1]);
        if left_err > orth_tol {
            return Err(format!(
                "||U^T U - I|| = {left_err:.3e} > tol {orth_tol:.3e}"
            ));
        }
    }
    if right_shape[0] > 0 && right_shape[1] > 0 {
        let right_v = conj_transpose(right_vh, right_shape[0], right_shape[1]);
        let right_gram = matmul(
            right_vh,
            &right_v,
            right_shape[0],
            right_shape[1],
            right_shape[0],
        );
        let right_err = identity_err(&right_gram, right_shape[0]);
        if right_err > orth_tol {
            return Err(format!(
                "||Vh Vh^T - I|| = {right_err:.3e} > tol {orth_tol:.3e}"
            ));
        }
    }
    Ok(())
}
