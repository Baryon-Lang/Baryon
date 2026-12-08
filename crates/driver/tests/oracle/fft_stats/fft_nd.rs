//! Differential oracle tests for 2D and N-D Fourier transforms (`fft2`, `ifft2`, `rfft2`,
//! `irfft2`, `fftn`, `ifftn` across ranks 1 to 4) against `numpy.fft` and `scipy.fft`.

use super::checks_fft_nd::{verify_fft_nd, verify_irfft2, verify_rfft2};
use super::{BARYON_COMMON_HELPERS, emit_load_nd, load_manifest, parse_cases, run_baryon};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::fmt::Write;

/// Known mismatches in `fft2_rfft2_and_irfft2_match_oracle`.
const KNOWN_FFT_2D: &[KnownMismatch] = &[];

/// Known mismatches in `fftn_and_ifftn_ranks_1_to_4_match_oracle`.
const KNOWN_FFTN: &[KnownMismatch] = &[];

/// Emits Baryon calls for `fft2`, `ifft2`, `rfft2`, and `irfft2` cases in `fft_nd.json`.
///
/// # Errors
///
/// Returns an error if fixture metadata is malformed.
fn emit_2d_body(
    out: &mut String,
    arrays: &Value,
    fft2_cases: &[Value],
    rfft2_cases: &[Value],
    irfft2_cases: &[Value],
) -> Result<(), String> {
    for (idx, case) in fft2_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let x_expr = emit_load_nd(arrays, case["x"].as_str().ok_or("missing x")?)?;
        let _ = writeln!(
            out,
            "    x2_{idx} = {x_expr}\n\
             \x20   f2_{idx} = fft2(x2_{idx})\n\
             \x20   i2_{idx} = ifft2(x2_{idx})\n\
             \x20   rf2_{idx} = ifft2(f2_{idx})\n\
             \x20   rr2_{idx} = fft2(i2_{idx})\n\
             \x20   print(f\"CASE\\tfft2.{cid}\\tOK\\t{{f2_{idx}.shape}}\\t\
             {{hex_bytes(f2_{idx}.tobytes())}}\\t{{i2_{idx}.shape}}\\t\
             {{hex_bytes(i2_{idx}.tobytes())}}\\t{{rf2_{idx}.shape}}\\t\
             {{hex_bytes(rf2_{idx}.tobytes())}}\\t{{rr2_{idx}.shape}}\\t\
             {{hex_bytes(rr2_{idx}.tobytes())}}\")"
        );
    }
    for (idx, case) in rfft2_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let shape = case["shape"].as_array().ok_or("missing shape")?;
        let (rows, cols) = (
            shape[0].as_u64().ok_or("row")?,
            shape[1].as_u64().ok_or("col")?,
        );
        let x_expr = emit_load_nd(arrays, case["x"].as_str().ok_or("missing x")?)?;
        let _ = writeln!(
            out,
            "    rx2_{idx} = {x_expr}\n\
             \x20   rs2_{idx} = rfft2(rx2_{idx})\n\
             \x20   rrt2_{idx} = irfft2(rs2_{idx}, s=({rows}, {cols}))\n\
             \x20   print(f\"CASE\\trfft2.{cid}\\tOK\\t{{rs2_{idx}.shape}}\\t\
             {{hex_bytes(rs2_{idx}.tobytes())}}\\t{{rrt2_{idx}.shape}}\\t\
             {{hex_bytes(rrt2_{idx}.tobytes())}}\")"
        );
    }
    for (idx, case) in irfft2_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let spec_expr = emit_load_nd(arrays, case["spec"].as_str().ok_or("missing spec")?)?;
        let call = match case["s_arg"].as_array() {
            Some(s) => format!(
                "irfft2(is2_{idx}, s=({}, {}))",
                s[0].as_u64().ok_or("s0")?,
                s[1].as_u64().ok_or("s1")?
            ),
            None => format!("irfft2(is2_{idx})"),
        };
        let _ = writeln!(
            out,
            "    is2_{idx} = {spec_expr}\n\
             \x20   io2_{idx} = {call}\n\
             \x20   print(f\"CASE\\tirfft2.{cid}\\tOK\\t{{io2_{idx}.shape}}\\t\
             {{hex_bytes(io2_{idx}.tobytes())}}\")"
        );
    }
    Ok(())
}

/// Emits Baryon calls for `fftn` and `ifftn` across ranks 1 to 4 in `fft_nd.json`.
///
/// # Errors
///
/// Returns an error if fixture metadata is malformed.
fn emit_fftn_body(out: &mut String, arrays: &Value, cases: &[Value]) -> Result<(), String> {
    for (idx, case) in cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let x_expr = emit_load_nd(arrays, case["x"].as_str().ok_or("missing x")?)?;
        let _ = writeln!(
            out,
            "    xn_{idx} = {x_expr}\n\
             \x20   fn_{idx} = fftn(xn_{idx})\n\
             \x20   in_{idx} = ifftn(xn_{idx})\n\
             \x20   rfn_{idx} = ifftn(fn_{idx})\n\
             \x20   rrn_{idx} = fftn(in_{idx})\n\
             \x20   print(f\"CASE\\tfftn.{cid}\\tOK\\t{{fn_{idx}.shape}}\\t\
             {{hex_bytes(fn_{idx}.tobytes())}}\\t{{in_{idx}.shape}}\\t\
             {{hex_bytes(in_{idx}.tobytes())}}\\t{{rfn_{idx}.shape}}\\t\
             {{hex_bytes(rfn_{idx}.tobytes())}}\\t{{rrn_{idx}.shape}}\\t\
             {{hex_bytes(rrn_{idx}.tobytes())}}\")"
        );
    }
    Ok(())
}

/// Tests 2D `fft2`, `ifft2`, `rfft2`, and `irfft2` across non-square rectangles (`(1, 7)`,
/// `(7, 1)`, `(3, 29)`, `(29, 15)`), mixed Stockham and Bluestein axes, extreme magnitudes, and
/// explicit odd/even `s=(m, n)` vs default `s=None` against `numpy.fft` and `scipy.fft`.
#[test]
fn fft2_rfft2_and_irfft2_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("fft_nd.json").expect("read fft_nd.json");
    let arrays = &inputs["arrays"];
    let fft2_cases = manifest["fft2_cases"].as_array().expect("fft2_cases");
    let rfft2_cases = manifest["rfft2_cases"].as_array().expect("rfft2_cases");
    let irfft2_cases = manifest["irfft2_cases"].as_array().expect("irfft2_cases");

    let mut program = format!(
        "from fft import fft2, ifft2, irfft2, rfft2\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n"
    );
    emit_2d_body(&mut program, arrays, fft2_cases, rfft2_cases, irfft2_cases).expect("emit 2d");

    let (stdout, _scratch) =
        run_baryon("fft_2d", &program, &["fft_stats_inputs.bin"]).expect("run fft_2d");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in fft2_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("fft2.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_fft_nd(arrays, case, p, "fft2"));
        results.push((full, outcome));
    }
    for case in rfft2_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("rfft2.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_rfft2(arrays, case, p));
        results.push((full, outcome));
    }
    for case in irfft2_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("irfft2.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_irfft2(case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("fft_stats::fft2", KNOWN_FFT_2D, &results);
}

/// Tests `fftn` and `ifftn` for ranks 1 to 4 including size-1 axes and mixed Stockham +
/// Bluestein prime axes (`(2, 3, 5)`, `(2, 3, 5, 7)`, `(3, 1, 29)`, `(2, 1, 3, 29)`) against
/// `numpy.fft`, `scipy.fft`, Parseval's theorem, and round-trips.
#[test]
fn fftn_and_ifftn_ranks_1_to_4_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("fft_nd.json").expect("read fft_nd.json");
    let arrays = &inputs["arrays"];
    let fftn_cases = manifest["fftn_cases"].as_array().expect("fftn_cases");

    let mut program = format!(
        "from fft import fftn, ifftn\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n"
    );
    emit_fftn_body(&mut program, arrays, fftn_cases).expect("emit fftn");

    let (stdout, _scratch) =
        run_baryon("fft_nd", &program, &["fft_stats_inputs.bin"]).expect("run fft_nd");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in fftn_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("fftn.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_fft_nd(arrays, case, p, "fftn"));
        results.push((full, outcome));
    }
    assert_oracle_results("fft_stats::fftn", KNOWN_FFTN, &results);
}
