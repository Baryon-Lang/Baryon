//! Differential oracle tests for `qr`, `svd`, and `svdvals` across rectangular, square,
//! empty, rank-deficient, and extreme-scale matrices.

use super::checks_decomp::{verify_qr, verify_svd};
use super::{
    BARYON_COMMON_HELPERS, emit_load_2d, fixture_dir, load_manifest, parse_cases, run_baryon,
};
use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::fmt::Write;
use std::fs;
use std::process::Command;

/// Known mismatches in `qr_matches_oracle`.
const KNOWN_QR: &[KnownMismatch] = &[
    KnownMismatch {
        case: "qr.f64_scale_tiny",
        roadmap: "1.9.751",
        summary: "unscaled norm-squared underflows to 0.0 and skips Householder reflection",
    },
    KnownMismatch {
        case: "qr.f64_scale_huge",
        roadmap: "1.9.751",
        summary: "unscaled norm-squared overflows to inf and yields NaN Q/R factors",
    },
    KnownMismatch {
        case: "qr.f32_scale_tiny",
        roadmap: "1.9.751",
        summary: "unscaled f32 norm-squared underflows to 0.0 and skips reflection",
    },
    KnownMismatch {
        case: "qr.f32_scale_huge",
        roadmap: "1.9.751",
        summary: "unscaled f32 norm-squared overflows to inf and yields NaN Q/R factors",
    },
    KnownMismatch {
        case: "qr.c128_scale_tiny",
        roadmap: "1.9.751",
        summary: "complex_qr unscaled norm-squared underflows and skips reflection",
    },
    KnownMismatch {
        case: "qr.c128_scale_huge",
        roadmap: "1.9.751",
        summary: "complex_qr unscaled norm-squared overflows to inf and yields NaN",
    },
];

/// Known mismatches in `svd_matches_oracle`.
const KNOWN_SVD: &[KnownMismatch] = &[
    KnownMismatch {
        case: "svd.f64_0x0_full",
        roadmap: "1.9.752",
        summary: "_jacobi_sweeps indexes work[0, 0] on (0, 0) matrix and panics",
    },
    KnownMismatch {
        case: "svd.f64_0x3_full",
        roadmap: "1.9.752",
        summary: "_jacobi_sweeps indexes work[0, 0] on (0, 3) matrix and panics",
    },
    KnownMismatch {
        case: "svd.f64_3x0_full",
        roadmap: "1.9.752",
        summary: "_jacobi_sweeps indexes work[0, 0] on (3, 0) matrix and panics",
    },
    KnownMismatch {
        case: "svd.f32_0x0",
        roadmap: "1.9.752",
        summary: "_jacobi_sweeps indexes work[0, 0] on f32 (0, 0) matrix and panics",
    },
    KnownMismatch {
        case: "svd.f64_null_ones5x4_full",
        roadmap: "1.9.753",
        summary: "_completed rejects basis vectors with residual <= 0.5 leaving zero U column",
    },
    KnownMismatch {
        case: "svd.f64_scale_huge",
        roadmap: "1.9.754",
        summary: "unscaled Jacobi alpha*beta overflows at 1e155 and yields NaN",
    },
    KnownMismatch {
        case: "svd.f64_scale_tiny",
        roadmap: "1.9.754",
        summary: "unscaled Jacobi dot products underflow into subnormals losing 8 digits",
    },
    KnownMismatch {
        case: "svd.f32_scale_huge",
        roadmap: "1.9.754",
        summary: "unscaled f32 alpha*beta overflows at 1e10 skipping Jacobi rotations",
    },
    KnownMismatch {
        case: "svd.f32_scale_tiny",
        roadmap: "1.9.754",
        summary: "unscaled f32 dot products underflow to 0.0 returning zero singular values",
    },
];

/// Emits Baryon calls for all `qr` cases in `decompositions.json`.
fn emit_qr_body(out: &mut String, arrays: &Value, cases: &[Value]) -> Result<(), String> {
    for (idx, case) in cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let a_expr = emit_load_2d(arrays, case["a"].as_str().ok_or("missing a")?)?;
        let _ = writeln!(
            out,
            "    qa_{idx} = {a_expr}\n\
             \x20   qq_{idx}, qr_{idx} = qr(qa_{idx})\n\
             \x20   print(f\"CASE\\tqr.{cid}\\tOK\\t{{qq_{idx}.shape}}\\t\
             {{hex_bytes(qq_{idx}.tobytes())}}\\t{{qr_{idx}.shape}}\\t\
             {{hex_bytes(qr_{idx}.tobytes())}}\")"
        );
    }
    Ok(())
}

/// Returns true if the input matrix for `case` has any zero-length dimension.
fn is_empty_matrix(arrays: &Value, case: &Value) -> bool {
    let a_name = case["a"].as_str().unwrap_or("");
    let shape = &arrays[a_name]["shape"];
    shape[0].as_u64().unwrap_or(0) == 0 || shape[1].as_u64().unwrap_or(0) == 0
}

/// Emits Baryon calls for non-empty `svd` and `svdvals` cases.
fn emit_svd_body(out: &mut String, arrays: &Value, cases: &[Value]) -> Result<(), String> {
    for (idx, case) in cases.iter().enumerate() {
        if is_empty_matrix(arrays, case) {
            continue;
        }
        let cid = case["id"].as_str().ok_or("missing id")?;
        let a_name = case["a"].as_str().ok_or("missing a")?;
        let full = case["full_matrices"]
            .as_bool()
            .ok_or("missing full_matrices")?;
        let full_lit = if full { "True" } else { "False" };
        let a_expr = emit_load_2d(arrays, a_name)?;
        let _ = writeln!(
            out,
            "    try:\n\
             \x20       sa_{idx} = {a_expr}\n\
             \x20       su_{idx}, ss_{idx}, svh_{idx} = svd(sa_{idx}, {full_lit})\n\
             \x20       ssv_{idx} = svdvals(sa_{idx})\n\
             \x20       print(f\"CASE\\tsvd.{cid}\\tOK\\t{{su_{idx}.shape}}\\t\
             {{hex_bytes(su_{idx}.tobytes())}}\\t{{ss_{idx}.shape}}\\t\
             {{hex_bytes(ss_{idx}.tobytes())}}\\t{{svh_{idx}.shape}}\\t\
             {{hex_bytes(svh_{idx}.tobytes())}}\\t{{ssv_{idx}.shape}}\\t\
             {{hex_bytes(ssv_{idx}.tobytes())}}\")\n\
             \x20   except LinAlgError as e:\n\
             \x20       print(f\"CASE\\tsvd.{cid}\\tERR\\tLinAlgError\\t{{e.message}}\")"
        );
    }
    Ok(())
}

/// Compiles one dispatcher program for empty-matrix `svd` cases (`sys.argv[1]`) and runs each
/// empty case in its own subprocess so panics isolate cleanly in a single build.
fn run_empty_svd_cases(
    results: &mut Vec<(String, Result<(), String>)>,
    arrays: &Value,
    empty_cases: &[&Value],
) -> Result<(), String> {
    let mut program = format!(
        "import sys\n\
         from linalg import LinAlgError, svd, svdvals\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError | LinAlgError]:\n\
         \x20   args = sys.argv\n\
         \x20   tag = args[1].copy()\n\
         \x20   raw = Array.fromfile(\"linalg_inputs.bin\", u8)\n"
    );
    for (idx, case) in empty_cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing empty svd case id")?;
        let a_expr = emit_load_2d(arrays, case["a"].as_str().unwrap_or(""))?;
        let full_lit = if case["full_matrices"].as_bool().unwrap_or(true) {
            "True"
        } else {
            "False"
        };
        let branch = if idx == 0 { "if" } else { "elif" };
        let _ = writeln!(
            program,
            "    {branch} tag == \"{cid}\":\n\
             \x20       ea_{idx} = {a_expr}\n\
             \x20       eu_{idx}, es_{idx}, evh_{idx} = svd(ea_{idx}, {full_lit})\n\
             \x20       esv_{idx} = svdvals(ea_{idx})\n\
             \x20       print(f\"CASE\\tsvd.{cid}\\tOK\\t{{eu_{idx}.shape}}\\t\
             {{hex_bytes(eu_{idx}.tobytes())}}\\t{{es_{idx}.shape}}\\t\
             {{hex_bytes(es_{idx}.tobytes())}}\\t{{evh_{idx}.shape}}\\t\
             {{hex_bytes(evh_{idx}.tobytes())}}\\t{{esv_{idx}.shape}}\\t\
             {{hex_bytes(esv_{idx}.tobytes())}}\")"
        );
    }
    let dir = package("linalg_svd_empty", &[("main.byn", &program)]).map_err(|e| e.to_string())?;
    fs::copy(
        fixture_dir().join("linalg_inputs.bin"),
        dir.join("linalg_inputs.bin"),
    )
    .map_err(|e| e.to_string())?;
    let (built, exe) = baryon_build(&dir).map_err(|e| e.to_string())?;
    if !built.status.success() {
        return Err(stderr(&built));
    }

    for case in empty_cases {
        let cid = case["id"].as_str().ok_or("missing empty svd case id")?;
        let full = format!("svd.{cid}");
        let outcome = Command::new(&exe)
            .arg(cid)
            .current_dir(&*dir)
            .output()
            .map_err(|e| e.to_string())
            .and_then(|out| {
                if !out.status.success() {
                    return Err(format!("exited {:?}: {}", out.status.code(), stderr(&out)));
                }
                let stdout = String::from_utf8_lossy(&out.stdout);
                let map = parse_cases(&stdout);
                let payload = map.get(&full).ok_or_else(|| format!("missing `{full}`"))?;
                verify_svd(arrays, case, payload)
            });
        results.push((full, outcome));
    }
    Ok(())
}

/// Tests `qr` across `f64`, `f32`, and `complex128` for square, tall, wide, empty, `1x1`,
/// rank-deficient, upper-triangular, Hilbert, and extreme-scale matrices.
#[test]
fn qr_matches_oracle() {
    let inputs = load_manifest("solve_lu.json").expect("read solve_lu.json");
    let decomp = load_manifest("decompositions.json").expect("read decompositions.json");
    let arrays = &inputs["arrays"];
    let qr_cases = decomp["qr"].as_array().expect("qr array");

    let mut program = format!(
        "from linalg import qr\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"linalg_inputs.bin\", u8)\n"
    );
    emit_qr_body(&mut program, arrays, qr_cases).expect("emit qr");

    let (stdout, _scratch) =
        run_baryon("linalg_qr", &program, &["linalg_inputs.bin"]).expect("run linalg_qr");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in qr_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("qr.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_qr(arrays, case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("linalg::qr", KNOWN_QR, &results);
}

/// Tests `svd` and `svdvals` across `f64` and `f32` for `full_matrices` both ways, rectangular,
/// empty, `1x1`, zero, rank-deficient, orthogonal, repeated, graded, Hilbert, and extreme-scale
/// matrices.
#[test]
fn svd_matches_oracle() {
    let inputs = load_manifest("solve_lu.json").expect("read solve_lu.json");
    let decomp = load_manifest("decompositions.json").expect("read decompositions.json");
    let arrays = &inputs["arrays"];
    let svd_cases = decomp["svd"].as_array().expect("svd array");

    let mut program = format!(
        "from linalg import LinAlgError, svd, svdvals\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"linalg_inputs.bin\", u8)\n"
    );
    emit_svd_body(&mut program, arrays, svd_cases).expect("emit svd");

    let (stdout, _scratch) =
        run_baryon("linalg_svd", &program, &["linalg_inputs.bin"]).expect("run linalg_svd");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    let mut empty_cases = Vec::new();
    for case in svd_cases {
        if is_empty_matrix(arrays, case) {
            empty_cases.push(case);
            continue;
        }
        let cid = case["id"].as_str().expect("id");
        let full = format!("svd.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_svd(arrays, case, p));
        results.push((full, outcome));
    }
    if !empty_cases.is_empty() {
        run_empty_svd_cases(&mut results, arrays, &empty_cases).expect("run empty svd");
    }
    assert_oracle_results("linalg::svd", KNOWN_SVD, &results);
}
