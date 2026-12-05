//! Differential oracle tests for 1D `fft`, `ifft`, `rfft`, `irfft`, `fftfreq`, and `rfftfreq`
//! against `numpy.fft`, `scipy.fft`, and `mpmath`.

use super::checks_fft::{verify_fft_1d, verify_freq, verify_irfft_1d, verify_rfft_1d};
use super::{BARYON_COMMON_HELPERS, emit_load_nd, load_manifest, parse_cases, run_baryon};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::fmt::Write;

/// Known mismatches in `fft_and_ifft_1d_match_oracle`.
const KNOWN_FFT_1D: &[KnownMismatch] = &[];

/// Known mismatches in `rfft_irfft_and_freq_1d_match_oracle`.
const KNOWN_RFFT_FREQ_1D: &[KnownMismatch] = &[];

/// Emits Baryon calls for every 1D `fft`/`ifft` case in `fft_1d.json`.
///
/// # Errors
///
/// Returns an error if fixture metadata is malformed.
fn emit_fft_1d_body(out: &mut String, arrays: &Value, cases: &[Value]) -> Result<(), String> {
    for (idx, case) in cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let x_expr = emit_load_nd(arrays, case["x"].as_str().ok_or("missing x")?)?;
        let _ = writeln!(
            out,
            "    x_{idx} = {x_expr}\n\
             \x20   f_{idx} = fft(x_{idx})\n\
             \x20   i_{idx} = ifft(x_{idx})\n\
             \x20   rf_{idx} = ifft(f_{idx})\n\
             \x20   rr_{idx} = fft(i_{idx})\n\
             \x20   print(f\"CASE\\tfft1d.{cid}\\tOK\\t{{f_{idx}.shape}}\\t\
             {{hex_bytes(f_{idx}.tobytes())}}\\t{{i_{idx}.shape}}\\t\
             {{hex_bytes(i_{idx}.tobytes())}}\\t{{rf_{idx}.shape}}\\t\
             {{hex_bytes(rf_{idx}.tobytes())}}\\t{{rr_{idx}.shape}}\\t\
             {{hex_bytes(rr_{idx}.tobytes())}}\")"
        );
    }
    Ok(())
}

/// Emits Baryon calls for `rfft`, `irfft`, `fftfreq`, and `rfftfreq` cases in `fft_1d.json`.
///
/// # Errors
///
/// Returns an error if fixture metadata is malformed.
fn emit_rfft_freq_body(
    out: &mut String,
    arrays: &Value,
    rfft_cases: &[Value],
    irfft_cases: &[Value],
    freq_cases: &[Value],
) -> Result<(), String> {
    for (idx, case) in rfft_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let n = case["n"].as_u64().ok_or("missing n")?;
        let x_expr = emit_load_nd(arrays, case["x"].as_str().ok_or("missing x")?)?;
        let _ = writeln!(
            out,
            "    rx_{idx} = {x_expr}\n\
             \x20   rs_{idx} = rfft(rx_{idx})\n\
             \x20   rrt_{idx} = irfft(rs_{idx}, n={n})\n\
             \x20   print(f\"CASE\\trfft.{cid}\\tOK\\t{{rs_{idx}.shape}}\\t\
             {{hex_bytes(rs_{idx}.tobytes())}}\\t{{rrt_{idx}.shape}}\\t\
             {{hex_bytes(rrt_{idx}.tobytes())}}\")"
        );
    }
    for (idx, case) in irfft_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let spec_expr = emit_load_nd(arrays, case["spec"].as_str().ok_or("missing spec")?)?;
        let call = match case["n_arg"].as_u64() {
            Some(n) => format!("irfft(is_{idx}, n={n})"),
            None => format!("irfft(is_{idx})"),
        };
        let _ = writeln!(
            out,
            "    is_{idx} = {spec_expr}\n\
             \x20   io_{idx} = {call}\n\
             \x20   print(f\"CASE\\tirfft.{cid}\\tOK\\t{{io_{idx}.shape}}\\t\
             {{hex_bytes(io_{idx}.tobytes())}}\")"
        );
    }
    for (idx, case) in freq_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let kind = case["kind"].as_str().ok_or("missing kind")?;
        let n = case["n"].as_u64().ok_or("missing n")?;
        let d = case["d"].as_f64().ok_or("missing d")?;
        let call = if (d - 1.0).abs() == 0.0 {
            format!("{kind}({n})")
        } else {
            format!("{kind}({n}, d={d:?})")
        };
        let _ = writeln!(
            out,
            "    fq_{idx} = {call}\n\
             \x20   print(f\"CASE\\tfreq.{cid}\\tOK\\t{{fq_{idx}.shape}}\\t\
             {{hex_bytes(fq_{idx}.tobytes())}}\")"
        );
    }
    Ok(())
}

/// Tests 1D `fft` and `ifft` across power-of-two, Stockham mixed-radix (primes up to 23),
/// Bluestein prime/composite sizes, zero/constant/impulse/exponential/Hermitian signals, and
/// extreme scales (`1e150`, `1e-150`, `1e-310`, `1e8 + 1e-4`) against `numpy.fft`, `scipy.fft`,
/// `mpmath`, Parseval's theorem, and bidirectional round-trips.
#[test]
fn fft_and_ifft_1d_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("fft_1d.json").expect("read fft_1d.json");
    let arrays = &inputs["arrays"];
    let fft_cases = manifest["fft_cases"].as_array().expect("fft_cases");

    let mut program = format!(
        "from fft import fft, ifft\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n"
    );
    emit_fft_1d_body(&mut program, arrays, fft_cases).expect("emit fft1d");

    let (stdout, _scratch) =
        run_baryon("fft_1d_complex", &program, &["fft_stats_inputs.bin"]).expect("run fft1d");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in fft_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("fft1d.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_fft_1d(arrays, case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("fft_stats::fft_1d", KNOWN_FFT_1D, &results);
}

/// Tests 1D `rfft`, `irfft` (default `n=None`, explicit odd/even `n`, `n=1`, truncation,
/// zero-padding, ignored DC/Nyquist imaginary parts), `fftfreq`, and `rfftfreq` against
/// `numpy.fft`, `scipy.fft`, `mpmath`, Hermitian symmetry, and Parseval's theorem.
#[test]
fn rfft_irfft_and_freq_1d_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("fft_1d.json").expect("read fft_1d.json");
    let arrays = &inputs["arrays"];
    let rfft_cases = manifest["rfft_cases"].as_array().expect("rfft_cases");
    let irfft_cases = manifest["irfft_cases"].as_array().expect("irfft_cases");
    let freq_cases = manifest["freq_cases"].as_array().expect("freq_cases");

    let mut program = format!(
        "from fft import fftfreq, irfft, rfft, rfftfreq\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n"
    );
    emit_rfft_freq_body(&mut program, arrays, rfft_cases, irfft_cases, freq_cases)
        .expect("emit rfft/freq");

    let (stdout, _scratch) =
        run_baryon("fft_1d_real", &program, &["fft_stats_inputs.bin"]).expect("run rfft1d");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in rfft_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("rfft.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_rfft_1d(arrays, case, p));
        results.push((full, outcome));
    }
    for case in irfft_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("irfft.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_irfft_1d(case, p));
        results.push((full, outcome));
    }
    for case in freq_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("freq.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_freq(case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("fft_stats::rfft_freq_1d", KNOWN_RFFT_FREQ_1D, &results);
}
