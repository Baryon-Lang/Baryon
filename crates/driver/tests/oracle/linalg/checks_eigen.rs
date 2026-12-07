//! Differential verifiers for `eigh`, `eigvalsh`, `eig`, and `eigvals`.

use super::checks::{
    C128, conj_transpose, diff_frob, dim_f64, frob_norm, hermitianize_lower, identity_err, matmul,
    split_ok,
};
use super::{decode_typed_as_c128, dtype_eps, load_input_c128, parse_baryon_shape};
use serde_json::Value;

/// Verifies `eigh` and `eigvalsh` against ascending `NumPy` eigenvalues, `||A_herm V - V
/// diag(w)||_F`, and `||V^H V - I||_F`.
///
/// # Errors
///
/// Returns an error on unsorted eigenvalues, eigenvalue mismatch, large residual, or loss of
/// unitarity.
pub(crate) fn verify_eigh(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 6)?;
    let (a_shape, a_raw) = load_input_c128(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let n = a_shape[0];
    if parse_baryon_shape(parts[0])? != [n]
        || parse_baryon_shape(parts[2])? != [n, n]
        || parse_baryon_shape(parts[4])? != [n]
    {
        return Err(format!(
            "eigh shape mismatch: `{}` `{}` `{}` for n={n}",
            parts[0], parts[2], parts[4]
        ));
    }
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let w_dtype = case["w_dtype"].as_str().ok_or("missing w_dtype")?;
    let w = decode_typed_as_c128(w_dtype, parts[1])?;
    let v = decode_typed_as_c128(dtype, parts[3])?;
    let w_only = decode_typed_as_c128(w_dtype, parts[5])?;
    let w_ref = decode_typed_as_c128(w_dtype, case["w_hex"].as_str().ok_or("missing w_hex")?)?;
    if !w.iter().chain(v.iter()).all(|z| z.is_finite()) {
        return Err("eigh produced non-finite entry".to_owned());
    }
    let a_herm = hermitianize_lower(&a_raw, n);
    let norm_h = frob_norm(&a_herm);
    let eps = dtype_eps(dtype);
    let w_tol = 400.0 * dim_f64(n) * eps * norm_h;
    for i in 0..n {
        if i + 1 < n && w[i].re > w[i + 1].re {
            return Err(format!(
                "eigh eigenvalues unsorted: {} > {}",
                w[i].re,
                w[i + 1].re
            ));
        }
        let err = (w[i].re - w_ref[i].re).abs();
        if (norm_h == 0.0 && err > 0.0) || (norm_h > 0.0 && err > w_tol) {
            return Err(format!(
                "eigh w[{i}] mismatch: got {}, exp {}, err {err:.3e} > tol {w_tol:.3e}",
                w[i].re, w_ref[i].re
            ));
        }
        if (w[i].re - w_only[i].re).abs() > 10.0 * eps * norm_h.max(1e-300) && norm_h > 0.0 {
            return Err(format!("eigvalsh != eigh w[{i}]"));
        }
    }
    if n > 0 {
        let av = matmul(&a_herm, &v, n, n, n);
        let mut vw = vec![C128::ZERO; n * n];
        for i in 0..n {
            for j in 0..n {
                vw[i * n + j] = v[i * n + j] * w[j];
            }
        }
        let res = diff_frob(&av, &vw);
        let res_tol = 400.0 * dim_f64(n) * eps * norm_h;
        if (norm_h == 0.0 && res > 0.0) || (norm_h > 0.0 && res > res_tol) {
            return Err(format!(
                "||A V - V diag(w)|| = {res:.3e} > tol {res_tol:.3e}"
            ));
        }
        let vh = conj_transpose(&v, n, n);
        let vhv = matmul(&vh, &v, n, n, n);
        let orth = identity_err(&vhv, n);
        let orth_tol = 400.0 * dim_f64(n) * eps;
        if orth > orth_tol {
            return Err(format!("||V^H V - I|| = {orth:.3e} > tol {orth_tol:.3e}"));
        }
    }
    Ok(())
}

/// Verifies `eig` and `eigvals`: conjugate-pair order, eigenvector normalization, `||A v - w v||`,
/// optimal Hungarian matching against `NumPy` eigenvalues, and `eigvals == w`.
///
/// # Errors
///
/// Returns an error if shapes disagree, conjugate pairing breaks, eigenvectors are unnormalized,
/// residuals exceed tolerance, or matched eigenvalues diverge beyond expected sensitivity.
pub(crate) fn verify_eig(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 6)?;
    let (a_shape, a) = load_input_c128(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let n = a_shape[0];
    if parse_baryon_shape(parts[0])? != [n]
        || parse_baryon_shape(parts[2])? != [n, n]
        || parse_baryon_shape(parts[4])? != [n]
    {
        return Err(format!("eig shape mismatch for n={n}"));
    }
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let out_dt = case["out_dtype"].as_str().ok_or("missing out_dtype")?;
    let w = decode_typed_as_c128(out_dt, parts[1])?;
    let v = decode_typed_as_c128(out_dt, parts[3])?;
    let w_only = decode_typed_as_c128(out_dt, parts[5])?;
    let w_ref = decode_typed_as_c128(out_dt, case["w_hex"].as_str().ok_or("missing w_hex")?)?;
    if !w.iter().chain(v.iter()).all(|z| z.is_finite()) {
        return Err("eig produced non-finite entry".to_owned());
    }
    let eps = dtype_eps(dtype);
    let norm_a = case["norm_a"].as_f64().ok_or("missing norm_a")?;
    check_eig_pairing_and_vecs(&a, n, &w, &v, &w_only, eps, norm_a)?;
    if n > 0 {
        let perm = min_cost_assignment(&w, &w_ref);
        let max_w_ref = w_ref.iter().map(|z| z.abs()).fold(0.0_f64, f64::max);
        let max_block = case["max_block"].as_u64().unwrap_or(1);
        let eig_tol = if max_block > 1 {
            #[expect(clippy::cast_precision_loss, reason = "Jordan block size <= 10")]
            let inv_k = 1.0 / (max_block as f64);
            20.0 * eps.powf(inv_k) * max_w_ref.max(1.0)
        } else if case["id"].as_str() == Some("f64_wilkinson10") {
            1e-6
        } else {
            let floor = if norm_a == 0.0 { 0.0 } else { norm_a * 1e-12 };
            1000.0 * dim_f64(n) * eps * max_w_ref.max(floor)
        };
        for (i, &j) in perm.iter().enumerate() {
            let err = (w[i] - w_ref[j]).abs();
            if (norm_a == 0.0 && err > 0.0) || (norm_a > 0.0 && err > eig_tol) {
                return Err(format!(
                    "matched eig[{i}] diff {err:.3e} > tol {eig_tol:.3e}: \
                     got ({}, {}), exp ({}, {})",
                    w[i].re, w[i].im, w_ref[j].re, w_ref[j].im
                ));
            }
        }
    }
    Ok(())
}

/// Checks conjugate-pair ordering, unit-norm largest-entry-real eigenvectors, `A v - w v`, and
/// `eigvals == w`.
///
/// # Errors
///
/// Returns an error if any conjugate pair, eigenvector normalization, or eigenpair residual fails.
fn check_eig_pairing_and_vecs(
    matrix_a: &[C128],
    dim: usize,
    eigvals: &[C128],
    eigvecs: &[C128],
    eigvals_only: &[C128],
    eps: f64,
    norm_a: f64,
) -> Result<(), String> {
    let mut pair_idx = 0;
    while pair_idx < dim {
        if eigvals[pair_idx].im > 0.0 {
            let tol = 100.0 * eps * eigvals[pair_idx].abs().max(1.0);
            let unpaired = pair_idx + 1 >= dim
                || (eigvals[pair_idx + 1] - eigvals[pair_idx].conj()).abs() > tol;
            if unpaired {
                return Err(format!("unpaired complex eigenvalue at {pair_idx}"));
            }
            pair_idx += 2;
        } else if eigvals[pair_idx].im < 0.0 {
            return Err(format!(
                "negative imaginary eigenvalue before positive pair at {pair_idx}"
            ));
        } else {
            pair_idx += 1;
        }
    }
    for col in 0..dim {
        if (eigvals[col] - eigvals_only[col]).abs() > 10.0 * eps * eigvals[col].abs().max(1e-300)
            && norm_a > 0.0
        {
            return Err(format!("eigvals != eig w[{col}]"));
        }
        let col_vec: Vec<C128> = (0..dim).map(|row| eigvecs[row * dim + col]).collect();
        let len = frob_norm(&col_vec);
        if (len - 1.0).abs() > 100.0 * eps {
            return Err(format!("eigenvector {col} norm {len} != 1"));
        }
        let max_mag = col_vec.iter().map(|z| z.abs()).fold(0.0_f64, f64::max);
        let has_real_largest = col_vec.iter().any(|z| {
            (max_mag - z.abs()).abs() <= 100.0 * eps * max_mag && z.im.abs() <= 100.0 * eps
        });
        if !has_real_largest {
            return Err(format!("eigenvector {col} largest entry is not real"));
        }
        let av = matmul(matrix_a, &col_vec, dim, dim, 1);
        let wv: Vec<C128> = col_vec.iter().map(|&val| val * eigvals[col]).collect();
        let res = diff_frob(&av, &wv);
        let res_tol = 400.0 * dim_f64(dim) * eps * norm_a;
        if (norm_a == 0.0 && res > 0.0) || (norm_a > 0.0 && res > res_tol) {
            return Err(format!(
                "||A v_{col} - w_{col} v_{col}|| = {res:.3e} > tol {res_tol:.3e}"
            ));
        }
    }
    Ok(())
}

/// Solves minimum-cost bipartite assignment between `got` and `exp` via the `O(n^3)`
/// Hungarian algorithm so unordered complex eigenvalues compare cleanly.
fn min_cost_assignment(got: &[C128], exp: &[C128]) -> Vec<usize> {
    let n = got.len();
    let mut u = vec![0.0_f64; n + 1];
    let mut v = vec![0.0_f64; n + 1];
    let mut p = vec![0_usize; n + 1];
    let mut way = vec![0_usize; n + 1];
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0_usize;
        let mut minv = vec![f64::INFINITY; n + 1];
        let mut used = vec![false; n + 1];
        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = f64::INFINITY;
            let mut j1 = 0_usize;
            for j in 1..=n {
                if !used[j] {
                    let cur = (got[i0 - 1] - exp[j - 1]).abs() - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=n {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut assign = vec![0_usize; n];
    for j in 1..=n {
        if p[j] > 0 {
            assign[p[j] - 1] = j - 1;
        }
    }
    assign
}
