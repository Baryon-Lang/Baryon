//! Complex arithmetic, Parseval energy helpers, and differential verifiers for 1D FFT
//! transforms (`fft`, `ifft`, `rfft`, `irfft`, `fftfreq`, `rfftfreq`) against `numpy.fft`,
//! `scipy.fft`, and `mpmath`.

use super::{decode_c128s, decode_f64s, parse_baryon_shape, split_ok};
use serde_json::Value;

/// Double-precision complex value used across FFT invariant and oracle checks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct C128 {
    /// Real component.
    pub(crate) re: f64,
    /// Imaginary component.
    pub(crate) im: f64,
}

impl C128 {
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

    /// True when both real and imaginary components are finite.
    pub(crate) fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl std::ops::Sub for C128 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
}

/// Computes scale-safe tolerance for complex or real FFT comparisons, respecting subnormal
/// quanta (`f64::from_bits(1)`) when magnitudes approach `1e-310`.
pub(crate) fn fft_tol(scale: f64, dim_factor: f64) -> f64 {
    if scale == 0.0 {
        return 0.0;
    }
    let quantum = f64::from_bits(1);
    (256.0 * dim_factor * f64::EPSILON * scale).max(512.0 * quantum)
}

/// Computes `max_i |a[i] - b[i]|` across two complex slices of equal length.
///
/// # Errors
///
/// Returns an error if the slice lengths differ.
pub(crate) fn max_c128_diff(a: &[C128], b: &[C128], label: &str) -> Result<f64, String> {
    if a.len() != b.len() {
        return Err(format!(
            "{label}: length mismatch ({} vs {})",
            a.len(),
            b.len()
        ));
    }
    Ok(a.iter()
        .zip(b)
        .map(|(&x, &y)| (x - y).abs())
        .fold(0.0_f64, f64::max))
}

/// Computes `max_i |a[i] - b[i]|` across two `f64` slices of equal length.
///
/// # Errors
///
/// Returns an error if the slice lengths differ.
pub(crate) fn max_f64_diff(a: &[f64], b: &[f64], label: &str) -> Result<f64, String> {
    if a.len() != b.len() {
        return Err(format!(
            "{label}: length mismatch ({} vs {})",
            a.len(),
            b.len()
        ));
    }
    Ok(a.iter()
        .zip(b)
        .map(|(&x, &y)| (x - y).abs())
        .fold(0.0_f64, f64::max))
}

/// Computes scaled root-energy `sqrt(sum |x[i]|^2)` without squaring overflow or underflow.
pub(crate) fn root_energy_c128(xs: &[C128]) -> f64 {
    let scale = xs.iter().map(|z| z.abs()).fold(0.0_f64, f64::max);
    if scale == 0.0 {
        return 0.0;
    }
    if !scale.is_finite() {
        return f64::INFINITY;
    }
    let inv = 1.0 / scale;
    let sum_sq: f64 = xs
        .iter()
        .map(|z| {
            let sr = z.re * inv;
            let si = z.im * inv;
            sr * sr + si * si
        })
        .sum();
    scale * sum_sq.sqrt()
}

/// Computes scaled root-energy `sqrt(sum x[i]^2)` for real slices without squaring overflow.
fn root_energy_f64(xs: &[f64]) -> f64 {
    let scale = xs.iter().map(|x| x.abs()).fold(0.0_f64, f64::max);
    if scale == 0.0 {
        return 0.0;
    }
    if !scale.is_finite() {
        return f64::INFINITY;
    }
    let inv = 1.0 / scale;
    let sum_sq: f64 = xs.iter().map(|x| (x * inv) * (x * inv)).sum();
    scale * sum_sq.sqrt()
}

/// Computes scaled root-energy of an `rfft` half-spectrum (`|X[0]|^2 + 2*sum |X[k]|^2 + Nyq`).
fn root_energy_rfft(spec: &[C128], n: usize) -> f64 {
    let scale = spec.iter().map(|z| z.abs()).fold(0.0_f64, f64::max);
    if scale == 0.0 {
        return 0.0;
    }
    if !scale.is_finite() {
        return f64::INFINITY;
    }
    let inv = 1.0 / scale;
    let mut sum_sq = 0.0_f64;
    for (k, z) in spec.iter().enumerate() {
        let sr = z.re * inv;
        let si = z.im * inv;
        let w = if k == 0 || (n.is_multiple_of(2) && k == n / 2) {
            1.0
        } else {
            2.0
        };
        sum_sq += w * (sr * sr + si * si);
    }
    scale * sum_sq.sqrt()
}

/// Checks Parseval's identity `||X||_2 == sqrt(n) * ||x||_2` in root-energy form.
///
/// # Errors
///
/// Returns an error if the relative root-energy mismatch exceeds tolerance.
pub(crate) fn check_parseval_roots(
    lhs: f64,
    rhs: f64,
    factor: f64,
    label: &str,
) -> Result<(), String> {
    if rhs == 0.0 {
        if lhs == 0.0 {
            return Ok(());
        }
        return Err(format!(
            "{label}: Parseval non-zero energy {lhs} for zero input"
        ));
    }
    let rel = (lhs - rhs).abs() / rhs;
    let tol = 256.0 * factor * f64::EPSILON;
    if rel > tol {
        return Err(format!(
            "{label}: Parseval root-energy rel err {rel:.3e} > tol {tol:.3e} ({lhs} vs {rhs})"
        ));
    }
    Ok(())
}

/// Compares 1D `fft`/`ifft` outputs against `numpy.fft`, `scipy.fft`, and optional `mpmath`.
fn check_fft_1d_oracles(
    case: &Value,
    forward: &[C128],
    inverse: &[C128],
    f_tol: f64,
    i_tol: f64,
) -> Result<(), String> {
    let np_fwd = decode_c128s(case["fft_np_hex"].as_str().ok_or("missing fft_np_hex")?)?;
    let sp_fwd = decode_c128s(case["fft_sp_hex"].as_str().ok_or("missing fft_sp_hex")?)?;
    let np_inv = decode_c128s(case["ifft_np_hex"].as_str().ok_or("missing ifft_np_hex")?)?;
    let sp_inv = decode_c128s(case["ifft_sp_hex"].as_str().ok_or("missing ifft_sp_hex")?)?;
    for (label, diff, tol) in [
        (
            "fft vs numpy",
            max_c128_diff(forward, &np_fwd, "fft_np")?,
            f_tol,
        ),
        (
            "fft vs scipy",
            max_c128_diff(forward, &sp_fwd, "fft_sp")?,
            f_tol,
        ),
        (
            "ifft vs numpy",
            max_c128_diff(inverse, &np_inv, "ifft_np")?,
            i_tol,
        ),
        (
            "ifft vs scipy",
            max_c128_diff(inverse, &sp_inv, "ifft_sp")?,
            i_tol,
        ),
    ] {
        if diff > tol {
            return Err(format!("{label}: max err {diff:.3e} > tol {tol:.3e}"));
        }
    }
    if let Some(mp_hex) = case["mpmath_fft_hex"].as_str() {
        let mp_fwd = decode_c128s(mp_hex)?;
        let diff = max_c128_diff(forward, &mp_fwd, "fft_mp")?;
        if diff > f_tol {
            return Err(format!(
                "fft vs mpmath: max err {diff:.3e} > tol {f_tol:.3e}"
            ));
        }
    }
    if let Some(mp_ihex) = case["mpmath_ifft_hex"].as_str() {
        let mp_inv = decode_c128s(mp_ihex)?;
        let diff = max_c128_diff(inverse, &mp_inv, "ifft_mp")?;
        if diff > i_tol {
            return Err(format!(
                "ifft vs mpmath: max err {diff:.3e} > tol {i_tol:.3e}"
            ));
        }
    }
    Ok(())
}

/// Verifies a 1D `fft`/`ifft` case (`fft(x)`, `ifft(x)`, round-trips, Parseval, `NumPy`,
/// `SciPy`, and optional `mpmath` 50-digit DFT).
///
/// # Errors
///
/// Returns an error on shape mismatch, non-finite values, Parseval violation, round-trip drift,
/// or divergence from `numpy.fft`, `scipy.fft`, or `mpmath`.
pub(crate) fn verify_fft_1d(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 8)?;
    let n =
        usize::try_from(case["n"].as_u64().ok_or("missing n")?).map_err(|err| err.to_string())?;
    for idx in [0, 2, 4, 6] {
        if parse_baryon_shape(parts[idx])? != [n] {
            return Err(format!(
                "fft1d shape mismatch at field {idx}: {}",
                parts[idx]
            ));
        }
    }
    let x_name = case["x"].as_str().ok_or("missing x")?;
    let x_in = decode_c128s(arrays[x_name]["hex"].as_str().ok_or("missing x hex")?)?;
    let forward = decode_c128s(parts[1])?;
    let inverse = decode_c128s(parts[3])?;
    let rt_fwd = decode_c128s(parts[5])?;
    let rt_rev = decode_c128s(parts[7])?;
    for vals in [&forward, &inverse, &rt_fwd, &rt_rev] {
        if !vals.iter().all(|z| z.is_finite()) {
            return Err("fft1d produced non-finite value".to_owned());
        }
    }
    let max_x = case["max_x_abs"].as_f64().ok_or("missing max_x_abs")?;
    let max_f = case["max_fft_abs"].as_f64().ok_or("missing max_fft_abs")?;
    let max_i = case["max_ifft_abs"]
        .as_f64()
        .ok_or("missing max_ifft_abs")?;
    #[expect(clippy::cast_precision_loss, reason = "1D FFT length <= 1000")]
    let n_f64 = n.max(1) as f64;
    let dim_fac = n_f64.log2().max(1.0);
    let f_tol = fft_tol(max_f.max(max_x * n_f64.sqrt()), dim_fac);
    let i_tol = fft_tol(max_i.max(max_x), dim_fac);
    let rt_tol = fft_tol(max_x, dim_fac);
    check_fft_1d_oracles(case, &forward, &inverse, f_tol, i_tol)?;
    for (label, diff) in [
        ("ifft(fft(x))", max_c128_diff(&rt_fwd, &x_in, "rt_fwd")?),
        ("fft(ifft(x))", max_c128_diff(&rt_rev, &x_in, "rt_rev")?),
    ] {
        if diff > rt_tol {
            return Err(format!("{label}: max err {diff:.3e} > tol {rt_tol:.3e}"));
        }
    }
    let e_in = root_energy_c128(&x_in);
    check_parseval_roots(
        root_energy_c128(&forward),
        n_f64.sqrt() * e_in,
        dim_fac,
        "fft",
    )?;
    check_parseval_roots(
        n_f64.sqrt() * root_energy_c128(&inverse),
        e_in,
        dim_fac,
        "ifft",
    )
}

/// Verifies a 1D `rfft` case against `numpy.fft.rfft`, `scipy.fft.rfft`, optional `mpmath`,
/// Hermitian conjugate symmetry, exact realness at DC/Nyquist, and Parseval's theorem.
///
/// # Errors
///
/// Returns an error if DC/Nyquist imaginary parts are nonzero, shape mismatches, Parseval
/// fails, or outputs diverge from reference libraries.
pub(crate) fn verify_rfft_1d(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 4)?;
    let n =
        usize::try_from(case["n"].as_u64().ok_or("missing n")?).map_err(|err| err.to_string())?;
    let expected_len = n / 2 + 1;
    if parse_baryon_shape(parts[0])? != [expected_len] || parse_baryon_shape(parts[2])? != [n] {
        return Err(format!(
            "rfft shape mismatch: `{}` `{}`",
            parts[0], parts[2]
        ));
    }
    let x_name = case["x"].as_str().ok_or("missing x")?;
    let x_in = decode_f64s(arrays[x_name]["hex"].as_str().ok_or("missing x hex")?)?;
    let got_spec = decode_c128s(parts[1])?;
    let got_rt = decode_f64s(parts[3])?;
    if !got_spec.iter().all(|z| z.is_finite()) || !got_rt.iter().all(|v| v.is_finite()) {
        return Err("rfft/irfft produced non-finite value".to_owned());
    }
    if got_spec[0].im != 0.0 {
        return Err(format!("rfft DC imag {} != 0.0", got_spec[0].im));
    }
    if n.is_multiple_of(2) && got_spec[n / 2].im != 0.0 {
        return Err(format!("rfft Nyquist imag {} != 0.0", got_spec[n / 2].im));
    }
    let np_spec = decode_c128s(case["rfft_np_hex"].as_str().ok_or("missing rfft_np_hex")?)?;
    let sp_spec = decode_c128s(case["rfft_sp_hex"].as_str().ok_or("missing rfft_sp_hex")?)?;
    let full_np = decode_c128s(case["full_fft_np_hex"].as_str().ok_or("missing full hex")?)?;
    let max_x = case["max_x_abs"].as_f64().ok_or("missing max_x_abs")?;
    let max_r = case["max_rfft_abs"]
        .as_f64()
        .ok_or("missing max_rfft_abs")?;
    #[expect(clippy::cast_precision_loss, reason = "1D FFT length <= 1000")]
    let n_f64 = n.max(1) as f64;
    let dim_fac = n_f64.log2().max(1.0);
    let spec_tol = fft_tol(max_r.max(max_x * n_f64.sqrt()), dim_fac);
    let rt_tol = fft_tol(max_x, dim_fac);
    for (label, diff, tol) in [
        (
            "rfft vs numpy",
            max_c128_diff(&got_spec, &np_spec, "rfft_np")?,
            spec_tol,
        ),
        (
            "rfft vs scipy",
            max_c128_diff(&got_spec, &sp_spec, "rfft_sp")?,
            spec_tol,
        ),
        (
            "irfft(rfft(x))",
            max_f64_diff(&got_rt, &x_in, "rfft_rt")?,
            rt_tol,
        ),
    ] {
        if diff > tol {
            return Err(format!("{label}: max err {diff:.3e} > tol {tol:.3e}"));
        }
    }
    for k in 1..expected_len {
        let conj_err = (got_spec[k].conj() - full_np[n - k]).abs();
        if conj_err > spec_tol {
            return Err(format!(
                "Hermitian conjugate error at k={k}: {conj_err:.3e}"
            ));
        }
    }
    if let Some(mp_hex) = case["mpmath_rfft_hex"].as_str() {
        let mp_spec = decode_c128s(mp_hex)?;
        let diff = max_c128_diff(&got_spec, &mp_spec, "rfft_mp")?;
        if diff > spec_tol {
            return Err(format!(
                "rfft vs mpmath: max err {diff:.3e} > tol {spec_tol:.3e}"
            ));
        }
    }
    let e_in = root_energy_f64(&x_in);
    check_parseval_roots(
        root_energy_rfft(&got_spec, n),
        n_f64.sqrt() * e_in,
        dim_fac,
        "rfft",
    )
}

/// Verifies a 1D `irfft` case against `numpy.fft.irfft` and `scipy.fft.irfft`.
///
/// # Errors
///
/// Returns an error on shape mismatch, non-finite values, or oracle divergence.
pub(crate) fn verify_irfft_1d(case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 2)?;
    let exp_len = usize::try_from(
        case["expected_len"]
            .as_u64()
            .ok_or("missing expected_len")?,
    )
    .map_err(|err| err.to_string())?;
    if parse_baryon_shape(parts[0])? != [exp_len] {
        return Err(format!("irfft shape mismatch: {}", parts[0]));
    }
    let got = decode_f64s(parts[1])?;
    if !got.iter().all(|v| v.is_finite()) {
        return Err("irfft produced non-finite value".to_owned());
    }
    let np_out = decode_f64s(
        case["expected_np_hex"]
            .as_str()
            .ok_or("missing expected_np_hex")?,
    )?;
    let sp_out = decode_f64s(
        case["expected_sp_hex"]
            .as_str()
            .ok_or("missing expected_sp_hex")?,
    )?;
    let max_s = case["max_spec_abs"]
        .as_f64()
        .ok_or("missing max_spec_abs")?;
    #[expect(clippy::cast_precision_loss, reason = "1D FFT length <= 1000")]
    let tol = fft_tol(max_s, (exp_len.max(1) as f64).log2().max(1.0));
    let np_diff = max_f64_diff(&got, &np_out, "irfft_np")?;
    let sp_diff = max_f64_diff(&got, &sp_out, "irfft_sp")?;
    if np_diff > tol || sp_diff > tol {
        return Err(format!(
            "irfft diff np={np_diff:.3e} sp={sp_diff:.3e} > tol {tol:.3e}"
        ));
    }
    Ok(())
}

/// Verifies `fftfreq` or `rfftfreq` for exact IEEE-754 bit equality with `numpy.fft`.
///
/// # Errors
///
/// Returns an error on length mismatch or any IEEE-754 bit discrepancy.
pub(crate) fn verify_freq(case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 2)?;
    let got = decode_f64s(parts[1])?;
    let np_exp = decode_f64s(
        case["expected_np_hex"]
            .as_str()
            .ok_or("missing expected_np_hex")?,
    )?;
    if parse_baryon_shape(parts[0])? != [np_exp.len()] || got.len() != np_exp.len() {
        return Err(format!(
            "freq shape mismatch: {} vs len {}",
            parts[0],
            np_exp.len()
        ));
    }
    for (idx, (&g, &e)) in got.iter().zip(&np_exp).enumerate() {
        if g.to_bits() != e.to_bits() {
            return Err(format!(
                "freq[{idx}] bit diff: got {g:?} ({:#x}), exp {e:?} ({:#x})",
                g.to_bits(),
                e.to_bits()
            ));
        }
    }
    Ok(())
}
