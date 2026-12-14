//! Differential oracle tests for Baryon's `erfa` standard-library module against `pyerfa`
//! (`2.0.1.5`) and `numpy` (`2.5.5`).
//!
//! Covers tranche 1 (`roadmap 3.31.1`, tracked in `3.100.14`) and tranche 2 (`roadmap 3.31.2`,
//! tracked in `3.100.15`), each across six family submodules sharing the [`verify_group`],
//! [`BARYON_HELPERS`], and [`check`] harness.

mod check;
mod tranche1_astrometry;
mod tranche1_models;
mod tranche1_stars_geo;
mod tranche1_statuses;
mod tranche1_time;
mod tranche1_vectors;
mod tranche2_cio_earth;
mod tranche2_frames;
mod tranche2_geom;
mod tranche2_models;
mod tranche2_places;
mod tranche2_statuses;

use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use check::verify_case_payload;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Shared Baryon module (`helpers.byn`) included alongside every ERFA oracle test program.
///
/// Provides IEEE-754 little-endian hex serialization for `f64`, `Vec3`, `Mat3`, `PV`, and
/// `Astrom`, binary input loaders for `f64` and `i64` buffers, and `CASE\t<id>\t...` output
/// formatters matching [`verify_case_payload`].
pub(crate) const BARYON_HELPERS: &str = r#"from erfa import Astrom, Mat3, PV, Vec3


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


def hex_f64(value: f64) -> str:
    return hex_bytes(Array([value]).tobytes())


def hex_list(values: list[f64]) -> str:
    arr = Array.zeros(len(values), f64)
    for i in range(len(values)):
        arr[i] = values[i]
    return hex_bytes(arr.tobytes())


def hex_vec3(v: Vec3) -> str:
    return hex_list([v[0], v[1], v[2]])


def hex_mat3(m: Mat3) -> str:
    return hex_list([
        m[0, 0], m[0, 1], m[0, 2],
        m[1, 0], m[1, 1], m[1, 2],
        m[2, 0], m[2, 1], m[2, 2],
    ])


def hex_pv(pv: PV) -> str:
    return hex_list([
        pv[0, 0], pv[0, 1], pv[0, 2],
        pv[1, 0], pv[1, 1], pv[1, 2],
    ])


def hex_astrom(a: Astrom) -> str:
    return hex_list([
        a.pmt,
        a.eb[0], a.eb[1], a.eb[2],
        a.eh[0], a.eh[1], a.eh[2],
        a.em,
        a.v[0], a.v[1], a.v[2],
        a.bm1,
        a.bpn[0, 0], a.bpn[0, 1], a.bpn[0, 2],
        a.bpn[1, 0], a.bpn[1, 1], a.bpn[1, 2],
        a.bpn[2, 0], a.bpn[2, 1], a.bpn[2, 2],
        a.along, a.phi, a.xpl, a.ypl, a.sphi, a.cphi,
        a.diurab, a.eral, a.refa, a.refb,
    ])


def vec3_at(fv: Array[f64, 1], i: int) -> Vec3:
    return Vec3(fv[i], fv[i + 1], fv[i + 2])


def mat3_at(fv: Array[f64, 1], i: int) -> Mat3:
    return Mat3(
        (fv[i], fv[i + 1], fv[i + 2]),
        (fv[i + 3], fv[i + 4], fv[i + 5]),
        (fv[i + 6], fv[i + 7], fv[i + 8]),
    )


def pv_at(fv: Array[f64, 1], i: int) -> PV:
    return PV(
        (fv[i], fv[i + 1], fv[i + 2]),
        (fv[i + 3], fv[i + 4], fv[i + 5]),
    )


def astrom_at(fv: Array[f64, 1], i: int) -> Astrom:
    return Astrom(
        fv[i],
        vec3_at(fv, i + 1),
        vec3_at(fv, i + 4),
        fv[i + 7],
        vec3_at(fv, i + 8),
        fv[i + 11],
        mat3_at(fv, i + 12),
        fv[i + 21],
        fv[i + 22],
        fv[i + 23],
        fv[i + 24],
        fv[i + 25],
        fv[i + 26],
        fv[i + 27],
        fv[i + 28],
        fv[i + 29],
        fv[i + 30],
    )


def load_f64_buf(path: str) -> Raises[Array[f64, 1], OSError]:
    raw = Array.fromfile(path, u8)
    return Array.frombuffer(raw, f64, count=len(raw) // 8, offset=0)


def load_i64_buf(path: str) -> Raises[Array[i64, 1], OSError]:
    raw = Array.fromfile(path, u8)
    return Array.frombuffer(raw, i64, count=len(raw) // 8, offset=0)


def emit_f64s(cid: str, vals: list[f64]) -> None:
    print(f"CASE\t{cid}\tOK\t{hex_list(vals)}")


def emit_vec3(cid: str, v: Vec3) -> None:
    print(f"CASE\t{cid}\tOK\t{hex_vec3(v)}")


def emit_mat3(cid: str, m: Mat3) -> None:
    print(f"CASE\t{cid}\tOK\t{hex_mat3(m)}")


def emit_pv(cid: str, pv: PV) -> None:
    print(f"CASE\t{cid}\tOK\t{hex_pv(pv)}")


def emit_astrom(cid: str, a: Astrom) -> None:
    print(f"CASE\t{cid}\tOK\t{hex_astrom(a)}")


def emit_astrom_f64(cid: str, a: Astrom, x: f64) -> None:
    print(f"CASE\t{cid}\tOK\t{hex_astrom(a)}{hex_f64(x)}")


def emit_err(cid: str, msg: str) -> None:
    print(f"CASE\t{cid}\tERR\tErfaError\t{msg}")
"#;

/// Returns the directory containing committed `erfa` oracle fixtures.
pub(crate) fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/fixtures/erfa")
}

/// Loads and parses a JSON oracle manifest from [`fixture_dir`].
///
/// # Errors
///
/// Returns a diagnostic string if reading or parsing `name` fails.
pub(crate) fn load_manifest(name: &str) -> Result<Value, String> {
    let text = fs::read_to_string(fixture_dir().join(name))
        .map_err(|err| format!("read erfa oracle manifest `{name}`: {err}"))?;
    serde_json::from_str(&text).map_err(|err| format!("parse erfa oracle manifest `{name}`: {err}"))
}

/// Formats `ops.txt` dispatch lines from a manifest group array (`<op>\t<id>\t<fi>\t<ii>...`).
///
/// # Errors
///
/// Returns an error if any case entry is missing required fields.
pub(crate) fn format_ops_lines(cases: &[Value]) -> Result<String, String> {
    let mut out = String::new();
    for case in cases {
        let op = case["op"]
            .as_str()
            .ok_or_else(|| String::from("manifest case missing `op`"))?;
        let id = case["id"]
            .as_str()
            .ok_or_else(|| String::from("manifest case missing `id`"))?;
        let fi = case["fi"]
            .as_u64()
            .ok_or_else(|| format!("{id}: missing `fi`"))?;
        let ii = case["ii"]
            .as_u64()
            .ok_or_else(|| format!("{id}: missing `ii`"))?;
        let strs = case["strs"]
            .as_array()
            .ok_or_else(|| format!("{id}: missing `strs`"))?;
        let _ = write!(out, "{op}\t{id}\t{fi}\t{ii}");
        for s in strs {
            let val = s
                .as_str()
                .ok_or_else(|| format!("{id}: non-string in `strs`"))?;
            let encoded = if val.is_empty() { "(empty)" } else { val };
            let _ = write!(out, "\t{encoded}");
        }
        out.push('\n');
    }
    Ok(out)
}

/// Compiles `program` with `ops.txt` and fixture binaries in a scratch directory and runs it.
///
/// # Errors
///
/// Returns a diagnostic string if creating the scratch directory, copying fixtures, compiling,
/// or running the program fails.
pub(crate) fn run_erfa_program(
    name: &str,
    program: &str,
    ops_text: &str,
    bin_files: &[&str],
) -> Result<String, String> {
    let directory = package(
        name,
        &[("main.byn", program), ("helpers.byn", BARYON_HELPERS)],
    )
    .map_err(|err| err.to_string())?;
    fs::write(directory.join("ops.txt"), ops_text).map_err(|err| err.to_string())?;
    let src_dir = fixture_dir();
    for file in bin_files {
        fs::copy(src_dir.join(file), directory.join(file)).map_err(|err| err.to_string())?;
    }
    let (built, executable) = baryon_build(&directory).map_err(|err| err.to_string())?;
    if !built.status.success() {
        return Err(format!(
            "baryon build failed for `{name}`:\n{}",
            stderr(&built)
        ));
    }
    let output = Command::new(&executable)
        .current_dir(&*directory)
        .output()
        .map_err(|err| err.to_string())?;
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

/// Parses `CASE\t<id>\t<payload>` lines emitted by a Baryon program into a sorted map.
///
/// # Errors
///
/// Returns an error if two `CASE\t` lines emit the same identifier.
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

/// Per-case ERFA oracle outcomes ready for [`assert_oracle_results`].
pub(crate) type GroupResults = Vec<(String, Result<(), String>)>;

/// Runs one ERFA manifest group through `program` and collects per-case outcomes.
///
/// # Errors
///
/// Returns a diagnostic string if the manifest cannot be loaded, `program` fails to build or run,
/// stdout contains duplicate case ids, or any case entry lacks a string `id`.
pub(crate) fn collect_group_results(
    program_name: &str,
    program: &str,
    manifest_file: &str,
    bin_files: &[&str],
    group_key: &str,
) -> Result<GroupResults, String> {
    let manifest = load_manifest(manifest_file)?;
    let cases = manifest["groups"][group_key]
        .as_array()
        .ok_or_else(|| format!("manifest `{manifest_file}` missing group `{group_key}`"))?;
    let ops_text = format_ops_lines(cases)?;
    let stdout = run_erfa_program(program_name, program, &ops_text, bin_files)?;
    let map = parse_cases(&stdout)?;

    let mut results = Vec::with_capacity(cases.len());
    for case in cases {
        let id = case["id"]
            .as_str()
            .ok_or_else(|| format!("manifest `{manifest_file}` case missing string `id`"))?
            .to_owned();
        let outcome = match map.get(&id) {
            Some(payload) => verify_case_payload(case, payload),
            None => Err(format!("missing output line for `{id}`")),
        };
        results.push((id, outcome));
    }
    Ok(results)
}

/// Runs a complete ERFA manifest group through `program` and validates all results against `known`.
///
/// # Panics
///
/// Panics if the manifest cannot be loaded, `program` fails to build/run, stdout fails to parse,
/// or [`assert_oracle_results`] detects unexpected failures or newly passing `KNOWN` cases.
pub(crate) fn verify_group(
    suite: &str,
    program_name: &str,
    program: &str,
    manifest_file: &str,
    bin_files: &[&str],
    group_key: &str,
    known: &[KnownMismatch],
) {
    let collected =
        collect_group_results(program_name, program, manifest_file, bin_files, group_key);
    assert!(
        collected.is_ok(),
        "oracle setup failed for `{suite}`: {collected:?}"
    );
    if let Ok(results) = collected {
        assert_oracle_results(suite, known, &results);
    }
}
