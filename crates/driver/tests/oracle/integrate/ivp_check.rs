//! Shared `OdeResult` and `OdeSolution` verification helpers used by [`super::ivp`] and
//! [`super::ivp_events`].

use super::{compare_f64_slices, decode_f64_vec};
use serde_json::Value;

/// Checks `OdeResult` header counts, status, message, `t`, and `y` against a JSON oracle entry.
///
/// # Errors
///
/// Returns a diagnostic message on any metadata, count, shape, time, or state mismatch.
pub(crate) fn check_ode_header_and_ty(
    cols: &[&str],
    want: &Value,
    case: &str,
    oracle_key: &str,
    msg_idx: usize,
    skip_y_on_fail: bool,
    mesh_tol: (f64, f64),
) -> Result<(), String> {
    let want_status = want["status"].to_string();
    let want_succ = if want["success"].as_bool() == Some(true) {
        "True"
    } else {
        "False"
    };
    let want_shape = want["y_shape"]
        .as_array()
        .ok_or_else(|| format!("missing y_shape for `{oracle_key}`"))?;
    let want_r0 = want_shape[0].to_string();
    let want_r1 = want_shape[1].to_string();
    let want_msg = want["message"]
        .as_str()
        .ok_or_else(|| format!("missing message for `{oracle_key}`"))?;
    if (cols[0], cols[1], cols[6], cols[7], cols[msg_idx])
        != (
            want_status.as_str(),
            want_succ,
            want_r0.as_str(),
            want_r1.as_str(),
            want_msg,
        )
    {
        return Err(format!(
            "metadata mismatch for `{case}`: got ({}, {}, {}x{}, `{}`), want ({}, {}, \
             {}x{}, `{}`)",
            cols[0],
            cols[1],
            cols[6],
            cols[7],
            cols[msg_idx],
            want_status,
            want_succ,
            want_r0,
            want_r1,
            want_msg
        ));
    }
    for (label, idx, field) in [
        ("nfev", 2, "nfev"),
        ("njev", 3, "njev"),
        ("nlu", 4, "nlu"),
        ("len_t", 5, "len_t"),
    ] {
        let w = want[field].to_string();
        if cols[idx] != w {
            return Err(format!(
                "{case}: {label} mismatch (got {}, want {w})",
                cols[idx]
            ));
        }
    }
    let got_t = decode_f64_vec(cols[8])?;
    let want_t = decode_f64_vec(
        want["t_hex"]
            .as_str()
            .ok_or_else(|| format!("missing t_hex for `{oracle_key}`"))?,
    )?;
    compare_f64_slices(
        &format!("{case}.t"),
        &got_t,
        &want_t,
        mesh_tol.0,
        mesh_tol.1,
    )?;
    if !skip_y_on_fail {
        let got_y = decode_f64_vec(cols[9])?;
        let want_y = decode_f64_vec(
            want["y_hex"]
                .as_str()
                .ok_or_else(|| format!("missing y_hex for `{oracle_key}`"))?,
        )?;
        compare_f64_slices(
            &format!("{case}.y"),
            &got_y,
            &want_y,
            mesh_tol.0,
            mesh_tol.1,
        )?;
    }
    Ok(())
}

/// Checks `OdeSolution` (`sol.ts` and `sol(t)` evaluations) against a JSON oracle entry.
///
/// # Errors
///
/// Returns a diagnostic message on presence, knot, or evaluated state mismatch.
pub(crate) fn check_ode_sol(
    cols: &[&str],
    want: &Value,
    case: &str,
    oracle_key: &str,
    ts_tol: (f64, f64),
    sol_checks: &[(&str, (f64, f64))],
) -> Result<(), String> {
    if let Some(want_sol) = want["sol"].as_object() {
        if cols[10] != "SOME" || cols.len() < 14 {
            return Err(format!("{case}: expected sol present, got `{}`", cols[10]));
        }
        let want_ts_len = want_sol["len_ts"].to_string();
        if cols[11] != want_ts_len {
            return Err(format!(
                "{case}: sol.ts len mismatch (got {}, want {want_ts_len})",
                cols[11]
            ));
        }
        let got_ts = decode_f64_vec(cols[12])?;
        let want_ts = decode_f64_vec(
            want_sol["ts_hex"]
                .as_str()
                .ok_or_else(|| format!("missing ts_hex for `{oracle_key}`"))?,
        )?;
        compare_f64_slices(
            &format!("{case}.sol.ts"),
            &got_ts,
            &want_ts,
            ts_tol.0,
            ts_tol.1,
        )?;
        let eval_strs: Vec<&str> = if cols[13].is_empty() {
            Vec::new()
        } else {
            cols[13].split(',').collect()
        };
        if eval_strs.len() != sol_checks.len() {
            return Err(format!(
                "{case}: sol eval count mismatch (got {}, want {})",
                eval_strs.len(),
                sol_checks.len()
            ));
        }
        for (&(tq, (rel, abs)), hex_s) in sol_checks.iter().zip(eval_strs) {
            let got_v = decode_f64_vec(hex_s)?;
            let want_v = decode_f64_vec(
                want_sol["evals"][tq]["hex"]
                    .as_str()
                    .ok_or_else(|| format!("missing sol eval `{tq}` for `{oracle_key}`"))?,
            )?;
            compare_f64_slices(&format!("{case}.sol({tq})"), &got_v, &want_v, rel, abs)?;
        }
    } else if cols[10] != "NONE" {
        return Err(format!("{case}: expected sol NONE, got `{}`", cols[10]));
    }
    Ok(())
}
