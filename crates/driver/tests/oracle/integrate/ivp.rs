//! Differential oracle tests for `integrate.solve_ivp` without events (`RK45`, `DOP853`,
//! backward spans, `t_eval`, `dense_output`, `args=`, runtime `method`, failures, and panics)
//! against `scipy.integrate` (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HEX_HELPERS, check_ode_header_and_ty, check_ode_sol, compare_f64_slices, decode_f64_vec,
    load_manifest, parse_cases, run_baryon, run_baryon_compile_error, run_baryon_panic,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches in `solve_ivp` integration checks.
const KNOWN_IVP: &[KnownMismatch] = &[];

/// Known differential mismatches in `solve_ivp` invalid-input panic checks.
const KNOWN_IVP_PANICS: &[KnownMismatch] = &[];

/// Baryon program exercising `RK45`, `DOP853`, and runtime `method` selection across `ivp.json`.
const IVP_PROGRAM: &str = r#"from math import exp, sqrt
from integrate import OdeResult, solve_ivp

Vec2 = Fixed[f64, (2,)]


def harmonic(t: f64, y: Vec2, omega: f64, damp: f64) -> Vec2:
    return Vec2(y[1], -omega * omega * y[0] - damp * y[1])


def decay(t: f64, y: f64, k: f64) -> f64:
    return -k * y


def kepler(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    r2 = y[0] * y[0] + y[1] * y[1]
    r3 = r2 * sqrt(r2)
    dy: Array[f64, 1] = Array.zeros(4)
    dy[0] = y[2]
    dy[1] = y[3]
    dy[2] = -y[0] / r3
    dy[3] = -y[1] / r3
    return dy


def empty_rhs(t: f64, y: Array[f64, 1]) -> Array[f64, 1]:
    out: Array[f64, 1] = Array.zeros(0)
    return out


def stiff_exp(t: f64, y: f64) -> f64:
    return exp(y)


def blowup(t: f64, y: f64) -> f64:
    return y * y


def emit_ivp(cid: str, r: Owned[OdeResult], ts_q: list[f64]):
    msg = r.message.replace("\n", "|")
    succ = "True" if r.success else "False"
    st = hex_bytes(r.t.tobytes())
    sy = hex_bytes(r.y.tobytes())
    r0 = r.y.shape[0]
    r1 = r.y.shape[1]
    meta = f"{r.status}\t{succ}\t{r.nfev}\t{r.njev}\t{r.nlu}\t{len(r.t)}\t{r0}\t{r1}"
    sol_part = "NONE"
    sol = r.sol
    if sol is not None:
        sts = hex_bytes(sol.ts.tobytes())
        parts: list[str] = []
        for tq in ts_q:
            parts.append(hex_bytes(sol(tq).tobytes()))
        joined = ",".join(parts)
        sol_part = f"SOME\t{len(sol.ts)}\t{sts}\t{joined}"
    print(f"CASE\t{cid}\t{meta}\t{st}\t{sy}\t{sol_part}\t{msg}")


def run_rk45(empty_a: Array[f64, 1], kep0: Array[f64, 1]):
    h_ts = [0.0, 1.25, 3.7, 6.0, -0.002, 6.05]
    y_h = Vec2(1.0, 0.0)
    emit_ivp(
        "harmonic_RK45",
        solve_ivp(
            harmonic, (0.0, 6.0), y_h, "RK45", args=(2.0, 0.2),
            rtol=1e-9, atol=1e-11, dense_output=True,
        ),
        h_ts,
    )
    emit_ivp(
        "kepler_arr_RK45",
        solve_ivp(
            kepler, (0.0, 4.0), kep0, "RK45", rtol=1e-9, atol=1e-11, dense_output=True
        ),
        [0.0, 1.5, 4.0],
    )
    emit_ivp(
        "backward_neg_RK45",
        solve_ivp(
            decay, (-2.0, -7.0), 2.0, "RK45", args=(0.3,),
            rtol=1e-8, atol=1e-10, dense_output=True,
        ),
        [-2.0, -4.5, -7.0, -7.05, -1.95],
    )
    emit_ivp(
        "t_eval_bounds_RK45",
        solve_ivp(decay, (0.0, 5.0), 3.0, "RK45", args=(0.4,), t_eval=Array([0.0, 5.0])),
        [],
    )
    emit_ivp(
        "t_eval_single_bwd_RK45",
        solve_ivp(
            decay, (5.0, 0.0), 3.0, "RK45", args=(0.4,),
            t_eval=Array([2.5]), dense_output=True,
        ),
        [5.0, 2.5, 0.0],
    )
    emit_ivp(
        "t_eval_empty_RK45",
        solve_ivp(decay, (0.0, 1.0), 1.0, "RK45", args=(1.0,), t_eval=empty_a),
        [],
    )
    emit_ivp(
        "empty_span_t_eval_RK45",
        solve_ivp(decay, (2.0, 2.0), 1.0, "RK45", args=(1.0,), t_eval=Array([2.0])),
        [],
    )
    emit_ivp(
        "empty_state_dense_RK45",
        solve_ivp(empty_rhs, (0.0, 1.0), empty_a, "RK45", dense_output=True),
        [],
    )
    emit_ivp(
        "rtol_clamp_RK45",
        solve_ivp(decay, (0.0, 1.0), 1.0, "RK45", args=(0.5,), rtol=1e-16, atol=1e-15),
        [],
    )
    emit_ivp("stiff_exp_fail_RK45", solve_ivp(stiff_exp, (0.0, 1.0), 1.0, "RK45"), [])
    emit_ivp(
        "blowup_dense_fail_RK45",
        solve_ivp(blowup, (0.0, 2.0), 1.0, "RK45", dense_output=True),
        [0.5],
    )


def run_dop853(empty_a: Array[f64, 1], kep0: Array[f64, 1]):
    h_ts = [0.0, 1.25, 3.7, 6.0, -0.002, 6.05]
    y_h = Vec2(1.0, 0.0)
    emit_ivp(
        "harmonic_DOP853",
        solve_ivp(
            harmonic, (0.0, 6.0), y_h, "DOP853", args=(2.0, 0.2),
            rtol=1e-9, atol=1e-11, dense_output=True,
        ),
        h_ts,
    )
    emit_ivp(
        "kepler_arr_DOP853",
        solve_ivp(
            kepler, (0.0, 4.0), kep0, "DOP853", rtol=1e-9, atol=1e-11, dense_output=True
        ),
        [0.0, 1.5, 4.0],
    )
    emit_ivp(
        "backward_neg_DOP853",
        solve_ivp(
            decay, (-2.0, -7.0), 2.0, "DOP853", args=(0.3,),
            rtol=1e-8, atol=1e-10, dense_output=True,
        ),
        [-2.0, -4.5, -7.0, -7.05, -1.95],
    )
    emit_ivp(
        "t_eval_bounds_DOP853",
        solve_ivp(decay, (0.0, 5.0), 3.0, "DOP853", args=(0.4,), t_eval=Array([0.0, 5.0])),
        [],
    )
    emit_ivp(
        "t_eval_single_bwd_DOP853",
        solve_ivp(
            decay, (5.0, 0.0), 3.0, "DOP853", args=(0.4,),
            t_eval=Array([2.5]), dense_output=True,
        ),
        [5.0, 2.5, 0.0],
    )
    emit_ivp(
        "t_eval_empty_DOP853",
        solve_ivp(decay, (0.0, 1.0), 1.0, "DOP853", args=(1.0,), t_eval=empty_a),
        [],
    )
    emit_ivp(
        "empty_span_t_eval_DOP853",
        solve_ivp(decay, (2.0, 2.0), 1.0, "DOP853", args=(1.0,), t_eval=Array([2.0])),
        [],
    )
    emit_ivp(
        "empty_state_dense_DOP853",
        solve_ivp(empty_rhs, (0.0, 1.0), empty_a, "DOP853", dense_output=True),
        [],
    )
    emit_ivp(
        "rtol_clamp_DOP853",
        solve_ivp(decay, (0.0, 1.0), 1.0, "DOP853", args=(0.5,), rtol=1e-16, atol=1e-15),
        [],
    )
    emit_ivp("stiff_exp_fail_DOP853", solve_ivp(stiff_exp, (0.0, 1.0), 1.0, "DOP853"), [])
    emit_ivp(
        "blowup_dense_fail_DOP853",
        solve_ivp(blowup, (0.0, 2.0), 1.0, "DOP853", dense_output=True),
        [0.5],
    )


def main() -> Raises[None, ValueError]:
    empty_a: Array[f64, 1] = Array.zeros(0)
    kep0 = Array([1.0, 0.0, 0.0, 0.8])
    run_rk45(empty_a, kep0)
    run_dop853(empty_a, kep0)

    h_ts = [0.0, 1.25, 3.7, 6.0, -0.002, 6.05]
    m1 = "RK45"
    emit_ivp(
        "runtime_RK45",
        solve_ivp(
            harmonic, (0.0, 6.0), Vec2(1.0, 0.0), method=m1, args=(2.0, 0.2),
            rtol=1e-9, atol=1e-11, dense_output=True,
        ),
        h_ts,
    )
    m2 = "DOP853"
    emit_ivp(
        "runtime_DOP853",
        solve_ivp(
            harmonic, (0.0, 6.0), Vec2(1.0, 0.0), method=m2, args=(2.0, 0.2),
            rtol=1e-9, atol=1e-11, dense_output=True,
        ),
        h_ts,
    )
    m_bad = "LSODA"
    try:
        _bad = solve_ivp(decay, (0.0, 1.0), 1.0, method=m_bad, args=(1.0,))
        print("CASE\truntime_bad\tUNEXPECTED_OK")
    except ValueError as err:
        print(f"CASE\truntime_bad\tERR\t{err.message}")
"#;

/// Decodes and checks one `solve_ivp` result line against `manifest["cases"][oracle_key]`.
fn check_ivp_case(
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    oracle_key: &str,
    skip_y_on_fail: bool,
    mesh_tol: (f64, f64),
    sol_checks: &[(&str, (f64, f64))],
) -> Result<(), String> {
    let payload = map
        .get(case)
        .ok_or_else(|| format!("missing output line for `{case}`"))?;
    let cols: Vec<&str> = payload.split('\t').collect();
    if cols.len() < 12 {
        return Err(format!(
            "malformed ivp payload ({} cols): `{payload}`",
            cols.len()
        ));
    }
    let want = &manifest["cases"][oracle_key];
    let msg_idx = cols.len() - 1;
    check_ode_header_and_ty(
        &cols,
        want,
        case,
        oracle_key,
        msg_idx,
        skip_y_on_fail,
        mesh_tol,
    )?;
    check_ode_sol(&cols, want, case, oracle_key, mesh_tol, sol_checks)
}

/// Checks `harmonic` and `kepler_arr` dense solutions against 40-digit `mpmath.odefun`.
fn check_ivp_mpmath(
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    mp_section: &str,
    sol_times: &[&str],
    eval_indices: &[usize],
) -> Result<(), String> {
    let payload = map
        .get(case)
        .ok_or_else(|| format!("missing output line for `{case}`"))?;
    let cols: Vec<&str> = payload.split('\t').collect();
    if cols.len() < 15 || cols[10] != "SOME" {
        return Err(format!("{case}: expected sol output for mpmath check"));
    }
    let eval_strs: Vec<&str> = cols[13].split(',').collect();
    for &idx in eval_indices {
        let tq = sol_times[idx];
        let got_v = decode_f64_vec(eval_strs[idx])?;
        let arr = manifest["mpmath"][mp_section][tq]
            .as_array()
            .ok_or_else(|| format!("missing mpmath `{mp_section}` at `{tq}`"))?;
        let want_v: Vec<f64> = arr.iter().filter_map(Value::as_f64).collect();
        compare_f64_slices(&format!("{case}.mpmath({tq})"), &got_v, &want_v, 1e-6, 1e-8)?;
    }
    Ok(())
}

/// Invalid `solve_ivp` calls (`t_eval` and solver option checks) expected to panic.
const IVP_PANIC_CASES: &[(&str, &str)] = &[
    (
        "t_eval_unsorted_fwd",
        "solve_ivp(decay, (0.0, 1.0), 1.0, args=(1.0,), t_eval=Array([0.0, 0.7, 0.3, 1.0]))",
    ),
    (
        "t_eval_unsorted_bwd",
        "solve_ivp(decay, (1.0, 0.0), 1.0, args=(1.0,), t_eval=Array([1.0, 0.3, 0.7, 0.0]))",
    ),
    (
        "t_eval_duplicate",
        "solve_ivp(decay, (0.0, 1.0), 1.0, args=(1.0,), t_eval=Array([0.5, 0.5]))",
    ),
    (
        "t_eval_outside",
        "solve_ivp(decay, (0.0, 1.0), 1.0, args=(1.0,), t_eval=Array([0.0, 1.5]))",
    ),
    (
        "first_step_neg",
        "solve_ivp(decay, (0.0, 1.0), 1.0, args=(1.0,), first_step=-0.1)",
    ),
    (
        "first_step_big",
        "solve_ivp(decay, (0.0, 1.0), 1.0, args=(1.0,), first_step=2.0)",
    ),
    (
        "atol_neg",
        "solve_ivp(decay, (0.0, 1.0), 1.0, args=(1.0,), atol=-1e-6)",
    ),
];

/// Runs a panicking `solve_ivp` call and verifies its panic line contains `SciPy`'s message.
fn check_ivp_panic(manifest: &Value, case: &str, call: &str) -> Result<(), String> {
    let want_msg = manifest["invalid"][case]["message"]
        .as_str()
        .ok_or_else(|| format!("missing invalid message for `{case}`"))?;
    let program = format!(
        "from integrate import solve_ivp\n\n\n\
         def decay(t: f64, y: f64, k: f64) -> f64:\n    return -k * y\n\n\n\
         def main():\n    r = {call}\n    print(r.status)\n"
    );
    let (code, _stdout, report) = run_baryon_panic(&format!("integrate-{case}"), &program)?;
    if code != Some(101) {
        return Err(format!(
            "expected exit code 101, got {code:?}; report: {report}"
        ));
    }
    let first_line = report.lines().next().unwrap_or("");
    if !first_line.contains(want_msg) {
        return Err(format!(
            "panic `{first_line}` did not contain SciPy message `{want_msg}`"
        ));
    }
    Ok(())
}

/// Test specification: `(stem, skip_y_on_fail, mesh_tol, sol_checks)`.
type IvpSpec<'a> = (&'a str, bool, (f64, f64), &'a [(&'a str, (f64, f64))]);

/// Differential checks for `solve_ivp` across `RK45`, `DOP853`, `f64`/`Fixed`/`Array` states,
/// backward spans, `t_eval`, `dense_output`, runtime `method`, `mpmath`, and failure reporting.
#[test]
fn solve_ivp_matches_scipy_and_mpmath() {
    let manifest = load_manifest("ivp.json").expect("load ivp.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{IVP_PROGRAM}");
    let stdout = run_baryon("integrate-ivp", &program).expect("run ivp oracle program");
    let map = parse_cases(&stdout).expect("parse ivp oracle cases");

    let mut results = Vec::new();
    let t_tight = (1e-8, 1e-12);
    let t_extrap = (1e-6, 1e-8);
    let t_mesh = (1e-5, 5e-7);

    let h_ts = ["0.0", "1.25", "3.7", "6.0", "-0.002", "6.05"];
    let h_checks = [
        ("0.0", t_tight),
        ("1.25", t_tight),
        ("3.7", t_tight),
        ("6.0", t_tight),
        ("-0.002", t_extrap),
        ("6.05", t_extrap),
    ];
    let kep_ts = ["0.0", "1.5", "4.0"];
    let kep_checks = [("0.0", t_tight), ("1.5", t_tight), ("4.0", t_tight)];
    let bwd_checks = [
        ("-2.0", t_tight),
        ("-4.5", t_tight),
        ("-7.0", t_tight),
        ("-7.05", t_extrap),
        ("-1.95", t_extrap),
    ];
    let sbwd_checks = [("5.0", t_tight), ("2.5", t_tight), ("0.0", t_tight)];
    let blow_checks = [("0.5", t_tight)];

    for method in ["RK45", "DOP853"] {
        let specs: [IvpSpec<'_>; 11] = [
            ("harmonic", false, t_mesh, &h_checks),
            ("kepler_arr", false, t_mesh, &kep_checks),
            ("backward_neg", false, t_mesh, &bwd_checks),
            ("t_eval_bounds", false, t_tight, &[]),
            ("t_eval_single_bwd", false, t_tight, &sbwd_checks),
            ("t_eval_empty", false, t_tight, &[]),
            ("empty_span_t_eval", false, t_tight, &[]),
            ("empty_state_dense", false, t_tight, &[]),
            ("rtol_clamp", false, t_tight, &[]),
            ("stiff_exp_fail", true, t_tight, &[]),
            ("blowup_dense_fail", true, t_tight, &blow_checks),
        ];
        for (stem, skip_y, mesh_tol, checks) in specs {
            let cid = format!("{stem}_{method}");
            let res = check_ivp_case(&map, &manifest, &cid, &cid, skip_y, mesh_tol, checks);
            results.push((cid, res));
        }
        let h_cid = format!("harmonic_{method}");
        let k_cid = format!("kepler_arr_{method}");
        results.push((
            format!("{h_cid}_mpmath"),
            check_ivp_mpmath(&map, &manifest, &h_cid, "harmonic", &h_ts, &[1, 2, 3]),
        ));
        results.push((
            format!("{k_cid}_mpmath"),
            check_ivp_mpmath(&map, &manifest, &k_cid, "kepler", &kep_ts, &[1, 2]),
        ));
    }

    for (cid, oracle) in [
        ("runtime_RK45", "harmonic_RK45"),
        ("runtime_DOP853", "harmonic_DOP853"),
    ] {
        let res = check_ivp_case(&map, &manifest, cid, oracle, false, t_mesh, &h_checks);
        results.push((cid.to_owned(), res));
    }
    let bad_res = match map.get("runtime_bad") {
        Some(line) if line.starts_with("ERR\t") && line.contains("'RK45', 'DOP853'") => Ok(()),
        Some(other) => Err(format!("unexpected runtime_bad outcome `{other}`")),
        None => Err("missing output line for `runtime_bad`".to_owned()),
    };
    results.push(("runtime_bad".to_owned(), bad_res));

    assert_oracle_results("integrate_ivp", KNOWN_IVP, &results);
}

/// Invalid-option panics and compile-time unknown `method` literal check for `solve_ivp`.
#[test]
fn solve_ivp_invalid_inputs_panic_and_reject_unknown_literal() {
    let manifest = load_manifest("ivp.json").expect("load ivp.json");
    let mut results = Vec::new();
    for &(case, call) in IVP_PANIC_CASES {
        results.push((case.to_owned(), check_ivp_panic(&manifest, case, call)));
    }
    assert_oracle_results("integrate_ivp_panics", KNOWN_IVP_PANICS, &results);

    let err = run_baryon_compile_error(
        "integrate-ivp-bad-lit",
        "from integrate import solve_ivp\n\n\
         def decay(t: f64, y: f64) -> f64:\n    return -y\n\n\
         def main():\n    print(solve_ivp(decay, (0.0, 1.0), 1.0, method=\"LSODA\").status)\n",
    )
    .expect("compile error on unknown method literal");
    assert!(err.contains("LSODA"), "unexpected compile error:\n{err}");
    assert!(
        err.contains("RK45") && err.contains("DOP853"),
        "err:\n{err}"
    );
}
