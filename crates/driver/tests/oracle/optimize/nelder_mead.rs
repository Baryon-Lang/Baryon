//! Differential oracle tests for `optimize.minimize(..., method="Nelder-Mead")` (roadmap
//! `3.20.3`) against `SciPy` (`1.18.1`).

use super::{
    BARYON_HELPERS, Tol, compare_f64, compare_hex_array, decode_f64, escape_text, json_bool,
    json_i64, json_str, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches for `minimize(..., method="Nelder-Mead")`.
const KNOWN_NELDER_MEAD: &[KnownMismatch] = &[];

/// Baryon program exercising `minimize` with `Nelder-Mead` across 1-D through 5-D problems,
/// shrink steps, option interactions, limits, `initial_simplex`, and `NaN` vertices.
const NELDER_MEAD_PROGRAM: &str = r#"from math import cos, nan
from optimize import MinimizeResult, minimize


def q1d(p: Array[f64, 1]) -> f64:
    return (p[0] - 3.5) * (p[0] - 3.5) + 2.0


def beale(p: Array[f64, 1]) -> f64:
    x = p[0]
    y = p[1]
    t1 = 1.5 - x + x * y
    t2 = 2.25 - x + x * y * y
    t3 = 2.625 - x + x * y * y * y
    return t1 * t1 + t2 * t2 + t3 * t3


def booth(p: Array[f64, 1]) -> f64:
    x = p[0]
    y = p[1]
    t1 = x + 2.0 * y - 7.0
    t2 = 2.0 * x + y - 5.0
    return t1 * t1 + t2 * t2


def matyas(p: Array[f64, 1]) -> f64:
    x = p[0]
    y = p[1]
    return 0.26 * (x * x + y * y) - 0.48 * x * y


def himmelblau(p: Array[f64, 1]) -> f64:
    x = p[0]
    y = p[1]
    t1 = x * x + y - 11.0
    t2 = x + y * y - 7.0
    return t1 * t1 + t2 * t2


def rosen(p: Array[f64, 1], a: f64, b: f64) -> f64:
    t1 = a - p[0]
    t2 = p[1] - p[0] * p[0]
    return t1 * t1 + b * t2 * t2


def powell(p: Array[f64, 1]) -> f64:
    t1 = p[0] + 10.0 * p[1]
    t2 = p[2] - p[3]
    t3 = p[1] - 2.0 * p[2]
    t4 = p[0] - p[3]
    return t1 * t1 + 5.0 * t2 * t2 + t3 * t3 * t3 * t3 + 10.0 * t4 * t4 * t4 * t4


def wood(p: Array[f64, 1]) -> f64:
    x1 = p[0]
    x2 = p[1]
    x3 = p[2]
    x4 = p[3]
    t1 = x2 - x1 * x1
    t2 = 1.0 - x1
    t3 = x4 - x3 * x3
    t4 = 1.0 - x3
    t5 = x2 + x4 - 2.0
    t6 = x2 - x4
    return (
        100.0 * t1 * t1
        + t2 * t2
        + 90.0 * t3 * t3
        + t4 * t4
        + 10.0 * t5 * t5
        + 0.1 * t6 * t6
    )


def bowl5(p: Array[f64, 1]) -> f64:
    s = 0.0
    for i in range(5):
        d = p[i] - f64(i + 1) * 0.5
        s += f64(i + 1) * d * d
    for i in range(4):
        s += 0.25 * (p[i] - p[i + 1]) * (p[i] - p[i + 1])
    return s


def shrink_obj(p: Array[f64, 1]) -> f64:
    if p[0] > 0.1 and p[1] > 0.2:
        return 5.0 + p[0] * p[0] + p[1] * p[1]
    if p[1] < -0.5:
        return 10.0 + p[0] * p[0] + p[1] * p[1]
    return p[0] * p[0] + 2.0 * p[1] * p[1] + 0.5 * p[0] + 1.5 * p[1]


def nan_after_start(p: Array[f64, 1]) -> f64:
    return nan if p[0] < -0.5 else (p[0] - 1.0) * (p[0] - 1.0) + p[1] * p[1]


def trans_bowl(p: Array[f64, 1]) -> f64:
    return (p[0] - 1.0) * (p[0] - 1.0) + (p[1] + 0.5) * (p[1] + 0.5) + cos(p[0] * p[1])


def emit(tag: str, r: MinimizeResult):
    head = f"{len(r.x)}\t{hex_arr(r.x)}\t{hex_f64(r.fun)}\t{r.nit}\t{r.nfev}"
    meta = f"{r.status}\t{r.success}\t{esc(r.message)}"
    sim = f"{r.final_simplex.size}\t{hex_arr2(r.final_simplex)}"
    vals = f"{len(r.final_values)}\t{hex_arr(r.final_values)}"
    print(f"CASE\t{tag}\t{head}\t{meta}\t{sim}\t{vals}")


def main():
    emit("1d_plain", minimize(q1d, Array([0.0]), method="Nelder-Mead"))
    emit(
        "1d_adaptive",
        minimize(q1d, Array([-5.0]), method="Nelder-Mead", adaptive=True, xatol=1e-8),
    )
    emit("beale", minimize(beale, Array([1.0, 1.0]), method="Nelder-Mead", xatol=1e-8, fatol=1e-8))
    emit("booth", minimize(booth, Array([0.0, 0.0]), method="Nelder-Mead"))
    emit("matyas", minimize(matyas, Array([-3.0, 4.0]), method="Nelder-Mead"))
    emit("himmelblau", minimize(himmelblau, Array([2.0, 1.0]), method="Nelder-Mead"))
    emit(
        "rosen_zero_neg",
        minimize(rosen, Array([0.0, -0.5]), args=(1.0, 100.0), method="nelder-mead", tol=1e-6),
    )
    emit(
        "powell_4d",
        minimize(
            powell,
            Array([3.0, -1.0, 0.0, 1.0]),
            method="Nelder-Mead",
            xatol=1e-6,
            fatol=1e-6,
            maxiter=600,
            maxfev=1000,
        ),
    )
    emit(
        "wood_4d_adaptive",
        minimize(
            wood,
            Array([-3.0, -1.0, -3.0, -1.0]),
            method="Nelder-Mead",
            adaptive=True,
            xatol=1e-6,
            fatol=1e-6,
        ),
    )
    emit(
        "bowl5_plain",
        minimize(
            bowl5, Array([0.0, 0.0, 0.0, 0.0, 0.0]), method="Nelder-Mead", xatol=1e-6, fatol=1e-6
        ),
    )
    emit(
        "bowl5_adaptive",
        minimize(
            bowl5,
            Array([0.0, 0.0, 0.0, 0.0, 0.0]),
            method="Nelder-Mead",
            adaptive=True,
            xatol=1e-6,
            fatol=1e-6,
        ),
    )

    shrink_sim = Array([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]])
    s_x0 = Array([0.0, 0.0])
    emit(
        "shrink_step",
        minimize(
            shrink_obj, s_x0, method="Nelder-Mead", initial_simplex=shrink_sim, maxiter=6
        ),
    )
    emit(
        "shrink_mid_maxfev",
        minimize(
            shrink_obj, s_x0.copy(), method="Nelder-Mead", initial_simplex=shrink_sim, maxfev=6
        ),
    )

    emit(
        "tol_xatol_prec",
        minimize(booth, Array([0.0, 0.0]), method="Nelder-Mead", tol=1e-2, xatol=1e-8),
    )
    emit(
        "tol_fatol_prec",
        minimize(booth, Array([0.0, 0.0]), method="Nelder-Mead", tol=1e-2, fatol=1e-8),
    )
    emit(
        "maxfev_only",
        minimize(rosen, Array([-1.2, 1.0]), args=(1.0, 100.0), method="Nelder-Mead", maxfev=250),
    )
    emit(
        "maxiter_only",
        minimize(rosen, Array([-1.2, 1.0]), args=(1.0, 100.0), method="Nelder-Mead", maxiter=150),
    )
    emit("maxfev_zero", minimize(q1d, Array([1.0]), method="Nelder-Mead", maxfev=0))
    emit("maxfev_one", minimize(booth, Array([0.0, 0.0]), method="Nelder-Mead", maxfev=1))
    emit("maxiter_zero", minimize(booth, Array([0.0, 0.0]), method="Nelder-Mead", maxiter=0))
    emit("maxiter_one", minimize(booth, Array([0.0, 0.0]), method="Nelder-Mead", maxiter=1))
    emit(
        "init_simplex_adaptive_args",
        minimize(
            rosen,
            Array([0.0, 0.0]),
            args=(1.5, 50.0),
            method="Nelder-Mead",
            adaptive=True,
            initial_simplex=Array([[0.0, 0.0], [1.2, 0.0], [0.0, 1.8]]),
        ),
    )
    emit(
        "nan_vertex",
        minimize(
            nan_after_start,
            Array([0.0, 0.0]),
            method="Nelder-Mead",
            initial_simplex=Array([[0.0, 0.0], [1.0, 0.0], [-1.0, 1.0]]),
            maxiter=3,
        ),
    )
    emit(
        "trans_bowl",
        minimize(trans_bowl, Array([0.2, -0.1]), method="Nelder-Mead", xatol=1e-9, fatol=1e-9),
    )
"#;

/// Checks one `MinimizeResult` output line against `manifest["cases"][case]`.
pub(super) fn check_nelder_result(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    tol: Tol,
) {
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let fields: Vec<&str> = payload.split('\t').collect();
        if fields.len() != 12 {
            return Err(format!("{case}: expected 12 fields, got `{payload}`"));
        }
        let want = &manifest["cases"][case];
        let x_len: usize = fields[0]
            .parse()
            .map_err(|e| format!("{case} x len: {e}"))?;
        compare_hex_array(&format!("{case}.x"), x_len, fields[1], &want["x"], tol)?;
        compare_f64(
            &format!("{case}.fun"),
            decode_f64(fields[2])?,
            decode_f64(json_str(&want["fun"], "hex")?)?,
            tol,
        )?;
        let got_nit: i64 = fields[3].parse().map_err(|e| format!("{case} nit: {e}"))?;
        let want_nit = json_i64(want, "nit")?;
        if got_nit != want_nit {
            return Err(format!("{case}.nit: got {got_nit}, want {want_nit}"));
        }
        let got_nfev: i64 = fields[4].parse().map_err(|e| format!("{case} nfev: {e}"))?;
        let want_nfev = json_i64(want, "nfev")?;
        if got_nfev != want_nfev {
            return Err(format!("{case}.nfev: got {got_nfev}, want {want_nfev}"));
        }
        let got_status: i64 = fields[5]
            .parse()
            .map_err(|e| format!("{case} status: {e}"))?;
        let want_status = json_i64(want, "status")?;
        if got_status != want_status {
            return Err(format!(
                "{case}.status: got {got_status}, want {want_status}"
            ));
        }
        let want_succ = if json_bool(want, "success")? {
            "True"
        } else {
            "False"
        };
        if fields[6] != want_succ {
            return Err(format!(
                "{case}.success: got `{}`, want `{want_succ}`",
                fields[6]
            ));
        }
        let want_msg = escape_text(json_str(want, "message")?);
        if fields[7] != want_msg {
            return Err(format!(
                "{case}.message: got `{}`, want `{want_msg}`",
                fields[7]
            ));
        }
        let sim_len: usize = fields[8]
            .parse()
            .map_err(|e| format!("{case} sim len: {e}"))?;
        compare_hex_array(
            &format!("{case}.final_simplex"),
            sim_len,
            fields[9],
            &want["final_simplex"],
            tol,
        )?;
        let val_len: usize = fields[10]
            .parse()
            .map_err(|e| format!("{case} val len: {e}"))?;
        compare_hex_array(
            &format!("{case}.final_values"),
            val_len,
            fields[11],
            &want["final_values"],
            tol,
        )?;
        Ok(())
    })();
    results.push((case.to_owned(), outcome));
}

/// Verifies `minimize(..., method="Nelder-Mead")` against `SciPy` (`nelder_mead.json`).
#[test]
fn optimize_nelder_mead_matches_scipy() {
    let manifest = load_manifest("nelder_mead.json").unwrap();
    let program = format!("{BARYON_HELPERS}\n{NELDER_MEAD_PROGRAM}");
    let stdout = run_baryon("optimize-nelder-mead", &program).unwrap();
    let map = parse_cases(&stdout).unwrap();
    let mut results = Vec::new();

    for case in [
        "1d_plain",
        "1d_adaptive",
        "beale",
        "booth",
        "matyas",
        "himmelblau",
        "rosen_zero_neg",
        "powell_4d",
        "wood_4d_adaptive",
        "bowl5_plain",
        "bowl5_adaptive",
        "shrink_step",
        "shrink_mid_maxfev",
        "tol_xatol_prec",
        "tol_fatol_prec",
        "maxfev_only",
        "maxiter_only",
        "maxfev_zero",
        "maxfev_one",
        "maxiter_zero",
        "maxiter_one",
        "init_simplex_adaptive_args",
        "nan_vertex",
    ] {
        check_nelder_result(&mut results, &map, &manifest, case, Tol::EXACT);
    }

    check_nelder_result(
        &mut results,
        &map,
        &manifest,
        "trans_bowl",
        Tol::approx(1e-10, 1e-10),
    );

    assert_oracle_results("optimize::nelder_mead", KNOWN_NELDER_MEAD, &results);
}
