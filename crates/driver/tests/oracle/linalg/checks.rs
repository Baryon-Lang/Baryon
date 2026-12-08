//! Complex arithmetic, matrix helpers, and differential verifiers for `solve`, `lu_factor`,
//! `lu_solve`, `det`, `inv`, and `cholesky`.

use super::{
    decode_i64s, decode_typed_as_c128, dtype_eps, load_input_c128, parse_baryon_shape,
    parse_json_shape,
};
use serde_json::Value;

/// Complex double-precision value used across real and complex matrix invariant checks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct C128 {
    /// Real component.
    pub(crate) re: f64,
    /// Imaginary component.
    pub(crate) im: f64,
}

impl C128 {
    /// Zero in the complex plane.
    pub(crate) const ZERO: Self = Self { re: 0.0, im: 0.0 };

    /// Multiplicative identity `1 + 0j`.
    pub(crate) const ONE: Self = Self { re: 1.0, im: 0.0 };

    /// Constructs `re + im * j`.
    pub(crate) const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    /// Complex conjugate `re - im * j`.
    pub(crate) const fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// Euclidean modulus `hypot(re, im)`.
    pub(crate) fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// Squared modulus `re^2 + im^2`.
    pub(crate) fn norm_sq(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    /// True if both components are finite.
    pub(crate) fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl std::ops::Add for C128 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl std::ops::Sub for C128 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl std::ops::Mul for C128 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

/// Converts a small matrix dimension into `f64` for tolerance scaling.
#[expect(
    clippy::cast_precision_loss,
    reason = "matrix dimensions in oracle tests are at most 32"
)]
pub(crate) fn dim_f64(dim: usize) -> f64 {
    dim.max(1) as f64
}

/// Computes `A @ B` for row-major matrices `A` (`rows x inner`) and `B` (`inner x cols`).
pub(crate) fn matmul(
    left: &[C128],
    right: &[C128],
    rows: usize,
    inner: usize,
    cols: usize,
) -> Vec<C128> {
    let mut out = vec![C128::ZERO; rows * cols];
    for row in 0..rows {
        for col in 0..cols {
            let mut sum = C128::ZERO;
            for idx in 0..inner {
                sum = sum + left[row * inner + idx] * right[idx * cols + col];
            }
            out[row * cols + col] = sum;
        }
    }
    out
}

/// Computes scaled Frobenius norm `||A||_F` without squaring overflow.
pub(crate) fn frob_norm(a: &[C128]) -> f64 {
    let scale = a.iter().map(|z| z.abs()).fold(0.0_f64, f64::max);
    if scale == 0.0 {
        return 0.0;
    }
    if !scale.is_finite() {
        return f64::INFINITY;
    }
    let inv = 1.0 / scale;
    let sum_sq: f64 = a
        .iter()
        .map(|z| C128::new(z.re * inv, z.im * inv).norm_sq())
        .sum();
    scale * sum_sq.sqrt()
}

/// Computes Frobenius norm of element-wise difference `||A - B||_F`.
pub(crate) fn diff_frob(a: &[C128], b: &[C128]) -> f64 {
    let diff: Vec<C128> = a.iter().zip(b).map(|(&x, &y)| x - y).collect();
    frob_norm(&diff)
}

/// Computes `||M - I_n||_F` for an `n x n` row-major matrix `M`.
pub(crate) fn identity_err(m: &[C128], n: usize) -> f64 {
    let mut delta = m.to_vec();
    for i in 0..n {
        delta[i * n + i] = delta[i * n + i] - C128::ONE;
    }
    frob_norm(&delta)
}

/// Splits an `"OK\t..."` payload emitted by Baryon into tab-separated tokens.
///
/// # Errors
///
/// Returns an error if the case failed or emitted an unexpected token count.
pub(crate) fn split_ok(payload: &str, expected_tokens: usize) -> Result<Vec<&str>, String> {
    let rest = payload
        .strip_prefix("OK\t")
        .ok_or_else(|| format!("expected OK payload, got `{payload}`"))?;
    let parts: Vec<&str> = rest.split('\t').collect();
    if parts.len() != expected_tokens {
        return Err(format!(
            "expected {expected_tokens} OK fields, got {}: `{payload}`",
            parts.len()
        ));
    }
    Ok(parts)
}

/// Verifies a `solve(a, b)` case against residual `||A X - B||` and `NumPy`'s solution.
///
/// # Errors
///
/// Returns an error if shapes disagree, values contain NaN/inf, residual exceeds backward-stable
/// bounds, or the difference from `NumPy` exceeds `cond(A) * eps`.
pub(crate) fn verify_solve(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 2)?;
    let got_shape = parse_baryon_shape(parts[0])?;
    let exp_shape = parse_json_shape(&case["expected_shape"])?;
    if got_shape != exp_shape {
        return Err(format!(
            "shape mismatch: got {got_shape:?}, expected {exp_shape:?}"
        ));
    }
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let got = decode_typed_as_c128(dtype, parts[1])?;
    let exp_hex = case["expected_hex"]
        .as_str()
        .ok_or("missing expected_hex")?;
    let exp = decode_typed_as_c128(dtype, exp_hex)?;
    if !got.iter().all(|z| z.is_finite()) {
        return Err("solve produced non-finite entry".to_owned());
    }
    let (a_shape, a) = load_input_c128(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let (b_shape, b) = load_input_c128(arrays, case["b"].as_str().ok_or("missing b")?)?;
    let n = a_shape[0];
    let rhs_cols = if b_shape.len() == 1 { 1 } else { b_shape[1] };
    let ax = matmul(&a, &got, n, n, rhs_cols);
    let res = diff_frob(&ax, &b);
    let norm_a = case["norm_a"].as_f64().ok_or("missing norm_a")?;
    let norm_b = case["norm_b"].as_f64().ok_or("missing norm_b")?;
    let norm_x = frob_norm(&got);
    let eps = dtype_eps(dtype);
    let residual_bound = 100.0 * dim_f64(n) * eps * (norm_a * norm_x + norm_b).max(1e-300);
    if res > residual_bound && (norm_a > 0.0 || norm_b > 0.0) {
        return Err(format!(
            "solve residual {res:.3e} > tol {residual_bound:.3e}"
        ));
    }
    let cond = case["cond"].as_f64().ok_or("missing cond")?;
    let err = diff_frob(&got, &exp);
    let scale = frob_norm(&exp).max(1.0);
    let oracle_bound = 400.0 * dim_f64(n) * eps * cond.max(1.0) * scale;
    if err > oracle_bound {
        return Err(format!(
            "solve diff vs NumPy {err:.3e} > tol {oracle_bound:.3e} (cond={cond:.3e})"
        ));
    }
    Ok(())
}

/// Verifies `lu_factor` and `lu_solve` (1D & 2D RHS) against `scipy.linalg` and `P^T L U == A`.
///
/// # Errors
///
/// Returns an error if pivot indices, `lu` entries, `P^T L U` reconstruction, or solved outputs
/// diverge beyond dtype bounds.
pub(crate) fn verify_lu(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 8)?;
    let n = usize::try_from(case["n"].as_u64().ok_or("missing n")?).map_err(|e| e.to_string())?;
    let cols = usize::try_from(case["rhs_cols"].as_u64().ok_or("missing rhs_cols")?)
        .map_err(|e| e.to_string())?;
    if parse_baryon_shape(parts[0])? != [n, n] || parse_baryon_shape(parts[2])? != [n] {
        return Err(format!(
            "lu_factor shape mismatch: `{}` `{}`",
            parts[0], parts[2]
        ));
    }
    if parse_baryon_shape(parts[4])? != [n] || parse_baryon_shape(parts[6])? != [n, cols] {
        return Err(format!(
            "lu_solve shape mismatch: `{}` `{}`",
            parts[4], parts[6]
        ));
    }
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let eps = dtype_eps(dtype);
    let got_lu = decode_typed_as_c128(dtype, parts[1])?;
    let exp_lu = decode_typed_as_c128(dtype, case["lu_hex"].as_str().ok_or("missing lu_hex")?)?;
    let got_piv = decode_i64s(parts[3])?;
    let exp_piv = decode_i64s(case["piv_hex"].as_str().ok_or("missing piv_hex")?)?;
    if got_piv != exp_piv {
        return Err(format!(
            "piv mismatch: got {got_piv:?}, expected {exp_piv:?}"
        ));
    }
    let cond = case["cond"].as_f64().ok_or("missing cond")?;
    let norm_lu = frob_norm(&exp_lu).max(1.0);
    let lu_diff = diff_frob(&got_lu, &exp_lu);
    let lu_tol = 400.0 * dim_f64(n) * eps * cond.max(1.0) * norm_lu;
    if lu_diff > lu_tol {
        return Err(format!("lu factor diff {lu_diff:.3e} > tol {lu_tol:.3e}"));
    }
    verify_lu_reconstruction(arrays, case, &got_lu, &got_piv, n, eps)?;
    let got_x1 = decode_typed_as_c128(dtype, parts[5])?;
    let exp_x1 = decode_typed_as_c128(dtype, case["x1_hex"].as_str().ok_or("missing x1_hex")?)?;
    let got_x2 = decode_typed_as_c128(dtype, parts[7])?;
    let exp_x2 = decode_typed_as_c128(dtype, case["x2_hex"].as_str().ok_or("missing x2_hex")?)?;
    let tol1 = 400.0 * dim_f64(n) * eps * cond.max(1.0) * frob_norm(&exp_x1).max(1.0);
    let tol2 = 400.0 * dim_f64(n) * eps * cond.max(1.0) * frob_norm(&exp_x2).max(1.0);
    let d1 = diff_frob(&got_x1, &exp_x1);
    if d1 > tol1 {
        return Err(format!("lu_solve 1D diff {d1:.3e} > tol {tol1:.3e}"));
    }
    let d2 = diff_frob(&got_x2, &exp_x2);
    if d2 > tol2 {
        return Err(format!("lu_solve 2D diff {d2:.3e} > tol {tol2:.3e}"));
    }
    Ok(())
}

/// Checks `P @ A == L @ U` for `lu_factor` output `(got_lu, got_piv)`.
///
/// # Errors
///
/// Returns an error if a pivot index is out of range or `||P A - L U||` exceeds tolerance.
fn verify_lu_reconstruction(
    arrays: &Value,
    case: &Value,
    lu: &[C128],
    piv: &[i64],
    n: usize,
    eps: f64,
) -> Result<(), String> {
    let (_, a) = load_input_c128(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let mut pa = a;
    for (k, &p_raw) in piv.iter().enumerate() {
        let p = usize::try_from(p_raw).map_err(|_| format!("negative pivot {p_raw}"))?;
        if p >= n {
            return Err(format!("pivot {p} out of range for n={n}"));
        }
        if p != k {
            for j in 0..n {
                pa.swap(k * n + j, p * n + j);
            }
        }
    }
    let mut l = vec![C128::ZERO; n * n];
    let mut u = vec![C128::ZERO; n * n];
    for i in 0..n {
        l[i * n + i] = C128::ONE;
        for j in 0..i {
            l[i * n + j] = lu[i * n + j];
        }
        for j in i..n {
            u[i * n + j] = lu[i * n + j];
        }
    }
    let prod = matmul(&l, &u, n, n, n);
    let err = diff_frob(&pa, &prod);
    let norm_a = case["norm_a"].as_f64().ok_or("missing norm_a")?;
    let tol = 100.0 * dim_f64(n) * eps * (frob_norm(&l) * frob_norm(&u) + norm_a).max(1e-300);
    if err > tol && norm_a > 0.0 {
        return Err(format!("||P A - L U|| = {err:.3e} > tol {tol:.3e}"));
    }
    Ok(())
}

/// Verifies `det(a)` against `NumPy` (`numpy.linalg.det`) including overflow/underflow limits.
///
/// # Errors
///
/// Returns an error if the determinant has wrong sign, non-finite mismatch, or relative error
/// exceeding condition-scaled bounds.
pub(crate) fn verify_det(case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 1)?;
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let got_vec = decode_typed_as_c128(dtype, parts[0])?;
    let exp_hex = case["expected_hex"]
        .as_str()
        .ok_or("missing expected_hex")?;
    let exp_vec = decode_typed_as_c128(dtype, exp_hex)?;
    let (got, exp) = (got_vec[0], exp_vec[0]);
    if exp.re.is_infinite() && exp.im == 0.0 {
        if got.re.is_infinite() && got.re.signum() == exp.re.signum() && got.im == 0.0 {
            return Ok(());
        }
        return Err(format!("expected {}, got ({}, {})", exp.re, got.re, got.im));
    }
    if !got.is_finite() {
        return Err(format!(
            "det produced non-finite ({}, {}) for finite expected ({}, {})",
            got.re, got.im, exp.re, exp.im
        ));
    }
    let exp_abs = exp.abs();
    if exp_abs == 0.0 {
        if got.abs() == 0.0 {
            return Ok(());
        }
        return Err(format!("expected zero det, got ({}, {})", got.re, got.im));
    }
    let eps = dtype_eps(dtype);
    let cond = case["cond"].as_f64().ok_or("missing cond")?;
    let cap = if dtype == "f32" { 1e-2 } else { 1e-5 };
    let tol = (400.0 * eps * cond.max(1.0)).min(cap);
    let rel = (got - exp).abs() / exp_abs;
    if rel > tol {
        return Err(format!(
            "det rel err {rel:.3e} > tol {tol:.3e}: got ({}, {}), exp ({}, {})",
            got.re, got.im, exp.re, exp.im
        ));
    }
    Ok(())
}

/// Verifies `inv(a)` against `A A^-1 == I`, `A^-1 A == I`, and `NumPy`.
///
/// # Errors
///
/// Returns an error on shape mismatch, non-finite output, large residual, or `NumPy` divergence.
pub(crate) fn verify_inv(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 2)?;
    let (a_shape, a) = load_input_c128(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let n = a_shape[0];
    if parse_baryon_shape(parts[0])? != [n, n] {
        return Err(format!("inv shape mismatch `{}` for n={n}", parts[0]));
    }
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let got = decode_typed_as_c128(dtype, parts[1])?;
    let exp = decode_typed_as_c128(dtype, case["expected_hex"].as_str().ok_or("missing hex")?)?;
    if !got.iter().all(|z| z.is_finite()) {
        return Err("inv produced non-finite entry".to_owned());
    }
    let eps = dtype_eps(dtype);
    let cond = case["cond"].as_f64().ok_or("missing cond")?;
    let norm_a = case["norm_a"].as_f64().ok_or("missing norm_a")?;
    let norm_inv = frob_norm(&got);
    let right_err = identity_err(&matmul(&a, &got, n, n, n), n);
    let left_err = identity_err(&matmul(&got, &a, n, n, n), n);
    let residual_bound = 200.0 * dim_f64(n) * eps * (norm_a * norm_inv).max(1.0);
    if right_err > residual_bound || left_err > residual_bound {
        return Err(format!(
            "inv residual right={right_err:.3e} left={left_err:.3e} > tol {residual_bound:.3e}"
        ));
    }
    let diff = diff_frob(&got, &exp);
    let oracle_bound = 400.0 * dim_f64(n) * eps * cond.max(1.0) * frob_norm(&exp).max(1.0);
    if diff > oracle_bound {
        return Err(format!(
            "inv diff vs NumPy {diff:.3e} > tol {oracle_bound:.3e}"
        ));
    }
    Ok(())
}

/// Verifies `cholesky(a)`: zero upper triangle, positive real diagonal, `L L^H == A_herm`, and
/// `NumPy` match.
///
/// # Errors
///
/// Returns an error if the upper triangle is nonzero, diagonal is non-positive, or reconstruction
/// fails.
pub(crate) fn verify_cholesky(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 2)?;
    let (a_shape, a_raw) = load_input_c128(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let n = a_shape[0];
    if parse_baryon_shape(parts[0])? != [n, n] {
        return Err(format!("cholesky shape mismatch `{}` for n={n}", parts[0]));
    }
    let dtype = case["dtype"].as_str().ok_or("missing dtype")?;
    let got = decode_typed_as_c128(dtype, parts[1])?;
    let exp = decode_typed_as_c128(dtype, case["expected_hex"].as_str().ok_or("missing hex")?)?;
    for i in 0..n {
        let diag = got[i * n + i];
        if !(diag.re > 0.0 && diag.im == 0.0) {
            return Err(format!(
                "cholesky diag [{i},{i}] = ({}, {}) not > 0",
                diag.re, diag.im
            ));
        }
        for j in (i + 1)..n {
            let up = got[i * n + j];
            if up.re != 0.0 || up.im != 0.0 {
                return Err(format!(
                    "cholesky upper [{i},{j}] = ({}, {}) != 0",
                    up.re, up.im
                ));
            }
        }
    }
    let a_herm = hermitianize_lower(&a_raw, n);
    let lh = conj_transpose(&got, n, n);
    let prod = matmul(&got, &lh, n, n, n);
    let rec_err = diff_frob(&prod, &a_herm);
    let norm_h = frob_norm(&a_herm);
    let eps = dtype_eps(dtype);
    let reconstruct_bound = 100.0 * dim_f64(n) * eps * norm_h.max(1e-300);
    if rec_err > reconstruct_bound && norm_h > 0.0 {
        return Err(format!(
            "||L L^H - A|| = {rec_err:.3e} > tol {reconstruct_bound:.3e}"
        ));
    }
    let cond = case["cond"].as_f64().ok_or("missing cond")?;
    let oracle_bound = 200.0 * dim_f64(n) * eps * cond.sqrt().max(1.0) * frob_norm(&exp).max(1.0);
    let diff = diff_frob(&got, &exp);
    if diff > oracle_bound {
        return Err(format!(
            "cholesky diff vs NumPy {diff:.3e} > tol {oracle_bound:.3e}"
        ));
    }
    Ok(())
}

/// Builds the Hermitian matrix defined by `A`'s lower triangle and real diagonal parts.
pub(crate) fn hermitianize_lower(a: &[C128], n: usize) -> Vec<C128> {
    let mut h = vec![C128::ZERO; n * n];
    for i in 0..n {
        h[i * n + i] = C128::new(a[i * n + i].re, 0.0);
        for j in 0..i {
            h[i * n + j] = a[i * n + j];
            h[j * n + i] = a[i * n + j].conj();
        }
    }
    h
}

/// Returns the conjugate transpose `A^H` of an `m x n` matrix `A`.
pub(crate) fn conj_transpose(a: &[C128], m: usize, n: usize) -> Vec<C128> {
    let mut out = vec![C128::ZERO; n * m];
    for i in 0..m {
        for j in 0..n {
            out[j * m + i] = a[i * n + j].conj();
        }
    }
    out
}
