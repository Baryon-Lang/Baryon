//! Differential oracle tests for `LinAlgError` cases (singular matrices, non-SPD/non-Hermitian
//! Cholesky, `inf`/`NaN` inputs) and documented shape-mismatch panic invariants.

use super::{BARYON_COMMON_HELPERS, emit_load_2d, load_manifest, parse_cases, run_baryon};
use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::process::Command;

/// Known mismatches in `linalg_errors_match_oracle`.
const KNOWN_ERRORS: &[KnownMismatch] = &[KnownMismatch {
    case: "svd.f64_inf",
    roadmap: "1.9.754",
    summary: "svd skips rotations when inf<=inf instead of raising LinAlgError",
}];

/// Known mismatches in `shape_mismatches_panic`.
const KNOWN_PANICS: &[KnownMismatch] = &[KnownMismatch {
    case: "lu_solve_2d_nonsquare_empty_rhs",
    roadmap: "1.9.758",
    summary: "_lu_solve_matrix skips lu squareness and piv length checks when b has 0 cols",
}];

/// Verifies a `CASE\t<id>\t...` entry matched `ERR\tLinAlgError\t<expected_msg>`.
fn check_linalg_err(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &std::collections::BTreeMap<String, String>,
    case: &str,
    expected_msg: &str,
) {
    let expected = format!("ERR\tLinAlgError\t{expected_msg}");
    let outcome = match map.get(case) {
        Some(actual) if actual == &expected => Ok(()),
        Some(actual) => Err(format!("expected `{expected}`, got `{actual}`")),
        None => Err(format!("missing output line for `{case}`")),
    };
    results.push((case.to_owned(), outcome));
}

/// Baryon test program checking `LinAlgError` cases across `solve`, `lu_factor`, `inv`,
/// `cholesky`, `eig`, `eigvals`, `svd`, and `svdvals`.
const ERRORS_PROGRAM_BODY: &str = r#"
    raw = Array.fromfile("linalg_inputs.bin", u8)
    s64 = Array([[1.0, 2.0], [2.0, 4.0]])
    s32 = Array([[f32(1.0), f32(2.0)], [f32(2.0), f32(4.0)]])
    sc128 = Array.zeros((2, 2), complex128)
    sc128[0, 0] = 1 + 1j
    sc128[0, 1] = 2 + 2j
    sc128[1, 0] = 2 + 2j
    sc128[1, 1] = 4 + 4j

    try:
        solve(s64, Array([1.0, 2.0]))
        print("CASE\tsolve.f64_sing_1d\tOK")
    except LinAlgError as e:
        print(f"CASE\tsolve.f64_sing_1d\tERR\tLinAlgError\t{e.message}")
    try:
        solve(s64, Array.ones((2, 2)))
        print("CASE\tsolve.f64_sing_2d\tOK")
    except LinAlgError as e:
        print(f"CASE\tsolve.f64_sing_2d\tERR\tLinAlgError\t{e.message}")
    try:
        solve(s32, Array([f32(1.0), f32(2.0)]))
        print("CASE\tsolve.f32_sing_1d\tOK")
    except LinAlgError as e:
        print(f"CASE\tsolve.f32_sing_1d\tERR\tLinAlgError\t{e.message}")
    try:
        solve(sc128, Array([1 + 0j, 2 + 0j]))
        print("CASE\tsolve.c128_sing_1d\tOK")
    except LinAlgError as e:
        print(f"CASE\tsolve.c128_sing_1d\tERR\tLinAlgError\t{e.message}")

    try:
        lu_factor(s64)
        print("CASE\tlu.f64_sing\tOK")
    except LinAlgError as e:
        print(f"CASE\tlu.f64_sing\tERR\tLinAlgError\t{e.message}")
    try:
        lu_factor(s32)
        print("CASE\tlu.f32_sing\tOK")
    except LinAlgError as e:
        print(f"CASE\tlu.f32_sing\tERR\tLinAlgError\t{e.message}")
    try:
        lu_factor(sc128)
        print("CASE\tlu.c128_sing\tOK")
    except LinAlgError as e:
        print(f"CASE\tlu.c128_sing\tERR\tLinAlgError\t{e.message}")

    try:
        inv(s64)
        print("CASE\tinv.f64_sing\tOK")
    except LinAlgError as e:
        print(f"CASE\tinv.f64_sing\tERR\tLinAlgError\t{e.message}")
    try:
        inv(s32)
        print("CASE\tinv.f32_sing\tOK")
    except LinAlgError as e:
        print(f"CASE\tinv.f32_sing\tERR\tLinAlgError\t{e.message}")
    try:
        inv(sc128)
        print("CASE\tinv.c128_sing\tOK")
    except LinAlgError as e:
        print(f"CASE\tinv.c128_sing\tERR\tLinAlgError\t{e.message}")

    try:
        cholesky(Array([[0.0, 0.0], [0.0, 1.0]]))
        print("CASE\tchol.f64_zero_diag\tOK")
    except LinAlgError as e:
        print(f"CASE\tchol.f64_zero_diag\tERR\tLinAlgError\t{e.message}")
    try:
        cholesky(Array([[1.0, 2.0], [2.0, 1.0]]))
        print("CASE\tchol.f64_indef\tOK")
    except LinAlgError as e:
        print(f"CASE\tchol.f64_indef\tERR\tLinAlgError\t{e.message}")
    try:
        cholesky(Array([[f32(-1.0), f32(0.0)], [f32(0.0), f32(-1.0)]]))
        print("CASE\tchol.f32_negdef\tOK")
    except LinAlgError as e:
        print(f"CASE\tchol.f32_negdef\tERR\tLinAlgError\t{e.message}")
    c_npd = Array.zeros((2, 2), complex128)
    c_npd[0, 0] = 1 + 0j
    c_npd[1, 0] = 1 + 1j
    c_npd[0, 1] = 1 - 1j
    c_npd[1, 1] = 1 + 0j
    try:
        cholesky(c_npd)
        print("CASE\tchol.c128_indef\tOK")
    except LinAlgError as e:
        print(f"CASE\tchol.c128_indef\tERR\tLinAlgError\t{e.message}")
    c_neg = Array.zeros((1, 1), complex128)
    c_neg[0, 0] = -2 + 5j
    try:
        cholesky(c_neg)
        print("CASE\tchol.c128_neg_diag\tOK")
    except LinAlgError as e:
        print(f"CASE\tchol.c128_neg_diag\tERR\tLinAlgError\t{e.message}")

    a_inf64 = __F64_INF__
    a_nan64 = __F64_NAN__
    a_inf32 = __F32_INF__
    a_nan32 = __F32_NAN__
    try:
        eig(a_inf64)
        print("CASE\teig.f64_inf\tOK")
    except LinAlgError as e:
        print(f"CASE\teig.f64_inf\tERR\tLinAlgError\t{e.message}")
    try:
        eigvals(a_nan64)
        print("CASE\teigvals.f64_nan\tOK")
    except LinAlgError as e:
        print(f"CASE\teigvals.f64_nan\tERR\tLinAlgError\t{e.message}")
    try:
        eig(a_inf32)
        print("CASE\teig.f32_inf\tOK")
    except LinAlgError as e:
        print(f"CASE\teig.f32_inf\tERR\tLinAlgError\t{e.message}")
    try:
        eigvals(a_nan32)
        print("CASE\teigvals.f32_nan\tOK")
    except LinAlgError as e:
        print(f"CASE\teigvals.f32_nan\tERR\tLinAlgError\t{e.message}")
    try:
        svd(a_inf64)
        print("CASE\tsvd.f64_inf\tOK")
    except LinAlgError as e:
        print(f"CASE\tsvd.f64_inf\tERR\tLinAlgError\t{e.message}")
    try:
        svdvals(a_nan64)
        print("CASE\tsvdvals.f64_nan\tOK")
    except LinAlgError as e:
        print(f"CASE\tsvdvals.f64_nan\tERR\tLinAlgError\t{e.message}")
"#;

/// Builds the combined Baryon program for `LinAlgError` differential checks.
fn build_errors_program(arrays: &serde_json::Value) -> Result<String, String> {
    let f64_inf = emit_load_2d(arrays, "err_f64_inf")?;
    let f64_nan = emit_load_2d(arrays, "err_f64_nan")?;
    let f32_inf = emit_load_2d(arrays, "err_f32_inf")?;
    let f32_nan = emit_load_2d(arrays, "err_f32_nan")?;
    let body = ERRORS_PROGRAM_BODY
        .replace("__F64_INF__", &f64_inf)
        .replace("__F64_NAN__", &f64_nan)
        .replace("__F32_INF__", &f32_inf)
        .replace("__F32_NAN__", &f32_nan);
    Ok(format!(
        "from linalg import (\n\
         \x20   LinAlgError, cholesky, eig, eigvals, inv, lu_factor, solve, svd, svdvals\n\
         )\n\
         {BARYON_COMMON_HELPERS}\n\n\n\
         def main() -> Raises[None, OSError]:{body}"
    ))
}

/// Evaluates parsed `LinAlgError` case lines against expected error messages.
fn collect_error_results(
    map: &std::collections::BTreeMap<String, String>,
) -> Vec<(String, Result<(), String>)> {
    let mut results = Vec::new();
    for case in [
        "solve.f64_sing_1d",
        "solve.f64_sing_2d",
        "solve.f32_sing_1d",
        "solve.c128_sing_1d",
        "lu.f64_sing",
        "lu.f32_sing",
        "lu.c128_sing",
        "inv.f64_sing",
        "inv.f32_sing",
        "inv.c128_sing",
    ] {
        check_linalg_err(&mut results, map, case, "Singular matrix");
    }
    for case in [
        "chol.f64_zero_diag",
        "chol.f64_indef",
        "chol.f32_negdef",
        "chol.c128_indef",
        "chol.c128_neg_diag",
    ] {
        check_linalg_err(&mut results, map, case, "Matrix is not positive definite");
    }
    for case in [
        "eig.f64_inf",
        "eigvals.f64_nan",
        "eig.f32_inf",
        "eigvals.f32_nan",
    ] {
        check_linalg_err(
            &mut results,
            map,
            case,
            "Array must not contain infs or NaNs",
        );
    }
    for case in ["svd.f64_inf", "svdvals.f64_nan"] {
        check_linalg_err(&mut results, map, case, "SVD did not converge");
    }
    results
}

/// Tests `LinAlgError` raising across `f64`, `f32`, and `complex128` for singular systems,
/// non-positive-definite Cholesky inputs, and `inf`/`NaN` in `eig`/`eigvals`/`svd`/`svdvals`.
#[test]
fn linalg_errors_match_oracle() {
    let manifest = load_manifest("solve_lu.json").expect("read solve_lu.json");
    let program = build_errors_program(&manifest["arrays"]).expect("build errors program");
    let (stdout, _scratch) =
        run_baryon("linalg_errors", &program, &["linalg_inputs.bin"]).expect("run linalg_errors");
    let map = parse_cases(&stdout);
    let results = collect_error_results(&map);
    assert_oracle_results("linalg::errors", KNOWN_ERRORS, &results);
}

/// Tests documented panic behaviors (`docs/reference/linear-algebra.md`) for non-square
/// matrices and shape mismatches across `solve`, `lu_factor`, `lu_solve`, `det`, `inv`,
/// `cholesky`, `eigh`, `eigvalsh`, `eig`, and `eigvals` using one compiled dispatcher binary.
#[test]
fn shape_mismatches_panic() {
    use std::fmt::Write;
    let specs = [
        (
            "solve_nonsquare",
            "print(solve(Array.zeros((2, 3)), Array.zeros(2)))",
            "square",
        ),
        (
            "solve_rhs_2d_rows",
            "print(solve(Array.zeros((3, 3)), Array.zeros((2, 2))))",
            "rows",
        ),
        (
            "lu_factor_nonsquare",
            "print(lu_factor(Array.zeros((2, 3))))",
            "square",
        ),
        (
            "lu_solve_piv_len",
            "print(lu_solve(Array.ones((3, 3)), Array.zeros(2, int), Array.zeros(3)))",
            "piv as long as lu",
        ),
        (
            "lu_solve_2d_nonsquare_empty_rhs",
            "print(lu_solve(Array.ones((2, 3)), Array.zeros(2, int), Array.zeros((2, 0))))",
            "square lu",
        ),
        ("det_nonsquare", "print(det(Array.zeros((3, 2))))", "square"),
        ("inv_nonsquare", "print(inv(Array.zeros((2, 3))))", "square"),
        (
            "chol_nonsquare",
            "print(cholesky(Array.zeros((2, 3))))",
            "square",
        ),
        (
            "eigh_nonsquare",
            "print(eigh(Array.zeros((2, 3))))",
            "square",
        ),
        (
            "eigvalsh_nonsquare",
            "print(eigvalsh(Array.zeros((3, 2))))",
            "square",
        ),
        ("eig_nonsquare", "print(eig(Array.zeros((2, 3))))", "square"),
        (
            "eigvals_nonsquare",
            "print(eigvals(Array.zeros((3, 2))))",
            "square",
        ),
    ];
    let mut program = String::from(
        "import sys\n\
         from linalg import (\n\
         \x20   LinAlgError, cholesky, det, eig, eigh, eigvals, eigvalsh, inv, lu_factor,\n\
         \x20   lu_solve, solve\n\
         )\n\n\n\
         def main() -> Raises[None, LinAlgError]:\n\
         \x20   args = sys.argv\n\
         \x20   tag = args[1].copy()\n",
    );
    for (idx, &(name, body, _)) in specs.iter().enumerate() {
        let branch = if idx == 0 { "if" } else { "elif" };
        let _ = writeln!(program, "    {branch} tag == \"{name}\":\n        {body}");
    }
    let dir = package("linalg_panics", &[("main.byn", &program)]).expect("package");
    let (built, exe) = baryon_build(&dir).expect("build linalg_panics");
    assert!(built.status.success(), "{}", stderr(&built));

    let results: Vec<(String, Result<(), String>)> = specs
        .iter()
        .map(|&(name, _, needle)| {
            let outcome = Command::new(&exe)
                .arg(name)
                .output()
                .map_err(|e| e.to_string())
                .and_then(|ran| {
                    let err_text = stderr(&ran);
                    if ran.status.code() != Some(101) || !err_text.contains(needle) {
                        return Err(format!(
                            "expected exit 101 containing `{needle}`, got {:?}: `{err_text}`",
                            ran.status.code()
                        ));
                    }
                    Ok(())
                });
            (name.to_owned(), outcome)
        })
        .collect();
    assert_oracle_results("linalg::panics", KNOWN_PANICS, &results);
}
