//! Differential oracle tests for Baryon's `netCDF4` module against Python `netCDF4`
//! (`1.7.5.1.post1` / `netcdf-c 4.10.1`, roadmap `3.100.4`).
//!
//! Each submodule executes compiled Baryon programs against pre-computed `netCDF4` fixtures under
//! `crates/driver/tests/oracle/fixtures/netcdf/` and compares every result against committed JSON
//! reference manifests via [`crate::known::assert_oracle_results`].

mod attributes;
mod reading;
mod subscripts;
mod writing;

use crate::harness::{Scratch, run_program, stderr};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Returns the path to the `NetCDF` oracle fixture directory.
pub(crate) fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/fixtures/netcdf")
}

/// Loads and parses a JSON oracle manifest from the `NetCDF` fixture directory.
///
/// # Errors
///
/// Returns a diagnostic string if the manifest file cannot be read or is not valid JSON.
pub(crate) fn load_manifest(name: &str) -> Result<Value, String> {
    let text = fs::read_to_string(fixture_dir().join(name))
        .map_err(|err| format!("read oracle manifest `{name}`: {err}"))?;
    serde_json::from_str(&text).map_err(|err| format!("parse oracle manifest `{name}`: {err}"))
}

/// Shared Baryon helper functions for formatting raw little-endian bytes and UTF-8 strings as
/// lowercase hexadecimal strings so arbitrary binary values and control characters pass over
/// stdout unambiguously.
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


def hex_str(text: str) -> str:
    return hex_bytes(text.encode())
";

/// Compiles and runs `program` in a fresh scratch directory alongside `files` from
/// [`fixture_dir`], returning its decoded stdout on zero exit or a diagnostic error string on
/// build or runtime failure.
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

/// Parses `CASE\t<id>\t<payload>` lines emitted by a Baryon test program into a map from case
/// identifier to payload.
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

/// Checks that `case` exists in `map` and matches `expected`, appending its outcome to `results`.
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

/// Checks that `case` exists in `map` and failed with the exception type `expected_exc`,
/// appending its outcome to `results`.
pub(crate) fn check_err(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    case: &str,
    expected_exc: &str,
) {
    let prefix = format!("ERR\t{expected_exc}\t");
    let outcome = match map.get(case) {
        Some(actual) if actual.starts_with(&prefix) => Ok(()),
        Some(actual) => Err(format!("expected `{prefix}...`, got `{actual}`")),
        None => Err(format!("missing output line for `{case}`")),
    };
    results.push((case.to_owned(), outcome));
}

/// Checks that `case` exists in `map` and failed with exact exception type and message,
/// appending its outcome to `results`.
pub(crate) fn check_err_exact(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    case: &str,
    expected_exc: &str,
    expected_msg: &str,
) {
    let expected = format!("ERR\t{expected_exc}\t{expected_msg}");
    check_eq(results, map, case, &expected);
}

/// Verifies `dimensions`, `shape`, and exact little-endian bytes (`tobytes`) for every variable in
/// `names` against `manifest` under `prefix`.
///
/// `case_spec` maps `<case_key>` (for `CASE\t<prefix>.<case_key>`) to `<manifest_key>` (under
/// `manifest["variables"]`).
pub(crate) fn check_var_map(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    prefix: &str,
    manifest: &Value,
    case_specs: &[(&str, &str)],
) {
    let Some(entries) = manifest.as_object() else {
        for &(case_key, _) in case_specs {
            results.push((
                format!("{prefix}.{case_key}"),
                Err("expected variable manifest JSON object".to_owned()),
            ));
        }
        return;
    };
    for &(case_key, manifest_key) in case_specs {
        let case = format!("{prefix}.{case_key}");
        let Some(info) = entries.get(manifest_key) else {
            results.push((
                case,
                Err(format!("missing manifest entry `{manifest_key}`")),
            ));
            continue;
        };
        let (Some(dim_items), Some(shape_items), Some(expected_hex)) = (
            info["dimensions"].as_array(),
            info["shape"].as_array(),
            info["hex"].as_str(),
        ) else {
            results.push((
                case,
                Err(format!("malformed manifest entry `{manifest_key}`")),
            ));
            continue;
        };
        let expected_dims = format_py_str_list(&Value::Array(dim_items.clone()));
        let expected_shape = format_py_shape(shape_items);
        let expected = format!("OK\t{expected_dims}\t{expected_shape}\t{expected_hex}");
        check_eq(results, map, &case, &expected);
    }
}

/// Formats a JSON array of dimension sizes as a Python tuple string matching Baryon's
/// `Array.shape` formatting (for example `(5,)` or `(3, 5)`).
pub(crate) fn format_py_shape(shape_items: &[Value]) -> String {
    let parts: Vec<String> = shape_items
        .iter()
        .map(|dim| {
            dim.as_u64()
                .map_or_else(|| format!("<{dim}>"), |val| val.to_string())
        })
        .collect();
    if parts.len() == 1 {
        format!("({},)", parts[0])
    } else {
        format!("({})", parts.join(", "))
    }
}

/// Appends isolated per-variable Baryon `try`/`except` read blocks to `out`, printing either
/// `CASE\t<tag>.<case_key>\tOK\t<dimensions>\t<shape>\t<hex>` or
/// `CASE\t<tag>.<case_key>\tERR\t<exc>\t<msg>`.
pub(crate) fn push_try_read_vars(
    out: &mut String,
    ds_var: &str,
    tag: &str,
    specs: &[(&str, &str, &str, u8)],
) {
    use std::fmt::Write;
    for (idx, &(case_key, var_name, elem_ty, rank)) in specs.iter().enumerate() {
        let var = format!("v_{tag}_{idx}");
        let arr = format!("a_{tag}_{idx}");
        let _ = writeln!(
            out,
            "        try:\n\
             \x20           {var} = {ds_var}.variables[\"{var_name}\"]\n\
             \x20           {arr}: Array[{elem_ty}, {rank}] = {var}[:]\n\
             \x20           print(f\"CASE\\t{tag}.{case_key}\\tOK\\t{{{var}.dimensions}}\\t{{{arr}.shape}}\\t{{hex_bytes({arr}.tobytes())}}\")\n\
             \x20       except OSError as e:\n\
             \x20           print(f\"CASE\\t{tag}.{case_key}\\tERR\\tOSError\\t{{e.strerror}}\")\n\
             \x20       except KeyError as e:\n\
             \x20           print(f\"CASE\\t{tag}.{case_key}\\tERR\\tKeyError\\t{{e.message}}\")\n\
             \x20       except IndexError as e:\n\
             \x20           print(f\"CASE\\t{tag}.{case_key}\\tERR\\tIndexError\\t{{e.message}}\")\n\
             \x20       except ValueError as e:\n\
             \x20           print(f\"CASE\\t{tag}.{case_key}\\tERR\\tValueError\\t{{e.message}}\")"
        );
    }
}

/// Formats a JSON string array like Python's `repr` of a `list[str]`.
pub(crate) fn format_py_str_list(array: &Value) -> String {
    let Some(items) = array.as_array() else {
        return format!("<invalid json list: {array}>");
    };
    let rendered: Vec<String> = items
        .iter()
        .map(|item| {
            item.as_str()
                .map_or_else(|| format!("<{item}>"), |text| format!("'{text}'"))
        })
        .collect();
    format!("[{}]", rendered.join(", "))
}

/// Converts a UTF-8 string into lowercase hexadecimal bytes matching Baryon's `hex_str`.
pub(crate) fn to_hex_utf8(text: &str) -> String {
    text.as_bytes()
        .iter()
        .fold(String::with_capacity(text.len() * 2), |mut acc, &byte| {
            use std::fmt::Write;
            let _ = write!(acc, "{byte:02x}");
            acc
        })
}

/// Computes the 64-bit FNV-1a digest of `bytes` as 16 lowercase hexadecimal characters.
pub(crate) fn fnv1a64(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |acc, &byte| {
        (acc ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// Computes the SHA-256 digest of `bytes` as 64 lowercase hexadecimal characters without external
/// crate dependencies.
#[expect(
    clippy::unreadable_literal,
    reason = "standard SHA-256 round constants and initial hash values"
)]
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (bytes.len() as u64) * 8;
    let mut padded = bytes.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for block in padded.chunks_exact(64) {
        let mut words = [0_u32; 64];
        for (idx, word) in block.chunks_exact(4).enumerate() {
            words[idx] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for round in 16..64 {
            let s0 = words[round - 15].rotate_right(7)
                ^ words[round - 15].rotate_right(18)
                ^ (words[round - 15] >> 3);
            let s1 = words[round - 2].rotate_right(17)
                ^ words[round - 2].rotate_right(19)
                ^ (words[round - 2] >> 10);
            words[round] = words[round - 16]
                .wrapping_add(s0)
                .wrapping_add(words[round - 7])
                .wrapping_add(s1);
        }
        let [
            mut ha,
            mut hb,
            mut hc,
            mut hd,
            mut he,
            mut hf,
            mut hg,
            mut hh,
        ] = state;
        for round in 0..64 {
            let s1 = he.rotate_right(6) ^ he.rotate_right(11) ^ he.rotate_right(25);
            let ch = (he & hf) ^ ((!he) & hg);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[round])
                .wrapping_add(words[round]);
            let s0 = ha.rotate_right(2) ^ ha.rotate_right(13) ^ ha.rotate_right(22);
            let maj = (ha & hb) ^ (ha & hc) ^ (hb & hc);
            let temp2 = s0.wrapping_add(maj);
            hh = hg;
            hg = hf;
            hf = he;
            he = hd.wrapping_add(temp1);
            hd = hc;
            hc = hb;
            hb = ha;
            ha = temp1.wrapping_add(temp2);
        }
        for (slot, delta) in state.iter_mut().zip([ha, hb, hc, hd, he, hf, hg, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    }
    state
        .iter()
        .fold(String::with_capacity(64), |mut acc, word| {
            use std::fmt::Write;
            let _ = write!(acc, "{word:08x}");
            acc
        })
}
