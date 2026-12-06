//! Differential oracle tests for `optimize.minimize_scalar` (roadmap `3.20.1`) against `SciPy`
//! (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HELPERS, Tol, check_text_eq, compare_f64, decode_f64, escape_text, json_bool, json_i64,
    json_str, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches for `minimize_scalar`.
const KNOWN_MINIMIZE_SCALAR: &[KnownMismatch] = &[];

/// Baryon program exercising `"brent"`, `"golden"`, and `"bounded"` modes of `minimize_scalar`.
const MINIMIZE_SCALAR_PROGRAM: &str = r#"from math import cos, exp, log, nan
from optimize import MinimizeScalarResult, minimize_scalar


def well_left(x: f64) -> f64:
    return (x + 50.0) * (x + 50.0) + 3.0


def well_right(x: f64) -> f64:
    return (x - 50.0) * (x - 50.0) - 2.0


def quartic(x: f64, a: f64, b: f64) -> f64:
    return (x - a) * (x - a) * (x * x + b) + x


def flat_fn(x: f64) -> f64:
    return 7.0


def mono_line(x: f64) -> f64:
    return 2.0 * x - 1.0


def nan_mid_brent(x: f64) -> f64:
    return nan if abs(x) < 0.05 else x * x + 1.0


def nan_bounded_mid(x: f64) -> f64:
    return nan if x > -0.6 and x < 0.6 else x * x + 1.0


def nan_bracket_walk(x: f64) -> f64:
    return nan if x > 1.2 else (x - 3.0) * (x - 3.0)


def quad(x: f64) -> f64:
    return (x - 2.0) * (x - 2.0) + 1.0


def edge_left(x: f64) -> f64:
    return (x + 2.0) * (x + 2.0)


def edge_right(x: f64) -> f64:
    return (x - 10.0) * (x - 10.0)


def cos_well(x: f64) -> f64:
    return x * x - 3.0 * cos(x)


def exp_well(x: f64) -> f64:
    return exp(x) - 2.0 * x


def xlogx(x: f64) -> f64:
    return x * log(x)


def emit(tag: str, res: MinimizeScalarResult):
    nums = f"{hex_f64(res.x)}\t{hex_f64(res.fun)}\t{res.nit}\t{res.nfev}\t{res.status}"
    print(f"CASE\t{tag}\t{nums}\t{res.success}\t{esc(res.message)}")


def main() -> Raises[None, ValueError | RuntimeError]:
    emit("brent.walk_left", minimize_scalar(well_left))
    emit("brent.walk_right", minimize_scalar(well_right))
    emit("brent.walk_2pt_swap", minimize_scalar(quad, [0.0, 3.0]))
    emit("brent.walk_2pt_noswap", minimize_scalar(quad, [3.0, 0.0]))
    emit("brent.bracket3_rev", minimize_scalar(quad, [5.0, 2.0, -5.0]))
    emit(
        "brent.bracket3_args",
        minimize_scalar(quartic, [-4.0, 1.5, 4.0], args=(1.5, 2.0)),
    )
    emit("brent.tol_precedence", minimize_scalar(quad, tol=1e-2, xtol=1e-9))
    emit("brent.tol_fallback", minimize_scalar(quad, tol=1e-5))
    emit("brent.xtol_zero", minimize_scalar(quad, [0.0, 2.5, 4.0], xtol=0.0))
    emit("brent.maxiter_zero", minimize_scalar(well_right, maxiter=0))
    emit("brent.maxiter_one", minimize_scalar(well_right, maxiter=1))
    emit("brent.flat_unbracketed", minimize_scalar(flat_fn))
    emit("brent.nan_walk_unbracketed", minimize_scalar(nan_bracket_walk))
    emit("brent.nan_mid_search", minimize_scalar(nan_mid_brent, [-2.0, 0.5, 2.0]))

    emit("golden.walk_right", minimize_scalar(well_right, method="golden"))
    emit(
        "golden.bracket3_args",
        minimize_scalar(quartic, [-4.0, 1.5, 4.0], args=(1.5, 2.0), method="golden"),
    )
    emit("golden.tol_precedence", minimize_scalar(quad, method="golden", tol=1e-2, xtol=1e-9))
    emit("golden.neg_xtol", minimize_scalar(quad, method="golden", xtol=-1.0))
    emit("golden.maxiter_zero", minimize_scalar(well_right, method="golden", maxiter=0))
    emit("golden.maxiter_three", minimize_scalar(well_right, method="golden", maxiter=3))
    emit("golden.flat_unbracketed", minimize_scalar(flat_fn, [2.0, 3.0], method="golden"))

    emit("bounded.interior", minimize_scalar(quad, bounds=(-1.0, 5.0)))
    emit("bounded.edge_left", minimize_scalar(edge_left, bounds=(0.0, 5.0)))
    emit("bounded.edge_right", minimize_scalar(edge_right, bounds=(0.0, 5.0)))
    emit("bounded.degenerate_eq", minimize_scalar(quad, bounds=(2.0, 2.0)))
    emit("bounded.neg_bounds", minimize_scalar(well_left, bounds=(-60.0, -40.0)))
    emit("bounded.wide", minimize_scalar(quad, bounds=(-1e4, 1e4), method="bounded"))
    emit(
        "bounded.narrow",
        minimize_scalar(quad, bounds=(1.0, 1.0 + 1e-7), method="bounded", tol=1e-12),
    )
    emit(
        "bounded.tol_precedence",
        minimize_scalar(quad, bounds=(-1.0, 5.0), tol=1e-1, xatol=1e-9),
    )
    emit("bounded.maxiter_zero", minimize_scalar(quad, bounds=(-1.0, 5.0), maxiter=0))
    emit("bounded.maxiter_one", minimize_scalar(quad, bounds=(-1.0, 5.0), maxiter=1))
    emit("bounded.nan_mid", minimize_scalar(nan_bounded_mid, bounds=(-2.0, 2.0), method="bounded"))

    emit("trans.cos_well_brent", minimize_scalar(cos_well, [-2.0, 0.0, 2.0]))
    emit("trans.exp_well_golden", minimize_scalar(exp_well, [-2.0, 0.5, 3.0], method="golden"))
    emit(
        "trans.xlogx_bounded",
        minimize_scalar(xlogx, bounds=(0.01, 5.0), method="bounded", xatol=1e-12),
    )

    try:
        minimize_scalar(mono_line)
    except RuntimeError as err:
        print(f"CASE\terr.walk_overflow_monotone\tRuntimeError:{esc(err.message)}")
    try:
        minimize_scalar(mono_line, [0.0, 1.0, 2.0])
    except ValueError as err:
        print(f"CASE\terr.invalid_bracket3_gt\tValueError:{esc(err.message)}")
    try:
        minimize_scalar(flat_fn, [0.0, 1.0, 2.0])
    except ValueError as err:
        print(f"CASE\terr.invalid_bracket3_eq\tValueError:{esc(err.message)}")
"#;

/// Checks one `minimize_scalar` result line against `manifest["cases"][case]`.
fn check_min_scalar(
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
        if fields.len() != 7 {
            return Err(format!("{case}: expected 7 fields, got `{payload}`"));
        }
        let want = &manifest["cases"][case];
        compare_f64(
            &format!("{case}.x"),
            decode_f64(fields[0])?,
            decode_f64(json_str(&want["x"], "hex")?)?,
            tol,
        )?;
        compare_f64(
            &format!("{case}.fun"),
            decode_f64(fields[1])?,
            decode_f64(json_str(&want["fun"], "hex")?)?,
            tol,
        )?;
        let got_nit: i64 = fields[2]
            .parse()
            .map_err(|err| format!("{case}: bad nit `{}`: {err}", fields[2]))?;
        let want_nit = json_i64(want, "nit")?;
        if got_nit != want_nit {
            return Err(format!("{case}.nit: got {got_nit}, want {want_nit}"));
        }
        let got_nfev: i64 = fields[3]
            .parse()
            .map_err(|err| format!("{case}: bad nfev `{}`: {err}", fields[3]))?;
        let want_nfev = json_i64(want, "nfev")?;
        if got_nfev != want_nfev {
            return Err(format!("{case}.nfev: got {got_nfev}, want {want_nfev}"));
        }
        let want_status = match want["status"].as_i64() {
            Some(v) => v.to_string(),
            None => "None".to_owned(),
        };
        if fields[4] != want_status {
            return Err(format!(
                "{case}.status: got `{}`, want `{want_status}`",
                fields[4]
            ));
        }
        let want_succ = if json_bool(want, "success")? {
            "True"
        } else {
            "False"
        };
        if fields[5] != want_succ {
            return Err(format!(
                "{case}.success: got `{}`, want `{want_succ}`",
                fields[5]
            ));
        }
        let want_msg = escape_text(json_str(want, "message")?);
        if fields[6] != want_msg {
            return Err(format!(
                "{case}.message: got `{}`, want `{want_msg}`",
                fields[6]
            ));
        }
        Ok(())
    })();
    results.push((case.to_owned(), outcome));
}

/// Checks one transcendental minimum against `mpmath` 50-digit reference values.
fn check_mpmath_min(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    x_tol: Tol,
) {
    let mp_id = format!("mpmath.{case}");
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let fields: Vec<&str> = payload.split('\t').collect();
        if fields.len() != 7 {
            return Err(format!("{mp_id}: expected 7 fields"));
        }
        let want = &manifest["mpmath_minima"][case];
        compare_f64(
            &format!("{mp_id}.x"),
            decode_f64(fields[0])?,
            decode_f64(json_str(&want["x"], "hex")?)?,
            x_tol,
        )?;
        compare_f64(
            &format!("{mp_id}.fun"),
            decode_f64(fields[1])?,
            decode_f64(json_str(&want["fun"], "hex")?)?,
            Tol::approx(1e-11, 1e-11),
        )?;
        Ok(())
    })();
    results.push((mp_id, outcome));
}

/// Verifies `minimize_scalar` across `"brent"`, `"golden"`, and `"bounded"` against `SciPy` and
/// `mpmath`.
#[test]
fn optimize_minimize_scalar_matches_scipy_and_mpmath() {
    let manifest = load_manifest("minimize_scalar.json").unwrap();
    let program = format!("{BARYON_HELPERS}\n{MINIMIZE_SCALAR_PROGRAM}");
    let stdout = run_baryon("optimize-minimize-scalar", &program).unwrap();
    let map = parse_cases(&stdout).unwrap();
    let mut results = Vec::new();

    for case in [
        "brent.walk_left",
        "brent.walk_right",
        "brent.walk_2pt_swap",
        "brent.walk_2pt_noswap",
        "brent.bracket3_rev",
        "brent.bracket3_args",
        "brent.tol_precedence",
        "brent.tol_fallback",
        "brent.xtol_zero",
        "brent.maxiter_zero",
        "brent.maxiter_one",
        "brent.flat_unbracketed",
        "brent.nan_walk_unbracketed",
        "brent.nan_mid_search",
        "golden.walk_right",
        "golden.bracket3_args",
        "golden.tol_precedence",
        "golden.neg_xtol",
        "golden.maxiter_zero",
        "golden.maxiter_three",
        "golden.flat_unbracketed",
        "bounded.interior",
        "bounded.edge_left",
        "bounded.edge_right",
        "bounded.degenerate_eq",
        "bounded.neg_bounds",
        "bounded.wide",
        "bounded.narrow",
        "bounded.tol_precedence",
        "bounded.maxiter_zero",
        "bounded.maxiter_one",
        "bounded.nan_mid",
    ] {
        check_min_scalar(&mut results, &map, &manifest, case, Tol::EXACT);
    }

    for (case, mp_xtol) in [
        ("trans.cos_well_brent", Tol::approx(1e-7, 1e-7)),
        ("trans.exp_well_golden", Tol::approx(1e-7, 1e-7)),
        ("trans.xlogx_bounded", Tol::approx(1e-7, 1e-7)),
    ] {
        check_min_scalar(
            &mut results,
            &map,
            &manifest,
            case,
            Tol::approx(1e-12, 1e-12),
        );
        check_mpmath_min(&mut results, &map, &manifest, case, mp_xtol);
    }

    for err_key in [
        "walk_overflow_monotone",
        "invalid_bracket3_gt",
        "invalid_bracket3_eq",
    ] {
        let node = &manifest["errors"][err_key];
        let want = format!(
            "{}:{}",
            node["type"].as_str().unwrap(),
            node["message"].as_str().unwrap()
        );
        check_text_eq(&mut results, &map, &format!("err.{err_key}"), &want);
    }

    assert_oracle_results("optimize::minimize_scalar", KNOWN_MINIMIZE_SCALAR, &results);
}
