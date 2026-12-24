//! Differential oracle tests for Baryon's `integrate` module against `scipy.integrate`
//! (`1.18.1`) and `mpmath` (`1.4.1`, roadmap `3.100.7`).
//!
//! Each submodule compiles and executes Baryon programs via [`crate::harness`] against
//! pre-computed JSON manifests under `crates/driver/tests/oracle/fixtures/integrate/` and checks
//! every outcome with [`crate::known::assert_oracle_results`].

mod fixed;
mod ivp;
mod ivp_check;
mod ivp_events;
mod multi;
mod multi_panics;
mod quad;
mod quad_weights;

pub(crate) use ivp_check::{check_ode_header_and_ty, check_ode_sol};

use crate::harness::{baryon_build, package, run_program, stderr};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Marker line preceding a runtime panic backtrace in Baryon standard error.
const BACKTRACE_MARKER: &str = "backtrace, most recent call last:\n";

/// Shared Baryon helpers encoding IEEE-754 little-endian `f64` bytes as lowercase hexadecimal.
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
";

/// Returns the path to the `integrate` oracle fixture directory.
pub(crate) fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/fixtures/integrate")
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

/// Compiles `program` and runs it, returning `(exit_code, stdout, panic_header)` where
/// `panic_header` strips any trailing backtrace.
///
/// # Errors
///
/// Returns a diagnostic string if compilation fails or spawning the executable errors.
pub(crate) fn run_baryon_panic(
    name: &str,
    program: &str,
) -> Result<(Option<i32>, String, String), String> {
    let directory = package(name, &[("main.byn", program)]).map_err(|err| err.to_string())?;
    let (built, executable) = baryon_build(&directory).map_err(|err| err.to_string())?;
    if !built.status.success() {
        return Err(format!(
            "baryon build failed for `{name}`:\n{}",
            stderr(&built)
        ));
    }
    let output = std::process::Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .map_err(|err| format!("run `{name}`: {err}"))?;
    let err_text = stderr(&output);
    let report = match err_text.split_once(BACKTRACE_MARKER) {
        Some((head, _)) => head.to_owned(),
        None => err_text,
    };
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        report,
    ))
}

/// Compiles `program` expecting a compiler failure and returns the compiler stderr diagnostics.
///
/// # Errors
///
/// Returns a diagnostic string if spawning `baryon build` fails or compilation unexpectedly
/// succeeds.
pub(crate) fn run_baryon_compile_error(name: &str, program: &str) -> Result<String, String> {
    let directory = package(name, &[("main.byn", program)]).map_err(|err| err.to_string())?;
    let (built, _) = baryon_build(&directory).map_err(|err| err.to_string())?;
    if built.status.success() {
        return Err(format!(
            "expected `{name}` to fail compilation, but it succeeded"
        ));
    }
    Ok(stderr(&built))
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

/// Records an exact string match for `case` against `expected`.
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

/// Records a `quad` comparison against `SciPy` (`manifest["cases"][case]`) and `mpmath`.
///
/// Expects payload `OK\t<value_hex>\t<error_hex>`. When `bits_on_linux` is true and running on
/// Linux, checks bit-for-bit equality against `SciPy`; otherwise checks `rel_tol` against `SciPy`
/// and verifies agreement with `mpmath` within `error + 1e-14 * |mpmath|` and `mpmath_rel_tol`.
pub(crate) fn check_quad_ok(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    bits_on_linux: bool,
    scipy_rel_tol: f64,
    mpmath_rel_tol: f64,
) {
    let info = &manifest["cases"][case];
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let rest = payload
            .strip_prefix("OK\t")
            .ok_or_else(|| format!("expected OK payload, got `{payload}`"))?;
        let (val_hex, err_hex) = rest
            .split_once('\t')
            .ok_or_else(|| format!("malformed OK payload `{payload}`"))?;
        let got_val = decode_f64(val_hex)?;
        let got_err = decode_f64(err_hex)?;
        let want_hex = info["value_hex"]
            .as_str()
            .ok_or_else(|| format!("missing value_hex for `{case}`"))?;
        let want_err_hex = info["error_hex"]
            .as_str()
            .ok_or_else(|| format!("missing error_hex for `{case}`"))?;
        let want_val = decode_f64(want_hex)?;
        let want_err = decode_f64(want_err_hex)?;
        if bits_on_linux && cfg!(target_os = "linux") {
            if val_hex != want_hex || err_hex != want_err_hex {
                return Err(format!(
                    "bit mismatch vs SciPy: got ({got_val:?} [{val_hex}], {got_err:?} \
                     [{err_hex}]), want ({want_val:?} [{want_hex}], {want_err:?} [{want_err_hex}])"
                ));
            }
        } else {
            let vdiff = (got_val - want_val).abs();
            let vtol = scipy_rel_tol * want_val.abs() + 1e-15;
            if vdiff > vtol {
                return Err(format!(
                    "value mismatch vs SciPy: got {got_val:?}, want {want_val:?}"
                ));
            }
            let ediff = (got_err - want_err).abs();
            let etol = scipy_rel_tol * want_err.abs() + 1e-15;
            if ediff > etol {
                return Err(format!(
                    "error mismatch vs SciPy: got {got_err:?}, want {want_err:?}"
                ));
            }
        }
        if let Some(mp_hex) = info["mpmath_hex"].as_str() {
            let exact = decode_f64(mp_hex)?;
            let off = (got_val - exact).abs();
            let bound = got_err.max(1e-14) + mpmath_rel_tol * exact.abs() + 1e-14;
            if off > bound {
                return Err(format!(
                    "value {got_val:?} off from mpmath {exact:?} by {off:.3e} (> {bound:.3e})"
                ));
            }
        }
        Ok(())
    })();
    results.push((case.to_owned(), outcome));
}

/// Checks that `quad` raised `IntegrationError` with `SciPy`'s exact warning message (newlines
/// escaped as `|`).
pub(crate) fn check_quad_err(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
) {
    let outcome = (|| -> Result<(), String> {
        let msg = manifest["cases"][case]["message"]
            .as_str()
            .ok_or_else(|| format!("missing warning message for `{case}`"))?;
        let expected = format!("ERR\tIntegrationError\t{}", msg.replace('\n', "|"));
        let actual = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        if actual == &expected {
            Ok(())
        } else {
            Err(format!("expected `{expected}`, got `{actual}`"))
        }
    })();
    results.push((case.to_owned(), outcome));
}

/// Checks a rank-1 `f64` array hex payload against `manifest["arrays"][case]["hex"]`.
pub(crate) fn check_array_hex(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
) {
    let outcome = (|| -> Result<(), String> {
        let info = &manifest["arrays"][case];
        let want_len = info["len"]
            .as_u64()
            .ok_or_else(|| format!("missing len for `{case}`"))?;
        let want_hex = info["hex"]
            .as_str()
            .ok_or_else(|| format!("missing hex for `{case}`"))?;
        let expected = format!("{want_len}\t{want_hex}");
        let actual = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        if actual == &expected {
            Ok(())
        } else {
            Err(format!("expected `{expected}`, got `{actual}`"))
        }
    })();
    results.push((case.to_owned(), outcome));
}

/// Compares two `f64` slices elementwise within `rel_tol * |want| + abs_tol`.
///
/// # Errors
///
/// Returns a diagnostic message on length mismatch or first element exceeding tolerance.
pub(crate) fn compare_f64_slices(
    label: &str,
    got: &[f64],
    want: &[f64],
    rel_tol: f64,
    abs_tol: f64,
) -> Result<(), String> {
    if got.len() != want.len() {
        return Err(format!(
            "{label}: length mismatch (got {}, want {})",
            got.len(),
            want.len()
        ));
    }
    for (idx, (&g, &w)) in got.iter().zip(want).enumerate() {
        let diff = (g - w).abs();
        let tol = rel_tol * w.abs() + abs_tol;
        if diff.is_nan() || diff > tol {
            return Err(format!(
                "{label}[{idx}]: got {g:?}, want {w:?} (diff {diff:.3e} > tol {tol:.3e})"
            ));
        }
    }
    Ok(())
}
