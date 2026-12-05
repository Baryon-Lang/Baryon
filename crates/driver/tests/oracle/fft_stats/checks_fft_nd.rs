//! Differential verifiers for 2D and N-D Fourier transforms (`fft2`, `ifft2`, `rfft2`,
//! `irfft2`, `fftn`, `ifftn`) against `numpy.fft`, `scipy.fft`, and Parseval's theorem.

use super::checks_fft::{
    check_parseval_roots, fft_tol, max_c128_diff, max_f64_diff, root_energy_c128,
};
use super::{decode_c128s, decode_f64s, parse_baryon_shape, parse_json_shape, split_ok};
use serde_json::Value;

/// Verifies a 2D or N-D `fft2`/`ifft2`/`fftn`/`ifftn` case against `numpy.fft`, `scipy.fft`,
/// round-trips, and Parseval's theorem.
///
/// # Errors
///
/// Returns an error on shape mismatch, non-finite values, Parseval violation, or oracle drift.
pub(crate) fn verify_fft_nd(
    arrays: &Value,
    case: &Value,
    payload: &str,
    prefix: &str,
) -> Result<(), String> {
    let parts = split_ok(payload, 8)?;
    let shape = parse_json_shape(&case["shape"])?;
    for idx in [0, 2, 4, 6] {
        if parse_baryon_shape(parts[idx])? != shape {
            return Err(format!("{prefix} shape mismatch at {idx}: {}", parts[idx]));
        }
    }
    let x_name = case["x"].as_str().ok_or("missing x")?;
    let x_hex = arrays[x_name]["hex"].as_str().ok_or("missing x hex")?;
    let x_in = decode_c128s(x_hex)?;
    let got_fwd = decode_c128s(parts[1])?;
    let got_inv = decode_c128s(parts[3])?;
    let got_rt_fwd = decode_c128s(parts[5])?;
    let got_rt_inv = decode_c128s(parts[7])?;
    for vals in [&got_fwd, &got_inv, &got_rt_fwd, &got_rt_inv] {
        if !vals.iter().all(|z| z.is_finite()) {
            return Err(format!("{prefix} produced non-finite value"));
        }
    }
    let np_fwd_k = format!("{prefix}_np_hex");
    let sp_fwd_k = format!("{prefix}_sp_hex");
    let np_inv_k = format!("i{prefix}_np_hex");
    let sp_inv_k = format!("i{prefix}_sp_hex");
    let np_fwd = decode_c128s(case[&np_fwd_k].as_str().ok_or("missing np_fwd")?)?;
    let sp_fwd = decode_c128s(case[&sp_fwd_k].as_str().ok_or("missing sp_fwd")?)?;
    let np_inv = decode_c128s(case[&np_inv_k].as_str().ok_or("missing np_inv")?)?;
    let sp_inv = decode_c128s(case[&sp_inv_k].as_str().ok_or("missing sp_inv")?)?;
    let total: usize = shape.iter().product();
    #[expect(
        clippy::cast_precision_loss,
        reason = "N-D FFT total element count <= 5000"
    )]
    let total_f64 = total.max(1) as f64;
    let dim_fac = total_f64.log2().max(1.0);
    let max_x = case["max_x_abs"].as_f64().ok_or("missing max_x_abs")?;
    let max_f = case["max_fft_abs"].as_f64().ok_or("missing max_fft_abs")?;
    let max_i = case["max_ifft_abs"]
        .as_f64()
        .ok_or("missing max_ifft_abs")?;
    let f_tol = fft_tol(max_f.max(max_x * total_f64.sqrt()), dim_fac);
    let i_tol = fft_tol(max_i.max(max_x), dim_fac);
    let rt_tol = fft_tol(max_x, dim_fac);
    for (label, diff, tol) in [
        (
            "fwd vs numpy",
            max_c128_diff(&got_fwd, &np_fwd, "np_fwd")?,
            f_tol,
        ),
        (
            "fwd vs scipy",
            max_c128_diff(&got_fwd, &sp_fwd, "sp_fwd")?,
            f_tol,
        ),
        (
            "inv vs numpy",
            max_c128_diff(&got_inv, &np_inv, "np_inv")?,
            i_tol,
        ),
        (
            "inv vs scipy",
            max_c128_diff(&got_inv, &sp_inv, "sp_inv")?,
            i_tol,
        ),
        (
            "ifft(fft(x))",
            max_c128_diff(&got_rt_fwd, &x_in, "rt_fwd")?,
            rt_tol,
        ),
        (
            "fft(ifft(x))",
            max_c128_diff(&got_rt_inv, &x_in, "rt_inv")?,
            rt_tol,
        ),
    ] {
        if diff > tol {
            return Err(format!("{prefix} {label}: err {diff:.3e} > tol {tol:.3e}"));
        }
    }
    let e_in = root_energy_c128(&x_in);
    check_parseval_roots(
        root_energy_c128(&got_fwd),
        total_f64.sqrt() * e_in,
        dim_fac,
        prefix,
    )?;
    check_parseval_roots(
        total_f64.sqrt() * root_energy_c128(&got_inv),
        e_in,
        dim_fac,
        prefix,
    )
}

/// Verifies `rfft2` against `numpy.fft.rfft2`, `scipy.fft.rfft2`, exact `0.0` corner imaginary
/// parts, and `irfft2(rfft2(x), s=x.shape)` round-trip.
///
/// # Errors
///
/// Returns an error if DC/Nyquist imaginary parts are nonzero, shape mismatches, or outputs drift.
pub(crate) fn verify_rfft2(arrays: &Value, case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 4)?;
    let shape = parse_json_shape(&case["shape"])?;
    let (rows, cols) = (shape[0], shape[1]);
    let spec_cols = cols / 2 + 1;
    let spec_shape = parse_baryon_shape(parts[0])?;
    let rt_shape = parse_baryon_shape(parts[2])?;
    if spec_shape != [rows, spec_cols] || rt_shape != shape {
        return Err(format!(
            "rfft2 shape mismatch: `{}` `{}`",
            parts[0], parts[2]
        ));
    }
    let x_name = case["x"].as_str().ok_or("missing x")?;
    let x_hex = arrays[x_name]["hex"].as_str().ok_or("missing x hex")?;
    let x_in = decode_f64s(x_hex)?;
    let got = decode_c128s(parts[1])?;
    let got_rt = decode_f64s(parts[3])?;
    if !got.iter().all(|z| z.is_finite()) || !got_rt.iter().all(|v| v.is_finite()) {
        return Err("rfft2/irfft2 produced non-finite value".to_owned());
    }
    for r in [0, rows / 2] {
        if r == 0 || rows.is_multiple_of(2) {
            for c in [0, cols / 2] {
                let im = got[r * spec_cols + c].im;
                if (c == 0 || cols.is_multiple_of(2)) && im != 0.0 {
                    return Err(format!("rfft2 [{r},{c}] imag {im} != 0.0"));
                }
            }
        }
    }
    let np_spec = decode_c128s(
        case["rfft2_np_hex"]
            .as_str()
            .ok_or("missing rfft2_np_hex")?,
    )?;
    let sp_spec = decode_c128s(
        case["rfft2_sp_hex"]
            .as_str()
            .ok_or("missing rfft2_sp_hex")?,
    )?;
    #[expect(clippy::cast_precision_loss, reason = "2D FFT element count <= 2000")]
    let total_f64 = (rows * cols).max(1) as f64;
    let dim_fac = total_f64.log2().max(1.0);
    let max_x = case["max_x_abs"].as_f64().ok_or("missing max_x_abs")?;
    let max_r = case["max_rfft_abs"]
        .as_f64()
        .ok_or("missing max_rfft_abs")?;
    let spec_tol = fft_tol(max_r.max(max_x * total_f64.sqrt()), dim_fac);
    let rt_tol = fft_tol(max_x, dim_fac);
    for (label, diff, tol) in [
        (
            "rfft2 vs numpy",
            max_c128_diff(&got, &np_spec, "rfft2_np")?,
            spec_tol,
        ),
        (
            "rfft2 vs scipy",
            max_c128_diff(&got, &sp_spec, "rfft2_sp")?,
            spec_tol,
        ),
        (
            "irfft2(rfft2(x))",
            max_f64_diff(&got_rt, &x_in, "rfft2_rt")?,
            rt_tol,
        ),
    ] {
        if diff > tol {
            return Err(format!("{label}: err {diff:.3e} > tol {tol:.3e}"));
        }
    }
    Ok(())
}

/// Verifies `irfft2` (explicit `s` or default `s=None`) against `numpy.fft.irfft2` and
/// `scipy.fft.irfft2`.
///
/// # Errors
///
/// Returns an error on shape mismatch, non-finite values, or oracle divergence.
pub(crate) fn verify_irfft2(case: &Value, payload: &str) -> Result<(), String> {
    let parts = split_ok(payload, 2)?;
    let exp_shape = parse_json_shape(&case["expected_shape"])?;
    if parse_baryon_shape(parts[0])? != exp_shape {
        return Err(format!(
            "irfft2 shape mismatch: {} vs {exp_shape:?}",
            parts[0]
        ));
    }
    let got = decode_f64s(parts[1])?;
    if !got.iter().all(|v| v.is_finite()) {
        return Err("irfft2 produced non-finite value".to_owned());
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
    let total: usize = exp_shape.iter().product();
    #[expect(clippy::cast_precision_loss, reason = "2D FFT element count <= 2000")]
    let tol = fft_tol(max_s, (total.max(1) as f64).log2().max(1.0));
    let np_diff = max_f64_diff(&got, &np_out, "irfft2_np")?;
    let sp_diff = max_f64_diff(&got, &sp_out, "irfft2_sp")?;
    if np_diff > tol || sp_diff > tol {
        return Err(format!(
            "irfft2 diff np={np_diff:.3e} sp={sp_diff:.3e} > tol {tol:.3e}"
        ));
    }
    Ok(())
}
