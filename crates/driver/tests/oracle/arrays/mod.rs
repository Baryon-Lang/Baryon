//! `NumPy` 2.5.5 differential oracle suite for Baryon 0.4.0 array features
//! (`ROADMAP.md` row `3.100.13`).
//!
//! Covers:
//! - [`views_and_stores`]: `.T` and `reshape` views (`#722`) and masked list stores and `**=`
//!   (`#723`), including `ReshapeSize` and length-mismatch runtime panics.
//! - [`clip_nonzero_in`]: one-bound and keyword `clip` (`#724`), arbitrary-rank `nonzero`
//!   (`#725`), and `x in a` / `x not in a` (`#726`).
//! - [`reductions`]: `prod`, `keepdims`, and tuple-axis reductions (`#707`, `#714`, `#715`),
//!   alongside `sum`, `min`, `max`, `mean`, `any`, and `all` across ranks `1..=4`.

mod clip_nonzero_in;
mod reductions;
mod views_and_stores;

use crate::harness::{baryon_build, package, run_program, stderr};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

/// Directory containing the pre-computed `NumPy` 2.5.5 oracle manifest `expected.json`.
pub(super) const FIXTURES: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle/fixtures/arrays");

/// Per-case comparison outcomes returned by [`run_suite_cases`] and [`check_panic_cases`].
pub(super) type CaseOutcomes = Vec<(String, Result<(), String>)>;

/// Shared Baryon module `dump.byn` prepended to oracle programs to serialize `dtype`, `shape`,
/// and exact little-endian element bytes (`.tobytes()`) into `out.bin` for verification in Rust.
pub(super) const DUMP_BYN: &str = r"
def push_u32(out: InOut[list[u8]], val: int) -> None:
    out.append(u8(val & 255))
    out.append(u8((val >> 8) & 255))
    out.append(u8((val >> 16) & 255))
    out.append(u8((val >> 24) & 255))


def push_str(out: InOut[list[u8]], text: str) -> None:
    raw = text.encode()
    push_u32(out, len(raw))
    for b in raw:
        out.append(b)


def emit(
    out: InOut[list[u8]],
    tag: str,
    dtype: str,
    shape: str,
    raw: Array[u8, 1],
) -> None:
    push_str(out, tag)
    push_str(out, dtype)
    push_str(out, shape)
    push_u32(out, len(raw))
    for b in raw:
        out.append(b)
";

/// One golden `NumPy` expectation loaded from `expected.json`.
pub(super) struct ExpectedRecord {
    /// Unique oracle case identifier.
    pub(super) case: String,
    /// Expected Baryon scalar type slug (`f64`, `f32`, `i64`, `i32`, `u8`, `bool`).
    pub(super) dtype: String,
    /// Expected shape dimensions (`[]` for a scalar result).
    pub(super) shape: Vec<usize>,
    /// Expected little-endian row-major element bytes.
    pub(super) bytes: Vec<u8>,
}

/// One serialized result parsed from `out.bin` produced by a compiled Baryon program.
pub(super) struct ActualRecord {
    /// Baryon scalar type slug (`f64`, `f32`, `i64`, `i32`, `u8`, `bool`).
    pub(super) dtype: String,
    /// Shape dimensions (`[]` for a scalar result).
    pub(super) shape: Vec<usize>,
    /// Little-endian row-major element bytes emitted by `.tobytes()`.
    pub(super) bytes: Vec<u8>,
}

/// Decodes a lowercase hexadecimal string into raw bytes.
///
/// # Errors
///
/// Returns an error if `hex` has an odd length or contains non-hexadecimal digits.
fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err(format!("odd hex length: {}", hex.len()));
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks_exact(2) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

/// Converts an ASCII hex digit byte into its `0..=15` value.
///
/// # Errors
///
/// Returns an error if `byte` is not an ASCII hexadecimal digit.
fn hex_nibble(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("invalid hex byte: {byte}")),
    }
}

/// Loads expected records for `suite` from `expected.json` under [`FIXTURES`].
///
/// # Errors
///
/// Returns an error if `expected.json` cannot be read, parsed, or lacks `suite`.
pub(super) fn load_suite(suite: &str) -> Result<Vec<ExpectedRecord>, String> {
    let path = Path::new(FIXTURES).join("expected.json");
    let text = fs::read_to_string(&path)
        .map_err(|err| format!("failed reading `{}`: {err}", path.display()))?;
    let root: Value = serde_json::from_str(&text).map_err(|err| format!("invalid JSON: {err}"))?;
    let raw = root["suites"][suite]
        .as_array()
        .ok_or_else(|| format!("expected.json missing suite `{suite}`"))?;
    let mut out = Vec::with_capacity(raw.len());
    for entry in raw {
        out.push(parse_expected_record(entry)?);
    }
    Ok(out)
}

/// Parses one [`ExpectedRecord`] entry from JSON.
///
/// # Errors
///
/// Returns an error if any expected field is missing or malformed.
fn parse_expected_record(entry: &Value) -> Result<ExpectedRecord, String> {
    let case = entry["case"]
        .as_str()
        .ok_or_else(|| String::from("record missing `case`"))?
        .to_owned();
    let dtype = entry["dtype"]
        .as_str()
        .ok_or_else(|| format!("record `{case}` missing `dtype`"))?
        .to_owned();
    let raw_shape = entry["shape"]
        .as_array()
        .ok_or_else(|| format!("record `{case}` missing `shape`"))?;
    let mut shape = Vec::with_capacity(raw_shape.len());
    for dim in raw_shape {
        let dim_u64 = dim
            .as_u64()
            .ok_or_else(|| format!("record `{case}` non-integer shape dim"))?;
        let dim_usize =
            usize::try_from(dim_u64).map_err(|err| format!("shape dim overflow: {err}"))?;
        shape.push(dim_usize);
    }
    let hex = entry["hex"]
        .as_str()
        .ok_or_else(|| format!("record `{case}` missing `hex`"))?;
    let bytes = decode_hex(hex)?;
    Ok(ExpectedRecord {
        case,
        dtype,
        shape,
        bytes,
    })
}

/// Parses a Baryon shape tuple string such as `"()"`, `"(6,)"`, or `"(2, 3)"`.
///
/// # Errors
///
/// Returns an error if `text` is not parenthesized or contains invalid dimension lengths.
fn parse_shape(text: &str) -> Result<Vec<usize>, String> {
    let trimmed = text.trim();
    let inner = trimmed
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .ok_or_else(|| format!("invalid shape tuple `{text}`"))?
        .trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    let mut dims = Vec::new();
    for part in inner.split(',') {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        let dim = token
            .parse::<usize>()
            .map_err(|err| format!("invalid shape dim `{token}` in `{text}`: {err}"))?;
        dims.push(dim);
    }
    Ok(dims)
}

/// Reads a `u32` length-prefixed byte slice from `buf` starting at `*cursor`.
///
/// # Errors
///
/// Returns an error if `buf` ends before the prefix or payload completes.
fn read_chunk<'a>(buf: &'a [u8], cursor: &mut usize, label: &str) -> Result<&'a [u8], String> {
    let len_bytes: [u8; 4] = buf
        .get(*cursor..*cursor + 4)
        .and_then(|s| s.try_into().ok())
        .ok_or_else(|| format!("truncated length for {label}"))?;
    *cursor += 4;
    let len = u32::from_le_bytes(len_bytes) as usize;
    let slice = buf
        .get(*cursor..*cursor + len)
        .ok_or_else(|| format!("truncated payload for {label} (wanted {len} bytes)"))?;
    *cursor += len;
    Ok(slice)
}

/// Reads a `u32` length-prefixed UTF-8 string from `buf` starting at `*cursor`.
///
/// # Errors
///
/// Returns an error if the bytes are truncated or invalid UTF-8.
fn read_text(buf: &[u8], cursor: &mut usize, label: &str) -> Result<String, String> {
    let raw = read_chunk(buf, cursor, label)?;
    std::str::from_utf8(raw)
        .map(str::to_owned)
        .map_err(|err| format!("invalid UTF-8 in {label}: {err}"))
}

/// Parses all serialized case records from `out.bin`.
///
/// # Errors
///
/// Returns an error if `bytes` is truncated or contains duplicate case tags.
fn parse_dump(bytes: &[u8]) -> Result<BTreeMap<String, ActualRecord>, String> {
    let mut cursor = 0usize;
    let mut map = BTreeMap::new();
    while cursor < bytes.len() {
        let case = read_text(bytes, &mut cursor, "case")?;
        let dtype = read_text(bytes, &mut cursor, &format!("{case}.dtype"))?;
        let shape_text = read_text(bytes, &mut cursor, &format!("{case}.shape"))?;
        let shape = parse_shape(&shape_text)?;
        let raw = read_chunk(bytes, &mut cursor, &format!("{case}.raw"))?.to_vec();
        let prev = map.insert(
            case.clone(),
            ActualRecord {
                dtype,
                shape,
                bytes: raw,
            },
        );
        if prev.is_some() {
            return Err(format!("duplicate emitted case `{case}` in out.bin"));
        }
    }
    Ok(map)
}

/// Compares `actual` against `expected` for exact `dtype`, `shape`, and element bytes (`NaN`
/// elements check `is_nan()`, all non-`NaN` floats and integers check exact bit equality).
///
/// # Errors
///
/// Returns a descriptive mismatch message if `dtype`, `shape`, length, or any element differs.
fn verify_record(expected: &ExpectedRecord, actual: &ActualRecord) -> Result<(), String> {
    if actual.dtype != expected.dtype {
        return Err(format!(
            "dtype `{}` != expected `{}`",
            actual.dtype, expected.dtype
        ));
    }
    if actual.shape != expected.shape {
        return Err(format!(
            "shape {:?} != expected {:?}",
            actual.shape, expected.shape
        ));
    }
    if actual.bytes.len() != expected.bytes.len() {
        return Err(format!(
            "byte length {} != expected {}",
            actual.bytes.len(),
            expected.bytes.len()
        ));
    }
    match expected.dtype.as_str() {
        "f64" => compare_f64_bytes(&expected.bytes, &actual.bytes),
        "f32" => compare_f32_bytes(&expected.bytes, &actual.bytes),
        _ => compare_exact_bytes(&expected.bytes, &actual.bytes),
    }
}

/// Checks byte-for-byte equality for integral and `bool` payloads.
///
/// # Errors
///
/// Returns the index and mismatched bytes of the first differing byte.
fn compare_exact_bytes(want: &[u8], got: &[u8]) -> Result<(), String> {
    for (idx, (w, g)) in want.iter().zip(got.iter()).enumerate() {
        if w != g {
            return Err(format!("byte {idx}: got {g:#04x} != expected {w:#04x}"));
        }
    }
    Ok(())
}

/// Checks `f64` IEEE-754 little-endian elements bit-for-bit, allowing any `NaN` bit pattern when
/// `want` is `NaN`.
///
/// # Errors
///
/// Returns an error naming the element index and bit/value mismatch on divergence.
fn compare_f64_bytes(want: &[u8], got: &[u8]) -> Result<(), String> {
    for (idx, (wc, gc)) in want.chunks_exact(8).zip(got.chunks_exact(8)).enumerate() {
        let w_arr: [u8; 8] = wc
            .try_into()
            .map_err(|err| format!("internal chunk error: {err}"))?;
        let g_arr: [u8; 8] = gc
            .try_into()
            .map_err(|err| format!("internal chunk error: {err}"))?;
        let wv = f64::from_le_bytes(w_arr);
        let gv = f64::from_le_bytes(g_arr);
        if wv.is_nan() {
            if !gv.is_nan() {
                return Err(format!("elem {idx}: expected NaN, got {gv}"));
            }
        } else if w_arr != g_arr {
            return Err(format!(
                "elem {idx}: got {gv:?} ({:#018x}) != expected {wv:?} ({:#018x})",
                gv.to_bits(),
                wv.to_bits()
            ));
        }
    }
    Ok(())
}

/// Checks `f32` IEEE-754 little-endian elements bit-for-bit, allowing any `NaN` bit pattern when
/// `want` is `NaN`.
///
/// # Errors
///
/// Returns an error naming the element index and bit/value mismatch on divergence.
fn compare_f32_bytes(want: &[u8], got: &[u8]) -> Result<(), String> {
    for (idx, (wc, gc)) in want.chunks_exact(4).zip(got.chunks_exact(4)).enumerate() {
        let w_arr: [u8; 4] = wc
            .try_into()
            .map_err(|err| format!("internal chunk error: {err}"))?;
        let g_arr: [u8; 4] = gc
            .try_into()
            .map_err(|err| format!("internal chunk error: {err}"))?;
        let wv = f32::from_le_bytes(w_arr);
        let gv = f32::from_le_bytes(g_arr);
        if wv.is_nan() {
            if !gv.is_nan() {
                return Err(format!("elem {idx}: expected NaN, got {gv}"));
            }
        } else if w_arr != g_arr {
            return Err(format!(
                "elem {idx}: got {gv:?} ({:#010x}) != expected {wv:?} ({:#010x})",
                gv.to_bits(),
                wv.to_bits()
            ));
        }
    }
    Ok(())
}

/// Builds and runs `program` (with [`DUMP_BYN`] prepended), parses `out.bin`, and compares every
/// case in `suite` against `expected.json`.
///
/// # Errors
///
/// Returns an error if loading `expected.json`, building/running `program`, parsing `out.bin`, or
/// matching emitted cases fails.
pub(super) fn run_suite_cases(
    suite: &str,
    pkg_name: &str,
    program: &str,
) -> Result<CaseOutcomes, String> {
    let expected = load_suite(suite)?;
    let full = format!("{DUMP_BYN}\n{program}");
    let (ran, scratch) = run_program(pkg_name, &full, Path::new(FIXTURES), &[])
        .map_err(|err| format!("run_program `{pkg_name}` failed: {err}"))?;
    if !ran.status.success() {
        return Err(format!(
            "`{pkg_name}` exited {:?}:\n{}",
            ran.status.code(),
            stderr(&ran)
        ));
    }
    let raw = fs::read(scratch.join("out.bin"))
        .map_err(|err| format!("failed reading `out.bin` for `{pkg_name}`: {err}"))?;
    let mut actuals = parse_dump(&raw)?;
    let mut results = Vec::with_capacity(expected.len());
    for exp in &expected {
        let outcome = match actuals.remove(&exp.case) {
            Some(act) => verify_record(exp, &act),
            None => Err(format!("case `{}` was not emitted by Baryon", exp.case)),
        };
        results.push((exp.case.clone(), outcome));
    }
    if !actuals.is_empty() {
        let extra: Vec<String> = actuals.into_keys().collect();
        return Err(format!(
            "unexpected extra cases emitted by `{pkg_name}`: {}",
            extra.join(", ")
        ));
    }
    Ok(results)
}

/// Compiles `program` once and invokes it with each `(case_name, expected_fragment)` pair,
/// verifying exit status `101` and panic message substring on standard error.
///
/// # Errors
///
/// Returns an error if creating/compiling the package or spawning the executable fails.
pub(super) fn check_panic_cases(
    pkg_name: &str,
    program: &str,
    cases: &[(&str, &str)],
) -> Result<CaseOutcomes, String> {
    let dir = package(pkg_name, &[("main.byn", program)])
        .map_err(|err| format!("package `{pkg_name}` failed: {err}"))?;
    let (built, exe) =
        baryon_build(&dir).map_err(|err| format!("baryon_build `{pkg_name}` failed: {err}"))?;
    if !built.status.success() {
        return Err(format!("build `{pkg_name}` failed:\n{}", stderr(&built)));
    }
    let mut results = Vec::with_capacity(cases.len());
    for &(case_name, fragment) in cases {
        let ran = Command::new(&exe)
            .arg(case_name)
            .output()
            .map_err(|err| format!("exec `{pkg_name}` `{case_name}` failed: {err}"))?;
        let err = stderr(&ran);
        let outcome = if ran.status.code() == Some(101) && err.contains(fragment) {
            Ok(())
        } else {
            Err(format!(
                "expected exit 101 containing `{fragment}`, got {:?}: {}",
                ran.status.code(),
                err.trim()
            ))
        };
        results.push((format!("panic/{case_name}"), outcome));
    }
    Ok(results)
}
