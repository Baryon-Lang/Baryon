//! Differential oracle tests for `optimize` (`roadmap 3.20.1`–`3.20.3`, `3.20.6`, `3.20.7`)
//! against `SciPy` (`1.18.1`), `NumPy` (`2.5.5`), and `mpmath` (`1.4.1`).
//!
//! Each submodule compiles and executes Baryon programs via [`crate::harness`], compares their
//! outputs against pre-computed JSON manifests under
//! `crates/driver/tests/oracle/fixtures/optimize/`, and validates all outcomes through
//! [`crate::known::assert_oracle_results`].

mod brackets;
mod errors_panics;
mod errors_panics_program;
mod lbfgsb;
mod lbfgsb_program;
mod least_squares_cf;
mod minimize_scalar;
mod nelder_mead;
mod nelder_mead_bounds;
mod newton_scalar;
mod trf;

use crate::harness::{baryon_build, package, run_program, stderr};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Marker line preceding a runtime panic backtrace in Baryon standard error.
const BACKTRACE_MARKER: &str = "backtrace, most recent call last:\n";

/// Tolerance specification for comparing floating-point values against oracle fixtures.
#[derive(Clone, Copy)]
pub(crate) struct Tol {
    /// Whether raw IEEE-754 bit equality (treating any two `NaN`s as equal) is required.
    pub(crate) exact_bits: bool,
    /// Relative tolerance `rel_tol * |want|` when `exact_bits` is `false`.
    pub(crate) rel: f64,
    /// Absolute tolerance `abs_tol` when `exact_bits` is `false`.
    pub(crate) abs: f64,
}

impl Tol {
    /// Requires exact IEEE-754 bit equality (with `NaN == NaN`).
    pub(crate) const EXACT: Self = Self {
        exact_bits: true,
        rel: 0.0,
        abs: 0.0,
    };

    /// Allows floating-point differences within `rel * |want| + abs`.
    pub(crate) const fn approx(rel: f64, abs: f64) -> Self {
        Self {
            exact_bits: false,
            rel,
            abs,
        }
    }
}

/// Shared Baryon helpers encoding scalars, arrays, masks, and escaped text on stdout.
pub(crate) const BARYON_HELPERS: &str = r#"def hex_bytes(raw: Array[u8, 1]) -> str:
    digits = "0123456789abcdef"
    parts: list[str] = []
    for i in range(len(raw)):
        b = i64(raw[i])
        hi = b // 16
        lo = b % 16
        parts.append(digits[hi : hi + 1])
        parts.append(digits[lo : lo + 1])
    return "".join(parts)


def hex_f64(value: f64) -> str:
    return hex_bytes(Array([value]).tobytes())


def hex_arr(values: Array[f64, 1]) -> str:
    return hex_bytes(values.tobytes())


def hex_arr2(values: Array[f64, 2]) -> str:
    return hex_bytes(values.tobytes())


def mask_csv(values: Array[int, 1]) -> str:
    parts: list[str] = []
    for i in range(len(values)):
        parts.append(f"{values[i]}")
    return ",".join(parts)


def esc(text: str) -> str:
    return text.replace("\n", "\\n").replace("\t", "\\t")
"#;

/// Returns the path to the `optimize` oracle fixture directory.
pub(crate) fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/fixtures/optimize")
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

/// Compiles one panic-dispatch Baryon program and executes each `(case, expected_msg)` via
/// `sys.argv[1]`, checking exit code `101`, empty stdout, and that stderr contains `expected_msg`.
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
                        "expected exit 101 containing `{expected_msg}`, got code={:?}, \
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

/// Compares two `f64` values according to [`Tol`].
///
/// # Errors
///
/// Returns a diagnostic string if the values diverge beyond `tol`.
pub(crate) fn compare_f64(label: &str, got: f64, want: f64, tol: Tol) -> Result<(), String> {
    if got.is_nan() && want.is_nan() {
        return Ok(());
    }
    if got.is_nan() || want.is_nan() {
        return Err(format!("{label}: got {got:?}, want {want:?}"));
    }
    if tol.exact_bits {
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
        let bound = tol.rel * want.abs() + tol.abs;
        if diff <= bound {
            Ok(())
        } else {
            Err(format!(
                "{label}: got {got:?}, want {want:?} (diff {diff:.3e} > tol {bound:.3e})"
            ))
        }
    }
}

/// Compares a hex-encoded vector against an expected manifest array entry (`len` + `hex`).
///
/// # Errors
///
/// Returns a diagnostic string if shapes, lengths, or element values diverge beyond `tol`.
pub(crate) fn compare_hex_array(
    label: &str,
    got_len: usize,
    got_hex: &str,
    want_obj: &Value,
    tol: Tol,
) -> Result<(), String> {
    let want_len = usize::try_from(
        want_obj["len"]
            .as_u64()
            .ok_or_else(|| format!("{label}: missing want len"))?,
    )
    .map_err(|err| format!("{label}: want len overflow: {err}"))?;
    let want_hex = want_obj["hex"]
        .as_str()
        .ok_or_else(|| format!("{label}: missing want hex"))?;
    if got_len != want_len {
        return Err(format!(
            "{label}: len mismatch got {got_len}, want {want_len}"
        ));
    }
    let got_vals = decode_f64_vec(got_hex)?;
    let want_vals = decode_f64_vec(want_hex)?;
    if got_vals.len() != want_vals.len() {
        return Err(format!(
            "{label}: decoded len {} != {}",
            got_vals.len(),
            want_vals.len()
        ));
    }
    for (idx, (&got, &want)) in got_vals.iter().zip(&want_vals).enumerate() {
        compare_f64(&format!("{label}[{idx}]"), got, want, tol)?;
    }
    Ok(())
}

/// Normalizes newline and tab escapes to match [`BARYON_HELPERS`]'s `esc`.
pub(crate) fn escape_text(text: &str) -> String {
    text.replace('\n', "\\n").replace('\t', "\\t")
}

/// Checks one bare `f64` hex case against an expected scalar JSON node (`val`, `hex`).
pub(crate) fn check_scalar(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    want_node: &Value,
    case: &str,
    tol: Tol,
) {
    let outcome = (|| -> Result<(), String> {
        let got_hex = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let want_hex = want_node["hex"]
            .as_str()
            .ok_or_else(|| format!("missing scalar hex for `{case}`"))?;
        compare_f64(case, decode_f64(got_hex)?, decode_f64(want_hex)?, tol)
    })();
    results.push((case.to_owned(), outcome));
}

/// Checks a `(root, RootResults)` line formatted as
/// `<hex_root>\t<iterations>\t<function_calls>\t<converged>\t<flag>\t<method>`.
pub(crate) fn check_root_result(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    want_node: &Value,
    case: &str,
    root_tol: Tol,
    documented_iter_zero: bool,
) {
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let fields: Vec<&str> = payload.split('\t').collect();
        if fields.len() != 6 {
            return Err(format!("{case}: expected 6 fields, got `{payload}`"));
        }
        let want_root_hex = want_node["root"]["hex"]
            .as_str()
            .ok_or_else(|| format!("{case}: missing want root hex"))?;
        compare_f64(
            &format!("{case}.root"),
            decode_f64(fields[0])?,
            decode_f64(want_root_hex)?,
            root_tol,
        )?;
        let got_iters: i64 = fields[1]
            .parse()
            .map_err(|err| format!("{case}: bad iterations `{}`: {err}", fields[1]))?;
        if documented_iter_zero {
            if got_iters != 0 {
                return Err(format!("{case}.iterations: expected 0, got {got_iters}"));
            }
        } else if let Some(want_iters) = want_node["iterations"].as_i64()
            && got_iters != want_iters
        {
            return Err(format!(
                "{case}.iterations: got {got_iters}, want {want_iters}"
            ));
        }
        let got_calls: i64 = fields[2]
            .parse()
            .map_err(|err| format!("{case}: bad calls `{}`: {err}", fields[2]))?;
        let want_calls = want_node["function_calls"]
            .as_i64()
            .ok_or_else(|| format!("{case}: missing want calls"))?;
        if got_calls != want_calls {
            return Err(format!(
                "{case}.function_calls: got {got_calls}, want {want_calls}"
            ));
        }
        let want_conv = want_node["converged"]
            .as_bool()
            .ok_or_else(|| format!("{case}: missing want converged"))?;
        let want_conv_str = if want_conv { "True" } else { "False" };
        if fields[3] != want_conv_str {
            return Err(format!(
                "{case}.converged: got `{}`, want `{want_conv_str}`",
                fields[3]
            ));
        }
        let want_flag = want_node["flag"]
            .as_str()
            .ok_or_else(|| format!("{case}: missing want flag"))?;
        if fields[4] != want_flag {
            return Err(format!(
                "{case}.flag: got `{}`, want `{want_flag}`",
                fields[4]
            ));
        }
        let want_method = want_node["method"]
            .as_str()
            .ok_or_else(|| format!("{case}: missing want method"))?;
        if fields[5] != want_method {
            return Err(format!(
                "{case}.method: got `{}`, want `{want_method}`",
                fields[5]
            ));
        }
        Ok(())
    })();
    results.push((case.to_owned(), outcome));
}

/// Checks an escaped text payload against an expected string.
pub(crate) fn check_text_eq(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    case: &str,
    expected_raw: &str,
) {
    let want = escape_text(expected_raw);
    let outcome = match map.get(case) {
        Some(got) if got == &want => Ok(()),
        Some(got) => Err(format!("{case}: got `{got}`, want `{want}`")),
        None => Err(format!("missing output line for `{case}`")),
    };
    results.push((case.to_owned(), outcome));
}

/// Extracts a required string field `key` from JSON value `val`.
///
/// # Errors
///
/// Returns an error if `val[key]` is missing or not a string.
pub(crate) fn json_str<'a>(val: &'a Value, key: &str) -> Result<&'a str, String> {
    val[key]
        .as_str()
        .ok_or_else(|| format!("missing string field `{key}`"))
}

/// Extracts a required integer field `key` from JSON value `val`.
///
/// # Errors
///
/// Returns an error if `val[key]` is missing or not an integer.
pub(crate) fn json_i64(val: &Value, key: &str) -> Result<i64, String> {
    val[key]
        .as_i64()
        .ok_or_else(|| format!("missing integer field `{key}`"))
}

/// Extracts a required boolean field `key` from JSON value `val`.
///
/// # Errors
///
/// Returns an error if `val[key]` is missing or not a boolean.
pub(crate) fn json_bool(val: &Value, key: &str) -> Result<bool, String> {
    val[key]
        .as_bool()
        .ok_or_else(|| format!("missing boolean field `{key}`"))
}
