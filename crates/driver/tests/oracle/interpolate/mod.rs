//! Differential oracle tests for `Array.interp` (`3.21.1`) and `interpolate` (`3.21.2`–`3.21.4`,
//! `3.21.6`, `3.21.7`) against `NumPy` (`2.5.5`), `SciPy` (`1.18.1`), and `mpmath` (`1.4.1`).
//!
//! Excludes `RegularGridInterpolator` and `interpn` (`3.21.5`, in progress). Each submodule runs
//! compiled Baryon programs via [`crate::harness`] against pre-computed JSON manifests under
//! `crates/driver/tests/oracle/fixtures/interpolate/` and validates outcomes through
//! [`crate::known::assert_oracle_results`].

mod array_interp;
mod bspline_fit;
mod bspline_make;
mod cubic_ppoly;
mod fitpack_classes;
mod fitpack_eval;
mod interp1d;
mod panics_fitpack;
mod panics_splines;
mod rect_bivariate;

use crate::harness::{baryon_build, package, run_program, stderr};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Marker line preceding a runtime panic backtrace in Baryon standard error.
const BACKTRACE_MARKER: &str = "backtrace, most recent call last:\n";

/// Shared Baryon helpers encoding `f64` values and 1-D arrays as little-endian hex strings.
pub(crate) const BARYON_HEX_HELPERS: &str = "\
def hex_bytes(raw: Array[u8, 1]) -> str:
    digits = \"0123456789abcdef\"
    parts: list[str] = []
    for i in range(len(raw)):
        b = i64(raw[i])
        hi = b // 16
        lo = b % 16
        parts.append(digits[hi : hi + 1])
        parts.append(digits[lo : lo + 1])
    return \"\".join(parts)


def hex_f64(value: f64) -> str:
    return hex_bytes(Array([value]).tobytes())


def hex_arr(values: Array[f64, 1]) -> str:
    return hex_bytes(values.tobytes())
";

/// Returns the path to the `interpolate` oracle fixture directory.
pub(crate) fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/fixtures/interpolate")
}

/// Loads and parses a JSON oracle manifest from [`fixture_dir`].
///
/// # Errors
///
/// Returns a diagnostic string if reading or parsing `name` fails.
pub(crate) fn load_manifest(name: &str) -> Result<Value, String> {
    let text = fs::read_to_string(fixture_dir().join(name))
        .map_err(|err| format!("read oracle manifest `{name}`: {err}"))?;
    serde_json::from_str(&text).map_err(|err| format!("parse oracle manifest `{name}`: {err}"))
}

/// Compiles and runs `program` in a scratch directory, returning decoded stdout on zero exit.
///
/// # Errors
///
/// Returns a diagnostic string if compilation or execution fails.
pub(crate) fn run_baryon(name: &str, program: &str) -> Result<String, String> {
    let (output, _scratch) =
        run_program(name, program, &fixture_dir(), &[]).map_err(|err| err.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "program `{name}` exited with {:?}:\nstdout:\n{}\nstderr:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            stderr(&output)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Compiles a single Baryon panic-dispatch program once and executes each `(case, expected_msg)`
/// by passing `case` as `sys.argv[1]` in its own process, checking exit code 101, empty stdout,
/// and that stderr contains `expected_msg`.
pub(crate) fn run_panic_dispatch(
    name: &str,
    program: &str,
    cases: &[(&str, &str)],
) -> Vec<(String, Result<(), String>)> {
    let Ok(directory) = package(name, &[("main.byn", program)]) else {
        return cases
            .iter()
            .map(|(case, _)| ((*case).to_owned(), Err(format!("create package `{name}`"))))
            .collect();
    };
    let (built, executable) = match baryon_build(&directory) {
        Ok(res) => res,
        Err(err) => {
            return cases
                .iter()
                .map(|(case, _)| ((*case).to_owned(), Err(err.to_string())))
                .collect();
        }
    };
    if !built.status.success() {
        let msg = format!("baryon build failed for `{name}`:\n{}", stderr(&built));
        return cases
            .iter()
            .map(|(case, _)| ((*case).to_owned(), Err(msg.clone())))
            .collect();
    }

    let mut results = Vec::with_capacity(cases.len());
    for &(case, expected_msg) in cases {
        let outcome = match Command::new(&executable)
            .arg(case)
            .current_dir(&*directory)
            .output()
        {
            Ok(output) => {
                let err_text = stderr(&output);
                let report = match err_text.split_once(BACKTRACE_MARKER) {
                    Some((head, _)) => head.to_owned(),
                    None => err_text,
                };
                let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
                if output.status.code() == Some(101)
                    && stdout.is_empty()
                    && report.contains(expected_msg)
                {
                    Ok(())
                } else {
                    Err(format!(
                        "expected exit 101 with `{expected_msg}`, got code={:?}, \
                         stdout=`{stdout}`, stderr=`{report}`",
                        output.status.code()
                    ))
                }
            }
            Err(err) => Err(format!("spawn `{name}` for `{case}`: {err}")),
        };
        results.push((case.to_owned(), outcome));
    }
    results
}

/// Parses `CASE\t<id>\t<payload>` lines from `stdout` into a map, rejecting duplicate IDs.
///
/// # Errors
///
/// Returns an error if two `CASE\t` lines repeat the same identifier.
pub(crate) fn parse_cases(stdout: &str) -> Result<BTreeMap<String, String>, String> {
    let mut map = BTreeMap::new();
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("CASE\t")
            && let Some((id, payload)) = rest.split_once('\t')
            && map.insert(id.to_owned(), payload.to_owned()).is_some()
        {
            return Err(format!("duplicate emitted case `{id}`"));
        }
    }
    Ok(map)
}

/// Decodes a sequence of 16-character little-endian IEEE-754 hex words into `f64` values.
///
/// # Errors
///
/// Returns a diagnostic string if `hex` length is not a multiple of 16 or contains invalid hex.
pub(crate) fn decode_f64_vec(hex: &str) -> Result<Vec<f64>, String> {
    if !hex.len().is_multiple_of(16) {
        return Err(format!("invalid f64 hex length {} in `{hex}`", hex.len()));
    }
    let mut out = Vec::with_capacity(hex.len() / 16);
    for chunk in hex.as_bytes().chunks_exact(16) {
        let mut bytes = [0_u8; 8];
        for (idx, pair) in chunk.chunks_exact(2).enumerate() {
            let text = std::str::from_utf8(pair).map_err(|err| err.to_string())?;
            bytes[idx] =
                u8::from_str_radix(text, 16).map_err(|err| format!("bad hex `{text}`: {err}"))?;
        }
        out.push(f64::from_le_bytes(bytes));
    }
    Ok(out)
}

/// Decodes one 16-character little-endian IEEE-754 hex word into an `f64`.
///
/// # Errors
///
/// Returns a diagnostic string if `hex` does not decode to a single `f64`.
pub(crate) fn decode_f64(hex: &str) -> Result<f64, String> {
    let vals = decode_f64_vec(hex)?;
    if vals.len() != 1 {
        return Err(format!("expected 1 f64 in `{hex}`, got {}", vals.len()));
    }
    Ok(vals[0])
}

/// Compares two `f64` values either bit-for-bit (treating any two NaNs as equal) or within
/// `rel_tol * |want| + abs_tol`.
///
/// # Errors
///
/// Returns a diagnostic string if the values diverge beyond the requested precision.
pub(crate) fn compare_f64(
    label: &str,
    got: f64,
    want: f64,
    exact_bits: bool,
    rel_tol: f64,
    abs_tol: f64,
) -> Result<(), String> {
    if got.is_nan() && want.is_nan() {
        return Ok(());
    }
    if got.is_nan() || want.is_nan() {
        return Err(format!("{label}: got {got:?}, want {want:?}"));
    }
    if exact_bits {
        if got.to_bits() == want.to_bits() {
            Ok(())
        } else {
            Err(format!(
                "{label}: bit mismatch got {got:?} (0x{:016x}), want {want:?} (0x{:016x})",
                got.to_bits(),
                want.to_bits()
            ))
        }
    } else if got.is_infinite() || want.is_infinite() {
        if got.is_infinite()
            && want.is_infinite()
            && got.is_sign_positive() == want.is_sign_positive()
        {
            Ok(())
        } else {
            Err(format!("{label}: got {got:?}, want {want:?}"))
        }
    } else {
        let diff = (got - want).abs();
        let tol = rel_tol * want.abs() + abs_tol;
        if diff <= tol {
            Ok(())
        } else {
            Err(format!(
                "{label}: got {got:?}, want {want:?} (diff {diff:.3e} > tol {tol:.3e})"
            ))
        }
    }
}

/// Checks one scalar hex output against `manifest["scalars"][case]` using bit equality.
pub(crate) fn check_scalar_bits(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
) {
    check_scalar_inner(results, map, manifest, case, true, 0.0, 0.0);
}

/// Checks one scalar hex output against `manifest["scalars"][case]` within tolerance.
pub(crate) fn check_scalar_tol(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    rel_tol: f64,
    abs_tol: f64,
) {
    check_scalar_inner(results, map, manifest, case, false, rel_tol, abs_tol);
}

/// Shared scalar hex verifier against `manifest["scalars"][case]`.
fn check_scalar_inner(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    exact_bits: bool,
    rel_tol: f64,
    abs_tol: f64,
) {
    let outcome = (|| -> Result<(), String> {
        let got_hex = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let want_hex = manifest["scalars"][case]["hex"]
            .as_str()
            .ok_or_else(|| format!("missing scalar hex for `{case}`"))?;
        let got = decode_f64(got_hex)?;
        let want = decode_f64(want_hex)?;
        compare_f64(case, got, want, exact_bits, rel_tol, abs_tol)
    })();
    results.push((case.to_owned(), outcome));
}

/// Checks one `<len>\t<hex>` array output against `manifest["arrays"][case]` bit-for-bit.
pub(crate) fn check_array_bits(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
) {
    check_array_inner(results, map, manifest, case, true, 0.0, 0.0);
}

/// Checks one `<len>\t<hex>` array output against `manifest["arrays"][case]` within tolerance.
pub(crate) fn check_array_tol(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    rel_tol: f64,
    abs_tol: f64,
) {
    check_array_inner(results, map, manifest, case, false, rel_tol, abs_tol);
}

/// Checks bit-for-bit on Linux and within tolerance on non-Linux hosts.
pub(crate) fn check_array_linux_bits(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    rel_tol: f64,
    abs_tol: f64,
) {
    check_array_inner(
        results,
        map,
        manifest,
        case,
        cfg!(target_os = "linux"),
        rel_tol,
        abs_tol,
    );
}

/// Shared array `<len>\t<hex>` verifier against `manifest["arrays"][case]`.
fn check_array_inner(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    exact_bits: bool,
    rel_tol: f64,
    abs_tol: f64,
) {
    let outcome = (|| -> Result<(), String> {
        let info = &manifest["arrays"][case];
        let want_len = info["len"]
            .as_u64()
            .ok_or_else(|| format!("missing len for `{case}`"))?;
        let want_hex = info["hex"]
            .as_str()
            .ok_or_else(|| format!("missing hex for `{case}`"))?;
        let payload = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let (len_str, hex_str) = payload
            .split_once('\t')
            .ok_or_else(|| format!("malformed array payload `{payload}` for `{case}`"))?;
        let got_len: u64 = len_str
            .parse()
            .map_err(|err| format!("bad length `{len_str}` for `{case}`: {err}"))?;
        if got_len != want_len {
            return Err(format!(
                "{case}: length mismatch got {got_len}, want {want_len}"
            ));
        }
        let got_vals = decode_f64_vec(hex_str)?;
        let want_vals = decode_f64_vec(want_hex)?;
        if got_vals.len() != want_vals.len() {
            return Err(format!(
                "{case}: decoded count mismatch got {}, want {}",
                got_vals.len(),
                want_vals.len()
            ));
        }
        for (idx, (&got, &want)) in got_vals.iter().zip(&want_vals).enumerate() {
            compare_f64(
                &format!("{case}[{idx}]"),
                got,
                want,
                exact_bits,
                rel_tol,
                abs_tol,
            )?;
        }
        Ok(())
    })();
    results.push((case.to_owned(), outcome));
}

/// Checks an exact string case emitted as `CASE\t<case>\t<payload>`.
pub(crate) fn check_eq(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    case: &str,
    expected: &str,
) {
    let outcome = match map.get(case) {
        Some(actual) if actual == expected => Ok(()),
        Some(actual) => Err(format!("expected `{expected}`, got `{actual}`")),
        None => Err(format!("missing output line for `{case}`")),
    };
    results.push((case.to_owned(), outcome));
}
