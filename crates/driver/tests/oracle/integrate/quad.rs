//! Differential oracle tests for `integrate.quad` without weights (`QAGS`, `QAGP`, `QAGI`)
//! against `scipy.integrate` (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HEX_HELPERS, check_quad_err, check_quad_ok, load_manifest, parse_cases, run_baryon,
    run_baryon_panic,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;

/// Known differential mismatches for unweighted `quad`.
const KNOWN_QUAD: &[KnownMismatch] = &[];

/// Known differential mismatches for invalid-input `quad` panics.
const KNOWN_QUAD_PANICS: &[KnownMismatch] = &[];

/// Success and `IntegrationError` cases for unweighted `quad`, emitted as `CASE\t...` lines.
const QUAD_PROGRAM: &str = r#"from math import cos, exp, inf, log, sin, sqrt
from integrate import IntegrationError, quad


def gauss_cos(x: f64) -> f64:
    return exp(-x * x) * cos(5.0 * x)


def sharp_lorentz(x: f64) -> f64:
    d = x - 0.37
    return 1.0 / (1e-4 + d * d)


def alg_ends(x: f64) -> f64:
    return (x - 1.0) ** (-0.7) * (3.0 - x) ** (-0.4)


def log_interior(x: f64) -> f64:
    return log(abs(x - 0.4))


def jump_discont(x: f64) -> f64:
    return 1.0 if x < 0.3 else -2.0


def multi_kinks(x: f64) -> f64:
    return abs(x - 0.2) + (2.0 if x > 0.7 else 0.0)


def sq(x: f64) -> f64:
    return x * x


def exp_sin(x: f64) -> f64:
    return exp(-x) * sin(3.0 * x)


def runge(x: f64) -> f64:
    return 1.0 / (1.0 + 25.0 * x * x)


def multi_args(x: f64, scale: f64, n: i64, flip: bool) -> f64:
    val = scale * exp(-0.5 * x) * cos(f64(n) * x)
    return -val if flip else val


def shifted_gauss(x: f64) -> f64:
    d = x - 4.0
    return exp(-d * d)


def heavy_tail(x: f64) -> f64:
    return 1.0 / (1.0 + x * x * x * x)


def exp2(x: f64) -> f64:
    return exp(-2.0 * x)


def lorentz(x: f64) -> f64:
    return 1.0 / (1.0 + x * x)


def inv_root_tail(x: f64) -> f64:
    return 1.0 / ((1.0 + x) * sqrt(x))


def exp_fn(x: f64) -> f64:
    return exp(x)


def shifted_lorentz(x: f64) -> f64:
    d = x - 1.0
    return 1.0 / (1.0 + d * d)


def pole(x: f64) -> f64:
    return 1.0 / (1.000000000000001 - x)


def eighth(x: f64) -> f64:
    return 1.0 / (sqrt(sqrt(sqrt(x))) ** 7)


def steep(x: f64) -> f64:
    return 1.0 / (x * sqrt(x))


def inv_1px(x: f64) -> f64:
    return 1.0 / (1.0 + x)


def cos20(x: f64) -> f64:
    return cos(20.0 * x)


def jump37(x: f64) -> f64:
    return 1.0 if x < 0.37 else 0.0


def cos_fn(x: f64) -> f64:
    return cos(x)


def gauss(x: f64) -> f64:
    return exp(-x * x)


def emit_ok(cid: str, res: tuple[f64, f64]):
    print(f"CASE\t{cid}\tOK\t{hex_f64(res[0])}\t{hex_f64(res[1])}")


def emit_err(cid: str, err: IntegrationError):
    msg = err.message.replace("\n", "|")
    print(f"CASE\t{cid}\tERR\tIntegrationError\t{msg}")


def main():
    empty_pts: list[f64] = []
    try:
        emit_ok("smooth_gauss_cos", quad(gauss_cos, 0.0, 3.0))
    except IntegrationError as err:
        emit_err("smooth_gauss_cos", err)
    try:
        emit_ok("reversed_smooth", quad(gauss_cos, 3.0, 0.0))
    except IntegrationError as err:
        emit_err("reversed_smooth", err)
    try:
        emit_ok("sharp_lorentz", quad(sharp_lorentz, -1.0, 2.0))
    except IntegrationError as err:
        emit_err("sharp_lorentz", err)
    try:
        emit_ok("zero_width_finite", quad(gauss_cos, 2.5, 2.5))
    except IntegrationError as err:
        emit_err("zero_width_finite", err)
    try:
        emit_ok("zero_width_pos_inf", quad(lorentz, inf, inf))
    except IntegrationError as err:
        emit_err("zero_width_pos_inf", err)
    try:
        emit_ok("zero_width_neg_inf", quad(lorentz, -inf, -inf))
    except IntegrationError as err:
        emit_err("zero_width_neg_inf", err)
    try:
        emit_ok("zero_width_bad_lim0", quad(sq, 1.0, 1.0, limit=0))
    except IntegrationError as err:
        emit_err("zero_width_bad_lim0", err)
    try:
        emit_ok("zero_width_bad_pts", quad(sq, 1.0, 1.0, points=[5.0]))
    except IntegrationError as err:
        emit_err("zero_width_bad_pts", err)
    try:
        emit_ok("alg_sing_ends", quad(alg_ends, 1.0, 3.0))
    except IntegrationError as err:
        emit_err("alg_sing_ends", err)
    try:
        emit_ok("log_interior_no_pts", quad(log_interior, 0.0, 1.0))
    except IntegrationError as err:
        emit_err("log_interior_no_pts", err)
    try:
        emit_ok("log_interior_pts", quad(log_interior, 0.0, 1.0, points=[0.4]))
    except IntegrationError as err:
        emit_err("log_interior_pts", err)
    try:
        emit_ok("jump_discont_pts", quad(jump_discont, 0.0, 1.0, points=[0.3]))
    except IntegrationError as err:
        emit_err("jump_discont_pts", err)
    try:
        pts = [0.7, 0.2, 0.7, -1.0, 0.0, 1.0, 5.0]
        emit_ok("multi_kinks_pts", quad(multi_kinks, 0.0, 1.0, points=pts))
    except IntegrationError as err:
        emit_err("multi_kinks_pts", err)
    try:
        emit_ok("multi_kinks_rev", quad(multi_kinks, 1.0, 0.0, points=[0.2, 0.7]))
    except IntegrationError as err:
        emit_err("multi_kinks_rev", err)
    try:
        emit_ok("points_empty_lim1", quad(sq, 0.0, 3.0, points=empty_pts, limit=1))
    except IntegrationError as err:
        emit_err("points_empty_lim1", err)
    try:
        emit_ok("points_oob_lim50", quad(sq, 0.0, 3.0, points=[1.0, 5.0], limit=50))
    except IntegrationError as err:
        emit_err("points_oob_lim50", err)
    try:
        emit_ok("tol_tight", quad(exp_sin, 0.0, 4.0, epsabs=0.0, epsrel=1e-13))
    except IntegrationError as err:
        emit_err("tol_tight", err)
    try:
        emit_ok("tol_abs_only", quad(exp_sin, 0.0, 4.0, epsabs=1e-12, epsrel=0.0))
    except IntegrationError as err:
        emit_err("tol_abs_only", err)
    try:
        emit_ok("tol_neg_epsabs", quad(sq, 0.0, 3.0, epsabs=-1.0, epsrel=1e-8))
    except IntegrationError as err:
        emit_err("tol_neg_epsabs", err)
    try:
        emit_ok("tol_loose", quad(runge, -1.0, 1.0, epsabs=1e-2, epsrel=1e-2))
    except IntegrationError as err:
        emit_err("tol_loose", err)
    try:
        emit_ok("args_multi", quad(multi_args, 0.0, 2.0, args=(2.5, 4, True)))
    except IntegrationError as err:
        emit_err("args_multi", err)
    try:
        emit_ok("inf_shifted_gauss", quad(shifted_gauss, -inf, inf))
    except IntegrationError as err:
        emit_err("inf_shifted_gauss", err)
    try:
        emit_ok("inf_heavy_tail", quad(heavy_tail, -inf, inf))
    except IntegrationError as err:
        emit_err("inf_heavy_tail", err)
    try:
        emit_ok("inf_shifted_rev", quad(shifted_gauss, inf, -inf))
    except IntegrationError as err:
        emit_err("inf_shifted_rev", err)
    try:
        emit_ok("right_pos_exp", quad(exp2, 1.5, inf))
    except IntegrationError as err:
        emit_err("right_pos_exp", err)
    try:
        emit_ok("right_neg_lorentz", quad(lorentz, -2.0, inf))
    except IntegrationError as err:
        emit_err("right_neg_lorentz", err)
    try:
        emit_ok("right_sing_root", quad(inv_root_tail, 0.0, inf))
    except IntegrationError as err:
        emit_err("right_sing_root", err)
    try:
        emit_ok("right_rev", quad(lorentz, inf, -2.0))
    except IntegrationError as err:
        emit_err("right_rev", err)
    try:
        emit_ok("left_neg_exp", quad(exp_fn, -inf, -2.0))
    except IntegrationError as err:
        emit_err("left_neg_exp", err)
    try:
        emit_ok("left_pos_lorentz", quad(shifted_lorentz, -inf, 3.0))
    except IntegrationError as err:
        emit_err("left_pos_lorentz", err)
    try:
        emit_ok("left_rev", quad(shifted_lorentz, 3.0, -inf))
    except IntegrationError as err:
        emit_err("left_rev", err)
    try:
        emit_ok("err_dup_pts_lim2", quad(sq, 0.0, 3.0, points=[1.0, 1.0], limit=2))
    except IntegrationError as err:
        emit_err("err_dup_pts_lim2", err)
    try:
        emit_ok("err_limit1_osc", quad(cos20, 0.0, 3.0, limit=1))
    except IntegrationError as err:
        emit_err("err_limit1_osc", err)
    try:
        emit_ok("err_limit5_jump", quad(jump37, 0.0, 1.0, limit=5))
    except IntegrationError as err:
        emit_err("err_limit5_jump", err)
    try:
        emit_ok("err_roundoff", quad(sq, 0.0, 1.0, epsabs=1e-300, epsrel=1e-14))
    except IntegrationError as err:
        emit_err("err_roundoff", err)
    try:
        emit_ok("err_bad_behavior", quad(pole, 0.0, 1.0))
    except IntegrationError as err:
        emit_err("err_bad_behavior", err)
    try:
        emit_ok("err_no_conv", quad(eighth, 0.0, 1.0, epsabs=1e-300, epsrel=3e-15))
    except IntegrationError as err:
        emit_err("err_no_conv", err)
    try:
        emit_ok("err_divergent", quad(steep, 0.0, 1.0))
    except IntegrationError as err:
        emit_err("err_divergent", err)
    try:
        emit_ok("err_inf_div", quad(inv_1px, 0.0, inf))
    except IntegrationError as err:
        emit_err("err_inf_div", err)
    try:
        emit_ok("err_inf_osc", quad(cos_fn, 0.0, inf))
    except IntegrationError as err:
        emit_err("err_inf_osc", err)
    try:
        emit_ok("err_inf_lim2", quad(gauss, -inf, inf, limit=2))
    except IntegrationError as err:
        emit_err("err_inf_lim2", err)
"#;

/// Case identifiers in `quad.json` expected to succeed against `SciPy` and `mpmath`.
const QUAD_OK_CASES: &[&str] = &[
    "smooth_gauss_cos",
    "reversed_smooth",
    "sharp_lorentz",
    "zero_width_finite",
    "zero_width_pos_inf",
    "zero_width_neg_inf",
    "zero_width_bad_lim0",
    "zero_width_bad_pts",
    "alg_sing_ends",
    "log_interior_no_pts",
    "log_interior_pts",
    "jump_discont_pts",
    "multi_kinks_pts",
    "multi_kinks_rev",
    "points_empty_lim1",
    "points_oob_lim50",
    "tol_tight",
    "tol_abs_only",
    "tol_neg_epsabs",
    "tol_loose",
    "args_multi",
    "inf_shifted_gauss",
    "inf_heavy_tail",
    "inf_shifted_rev",
    "right_pos_exp",
    "right_neg_lorentz",
    "right_sing_root",
    "right_rev",
    "left_neg_exp",
    "left_pos_lorentz",
    "left_rev",
];

/// Case identifiers in `quad.json` expected to raise `IntegrationError` with `SciPy`'s warning.
const QUAD_ERR_CASES: &[&str] = &[
    "err_dup_pts_lim2",
    "err_limit1_osc",
    "err_limit5_jump",
    "err_roundoff",
    "err_bad_behavior",
    "err_no_conv",
    "err_divergent",
    "err_inf_div",
    "err_inf_osc",
    "err_inf_lim2",
];

/// Invalid-argument `quad` calls expected to panic with `SciPy`'s `ValueError` message.
const QUAD_PANIC_CASES: &[(&str, &str)] = &[
    ("panic_limit0", "quad(sq, 0.0, 3.0, limit=0)"),
    ("panic_limit_neg", "quad(sq, 0.0, 3.0, limit=-1)"),
    (
        "panic_tight_eps",
        "quad(sq, 0.0, 3.0, epsabs=0.0, epsrel=1e-15)",
    ),
    (
        "panic_pts_eq_lim",
        "quad(sq, 0.0, 3.0, points=[1.0, 2.0], limit=2)",
    ),
    (
        "panic_pts_oob_lim1",
        "quad(sq, 0.0, 3.0, points=[1.0, 5.0], limit=1)",
    ),
    ("panic_pts_inf", "quad(sq, 0.0, inf, points=[1.0])"),
];

/// Checks a single panicking `quad` call against `manifest["cases"][case]["message"]`.
fn check_quad_panic(manifest: &Value, case: &str, call: &str) -> Result<(), String> {
    let want_msg = manifest["cases"][case]["message"]
        .as_str()
        .ok_or_else(|| format!("missing exception message for `{case}`"))?;
    let program = format!(
        "from math import inf\nfrom integrate import IntegrationError, quad\n\n\n\
         def sq(x: f64) -> f64:\n    return x * x\n\n\n\
         def main() -> Raises[None, IntegrationError]:\n    print({call})\n"
    );
    let (code, _stdout, report) = run_baryon_panic(&format!("integrate-{case}"), &program)?;
    if code != Some(101) {
        return Err(format!(
            "expected exit code 101, got {code:?}; report: {report}"
        ));
    }
    let first_line = report.lines().next().unwrap_or("");
    let expected = if case == "panic_pts_eq_lim" {
        "Number of break points must be less than subinterval limit"
    } else {
        want_msg
    };
    if !first_line.contains(expected) {
        return Err(format!(
            "panic `{first_line}` did not contain expected message `{expected}`"
        ));
    }
    Ok(())
}

/// Differential checks for `quad` finite (`QAGS`), break-points (`QAGP`), infinite (`QAGI`),
/// tolerances, `args=`, and `IntegrationError` against `quad.json`.
#[test]
fn quad_matches_scipy_and_mpmath() {
    let manifest = load_manifest("quad.json").expect("load quad.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{QUAD_PROGRAM}");
    let stdout = run_baryon("integrate-quad", &program).expect("run quad oracle program");
    let map = parse_cases(&stdout).expect("parse quad oracle cases");

    let mut results = Vec::new();
    for &case in QUAD_OK_CASES {
        check_quad_ok(&mut results, &map, &manifest, case, true, 1e-11, 1e-8);
    }
    for &case in QUAD_ERR_CASES {
        check_quad_err(&mut results, &map, &manifest, case);
    }
    assert_oracle_results("integrate_quad", KNOWN_QUAD, &results);
}

/// Invalid-argument checks confirming unweighted `quad` panics with `SciPy`'s `ValueError`
/// messages rather than silently succeeding or producing corrupt intervals.
#[test]
fn quad_invalid_inputs_panic() {
    let manifest = load_manifest("quad.json").expect("load quad.json");
    let mut results = Vec::new();
    for &(case, call) in QUAD_PANIC_CASES {
        results.push((case.to_owned(), check_quad_panic(&manifest, case, call)));
    }
    assert_oracle_results("integrate_quad_panics", KNOWN_QUAD_PANICS, &results);
}
