//! Differential oracle tests for Baryon's `stats` module (`median`, `quantile`, `percentile`,
//! `average`, `histogram`, `cov`, `corrcoef`) against `NumPy` and 50-digit `mpmath`.

use super::checks_stats::{verify_cov_corr, verify_histogram, verify_scalar_f64};
use super::{
    BARYON_COMMON_HELPERS, emit_load_nd, fixture_dir, load_manifest, parse_cases, run_baryon,
};
use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::fmt::Write;
use std::fs;
use std::process::Command;

/// Known mismatches in `stats_scalar_and_cov_match_oracle`.
const KNOWN_STATS: &[KnownMismatch] = &[KnownMismatch {
    case: "med.neg_zeros_even",
    roadmap: "1.9.852",
    summary: "stats.median preserves -0.0 where NumPy median reduces through mean to +0.0",
}];

/// Known mismatches in `histogram_matches_oracle`.
const KNOWN_HISTOGRAM: &[KnownMismatch] = &[];

/// Applies a Baryon slice expression for `view_kind` to variable `var`.
///
/// # Errors
///
/// Returns an error if `view_kind` is unrecognized.
fn apply_view_expr(var: &str, view_kind: &str) -> Result<String, String> {
    match view_kind {
        "whole" => Ok(var.to_owned()),
        "rev" => Ok(format!("{var}[::-1]")),
        "stride3" => Ok(format!("{var}[1::3]")),
        "col1" => Ok(format!("{var}[:, 1]")),
        other => Err(format!("unsupported stats view_kind `{other}`")),
    }
}

/// Appends chunked `average`, `cov`, and `corrcoef` Baryon functions and call sites.
///
/// # Errors
///
/// Returns an error if fixture metadata is malformed.
fn emit_avg_cov_batches(
    arrays: &Value,
    manifest: &Value,
    chunks: &mut String,
    calls: &mut String,
    fn_id: &mut usize,
) -> Result<(), String> {
    let avg_cases = manifest["average_cases"]
        .as_array()
        .ok_or("average_cases")?;
    for batch in avg_cases.chunks(24) {
        let _ = writeln!(chunks, "def run_s_{fn_id}(raw: Array[u8, 1]):");
        for (idx, case) in batch.iter().enumerate() {
            let cid = case["id"].as_str().ok_or("missing id")?;
            let load_a = emit_load_nd(arrays, case["a"].as_str().ok_or("missing a")?)?;
            let load_w = emit_load_nd(arrays, case["w"].as_str().ok_or("missing w")?)?;
            let vk = case["view_kind"].as_str().ok_or("view_kind")?;
            let va = apply_view_expr(&format!("aa_{idx}"), vk)?;
            let vw = apply_view_expr(&format!("aw_{idx}"), vk)?;
            let _ = writeln!(
                chunks,
                "    aa_{idx} = {load_a}\n\
                 \x20   aw_{idx} = {load_w}\n\
                 \x20   av_{idx} = Array([average({va}, {vw})])\n\
                 \x20   print(f\"CASE\\tavg.{cid}\\tOK\\t{{hex_bytes(av_{idx}.tobytes())}}\")"
            );
        }
        let _ = writeln!(chunks);
        let _ = writeln!(calls, "    run_s_{fn_id}(raw)");
        *fn_id += 1;
    }

    let cov_cases = manifest["cov_cases"].as_array().ok_or("cov_cases")?;
    for batch in cov_cases.chunks(20) {
        let _ = writeln!(chunks, "def run_s_{fn_id}(raw: Array[u8, 1]):");
        for (idx, case) in batch.iter().enumerate() {
            let cid = case["id"].as_str().ok_or("missing id")?;
            let load_x = emit_load_nd(arrays, case["x"].as_str().ok_or("missing x")?)?;
            let load_y = emit_load_nd(arrays, case["y"].as_str().ok_or("missing y")?)?;
            let vk = case["view_kind"].as_str().ok_or("view_kind")?;
            let vx = apply_view_expr(&format!("cx_{idx}"), vk)?;
            let vy = apply_view_expr(&format!("cy_{idx}"), vk)?;
            let _ = writeln!(
                chunks,
                "    cx_{idx} = {load_x}\n\
                 \x20   cy_{idx} = {load_y}\n\
                 \x20   cc_{idx} = cov({vx}, {vy})\n\
                 \x20   cr_{idx} = corrcoef({vx}, {vy})\n\
                 \x20   print(f\"CASE\\tcov.{cid}\\tOK\\t{{cc_{idx}.shape}}\\t\
                 {{hex_bytes(cc_{idx}.tobytes())}}\\t{{cr_{idx}.shape}}\\t\
                 {{hex_bytes(cr_{idx}.tobytes())}}\")"
            );
        }
        let _ = writeln!(chunks);
        let _ = writeln!(calls, "    run_s_{fn_id}(raw)");
        *fn_id += 1;
    }
    Ok(())
}

/// Emits chunked Baryon helper functions (~24 cases each) so `clang` compiles fast.
///
/// # Errors
///
/// Returns an error if fixture metadata is malformed.
fn emit_stats_program(arrays: &Value, manifest: &Value) -> Result<String, String> {
    let mut chunks = String::new();
    let mut calls = String::new();
    let mut fn_id = 0_usize;

    let med_cases = manifest["median_cases"].as_array().ok_or("median_cases")?;
    for batch in med_cases.chunks(24) {
        let _ = writeln!(chunks, "def run_s_{fn_id}(raw: Array[u8, 1]):");
        for (idx, case) in batch.iter().enumerate() {
            let cid = case["id"].as_str().ok_or("missing id")?;
            let load = emit_load_nd(arrays, case["a"].as_str().ok_or("missing a")?)?;
            let vk = case["view_kind"].as_str().ok_or("view_kind")?;
            let view = apply_view_expr(&format!("ma_{idx}"), vk)?;
            let _ = writeln!(
                chunks,
                "    ma_{idx} = {load}\n\
                 \x20   mv_{idx} = Array([median({view})])\n\
                 \x20   print(f\"CASE\\tmed.{cid}\\tOK\\t{{hex_bytes(mv_{idx}.tobytes())}}\")"
            );
        }
        let _ = writeln!(chunks);
        let _ = writeln!(calls, "    run_s_{fn_id}(raw)");
        fn_id += 1;
    }

    let q_cases = manifest["quantile_cases"]
        .as_array()
        .ok_or("quantile_cases")?;
    for batch in q_cases.chunks(24) {
        let _ = writeln!(chunks, "def run_s_{fn_id}(raw: Array[u8, 1]):");
        for (idx, case) in batch.iter().enumerate() {
            let cid = case["id"].as_str().ok_or("missing id")?;
            let load = emit_load_nd(arrays, case["a"].as_str().ok_or("missing a")?)?;
            let vk = case["view_kind"].as_str().ok_or("view_kind")?;
            let view = apply_view_expr(&format!("qa_{idx}"), vk)?;
            let q_lit = case["q_lit"].as_str().ok_or("missing q_lit")?;
            let fn_name = if case["is_percentile"].as_bool().unwrap_or(false) {
                "percentile"
            } else {
                "quantile"
            };
            let _ = writeln!(
                chunks,
                "    qa_{idx} = {load}\n\
                 \x20   qv_{idx} = Array([{fn_name}({view}, {q_lit})])\n\
                 \x20   print(f\"CASE\\tquant.{cid}\\tOK\\t{{hex_bytes(qv_{idx}.tobytes())}}\")"
            );
        }
        let _ = writeln!(chunks);
        let _ = writeln!(calls, "    run_s_{fn_id}(raw)");
        fn_id += 1;
    }

    emit_avg_cov_batches(arrays, manifest, &mut chunks, &mut calls, &mut fn_id)?;

    Ok(format!(
        "from stats import average, corrcoef, cov, median, percentile, quantile\n\
         {BARYON_COMMON_HELPERS}\n\n\
         {chunks}\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n\
         {calls}"
    ))
}

/// Tests `median`, `quantile`, `percentile`, `average`, `cov`, and `corrcoef` for exact `NumPy`
/// IEEE-754 bit equality (where guaranteed) and `mpmath` 50-digit accuracy on cancellation,
/// extreme scales, NaNs, infinities, ties, signed zeros, empty/short arrays, and strided views.
#[test]
fn stats_scalar_and_cov_match_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("stats_oracle.json").expect("read stats_oracle.json");
    let program = emit_stats_program(&inputs["arrays"], &manifest).expect("emit stats");

    let (stdout, _scratch) =
        run_baryon("stats_scalar_cov", &program, &["fft_stats_inputs.bin"]).expect("run stats");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in manifest["median_cases"].as_array().expect("median_cases") {
        let cid = case["id"].as_str().expect("id");
        let full = format!("med.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_scalar_f64(case, p, &full));
        results.push((full, outcome));
    }
    for case in manifest["quantile_cases"]
        .as_array()
        .expect("quantile_cases")
    {
        let cid = case["id"].as_str().expect("id");
        let full = format!("quant.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_scalar_f64(case, p, &full));
        results.push((full, outcome));
    }
    for case in manifest["average_cases"].as_array().expect("average_cases") {
        let cid = case["id"].as_str().expect("id");
        let full = format!("avg.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_scalar_f64(case, p, &full));
        results.push((full, outcome));
    }
    for case in manifest["cov_cases"].as_array().expect("cov_cases") {
        let cid = case["id"].as_str().expect("id");
        let full = format!("cov.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_cov_corr(case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("fft_stats::stats", KNOWN_STATS, &results);
}

/// Tests `histogram(a, bins)` via an isolated dispatcher binary for exact `NumPy` count and edge
/// bit equality across bin counts, exact bin-edge hits, 1-ULP neighbors, empty/constant inputs,
/// subnormals, extreme ranges, and strided views.
#[test]
fn histogram_matches_oracle() {
    let inputs = load_manifest("inputs.json").expect("read inputs.json");
    let manifest = load_manifest("stats_oracle.json").expect("read stats_oracle.json");
    let arrays = &inputs["arrays"];
    let hist_cases = manifest["histogram_cases"]
        .as_array()
        .expect("histogram_cases");

    let mut program = format!(
        "import sys\n\
         from stats import histogram\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   args = sys.argv\n\
         \x20   tag = args[1].copy()\n\
         \x20   raw = Array.fromfile(\"fft_stats_inputs.bin\", u8)\n"
    );
    for (idx, case) in hist_cases.iter().enumerate() {
        let cid = case["id"].as_str().expect("id");
        let load = emit_load_nd(arrays, case["a"].as_str().expect("a")).expect("load");
        let vk = case["view_kind"].as_str().expect("view_kind");
        let view = apply_view_expr(&format!("ha_{idx}"), vk).expect("view");
        let bins = case["bins"].as_u64().expect("bins");
        let branch = if idx == 0 { "if" } else { "elif" };
        let _ = writeln!(
            program,
            "    {branch} tag == \"{cid}\":\n\
             \x20       ha_{idx} = {load}\n\
             \x20       hc_{idx}, he_{idx} = histogram({view}, {bins})\n\
             \x20       print(f\"CASE\\thist.{cid}\\tOK\\t{{hc_{idx}.shape}}\\t\
             {{hex_bytes(hc_{idx}.tobytes())}}\\t{{he_{idx}.shape}}\\t\
             {{hex_bytes(he_{idx}.tobytes())}}\")"
        );
    }
    let dir = package("stats_histogram", &[("main.byn", &program)]).expect("package");
    fs::copy(
        fixture_dir().join("fft_stats_inputs.bin"),
        dir.join("fft_stats_inputs.bin"),
    )
    .expect("copy bin");
    let (built, exe) = baryon_build(&dir).expect("build stats_histogram");
    assert!(built.status.success(), "{}", stderr(&built));

    let mut results = Vec::new();
    for case in hist_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("hist.{cid}");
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
                verify_histogram(case, payload)
            });
        results.push((full, outcome));
    }
    assert_oracle_results("fft_stats::histogram", KNOWN_HISTOGRAM, &results);
}
