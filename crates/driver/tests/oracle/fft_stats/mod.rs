//! Differential oracle tests for Baryon's `fft` and `stats` modules and array reduction
//! methods (`mean`, `var`, `std`) against `numpy.fft`, `scipy.fft`, `numpy`, and `mpmath`
//! (roadmap `3.100.8`).
//!
//! Each submodule compiles and runs Baryon programs against pre-computed IEEE-754 little-endian
//! inputs in `crates/driver/tests/oracle/fixtures/fft_stats/fft_stats_inputs.bin` and verifies
//! outputs and mathematical invariants against committed JSON manifests via
//! [`crate::known::assert_oracle_results`].

mod checks_fft;
mod checks_fft_nd;
mod checks_stats;
mod errors;
mod fft_1d;
mod fft_nd;
mod reductions;
mod stats;

use crate::harness::{Scratch, run_program, stderr};
use checks_fft::C128;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Outcomes of individual named oracle cases (`(case_id, ok_or_diagnostic)`).
pub(crate) type CaseOutcomes = Vec<(String, Result<(), String>)>;

/// Returns the path to the `fft_stats` oracle fixture directory.
pub(crate) fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/fixtures/fft_stats")
}

/// Loads and parses a JSON oracle manifest from the `fft_stats` fixture directory.
///
/// # Errors
///
/// Returns a diagnostic string if the manifest cannot be read or parsed as JSON.
pub(crate) fn load_manifest(name: &str) -> Result<Value, String> {
    let text = fs::read_to_string(fixture_dir().join(name))
        .map_err(|err| format!("read oracle manifest `{name}`: {err}"))?;
    serde_json::from_str(&text).map_err(|err| format!("parse oracle manifest `{name}`: {err}"))
}

/// Shared Baryon helpers for reading binary inputs and formatting outputs as lowercase hex.
pub(crate) const BARYON_COMMON_HELPERS: &str = r#"
def hex_bytes(raw: Array[u8, 1]) -> str:
    digits = "0123456789abcdef"
    parts: list[str] = []
    for i in range(len(raw)):
        b = i64(raw[i])
        hi = b // 16
        lo = b % 16
        parts.append(digits[hi : hi + 1])
        parts.append(digits[lo : lo + 1])
    return "".join(parts)


def load_f64_1d(raw: Array[u8, 1], offset: int, n: int) -> Array[f64, 1]:
    if n == 0:
        return Array.zeros(0, f64)
    return Array.frombuffer(raw, f64, count=n, offset=offset)


def load_f64_2d(raw: Array[u8, 1], offset: int, rows: int, cols: int) -> Array[f64, 2]:
    out = Array.zeros((rows, cols), f64)
    if rows * cols == 0:
        return out
    flat = Array.frombuffer(raw, f64, count=rows * cols, offset=offset)
    for i in range(rows):
        for j in range(cols):
            out[i, j] = flat[i * cols + j]
    return out


def load_f64_3d(raw: Array[u8, 1], offset: int, d0: int, d1: int, d2: int) -> Array[f64, 3]:
    out = Array.zeros((d0, d1, d2), f64)
    if d0 * d1 * d2 == 0:
        return out
    flat = Array.frombuffer(raw, f64, count=d0 * d1 * d2, offset=offset)
    for i in range(d0):
        for j in range(d1):
            for k in range(d2):
                out[i, j, k] = flat[(i * d1 + j) * d2 + k]
    return out


def load_f32_1d(raw: Array[u8, 1], offset: int, n: int) -> Array[f32, 1]:
    if n == 0:
        return Array.zeros(0, f32)
    return Array.frombuffer(raw, f32, count=n, offset=offset)


def load_f32_2d(raw: Array[u8, 1], offset: int, rows: int, cols: int) -> Array[f32, 2]:
    out = Array.zeros((rows, cols), f32)
    if rows * cols == 0:
        return out
    flat = Array.frombuffer(raw, f32, count=rows * cols, offset=offset)
    for i in range(rows):
        for j in range(cols):
            out[i, j] = flat[i * cols + j]
    return out


def load_f32_3d(raw: Array[u8, 1], offset: int, d0: int, d1: int, d2: int) -> Array[f32, 3]:
    out = Array.zeros((d0, d1, d2), f32)
    if d0 * d1 * d2 == 0:
        return out
    flat = Array.frombuffer(raw, f32, count=d0 * d1 * d2, offset=offset)
    for i in range(d0):
        for j in range(d1):
            for k in range(d2):
                out[i, j, k] = flat[(i * d1 + j) * d2 + k]
    return out


def load_c128_1d(raw: Array[u8, 1], offset: int, n: int) -> Array[complex128, 1]:
    if n == 0:
        return Array.zeros(0, complex128)
    return Array.frombuffer(raw, complex128, count=n, offset=offset)


def load_c128_2d(raw: Array[u8, 1], offset: int, rows: int, cols: int) -> Array[complex128, 2]:
    out = Array.zeros((rows, cols), complex128)
    if rows * cols == 0:
        return out
    flat = Array.frombuffer(raw, complex128, count=rows * cols, offset=offset)
    for i in range(rows):
        for j in range(cols):
            out[i, j] = flat[i * cols + j]
    return out


def load_c128_3d(
    raw: Array[u8, 1], offset: int, d0: int, d1: int, d2: int
) -> Array[complex128, 3]:
    out = Array.zeros((d0, d1, d2), complex128)
    if d0 * d1 * d2 == 0:
        return out
    flat = Array.frombuffer(raw, complex128, count=d0 * d1 * d2, offset=offset)
    for i in range(d0):
        for j in range(d1):
            for k in range(d2):
                out[i, j, k] = flat[(i * d1 + j) * d2 + k]
    return out


def load_c128_4d(
    raw: Array[u8, 1], offset: int, d0: int, d1: int, d2: int, d3: int
) -> Array[complex128, 4]:
    out = Array.zeros((d0, d1, d2, d3), complex128)
    if d0 * d1 * d2 * d3 == 0:
        return out
    flat = Array.frombuffer(raw, complex128, count=d0 * d1 * d2 * d3, offset=offset)
    for i in range(d0):
        for j in range(d1):
            for k in range(d2):
                for m in range(d3):
                    out[i, j, k, m] = flat[((i * d1 + j) * d2 + k) * d3 + m]
    return out


def load_i64_1d(raw: Array[u8, 1], offset: int, n: int) -> Array[i64, 1]:
    if n == 0:
        return Array.zeros(0, i64)
    return Array.frombuffer(raw, i64, count=n, offset=offset)


def load_i32_1d(raw: Array[u8, 1], offset: int, n: int) -> Array[i32, 1]:
    if n == 0:
        return Array.zeros(0, i32)
    return Array.frombuffer(raw, i32, count=n, offset=offset)


def load_u8_1d(raw: Array[u8, 1], offset: int, n: int) -> Array[u8, 1]:
    if n == 0:
        return Array.zeros(0, u8)
    return Array.frombuffer(raw, u8, count=n, offset=offset)
"#;

/// Compiles and runs `program` in a fresh scratch directory alongside `files` from
/// [`fixture_dir`], returning its decoded stdout on zero exit or a diagnostic error string.
///
/// # Errors
///
/// Returns an error string if building or executing the Baryon program fails.
pub(crate) fn run_baryon(
    name: &str,
    program: &str,
    files: &[&str],
) -> Result<(String, Scratch), String> {
    let (output, scratch) =
        run_program(name, program, &fixture_dir(), files).map_err(|err| err.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "program `{name}` exited with {:?}:\nstdout:\n{}\nstderr:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            stderr(&output)
        ));
    }
    Ok((
        String::from_utf8_lossy(&output.stdout).into_owned(),
        scratch,
    ))
}

/// Parses `CASE\t<id>\t<payload>` lines emitted by a Baryon test program into a map.
///
/// # Panics
///
/// Panics if a `CASE\t` line appears twice with the same identifier.
pub(crate) fn parse_cases(stdout: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("CASE\t")
            && let Some((id, payload)) = rest.split_once('\t')
        {
            assert!(
                map.insert(id.to_owned(), payload.to_owned()).is_none(),
                "duplicate emitted case `{id}`"
            );
        }
    }
    map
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

/// Decodes a lowercase hexadecimal string into raw bytes.
///
/// # Errors
///
/// Returns an error if the hex length is odd or contains non-hex characters.
pub(crate) fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err(format!("odd hex length {}", hex.len()));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks_exact(2) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        bytes.push((hi << 4) | lo);
    }
    Ok(bytes)
}

/// Converts a single ASCII hex digit into its 4-bit value.
///
/// # Errors
///
/// Returns an error for non-hexadecimal bytes.
fn hex_nibble(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("invalid hex digit `{}`", byte as char)),
    }
}

/// Decodes little-endian `f64` values from a hex string.
///
/// # Errors
///
/// Returns an error if the byte count is not a multiple of 8 or the hex is malformed.
pub(crate) fn decode_f64s(hex: &str) -> Result<Vec<f64>, String> {
    let bytes = decode_hex(hex)?;
    if !bytes.len().is_multiple_of(8) {
        return Err(format!("expected multiple of 8 bytes, got {}", bytes.len()));
    }
    Ok(bytes
        .chunks_exact(8)
        .map(|chunk| {
            f64::from_le_bytes([
                chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
            ])
        })
        .collect())
}

/// Decodes little-endian `f32` values from a hex string.
///
/// # Errors
///
/// Returns an error if the byte count is not a multiple of 4 or the hex is malformed.
pub(crate) fn decode_f32_raw(hex: &str) -> Result<Vec<f32>, String> {
    let bytes = decode_hex(hex)?;
    if !bytes.len().is_multiple_of(4) {
        return Err(format!("expected multiple of 4 bytes, got {}", bytes.len()));
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect())
}

/// Decodes little-endian `complex128` values from a hex string.
///
/// # Errors
///
/// Returns an error if the byte count is not a multiple of 16 or the hex is malformed.
pub(crate) fn decode_c128s(hex: &str) -> Result<Vec<C128>, String> {
    let reals = decode_f64s(hex)?;
    if !reals.len().is_multiple_of(2) {
        return Err(format!(
            "expected even number of f64 parts for complex128, got {}",
            reals.len()
        ));
    }
    Ok(reals
        .chunks_exact(2)
        .map(|pair| C128::new(pair[0], pair[1]))
        .collect())
}

/// Decodes little-endian `i64` values from a hex string.
///
/// # Errors
///
/// Returns an error if the byte count is not a multiple of 8 or the hex is malformed.
pub(crate) fn decode_i64s(hex: &str) -> Result<Vec<i64>, String> {
    let bytes = decode_hex(hex)?;
    if !bytes.len().is_multiple_of(8) {
        return Err(format!("expected multiple of 8 bytes, got {}", bytes.len()));
    }
    Ok(bytes
        .chunks_exact(8)
        .map(|chunk| {
            i64::from_le_bytes([
                chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
            ])
        })
        .collect())
}

/// Parses a JSON integer array `[d0, d1, ...]` into dimensions.
///
/// # Errors
///
/// Returns an error if `shape` is not an array of non-negative integers.
pub(crate) fn parse_json_shape(shape: &Value) -> Result<Vec<usize>, String> {
    let items = shape
        .as_array()
        .ok_or_else(|| format!("expected JSON shape array, got {shape}"))?;
    let mut dims = Vec::with_capacity(items.len());
    for item in items {
        let dim = item
            .as_u64()
            .ok_or_else(|| format!("non-integer shape dimension {item}"))?;
        dims.push(usize::try_from(dim).map_err(|err| err.to_string())?);
    }
    Ok(dims)
}

/// Parses a printed Baryon shape tuple such as `"()"`, `"(4,)"`, or `"(4, 3)"`.
///
/// # Errors
///
/// Returns an error if `text` is not a valid tuple of non-negative integers.
pub(crate) fn parse_baryon_shape(text: &str) -> Result<Vec<usize>, String> {
    let inner = text
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .ok_or_else(|| format!("invalid shape tuple `{text}`"))?;
    let mut dims = Vec::new();
    for part in inner.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let val = trimmed
            .parse::<usize>()
            .map_err(|err| format!("invalid shape dim `{trimmed}`: {err}"))?;
        dims.push(val);
    }
    Ok(dims)
}

/// Emits the Baryon load call for an array of any supported rank (1 to 4) from `arrays`.
///
/// # Errors
///
/// Returns an error if the array metadata is missing or rank is outside `1..=4`.
pub(crate) fn emit_load_nd(arrays: &Value, name: &str) -> Result<String, String> {
    let info = &arrays[name];
    let dtype = info["dtype"]
        .as_str()
        .ok_or_else(|| format!("missing dtype for `{name}`"))?;
    let offset = info["offset"]
        .as_u64()
        .ok_or_else(|| format!("missing offset for `{name}`"))?;
    let shape = parse_json_shape(&info["shape"])?;
    match shape.as_slice() {
        [n] => Ok(format!("load_{dtype}_1d(raw, {offset}, {n})")),
        [r, c] => Ok(format!("load_{dtype}_2d(raw, {offset}, {r}, {c})")),
        [d0, d1, d2] => Ok(format!("load_{dtype}_3d(raw, {offset}, {d0}, {d1}, {d2})")),
        [d0, d1, d2, d3] => Ok(format!(
            "load_{dtype}_4d(raw, {offset}, {d0}, {d1}, {d2}, {d3})"
        )),
        _ => Err(format!("unsupported shape `{shape:?}` for `{name}`")),
    }
}
