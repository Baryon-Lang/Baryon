//! Differential oracle tests for array reduction methods (`mean`, `var(ddof=...)`,
//! `std(ddof=...)`) whole-array and along axes across `f64`, `f32`, integer `mean`, `Fixed`
//! arrays, strided views, whole-array expressions, extreme scales, and empty shapes.

use super::checks_stats::verify_reduction;
use super::{
    BARYON_COMMON_HELPERS, CaseOutcomes, emit_load_nd, fixture_dir, load_manifest, parse_cases,
    run_baryon,
};
use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::process::Command;

/// Known mismatches in `reductions_1d_and_views_match_oracle`.
const KNOWN_RED_1D_VIEWS: &[KnownMismatch] = &[];

/// Known mismatches in `reductions_2d_whole_match_oracle`.
const KNOWN_RED_2D: &[KnownMismatch] = &[];

/// Known mismatches in `reductions_3d_whole_match_oracle`.
const KNOWN_RED_3D: &[KnownMismatch] = &[];

/// Known mismatches in `reductions_fixed_match_oracle`.
const KNOWN_RED_FIXED: &[KnownMismatch] = &[];

/// Known mismatches in `empty_axis_reductions_match_oracle`.
const KNOWN_EMPTY_REDUCTIONS: &[KnownMismatch] = &[];

/// Formats the `.mean/.var/.std(...)` suffix for a reduction fixture record.
fn reduction_method_call(case: &Value) -> Result<String, String> {
    let op = case["op"].as_str().ok_or("missing op")?;
    let mut args = Vec::new();
    if let Some(ax) = case["axis"].as_i64() {
        args.push(format!("axis={ax}"));
    }
    if let Some(ddof) = case["ddof"].as_i64() {
        args.push(format!("ddof={ddof}"));
    }
    Ok(format!("{op}({})", args.join(", ")))
}

/// Emits one inline reduction call and prints its shape and IEEE-754 hex bytes.
///
/// # Errors
///
/// Returns an error if `view_kind` or `op` is unrecognized.
fn emit_reduction_case(
    out: &mut String,
    idx: usize,
    arrays: &Value,
    case: &Value,
    indent: &str,
) -> Result<(), String> {
    let cid = case["id"].as_str().ok_or("missing id")?;
    let vk = case["view_kind"].as_str().ok_or("missing view_kind")?;
    let out_dt = case["out_dtype"].as_str().ok_or("missing out_dtype")?;
    let rank = case["rank"].as_u64().ok_or("missing rank")?;
    let load = emit_load_nd(arrays, case["a"].as_str().ok_or("missing a")?)?;
    let _ = writeln!(out, "{indent}ra_{idx} = {load}");

    let recv = match vk {
        "whole" => format!("ra_{idx}"),
        "rev" => format!("ra_{idx}[::-1]"),
        "stride3" => format!("ra_{idx}[1::3]"),
        "slice2d" => format!("ra_{idx}[:, 1:12:3]"),
        "slice2d_rev" => format!("ra_{idx}[::-1, ::2]"),
        "slice3d" => format!("ra_{idx}[::-1, :, ::2]"),
        "expr_scale" => format!("(ra_{idx} * 3.0 - 1.0)"),
        "fixed1d" => {
            let n = case["shape"][0].as_u64().ok_or("shape0")?;
            let _ = writeln!(
                out,
                "{indent}fx_{idx} = Fix1d{n}.zeros()\n\
                 {indent}for fi in range({n}):\n\
                 {indent}    fx_{idx}[fi] = ra_{idx}[fi]"
            );
            format!("fx_{idx}")
        }
        "fixed2d" => {
            let _ = writeln!(
                out,
                "{indent}fx_{idx} = Fix2d.zeros()\n\
                 {indent}for fi in range(3):\n\
                 {indent}    for fj in range(4):\n\
                 {indent}        fx_{idx}[fi, fj] = ra_{idx}[fi, fj]"
            );
            format!("fx_{idx}")
        }
        other => return Err(format!("unsupported reduction view_kind `{other}`")),
    };

    let suffix = reduction_method_call(case)?;
    let _ = writeln!(out, "{indent}res_{idx} = {recv}.{suffix}");
    let is_scalar = case["axis"].is_null() || rank == 1;
    if is_scalar {
        let _ = writeln!(
            out,
            "{indent}box_{idx} = Array([res_{idx}])\n\
             {indent}print(f\"CASE\\tred.{cid}\\tOK\\t()\\t\
             {{hex_bytes(box_{idx}.tobytes())}}\")"
        );
    } else if vk == "fixed2d" {
        let exp_len = case["expected_shape"][0].as_u64().ok_or("exp_len")?;
        let _ = writeln!(
            out,
            "{indent}box_{idx} = Array.zeros({exp_len}, {out_dt})\n\
             {indent}for bi in range({exp_len}):\n\
             {indent}    box_{idx}[bi] = res_{idx}[bi]\n\
             {indent}print(f\"CASE\\tred.{cid}\\tOK\\t{{box_{idx}.shape}}\\t\
             {{hex_bytes(box_{idx}.tobytes())}}\")"
        );
    } else {
        let _ = writeln!(
            out,
            "{indent}print(f\"CASE\\tred.{cid}\\tOK\\t{{res_{idx}.shape}}\\t\
             {{hex_bytes(res_{idx}.tobytes())}}\")"
        );
    }
    Ok(())
}

/// Runs a batch of inline reduction cases as a compiled Baryon program and collects outcomes.
///
/// # Errors
///
/// Returns an error if emitting or running the Baryon binary fails.
fn run_inline_reductions(
    pkg: &str,
    arrays: &Value,
    cases: &[&Value],
) -> Result<CaseOutcomes, String> {
    let mut chunks = String::new();
    let mut calls = String::new();
    for (fn_id, batch) in cases.chunks(20).enumerate() {
        let _ = writeln!(chunks, "def run_r_{fn_id}(raw: Array[u8, 1]):");
        for (idx, case) in batch.iter().enumerate() {
            emit_reduction_case(&mut chunks, idx, arrays, case, "    ")?;
        }
        let _ = writeln!(chunks);
        let _ = writeln!(calls, "    run_r_{fn_id}(raw)");
    }
    let program = format!(
        "Fix1d3 = Fixed[f64, (3,)]\n\
         Fix1d8 = Fixed[f64, (8,)]\n\
         Fix2d = Fixed[f64, (3, 4)]\n\
         {BARYON_COMMON_HELPERS}\n\n\
         {chunks}\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n\
         {calls}"
    );
    let (stdout, _scratch) = run_baryon(pkg, &program, &["fft_stats_inputs.bin"])?;
    collect_reduction_results(&stdout, cases)
}

/// Compiles and executes `whole` multi-dimensional reductions using one reusable Baryon helper
/// per unique `(dtype, op, axis, ddof)` signature so axis-reduction lowering runs once per op.
///
/// # Errors
///
/// Returns an error if fixture metadata is malformed or running the Baryon binary fails.
fn run_nd_whole_reductions(
    pkg: &str,
    arrays: &Value,
    cases: &[&Value],
) -> Result<CaseOutcomes, String> {
    type SigKey = (String, String, Option<i64>, Option<i64>);
    let mut helpers: BTreeMap<SigKey, usize> = BTreeMap::new();
    let mut defs = String::new();
    let mut chunks = String::new();
    let mut calls = String::new();

    for case in cases {
        let a_name = case["a"].as_str().ok_or("missing a")?;
        let dtype = arrays[a_name]["dtype"]
            .as_str()
            .ok_or("missing dtype")?
            .to_owned();
        let rank = case["rank"].as_u64().ok_or("missing rank")?;
        let op = case["op"].as_str().ok_or("missing op")?.to_owned();
        let axis = case["axis"].as_i64();
        let ddof = case["ddof"].as_i64();
        let sig = (dtype.clone(), op, axis, ddof);
        if !helpers.contains_key(&sig) {
            let hid = helpers.len();
            helpers.insert(sig, hid);
            let suffix = reduction_method_call(case)?;
            if axis.is_none() {
                let _ = writeln!(
                    defs,
                    "def sig_{hid}(cid: str, arr: Array[{dtype}, {rank}]):\n\
                     \x20   res = arr.{suffix}\n\
                     \x20   box = Array([res])\n\
                     \x20   print(f\"CASE\\tred.{{cid}}\\tOK\\t()\\t\
                     {{hex_bytes(box.tobytes())}}\")\n"
                );
            } else {
                let _ = writeln!(
                    defs,
                    "def sig_{hid}(cid: str, arr: Array[{dtype}, {rank}]):\n\
                     \x20   res = arr.{suffix}\n\
                     \x20   print(f\"CASE\\tred.{{cid}}\\tOK\\t{{res.shape}}\\t\
                     {{hex_bytes(res.tobytes())}}\")\n"
                );
            }
        }
    }

    for (fn_id, batch) in cases.chunks(20).enumerate() {
        let _ = writeln!(chunks, "def run_nd_{fn_id}(raw: Array[u8, 1]):");
        for (idx, case) in batch.iter().enumerate() {
            let cid = case["id"].as_str().ok_or("missing id")?;
            let a_name = case["a"].as_str().ok_or("missing a")?;
            let dtype = arrays[a_name]["dtype"]
                .as_str()
                .ok_or("missing dtype")?
                .to_owned();
            let op = case["op"].as_str().ok_or("missing op")?.to_owned();
            let sig = (dtype, op, case["axis"].as_i64(), case["ddof"].as_i64());
            let hid = helpers[&sig];
            let load = emit_load_nd(arrays, a_name)?;
            let _ = writeln!(
                chunks,
                "    ra_{idx} = {load}\n    sig_{hid}(\"{cid}\", ra_{idx})"
            );
        }
        let _ = writeln!(chunks);
        let _ = writeln!(calls, "    run_nd_{fn_id}(raw)");
    }

    let program = format!(
        "{BARYON_COMMON_HELPERS}\n\n\
         {defs}\n\
         {chunks}\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n\
         {calls}"
    );
    let (stdout, _scratch) = run_baryon(pkg, &program, &["fft_stats_inputs.bin"])?;
    collect_reduction_results(&stdout, cases)
}

/// Parses emitted stdout lines and verifies every case in `cases` against its oracle record.
fn collect_reduction_results(stdout: &str, cases: &[&Value]) -> Result<CaseOutcomes, String> {
    let map = parse_cases(stdout);
    let mut results = Vec::with_capacity(cases.len());
    for case in cases {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let full = format!("red.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_reduction(case, p));
        results.push((full, outcome));
    }
    Ok(results)
}

/// Tests 1D reductions across `f64`, `f32`, integer `mean`, strided views, whole-array
/// expressions, extreme scales, and 2D/3D strided view/expression slices.
#[test]
fn reductions_1d_and_views_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("stats_oracle.json").expect("read stats_oracle.json");
    let all = manifest["reduction_cases"]
        .as_array()
        .expect("reduction_cases");
    let cases: Vec<&Value> = all
        .iter()
        .filter(|c| {
            let cid = c["id"].as_str().unwrap_or("");
            let vk = c["view_kind"].as_str().unwrap_or("");
            let rank = c["rank"].as_u64().unwrap_or(0);
            !cid.starts_with("emp_") && !vk.starts_with("fixed") && (rank == 1 || vk != "whole")
        })
        .collect();
    let results =
        run_inline_reductions("stats_red_1d_views", &inputs["arrays"], &cases).expect("run 1d");
    assert_oracle_results(
        "fft_stats::reductions_1d_views",
        KNOWN_RED_1D_VIEWS,
        &results,
    );
}

/// Tests whole-array 2D reductions (`mean`, `var`, `std`, whole and along axes 0 and 1) for
/// `f64` and `f32` arrays of differing aspect ratios and prime dimensions.
#[test]
fn reductions_2d_whole_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("stats_oracle.json").expect("read stats_oracle.json");
    let all = manifest["reduction_cases"]
        .as_array()
        .expect("reduction_cases");
    let cases: Vec<&Value> = all
        .iter()
        .filter(|c| {
            let cid = c["id"].as_str().unwrap_or("");
            let vk = c["view_kind"].as_str().unwrap_or("");
            !cid.starts_with("emp_") && vk == "whole" && c["rank"].as_u64() == Some(2)
        })
        .collect();
    let results =
        run_nd_whole_reductions("stats_red_2d", &inputs["arrays"], &cases).expect("run 2d");
    assert_oracle_results("fft_stats::reductions_2d", KNOWN_RED_2D, &results);
}

/// Tests whole-array 3D reductions (`mean`, `var`, `std`, whole and along axes 0, 1, and 2) for
/// `f64` and `f32` tensors across small and large axis lengths.
#[test]
fn reductions_3d_whole_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("stats_oracle.json").expect("read stats_oracle.json");
    let all = manifest["reduction_cases"]
        .as_array()
        .expect("reduction_cases");
    let cases: Vec<&Value> = all
        .iter()
        .filter(|c| {
            let cid = c["id"].as_str().unwrap_or("");
            let vk = c["view_kind"].as_str().unwrap_or("");
            !cid.starts_with("emp_") && vk == "whole" && c["rank"].as_u64() == Some(3)
        })
        .collect();
    let results =
        run_nd_whole_reductions("stats_red_3d", &inputs["arrays"], &cases).expect("run 3d");
    assert_oracle_results("fft_stats::reductions_3d", KNOWN_RED_3D, &results);
}

/// Tests 1D and 2D `Fixed` array reductions (`mean`, `var`, `std`, whole and along axes 0, 1,
/// and -1) for exact `NumPy` IEEE-754 bit equality.
#[test]
fn reductions_fixed_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("stats_oracle.json").expect("read stats_oracle.json");
    let all = manifest["reduction_cases"]
        .as_array()
        .expect("reduction_cases");
    let cases: Vec<&Value> = all
        .iter()
        .filter(|c| c["view_kind"].as_str().unwrap_or("").starts_with("fixed"))
        .collect();
    let results =
        run_inline_reductions("stats_red_fixed", &inputs["arrays"], &cases).expect("run fixed");
    assert_oracle_results("fft_stats::reductions_fixed", KNOWN_RED_FIXED, &results);
}

/// Tests `mean`, `var`, and `std` along zero-length and non-zero axes of empty multi-dimensional
/// arrays (`(0, 4)`, `(3, 0)`, `(0, 0)`, `(2, 0, 3)`) via an isolated dispatcher binary.
#[test]
fn empty_axis_reductions_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("stats_oracle.json").expect("read stats_oracle.json");
    let arrays = &inputs["arrays"];
    let all_cases = manifest["reduction_cases"]
        .as_array()
        .expect("reduction_cases");
    let cases: Vec<&Value> = all_cases
        .iter()
        .filter(|c| c["id"].as_str().unwrap_or("").starts_with("emp_"))
        .collect();

    let mut program = format!(
        "import sys\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   args = sys.argv\n\
         \x20   tag = args[1].copy()\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n"
    );
    for (idx, case) in cases.iter().enumerate() {
        let cid = case["id"].as_str().expect("id");
        let branch = if idx == 0 { "if" } else { "elif" };
        let _ = writeln!(program, "    {branch} tag == \"{cid}\":");
        emit_reduction_case(&mut program, idx, arrays, case, "        ").expect("emit empty red");
    }
    let dir = package("stats_empty_red", &[("main.byn", &program)]).expect("package");
    fs::copy(
        fixture_dir().join("fft_stats_inputs.bin"),
        dir.join("fft_stats_inputs.bin"),
    )
    .expect("copy bin");
    let (built, exe) = baryon_build(&dir).expect("build stats_empty_red");
    assert!(built.status.success(), "{}", stderr(&built));

    let mut results = Vec::new();
    for case in cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("red.{cid}");
        let outcome = Command::new(&exe)
            .arg(cid)
            .current_dir(&*dir)
            .output()
            .map_err(|e| e.to_string())
            .and_then(|out| {
                if !out.status.success() {
                    return Err(format!(
                        "exited {:?}: {}",
                        out.status.code(),
                        stderr(&out).trim()
                    ));
                }
                let stdout = String::from_utf8_lossy(&out.stdout);
                let map = parse_cases(&stdout);
                let payload = map.get(&full).ok_or_else(|| format!("missing `{full}`"))?;
                verify_reduction(case, payload)
            });
        results.push((full, outcome));
    }
    assert_oracle_results(
        "fft_stats::empty_reductions",
        KNOWN_EMPTY_REDUCTIONS,
        &results,
    );
}
