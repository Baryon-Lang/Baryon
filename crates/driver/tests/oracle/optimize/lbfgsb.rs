//! Differential oracle tests for `optimize.minimize(..., method="L-BFGS-B")` (roadmap
//! `3.20.7`) against `SciPy` (`1.18.1`).

use super::lbfgsb_program::LBFGSB_PROGRAM;
use super::{
    BARYON_HELPERS, Tol, check_text_eq, compare_f64, compare_hex_array, decode_f64, escape_text,
    json_bool, json_i64, json_str, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches for `minimize(..., method="L-BFGS-B")`.
const KNOWN_LBFGSB: &[KnownMismatch] = &[];

/// Tolerances and metadata strictness for checking one `LbfgsbResult` fixture case.
struct LbfgsbCheck {
    /// Tolerance for comparing solution vector `x`.
    x_tol: Tol,
    /// Tolerance for comparing gradient vector `jac`.
    jac_tol: Tol,
    /// Tolerance for comparing final objective value `fun`.
    fun_tol: Tol,
    /// Whether `nit`, `nfev`, `njev`, and `message` must match `SciPy` identically.
    strict_meta: bool,
}

/// Checks one `LbfgsbResult` output line against `manifest["cases"][case]`.
fn check_lbfgsb_result(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    check: &LbfgsbCheck,
) {
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let fields: Vec<&str> = payload.split('\t').collect();
        if fields.len() != 11 {
            return Err(format!("{case}: expected 11 fields, got `{payload}`"));
        }
        let want = &manifest["cases"][case];
        let x_len: usize = fields[0]
            .parse()
            .map_err(|e| format!("{case} x len: {e}"))?;
        compare_hex_array(
            &format!("{case}.x"),
            x_len,
            fields[1],
            &want["x"],
            check.x_tol,
        )?;
        let jac_len: usize = fields[2]
            .parse()
            .map_err(|e| format!("{case} jac len: {e}"))?;
        compare_hex_array(
            &format!("{case}.jac"),
            jac_len,
            fields[3],
            &want["jac"],
            check.jac_tol,
        )?;
        let fun_want = decode_f64(json_str(&want["fun"], "hex")?)?;
        compare_f64(
            &format!("{case}.fun"),
            decode_f64(fields[4])?,
            fun_want,
            check.fun_tol,
        )?;
        for (idx, field_name) in [(5, "nit"), (6, "nfev"), (7, "njev"), (8, "status")] {
            let got: i64 = fields[idx]
                .parse()
                .map_err(|e| format!("{case} {field_name}: {e}"))?;
            let want_v = json_i64(want, field_name)?;
            if (check.strict_meta || field_name == "status") && got != want_v {
                return Err(format!("{case}.{field_name}: got {got}, want {want_v}"));
            }
        }
        let want_succ = if json_bool(want, "success")? {
            "True"
        } else {
            "False"
        };
        if fields[9] != want_succ {
            return Err(format!(
                "{case}.success: got `{}`, want `{want_succ}`",
                fields[9]
            ));
        }
        let want_msg = escape_text(json_str(want, "message")?);
        if check.strict_meta {
            if fields[10] != want_msg {
                return Err(format!(
                    "{case}.message: got `{}`, want `{want_msg}`",
                    fields[10]
                ));
            }
        } else if !fields[10].starts_with("CONVERGENCE: ") && fields[10] != want_msg {
            return Err(format!(
                "{case}.message: got `{}`, want `{want_msg}`",
                fields[10]
            ));
        }
        Ok(())
    })();
    results.push((case.to_owned(), outcome));
}

/// Fixture cases that match `SciPy` 1.18.1 bit-for-bit across all outputs and counts.
const EXACT_CASES: &[&str] = &[
    "rosen_args_jac",
    "rosen_active_bound_jac",
    "bowl_3d_unconstrained_fd",
    "bowl_3d_bounded_active_jac",
    "quad_1d_unconstrained_fd",
    "quad_1d_active_jac",
    "0d_empty_fd",
    "0d_empty_jac",
    "all_fixed_fd",
    "all_fixed_jac",
    "partial_fixed_fd",
    "partial_fixed_jac",
    "half_infinite_fd",
    "hit_maxiter",
    "hit_maxfun_fd",
    "maxcor_0",
    "ftol_neg",
    "maxls_1",
    "tol_1e_12",
];

/// Checks `L-BFGS-B` cases whose trajectories shift slightly due to `OpenBLAS` vs IEEE scalar
/// arithmetic, within tight empirically established tolerances.
fn check_approx_cases(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
) {
    let apx = |v: f64| Tol::approx(v, v);
    let (j1, j2, j3) = (apx(1e-15), apx(1e-14), apx(1e-13));
    for (case, x_tol, jac_tol, fun_tol, strict_meta) in [
        ("hit_maxfun_jac", j1, j3, j1, true),
        ("nan_lb_jac", j1, j3, j1, true),
        ("rosen_unconstrained_jac", j2, apx(1e-12), j1, true),
        ("tol_and_explicit_gtol", j2, apx(1e-12), j1, true),
        ("rosen_oob_x0_jac", apx(5e-14), apx(5e-12), j1, true),
        ("maxcor_3", apx(1e-12), apx(5e-11), j1, true),
        ("centroid_symmetry_jac", Tol::EXACT, j1, j1, true),
        (
            "rosen_active_bound_fd",
            apx(1e-11),
            apx(5e-9),
            Tol::EXACT,
            true,
        ),
        (
            "rosen_bcast_bounds_fd",
            apx(1e-11),
            apx(5e-9),
            Tol::EXACT,
            true,
        ),
        ("nan_lb_fd", apx(1e-10), apx(1e-9), j1, true),
        ("centroid_symmetry_fd", apx(5e-10), apx(5e-9), j1, true),
        ("eps_1e_6", apx(5e-9), apx(1e-8), apx(1e-12), true),
        (
            "rosen_unconstrained_fd",
            apx(5e-7),
            apx(2e-6),
            apx(2e-12),
            true,
        ),
        (
            "rosen_6d_bounded_fd",
            apx(5e-6),
            apx(2e-3),
            apx(2e-9),
            false,
        ),
        (
            "rosen_box_interior_fd",
            apx(1e-5),
            apx(5e-4),
            apx(1e-12),
            false,
        ),
        ("abnormal_nonsmooth", apx(1e-3), apx(2e-3), apx(2e-3), false),
    ] {
        let check = LbfgsbCheck {
            x_tol,
            jac_tol,
            fun_tol,
            strict_meta,
        };
        check_lbfgsb_result(results, map, manifest, case, &check);
    }
}

/// Verifies `minimize(..., method="L-BFGS-B")` against `SciPy` (`lbfgsb.json`).
#[test]
fn optimize_lbfgsb_matches_scipy() {
    let manifest = load_manifest("lbfgsb.json").unwrap();
    let program = format!("{BARYON_HELPERS}\n{LBFGSB_PROGRAM}");
    let stdout = run_baryon("optimize-lbfgsb", &program).unwrap();
    let map = parse_cases(&stdout).unwrap();
    let mut results = Vec::new();
    let exact = LbfgsbCheck {
        x_tol: Tol::EXACT,
        jac_tol: Tol::EXACT,
        fun_tol: Tol::EXACT,
        strict_meta: true,
    };

    for case in EXACT_CASES {
        check_lbfgsb_result(&mut results, &map, &manifest, case, &exact);
    }
    check_approx_cases(&mut results, &map, &manifest);

    for key in [
        "infeasible_lb_gt_ub",
        "bounds_bad_len",
        "bounds_empty",
        "maxls_zero",
    ] {
        let want_msg = json_str(&manifest["errors"][key], "message").unwrap();
        check_text_eq(&mut results, &map, &format!("err_{key}"), want_msg);
    }

    assert_oracle_results("optimize::lbfgsb", KNOWN_LBFGSB, &results);
}
