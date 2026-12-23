//! Differential oracle tests for `integrate.solve_ivp` with `events=` (card 73) against
//! `scipy.integrate` (`1.18.1`).

use super::{
    BARYON_HEX_HELPERS, check_ode_header_and_ty, check_ode_sol, compare_f64_slices, decode_f64_vec,
    load_manifest, parse_cases, run_baryon, run_baryon_compile_error, run_baryon_panic,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches in `solve_ivp` event checks.
const KNOWN_IVP_EVENTS: &[KnownMismatch] = &[];

/// Known differential mismatches in `solve_ivp` invalid event parameter panics.
const KNOWN_EVENT_PANICS: &[KnownMismatch] = &[];

/// Baryon program running all event oracle scenarios in `ivp_events.json`.
const IVP_EVENTS_PROGRAM: &str = r#"from integrate import OdeResult, solve_ivp

Vec2 = Fixed[f64, (2,)]
Vec3 = Fixed[f64, (3,)]


def two_lin(t: f64, y: Vec2) -> Vec2:
    return Vec2(1.0, 2.0)


def ev_lin(t: f64, y: Vec2) -> Vec2:
    return Vec2(y[0] - 0.8, y[1] - 0.6)


def harm(t: f64, y: Array[f64, 1], w: f64) -> Array[f64, 1]:
    dy: Array[f64, 1] = Array.zeros(2)
    dy[0] = y[1]
    dy[1] = -w * w * y[0]
    return dy


def harm_ev(t: f64, y: Array[f64, 1], w: f64) -> Vec3:
    return Vec3(y[0], y[1] - 0.25, y[0] - 5.0)


def one_rhs(t: f64, y: f64) -> f64:
    return 1.0


def ev_y(t: f64, y: f64) -> f64:
    return y


def ev_t1(t: f64, y: f64) -> f64:
    return t - 1.0


def decay(t: f64, y: f64, k: f64) -> f64:
    return -k * y


def ev_decay(t: f64, y: f64, k: f64) -> f64:
    return y - 0.5


def ev_tan(t: f64, y: f64, k: f64) -> f64:
    d = t - 0.5
    return d * d


def blowup(t: f64, y: f64) -> f64:
    return y * y


def ev_blow(t: f64, y: f64) -> f64:
    return y - 10.0


def fmt_events(
    te_list: list[Array[f64, 1]] | None, ye_list: list[Array[f64, 2]] | None
) -> str:
    ev_parts: list[str] = []
    if te_list is not None and ye_list is not None:
        for i in range(len(te_list)):
            te_hex = hex_bytes(te_list[i].tobytes())
            s0 = ye_list[i].shape[0]
            s1 = ye_list[i].shape[1]
            ye_hex = hex_bytes(ye_list[i].tobytes())
            ev_parts.append(f"{len(te_list[i])}:{te_hex}:{s0}x{s1}:{ye_hex}")
    return ";".join(ev_parts)


def emit_ev(cid: str, r: Owned[OdeResult], ts_q: list[f64]):
    msg = r.message.replace("\n", "|")
    succ = "True" if r.success else "False"
    st = hex_bytes(r.t.tobytes())
    sy = hex_bytes(r.y.tobytes())
    r0 = r.y.shape[0]
    r1 = r.y.shape[1]
    meta = f"{r.status}\t{succ}\t{r.nfev}\t{r.njev}\t{r.nlu}\t{len(r.t)}\t{r0}\t{r1}"
    evs = fmt_events(r.t_events, r.y_events)
    sol_part = "NONE"
    sol = r.sol
    if sol is not None:
        sts = hex_bytes(sol.ts.tobytes())
        parts: list[str] = []
        for tq in ts_q:
            parts.append(hex_bytes(sol(tq).tobytes()))
        joined = ",".join(parts)
        sol_part = f"SOME\t{len(sol.ts)}\t{sts}\t{joined}"
    print(f"CASE\t{cid}\t{meta}\t{st}\t{sy}\t{sol_part}\t{evs}\t{msg}")


def run_by_method(
    tag: str, m: str, h_ts: Array[f64, 1], c_ts: Array[f64, 1]
) -> Raises[None, ValueError]:
    h0 = Array([1.0, 0.0])
    emit_ev(
        f"sim_fwd_{tag}",
        solve_ivp(
            two_lin, (0.0, 2.0), Vec2(0.0, 0.0), events=ev_lin, method=m,
            first_step=1.0, max_step=1.0, terminal=[1, 1], dense_output=True,
        ),
        [0.0, 0.3],
    )
    emit_ev(
        f"sim_bwd_{tag}",
        solve_ivp(
            two_lin, (2.0, 0.0), Vec2(2.0, 4.0), events=ev_lin, method=m,
            first_step=1.0, max_step=1.0, terminal=[1, 1], dense_output=True,
        ),
        [2.0, 0.8],
    )
    emit_ev(
        f"harm_three_{tag}",
        solve_ivp(
            harm, (0.0, 12.0), h0, events=harm_ev, method=m, args=(1.5,), t_eval=h_ts,
            dense_output=True, terminal=[2, 0, 0], direction=[1.0, -1.0, 0.0],
        ),
        [0.0, 2.0, 4.0],
    )
    emit_ev(
        f"single_cutoff_{tag}",
        solve_ivp(
            decay, (0.0, 5.0), 2.0, events=ev_decay, method=m, args=(0.5,),
            t_eval=c_ts, dense_output=True, terminal=True, direction=-1.0,
        ),
        [0.0, 2.0],
    )
    emit_ev(
        f"blowup_ev_{tag}",
        solve_ivp(blowup, (0.0, 2.0), 1.0, events=ev_blow, method=m),
        [],
    )


def main() -> Raises[None, ValueError]:
    h_ts = Array([
        0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
    ])
    c_ts = Array([0.0, 1.0, 2.0, 3.0])

    run_by_method("RK45", "RK45", h_ts, c_ts)
    run_by_method("DOP853", "DOP853", h_ts, c_ts)

    emit_ev(
        "ev_t0_term",
        solve_ivp(
            one_rhs, (0.0, 1.0), 0.0, events=ev_y, terminal=True, dense_output=True
        ),
        [],
    )
    emit_ev(
        "ev_t0_nonterm",
        solve_ivp(
            one_rhs, (0.0, 1.0), 0.0, events=ev_y, terminal=False, dense_output=True
        ),
        [],
    )
    emit_ev(
        "ev_empty_span_t0",
        solve_ivp(one_rhs, (1.0, 1.0), 0.0, events=ev_y, terminal=True),
        [],
    )
    emit_ev(
        "ev_step_bound_nt",
        solve_ivp(
            one_rhs, (0.0, 2.0), -1.0, events=ev_t1, first_step=1.0, max_step=1.0
        ),
        [],
    )
    emit_ev(
        "ev_step_bound_t_nodense",
        solve_ivp(
            one_rhs, (0.0, 2.0), -1.0, events=ev_t1, first_step=1.0, max_step=1.0,
            terminal=True, dense_output=False,
        ),
        [],
    )
    emit_ev(
        "ev_step_bound_t_dense",
        solve_ivp(
            one_rhs, (0.0, 2.0), -1.0, events=ev_t1, first_step=1.0, max_step=1.0,
            terminal=True, dense_output=True,
        ),
        [1.0],
    )
    emit_ev(
        "ev_tangent",
        solve_ivp(decay, (0.0, 1.0), 1.0, events=ev_tan, args=(1.0,)),
        [],
    )

    m_bad = "LSODA"
    try:
        _bad = solve_ivp(one_rhs, (0.0, 1.0), 0.0, events=ev_y, method=m_bad)
        print("CASE\tev_runtime_bad\tUNEXPECTED_OK")
    except ValueError as err:
        print(f"CASE\tev_runtime_bad\tERR\t{err.message}")
"#;

/// Verifies `t_events` and `y_events` chunks against `manifest["cases"][oracle_key]`.
fn check_events_payload(want: &Value, case: &str, evs_col: &str) -> Result<(), String> {
    let times_arr = want["t_events"]
        .as_array()
        .ok_or_else(|| format!("missing t_events for `{case}`"))?;
    let states_arr = want["y_events"]
        .as_array()
        .ok_or_else(|| format!("missing y_events for `{case}`"))?;
    let got_chunks: Vec<&str> = if evs_col.is_empty() {
        Vec::new()
    } else {
        evs_col.split(';').collect()
    };
    if got_chunks.len() != times_arr.len() {
        return Err(format!(
            "{case}: event count mismatch (got {}, want {})",
            got_chunks.len(),
            times_arr.len()
        ));
    }
    for (idx, chunk) in got_chunks.iter().enumerate() {
        let parts: Vec<&str> = chunk.split(':').collect();
        if parts.len() != 4 {
            return Err(format!("{case}: malformed event chunk `{chunk}`"));
        }
        let want_len = times_arr[idx]["len"].to_string();
        if parts[0] != want_len {
            return Err(format!(
                "{case}: t_events[{idx}] len mismatch (got {}, want {want_len})",
                parts[0]
            ));
        }
        let got_t = decode_f64_vec(parts[1])?;
        let want_t = decode_f64_vec(
            times_arr[idx]["hex"]
                .as_str()
                .ok_or_else(|| format!("missing t_events[{idx}] hex"))?,
        )?;
        compare_f64_slices(
            &format!("{case}.t_events[{idx}]"),
            &got_t,
            &want_t,
            1e-8,
            1e-12,
        )?;

        let s_arr = states_arr[idx]["shape"]
            .as_array()
            .ok_or_else(|| format!("missing y_events[{idx}] shape"))?;
        let want_shape = format!("{}x{}", s_arr[0], s_arr[1]);
        if parts[2] != want_shape {
            return Err(format!(
                "{case}: y_events[{idx}] shape mismatch (got {}, want {want_shape})",
                parts[2]
            ));
        }
        let got_y = decode_f64_vec(parts[3])?;
        let want_y = decode_f64_vec(
            states_arr[idx]["hex"]
                .as_str()
                .ok_or_else(|| format!("missing y_events[{idx}] hex"))?,
        )?;
        compare_f64_slices(
            &format!("{case}.y_events[{idx}]"),
            &got_y,
            &want_y,
            1e-8,
            1e-12,
        )?;
    }
    Ok(())
}

/// Checks one complete `solve_ivp(..., events=...)` result line against `ivp_events.json`.
fn check_ivp_events_case(
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    oracle_key: &str,
    sol_times: &[&str],
    skip_y_on_fail: bool,
) -> Result<(), String> {
    let payload = map
        .get(case)
        .ok_or_else(|| format!("missing output line for `{case}`"))?;
    let cols: Vec<&str> = payload.split('\t').collect();
    if cols.len() < 13 {
        return Err(format!(
            "malformed events payload ({} cols): `{payload}`",
            cols.len()
        ));
    }
    let want = &manifest["cases"][oracle_key];
    let (evs_idx, msg_idx) = if cols[10] == "SOME" {
        if cols.len() < 16 {
            return Err(format!("{case}: malformed SOME payload `{payload}`"));
        }
        (14, 15)
    } else {
        (11, 12)
    };
    let tight = (1e-8, 1e-12);
    let sol_checks: Vec<(&str, (f64, f64))> = sol_times.iter().map(|&t| (t, tight)).collect();
    check_ode_header_and_ty(
        &cols,
        want,
        case,
        oracle_key,
        msg_idx,
        skip_y_on_fail,
        tight,
    )?;
    check_ode_sol(&cols, want, case, oracle_key, tight, &sol_checks)?;
    check_events_payload(want, case, cols[evs_idx])
}

/// Invalid event option calls expected to panic at runtime.
const EVENT_PANIC_CASES: &[(&str, &str)] = &[
    (
        "term_len_mismatch",
        "solve_ivp(two_lin, (0.0, 2.0), Vec2(0.0, 0.0), events=ev_lin, terminal=[1])",
    ),
    (
        "term_negative",
        "solve_ivp(two_lin, (0.0, 2.0), Vec2(0.0, 0.0), events=ev_lin, terminal=[-1, 0])",
    ),
    (
        "dir_len_mismatch",
        "solve_ivp(two_lin, (0.0, 2.0), Vec2(0.0, 0.0), events=ev_lin, direction=[1.0])",
    ),
];

/// Runs a panicking `solve_ivp(..., events=...)` call and asserts non-zero exit with `panic:`.
fn check_event_panic(case: &str, call: &str) -> Result<(), String> {
    let program = format!(
        "from integrate import solve_ivp\n\nVec2 = Fixed[f64, (2,)]\n\n\n\
         def two_lin(t: f64, y: Vec2) -> Vec2:\n    return Vec2(1.0, 2.0)\n\n\n\
         def ev_lin(t: f64, y: Vec2) -> Vec2:\n    return Vec2(y[0] - 0.8, y[1] - 0.6)\n\n\n\
         def main() -> Raises[None, ValueError]:\n    r = {call}\n    print(r.status)\n"
    );
    let (code, _stdout, report) = run_baryon_panic(&format!("integrate-ev-{case}"), &program)?;
    if code != Some(101) || !report.starts_with("panic:") {
        return Err(format!(
            "expected exit 101 panic for `{case}`, got {code:?}: `{report}`"
        ));
    }
    Ok(())
}

/// Differential checks for `solve_ivp(..., events=...)` across `RK45`, `DOP853`, simultaneous
/// and tangent events, boundary zeros, runtime `method`, and failures against `ivp_events.json`.
#[test]
fn solve_ivp_events_match_scipy() {
    let manifest = load_manifest("ivp_events.json").expect("load ivp_events.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{IVP_EVENTS_PROGRAM}");
    let stdout = run_baryon("integrate-ivp-events", &program).expect("run ivp_events program");
    let map = parse_cases(&stdout).expect("parse ivp_events cases");

    let mut results = Vec::new();
    for m in ["RK45", "DOP853"] {
        let specs: [(&str, &[&str], bool); 5] = [
            ("sim_fwd", &["0.0", "0.3"], false),
            ("sim_bwd", &["2.0", "0.8"], false),
            ("harm_three", &["0.0", "2.0", "4.0"], false),
            ("single_cutoff", &["0.0", "2.0"], false),
            ("blowup_ev", &[], true),
        ];
        for (stem, ts, skip_y) in specs {
            let cid = format!("{stem}_{m}");
            let res = check_ivp_events_case(&map, &manifest, &cid, &cid, ts, skip_y);
            results.push((cid, res));
        }
    }
    let singles: [(&str, &[&str]); 7] = [
        ("ev_t0_term", &[]),
        ("ev_t0_nonterm", &[]),
        ("ev_empty_span_t0", &[]),
        ("ev_step_bound_nt", &[]),
        ("ev_step_bound_t_nodense", &[]),
        ("ev_step_bound_t_dense", &["1.0"]),
        ("ev_tangent", &[]),
    ];
    for (cid, ts) in singles {
        let res = check_ivp_events_case(&map, &manifest, cid, cid, ts, false);
        results.push((cid.to_owned(), res));
    }
    let bad_res = match map.get("ev_runtime_bad") {
        Some(line) if line.starts_with("ERR\t") && line.contains("'RK45', 'DOP853'") => Ok(()),
        Some(other) => Err(format!("unexpected ev_runtime_bad `{other}`")),
        None => Err("missing output line for `ev_runtime_bad`".to_owned()),
    };
    results.push(("ev_runtime_bad".to_owned(), bad_res));

    assert_oracle_results("integrate_ivp_events", KNOWN_IVP_EVENTS, &results);
}

/// Invalid event-argument panics and compile-time checks for `solve_ivp(..., events=...)`.
#[test]
fn solve_ivp_events_invalid_inputs_panic_and_reject_bad_calls() {
    let mut results = Vec::new();
    for &(case, call) in EVENT_PANIC_CASES {
        results.push((case.to_owned(), check_event_panic(case, call)));
    }
    assert_oracle_results("integrate_ivp_event_panics", KNOWN_EVENT_PANICS, &results);

    let pos_err = run_baryon_compile_error(
        "integrate-ev-pos",
        "from integrate import solve_ivp\n\n\
         def f(t: f64, y: f64) -> f64:\n    return -y\n\n\
         def main() -> Raises[None, ValueError]:\n    \
         print(solve_ivp(f, (0.0, 1.0), 1.0, \"RK45\", events=f).status)\n",
    )
    .expect("positional method beside events should fail compilation");
    assert!(pos_err.contains("events="), "unexpected err:\n{pos_err}");

    let lit_err = run_baryon_compile_error(
        "integrate-ev-badlit",
        "from integrate import solve_ivp\n\n\
         def f(t: f64, y: f64) -> f64:\n    return -y\n\n\
         def main() -> Raises[None, ValueError]:\n    \
         print(solve_ivp(f, (0.0, 1.0), 1.0, events=f, method=\"LSODA\").status)\n",
    )
    .expect("unknown method literal with events should fail compilation");
    assert!(lit_err.contains("LSODA"), "unexpected err:\n{lit_err}");

    let term_err = run_baryon_compile_error(
        "integrate-ev-scalarterm",
        "from integrate import solve_ivp\n\n\
         def f(t: f64, y: f64) -> f64:\n    return y\n\n\
         def main() -> Raises[None, ValueError]:\n    \
         print(solve_ivp(f, (0.0, 2.0), 0.0, events=f, terminal=-1).status)\n",
    )
    .expect("int terminal on scalar event should fail compilation");
    assert!(
        term_err.contains("terminal") && term_err.contains("i64"),
        "unexpected err:\n{term_err}"
    );
}
