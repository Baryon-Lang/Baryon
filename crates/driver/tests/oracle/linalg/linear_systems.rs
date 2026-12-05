//! Differential oracle tests for `solve`, `lu_factor`, `lu_solve`, `det`, `inv`, and
//! `cholesky` across `f64`, `f32`, and `complex128`.

use super::checks::{verify_cholesky, verify_det, verify_inv, verify_lu, verify_solve};
use super::{
    BARYON_COMMON_HELPERS, emit_load_1d, emit_load_2d, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::fmt::Write;

/// Known mismatches in `solve_and_lu_match_oracle`.
const KNOWN_SOLVE_LU: &[KnownMismatch] = &[];

/// Known mismatches in `det_inv_and_cholesky_match_oracle`.
const KNOWN_DET_INV_CHOL: &[KnownMismatch] = &[
    KnownMismatch {
        case: "det.f64_balanced_overflow",
        roadmap: "1.9.750",
        summary: "sequential lu[k, k] product overflows intermediate to inf instead of 1.0",
    },
    KnownMismatch {
        case: "det.f64_balanced_underflow",
        roadmap: "1.9.750",
        summary: "sequential lu[k, k] product underflows intermediate to 0.0 instead of 1.0",
    },
    KnownMismatch {
        case: "det.f32_balanced_overflow",
        roadmap: "1.9.750",
        summary: "sequential f32 lu[k, k] product overflows intermediate to inf instead of 1.0",
    },
    KnownMismatch {
        case: "det.f32_balanced_underflow",
        roadmap: "1.9.750",
        summary: "sequential f32 lu[k, k] product underflows intermediate to 0.0 instead of 1.0",
    },
    KnownMismatch {
        case: "det.c128_balanced_overflow",
        roadmap: "1.9.750",
        summary: "sequential complex128 lu[k, k] product yields NaN+NaNj via inf*0",
    },
    KnownMismatch {
        case: "det.c128_balanced_underflow",
        roadmap: "1.9.750",
        summary: "sequential complex128 lu[k, k] product underflows to 0j instead of 1+0j",
    },
];

/// Emits Baryon calls for all `solve` cases in `manifest`.
fn emit_solve_body(out: &mut String, arrays: &Value, cases: &[Value]) -> Result<(), String> {
    for (idx, case) in cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let a_expr = emit_load_2d(arrays, case["a"].as_str().ok_or("missing a")?)?;
        let b_name = case["b"].as_str().ok_or("missing b")?;
        let b_rank = case["b_rank"].as_u64().ok_or("missing b_rank")?;
        let b_expr = if b_rank == 1 {
            emit_load_1d(arrays, b_name)?
        } else {
            emit_load_2d(arrays, b_name)?
        };
        let _ = writeln!(
            out,
            "    try:\n\
             \x20       sa_{idx} = {a_expr}\n\
             \x20       sb_{idx} = {b_expr}\n\
             \x20       sx_{idx} = solve(sa_{idx}, sb_{idx})\n\
             \x20       print(f\"CASE\\tsolve.{cid}\\tOK\\t{{sx_{idx}.shape}}\\t\
             {{hex_bytes(sx_{idx}.tobytes())}}\")\n\
             \x20   except LinAlgError as e:\n\
             \x20       print(f\"CASE\\tsolve.{cid}\\tERR\\tLinAlgError\\t{{e.message}}\")"
        );
    }
    Ok(())
}

/// Emits Baryon calls for all `lu_factor` and `lu_solve` cases in `manifest`.
fn emit_lu_body(out: &mut String, arrays: &Value, cases: &[Value]) -> Result<(), String> {
    for (idx, case) in cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let a_expr = emit_load_2d(arrays, case["a"].as_str().ok_or("missing a")?)?;
        let b1_expr = emit_load_1d(arrays, case["b1"].as_str().ok_or("missing b1")?)?;
        let b2_expr = emit_load_2d(arrays, case["b2"].as_str().ok_or("missing b2")?)?;
        let _ = writeln!(
            out,
            "    try:\n\
             \x20       la_{idx} = {a_expr}\n\
             \x20       lb1_{idx} = {b1_expr}\n\
             \x20       lb2_{idx} = {b2_expr}\n\
             \x20       lu_{idx}, piv_{idx} = lu_factor(la_{idx})\n\
             \x20       lx1_{idx} = lu_solve(lu_{idx}, piv_{idx}, lb1_{idx})\n\
             \x20       lx2_{idx} = lu_solve(lu_{idx}, piv_{idx}, lb2_{idx})\n\
             \x20       print(f\"CASE\\tlu.{cid}\\tOK\\t{{lu_{idx}.shape}}\\t\
             {{hex_bytes(lu_{idx}.tobytes())}}\\t{{piv_{idx}.shape}}\\t\
             {{hex_bytes(piv_{idx}.tobytes())}}\\t{{lx1_{idx}.shape}}\\t\
             {{hex_bytes(lx1_{idx}.tobytes())}}\\t{{lx2_{idx}.shape}}\\t\
             {{hex_bytes(lx2_{idx}.tobytes())}}\")\n\
             \x20   except LinAlgError as e:\n\
             \x20       print(f\"CASE\\tlu.{cid}\\tERR\\tLinAlgError\\t{{e.message}}\")"
        );
    }
    Ok(())
}

/// Emits Baryon calls for `det`, `inv`, and `cholesky` cases in `manifest`.
fn emit_det_inv_chol_body(
    out: &mut String,
    arrays: &Value,
    det_cases: &[Value],
    inv_cases: &[Value],
    chol_cases: &[Value],
) -> Result<(), String> {
    for (idx, case) in det_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let a_expr = emit_load_2d(arrays, case["a"].as_str().ok_or("missing a")?)?;
        let _ = writeln!(
            out,
            "    da_{idx} = {a_expr}\n\
             \x20   dd_{idx} = Array([det(da_{idx})])\n\
             \x20   print(f\"CASE\\tdet.{cid}\\tOK\\t{{hex_bytes(dd_{idx}.tobytes())}}\")"
        );
    }
    for (idx, case) in inv_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let a_expr = emit_load_2d(arrays, case["a"].as_str().ok_or("missing a")?)?;
        let _ = writeln!(
            out,
            "    try:\n\
             \x20       ia_{idx} = {a_expr}\n\
             \x20       iv_{idx} = inv(ia_{idx})\n\
             \x20       print(f\"CASE\\tinv.{cid}\\tOK\\t{{iv_{idx}.shape}}\\t\
             {{hex_bytes(iv_{idx}.tobytes())}}\")\n\
             \x20   except LinAlgError as e:\n\
             \x20       print(f\"CASE\\tinv.{cid}\\tERR\\tLinAlgError\\t{{e.message}}\")"
        );
    }
    for (idx, case) in chol_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let a_expr = emit_load_2d(arrays, case["a"].as_str().ok_or("missing a")?)?;
        let _ = writeln!(
            out,
            "    try:\n\
             \x20       ca_{idx} = {a_expr}\n\
             \x20       cl_{idx} = cholesky(ca_{idx})\n\
             \x20       print(f\"CASE\\tchol.{cid}\\tOK\\t{{cl_{idx}.shape}}\\t\
             {{hex_bytes(cl_{idx}.tobytes())}}\")\n\
             \x20   except LinAlgError as e:\n\
             \x20       print(f\"CASE\\tchol.{cid}\\tERR\\tLinAlgError\\t{{e.message}}\")"
        );
    }
    Ok(())
}

/// Tests `solve`, `lu_factor`, and `lu_solve` across `f64`, `f32`, and `complex128` for 1D and
/// multi-RHS 2D systems, pivoting edge cases, empty matrices, and ill-conditioned Hilbert and
/// Vandermonde systems.
#[test]
fn solve_and_lu_match_oracle() {
    let manifest = load_manifest("solve_lu.json").expect("read solve_lu.json");
    let arrays = &manifest["arrays"];
    let solve_cases = manifest["solve"].as_array().expect("solve array");
    let lu_cases = manifest["lu"].as_array().expect("lu array");

    let mut program = format!(
        "from linalg import LinAlgError, lu_factor, lu_solve, solve\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"linalg_inputs.bin\", u8)\n"
    );
    emit_solve_body(&mut program, arrays, solve_cases).expect("emit solve");
    emit_lu_body(&mut program, arrays, lu_cases).expect("emit lu");

    let (stdout, _scratch) = run_baryon("linalg_solve_lu", &program, &["linalg_inputs.bin"])
        .expect("run linalg_solve_lu");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in solve_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("solve.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_solve(arrays, case, p));
        results.push((full, outcome));
    }
    for case in lu_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("lu.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_lu(arrays, case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("linalg::solve_lu", KNOWN_SOLVE_LU, &results);
}

/// Tests `det`, `inv`, and `cholesky` across `f64`, `f32`, and `complex128` for permutation
/// parity, overflow/underflow boundaries, empty/singular matrices, lower-triangle-only Cholesky,
/// and ill-conditioned systems.
#[test]
fn det_inv_and_cholesky_match_oracle() {
    let manifest = load_manifest("solve_lu.json").expect("read solve_lu.json");
    let arrays = &manifest["arrays"];
    let det_cases = manifest["det"].as_array().expect("det array");
    let inv_cases = manifest["inv"].as_array().expect("inv array");
    let chol_cases = manifest["cholesky"].as_array().expect("cholesky array");

    let mut program = format!(
        "from linalg import LinAlgError, cholesky, det, inv\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"linalg_inputs.bin\", u8)\n"
    );
    emit_det_inv_chol_body(&mut program, arrays, det_cases, inv_cases, chol_cases)
        .expect("emit det_inv_chol");

    let (stdout, _scratch) = run_baryon("linalg_det_inv_chol", &program, &["linalg_inputs.bin"])
        .expect("run linalg_det_inv_chol");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in det_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("det.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_det(case, p));
        results.push((full, outcome));
    }
    for case in inv_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("inv.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_inv(arrays, case, p));
        results.push((full, outcome));
    }
    for case in chol_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("chol.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_cholesky(arrays, case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("linalg::det_inv_chol", KNOWN_DET_INV_CHOL, &results);
}
