//! Differential oracle tests for Baryon's `linalg` module against `numpy.linalg` (`2.5.5`),
//! `scipy.linalg` (`1.18.1`), and `mpmath` (`1.4.1`) (roadmap `3.100.6`).
//!
//! Each submodule compiles and runs Baryon programs against pre-computed IEEE-754 little-endian
//! inputs in `crates/driver/tests/oracle/fixtures/linalg/linalg_inputs.bin` and verifies outputs
//! and matrix invariants against the committed JSON manifests via
//! [`crate::known::assert_oracle_results`].

mod checks;
mod checks_decomp;
mod checks_eigen;
mod decompositions;
mod eigen;
mod errors;
mod linear_systems;

use crate::harness::{Scratch, run_program, stderr};
use checks::C128;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Returns the path to the `linalg` oracle fixture directory.
pub(crate) fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/fixtures/linalg")
}

/// Loads and parses a JSON oracle manifest from the `linalg` fixture directory.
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

/// Decodes little-endian `f32` values widened to `f64` from a hex string.
///
/// # Errors
///
/// Returns an error if the byte count is not a multiple of 4 or the hex is malformed.
pub(crate) fn decode_f32s(hex: &str) -> Result<Vec<f64>, String> {
    let bytes = decode_hex(hex)?;
    if !bytes.len().is_multiple_of(4) {
        return Err(format!("expected multiple of 4 bytes, got {}", bytes.len()));
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|chunk| f64::from(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])))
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

/// Decodes little-endian `complex64` values widened to [`C128`] from a hex string.
///
/// # Errors
///
/// Returns an error if the byte count is not a multiple of 8 or the hex is malformed.
pub(crate) fn decode_c64s(hex: &str) -> Result<Vec<C128>, String> {
    let reals = decode_f32s(hex)?;
    if !reals.len().is_multiple_of(2) {
        return Err(format!(
            "expected even number of f32 parts for complex64, got {}",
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

/// Decodes an input array from the JSON `"arrays"` table into [`C128`] entries.
///
/// # Errors
///
/// Returns an error if the array metadata is missing or malformed.
pub(crate) fn load_input_c128(
    arrays: &Value,
    name: &str,
) -> Result<(Vec<usize>, Vec<C128>), String> {
    let info = &arrays[name];
    let dtype = info["dtype"]
        .as_str()
        .ok_or_else(|| format!("missing dtype for array `{name}`"))?;
    let hex = info["hex"]
        .as_str()
        .ok_or_else(|| format!("missing hex for array `{name}`"))?;
    let shape = parse_json_shape(&info["shape"])?;
    let data = decode_typed_as_c128(dtype, hex)?;
    Ok((shape, data))
}

/// Decodes a hex buffer of `"f64"`, `"f32"`, `"c128"`, or `"c64"` into [`C128`] elements.
///
/// # Errors
///
/// Returns an error if the dtype tag is unknown or hex decoding fails.
pub(crate) fn decode_typed_as_c128(dtype: &str, hex: &str) -> Result<Vec<C128>, String> {
    match dtype {
        "f64" => Ok(decode_f64s(hex)?
            .into_iter()
            .map(|r| C128::new(r, 0.0))
            .collect()),
        "f32" => Ok(decode_f32s(hex)?
            .into_iter()
            .map(|r| C128::new(r, 0.0))
            .collect()),
        "c128" => decode_c128s(hex),
        "c64" => decode_c64s(hex),
        other => Err(format!("unsupported dtype tag `{other}`")),
    }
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

/// Parses a printed Baryon shape tuple such as `"(4,)"` or `"(4, 3)"`.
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

/// Machine epsilon for the given `linalg` dtype tag (`"f64"`, `"f32"`, `"c128"`, `"c64"`).
pub(crate) fn dtype_eps(dtype: &str) -> f64 {
    match dtype {
        "f32" | "c64" => f64::from(f32::EPSILON),
        _ => f64::EPSILON,
    }
}

/// Looks up `(offset, rows, cols)` for a 2D array in `arrays` and emits the Baryon load call.
///
/// # Errors
///
/// Returns an error if the array metadata is missing or not 2D.
pub(crate) fn emit_load_2d(arrays: &Value, name: &str) -> Result<String, String> {
    let info = &arrays[name];
    let dtype = info["dtype"]
        .as_str()
        .ok_or_else(|| format!("missing dtype for `{name}`"))?;
    let offset = info["offset"]
        .as_u64()
        .ok_or_else(|| format!("missing offset for `{name}`"))?;
    let shape = parse_json_shape(&info["shape"])?;
    if shape.len() != 2 {
        return Err(format!("expected 2D shape for `{name}`, got {shape:?}"));
    }
    Ok(format!(
        "load_{dtype}_2d(raw, {offset}, {}, {})",
        shape[0], shape[1]
    ))
}

/// Looks up `(offset, len)` for a 1D array in `arrays` and emits the Baryon load call.
///
/// # Errors
///
/// Returns an error if the array metadata is missing or not 1D.
pub(crate) fn emit_load_1d(arrays: &Value, name: &str) -> Result<String, String> {
    let info = &arrays[name];
    let dtype = info["dtype"]
        .as_str()
        .ok_or_else(|| format!("missing dtype for `{name}`"))?;
    let offset = info["offset"]
        .as_u64()
        .ok_or_else(|| format!("missing offset for `{name}`"))?;
    let shape = parse_json_shape(&info["shape"])?;
    if shape.len() != 1 {
        return Err(format!("expected 1D shape for `{name}`, got {shape:?}"));
    }
    Ok(format!("load_{dtype}_1d(raw, {offset}, {})", shape[0]))
}
