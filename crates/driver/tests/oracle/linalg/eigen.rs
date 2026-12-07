//! Differential oracle tests for `eigh`, `eigvalsh`, `eig`, and `eigvals` across `f64`,
//! `f32`, and `complex128`.

use super::checks_eigen::{verify_eig, verify_eigh};
use super::{
    BARYON_COMMON_HELPERS, emit_load_2d, fixture_dir, load_manifest, parse_cases, run_baryon,
};
use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::fmt::Write;
use std::fs;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Known mismatches in `eigh_matches_oracle`.
const KNOWN_EIGH: &[KnownMismatch] = &[
    KnownMismatch {
        case: "eigh.f64_scale_huge",
        roadmap: "1.9.755",
        summary: "_diagonalize multiplies next_off*e[l] before dividing, overflowing at 1e200",
    },
    KnownMismatch {
        case: "eigh.f64_scale_tiny",
        roadmap: "1.9.755",
        summary: "_diagonalize multiplies next_off*e[l] before dividing, underflowing at 1e-200",
    },
    KnownMismatch {
        case: "eigh.f32_scale_huge",
        roadmap: "1.9.755",
        summary: "_diagonalize f32 next_off*e[l] overflows to inf/NaN at 1e25",
    },
    KnownMismatch {
        case: "eigh.f32_scale_tiny",
        roadmap: "1.9.755",
        summary: "_diagonalize f32 next_off*e[l] underflows to 0.0 at 1e-25",
    },
    KnownMismatch {
        case: "eigh.c128_scale_huge",
        roadmap: "1.9.755",
        summary: "_reduce_hermitian and _diagonalize overflow at 1e200 giving NaN",
    },
    KnownMismatch {
        case: "eigh.c128_scale_tiny",
        roadmap: "1.9.755",
        summary: "_reduce_hermitian unscaled squares underflow at 1e-200 corrupting eigenvalues",
    },
];

/// Known mismatches in `eig_matches_oracle`.
const KNOWN_EIG: &[KnownMismatch] = &[
    KnownMismatch {
        case: "eig.f64_zero2",
        roadmap: "1.9.756",
        summary: "schur divides 0.0/0.0 on 2x2 zero matrix returning NaN eigenvectors",
    },
    KnownMismatch {
        case: "eig.f64_zero3",
        roadmap: "1.9.756",
        summary: "schur uses strict < when s==0 on 3x3 zero matrix and fails to converge",
    },
    KnownMismatch {
        case: "eig.f64_zero4",
        roadmap: "1.9.756",
        summary: "schur uses strict < when s==0 on 4x4 zero matrix and fails to converge",
    },
    KnownMismatch {
        case: "eig.f32_zero3",
        roadmap: "1.9.756",
        summary: "schur uses strict < when s==0 on f32 3x3 zero matrix and fails to converge",
    },
    KnownMismatch {
        case: "eig.f64_huge_nearmax",
        roadmap: "1.9.757",
        summary: "_balance infinite-loops when row>=f64::MAX/2 and column overshoots to inf",
    },
];

/// Cases in `eig` whose Baryon execution infinite-loops today and must run under an isolated
/// watchdog timeout until fixed.
const EIG_WATCHDOG_CASES: &[&str] = &["f64_huge_nearmax"];

/// Emits Baryon calls for all `eigh` and `eigvalsh` cases in `decompositions.json`.
fn emit_eigh_body(out: &mut String, arrays: &Value, cases: &[Value]) -> Result<(), String> {
    for (idx, case) in cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        let a_expr = emit_load_2d(arrays, case["a"].as_str().ok_or("missing a")?)?;
        let _ = writeln!(
            out,
            "    try:\n\
             \x20       ha_{idx} = {a_expr}\n\
             \x20       hw_{idx}, hv_{idx} = eigh(ha_{idx})\n\
             \x20       hw2_{idx} = eigvalsh(ha_{idx})\n\
             \x20       print(f\"CASE\\teigh.{cid}\\tOK\\t{{hw_{idx}.shape}}\\t\
             {{hex_bytes(hw_{idx}.tobytes())}}\\t{{hv_{idx}.shape}}\\t\
             {{hex_bytes(hv_{idx}.tobytes())}}\\t{{hw2_{idx}.shape}}\\t\
             {{hex_bytes(hw2_{idx}.tobytes())}}\")\n\
             \x20   except LinAlgError as e:\n\
             \x20       print(f\"CASE\\teigh.{cid}\\tERR\\tLinAlgError\\t{{e.message}}\")"
        );
    }
    Ok(())
}

/// Emits Baryon calls for `eig` and `eigvals` cases not listed in [`EIG_WATCHDOG_CASES`].
fn emit_eig_body(out: &mut String, arrays: &Value, cases: &[Value]) -> Result<(), String> {
    for (idx, case) in cases.iter().enumerate() {
        let cid = case["id"].as_str().ok_or("missing id")?;
        if EIG_WATCHDOG_CASES.contains(&cid) {
            continue;
        }
        let a_expr = emit_load_2d(arrays, case["a"].as_str().ok_or("missing a")?)?;
        let _ = writeln!(
            out,
            "    try:\n\
             \x20       ea_{idx} = {a_expr}\n\
             \x20       ew_{idx}, ev_{idx} = eig(ea_{idx})\n\
             \x20       ew2_{idx} = eigvals(ea_{idx})\n\
             \x20       print(f\"CASE\\teig.{cid}\\tOK\\t{{ew_{idx}.shape}}\\t\
             {{hex_bytes(ew_{idx}.tobytes())}}\\t{{ev_{idx}.shape}}\\t\
             {{hex_bytes(ev_{idx}.tobytes())}}\\t{{ew2_{idx}.shape}}\\t\
             {{hex_bytes(ew2_{idx}.tobytes())}}\")\n\
             \x20   except LinAlgError as e:\n\
             \x20       print(f\"CASE\\teig.{cid}\\tERR\\tLinAlgError\\t{{e.message}}\")"
        );
    }
    Ok(())
}

/// Runs one isolated `eig` case under a 2-second watchdog so infinite loops fail cleanly without
/// hanging CI or leaving child processes behind.
fn run_isolated_eig_watchdog(arrays: &Value, case: &Value) -> (String, Result<(), String>) {
    let cid = case["id"].as_str().unwrap_or("unknown");
    let full = format!("eig.{cid}");
    let a_expr = match emit_load_2d(arrays, case["a"].as_str().unwrap_or("")) {
        Ok(expr) => expr,
        Err(err) => return (full, Err(err)),
    };
    let program = format!(
        "from linalg import LinAlgError, eig, eigvals\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError | LinAlgError]:\n\
         \x20   raw = Array.fromfile(\"linalg_inputs.bin\", u8)\n\
         \x20   a = {a_expr}\n\
         \x20   w, v = eig(a)\n\
         \x20   w2 = eigvals(a)\n\
         \x20   print(f\"CASE\\t{full}\\tOK\\t{{w.shape}}\\t{{hex_bytes(w.tobytes())}}\\t\
         {{v.shape}}\\t{{hex_bytes(v.tobytes())}}\\t{{w2.shape}}\\t\
         {{hex_bytes(w2.tobytes())}}\")\n"
    );
    let outcome = (|| -> Result<(), String> {
        let pkg_name = format!("linalg_eig_{cid}");
        let dir = package(&pkg_name, &[("main.byn", &program)]).map_err(|e| e.to_string())?;
        fs::copy(
            fixture_dir().join("linalg_inputs.bin"),
            dir.join("linalg_inputs.bin"),
        )
        .map_err(|e| e.to_string())?;
        let (built, exe) = baryon_build(&dir).map_err(|e| e.to_string())?;
        if !built.status.success() {
            return Err(format!("build failed:\n{}", stderr(&built)));
        }
        let mut child = Command::new(&exe)
            .current_dir(&*dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                let output = child.wait_with_output().map_err(|e| e.to_string())?;
                if !status.success() {
                    return Err(format!("exited {:?}: {}", status.code(), stderr(&output)));
                }
                let stdout = String::from_utf8_lossy(&output.stdout);
                let map = parse_cases(&stdout);
                let payload = map.get(&full).ok_or_else(|| format!("missing `{full}`"))?;
                return verify_eig(arrays, case, payload);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        let _ = child.kill();
        let _ = child.wait();
        Err(format!("`{full}` timed out (>2s): infinite loop in eig"))
    })();
    (full, outcome)
}

/// Tests `eigh` and `eigvalsh` across `f64`, `f32`, and `complex128` including repeated and
/// degenerate eigenvalues, clustered Wilkinson tridiagonal, pure-imaginary Hermitian,
/// lower-triangle-only read, and extreme-scale matrices.
#[test]
fn eigh_matches_oracle() {
    let inputs = load_manifest("solve_lu.json").expect("read solve_lu.json");
    let decomp = load_manifest("decompositions.json").expect("read decompositions.json");
    let arrays = &inputs["arrays"];
    let eigh_cases = decomp["eigh"].as_array().expect("eigh array");

    let mut program = format!(
        "from linalg import LinAlgError, eigh, eigvalsh\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"linalg_inputs.bin\", u8)\n"
    );
    emit_eigh_body(&mut program, arrays, eigh_cases).expect("emit eigh");

    let (stdout, _scratch) =
        run_baryon("linalg_eigh", &program, &["linalg_inputs.bin"]).expect("run linalg_eigh");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in eigh_cases {
        let cid = case["id"].as_str().expect("id");
        let full = format!("eigh.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_eigh(arrays, case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("linalg::eigh", KNOWN_EIGH, &results);
}

/// Tests `eig` and `eigvals` across `f64` and `f32` (`complex64`) including complex conjugate
/// pairs, defective Jordan blocks, zero matrices of size 0..4, permutations, skew-symmetric,
/// orthogonal, Wilkinson companion, extreme balancing, Hilbert, and Vandermonde matrices.
#[test]
fn eig_matches_oracle() {
    let inputs = load_manifest("solve_lu.json").expect("read solve_lu.json");
    let decomp = load_manifest("decompositions.json").expect("read decompositions.json");
    let arrays = &inputs["arrays"];
    let eig_cases = decomp["eig"].as_array().expect("eig array");

    let mut program = format!(
        "from linalg import LinAlgError, eig, eigvals\n\
         {BARYON_COMMON_HELPERS}\n\n\
         def main() -> Raises[None, OSError]:\n\
         \x20   raw = Array.fromfile(\"linalg_inputs.bin\", u8)\n"
    );
    emit_eig_body(&mut program, arrays, eig_cases).expect("emit eig");

    let (stdout, _scratch) =
        run_baryon("linalg_eig", &program, &["linalg_inputs.bin"]).expect("run linalg_eig");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in eig_cases {
        let cid = case["id"].as_str().expect("id");
        if EIG_WATCHDOG_CASES.contains(&cid) {
            results.push(run_isolated_eig_watchdog(arrays, case));
            continue;
        }
        let full = format!("eig.{cid}");
        let outcome = map
            .get(&full)
            .ok_or_else(|| format!("missing `{full}`"))
            .and_then(|p| verify_eig(arrays, case, p));
        results.push((full, outcome));
    }
    assert_oracle_results("linalg::eig", KNOWN_EIG, &results);
}
