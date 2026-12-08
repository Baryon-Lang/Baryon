//! Differential oracle tests for `integrate.quad` with `weight=` (`QAWO`, `QAWF`, `QAWC`,
//! `QAWS`) against `scipy.integrate` (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HEX_HELPERS, check_quad_err, check_quad_ok, load_manifest, parse_cases, run_baryon,
    run_baryon_panic,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;

/// Known differential mismatches in weighted `quad` value/error checks.
const KNOWN_QUAD_WEIGHTS: &[KnownMismatch] = &[];

/// Known bugs in weighted `quad` input validation (`1.9.800` and `1.9.801`).
const KNOWN_WEIGHT_PANICS: &[KnownMismatch] = &[
    KnownMismatch {
        case: "panic_cos_limit_0",
        roadmap: "1.9.800",
        summary: "QAWO qawoe fails with out-of-bounds index 0 when limit=0 instead of ier=6 panic",
    },
    KnownMismatch {
        case: "panic_sin_inf_limit_0",
        roadmap: "1.9.800",
        summary: "QAWF qawfe calls qawoe without limit>=1 check, panicking with index 0 OOB",
    },
    KnownMismatch {
        case: "panic_cauchy_limit_0_fast",
        roadmap: "1.9.801",
        summary: "QAWC qawce silently succeeds with limit=0 when 1st Cauchy rule satisfies bound",
    },
    KnownMismatch {
        case: "panic_cauchy_limit_0_sub",
        roadmap: "1.9.801",
        summary: "QAWC qawce crashes with index 0 OOB on limit=0 subdivision instead of ier=6",
    },
];

/// Baryon program exercising all 48 weighted `quad` successes and 8 `IntegrationError` cases.
const QUAD_WEIGHTS_PROGRAM: &str = r#"from math import cos, exp, inf
from integrate import IntegrationError, quad


def f_exp_poly(x: f64) -> f64:
    return exp(-0.3 * x) * (1.0 + 0.5 * x)


def lorentz(x: f64) -> f64:
    return 1.0 / (1.0 + x * x)


def exp_shift(x: f64) -> f64:
    return exp(0.5 * x)


def one(x: f64) -> f64:
    return 1.0


def sq(x: f64) -> f64:
    return x * x


def peak(x: f64) -> f64:
    d = x - 0.3
    return 1.0 / (1.0 + 100.0 * d * d)


def inv_1px(x: f64) -> f64:
    return 1.0 / (1.0 + x)


def tail4(x: f64, k: f64) -> f64:
    return 1.0 / (k + x * x * x * x)


def cos30(x: f64) -> f64:
    return cos(30.0 * x)


def run_case(i: i64) -> Raises[tuple[f64, f64], IntegrationError]:
    if i == 0:
        return quad(f_exp_poly, 0.0, 2.0, weight="cos", wvar=1e-4)
    if i == 1:
        return quad(f_exp_poly, 0.0, 2.0, weight="sin", wvar=1e-4)
    if i == 2:
        return quad(f_exp_poly, -1.0, 3.0, weight="cos", wvar=-5.5)
    if i == 3:
        return quad(f_exp_poly, -1.0, 3.0, weight="sin", wvar=-5.5)
    if i == 4:
        return quad(f_exp_poly, 3.0, -1.0, weight="cos", wvar=-5.5)
    if i == 5:
        return quad(f_exp_poly, 3.0, -1.0, weight="sin", wvar=-5.5)
    if i == 6:
        return quad(lorentz, 0.0, 4.0, weight="cos", wvar=250.0)
    if i == 7:
        return quad(lorentz, 0.0, 4.0, weight="sin", wvar=250.0)
    if i == 8:
        return quad(sq, 0.0, 2.0, weight="cos", wvar=0.0)
    if i == 9:
        return quad(sq, 0.0, 2.0, weight="sin", wvar=0.0)
    if i == 10:
        return quad(sq, 2.0, 2.0, weight="cos", wvar=3.0)
    if i == 11:
        return quad(sq, 2.0, 2.0, weight="sin", wvar=3.0)
    if i == 12:
        return quad(sq, 2.0, 2.0, weight="cauchy", wvar=1.0)
    if i == 13:
        return quad(sq, 2.0, 2.0, weight="alg", wvar=(-0.5, 0.5))
    if i == 14:
        return quad(peak, 0.0, 5.0, weight="cos", wvar=50.0, maxp1=50)
    if i == 15:
        return quad(lorentz, 1.5, inf, weight="cos", wvar=2.5)
    if i == 16:
        return quad(lorentz, 1.5, inf, weight="sin", wvar=-2.5)
    if i == 17:
        return quad(lorentz, -inf, -1.0, weight="cos", wvar=-2.5)
    if i == 18:
        return quad(lorentz, -inf, -1.0, weight="sin", wvar=-2.5)
    if i == 19:
        return quad(lorentz, -inf, 1.5, weight="cos", wvar=3.0)
    if i == 20:
        return quad(lorentz, -1.0, inf, weight="sin", wvar=3.0)
    if i == 21:
        return quad(lorentz, inf, 1.5, weight="cos", wvar=2.5)
    if i == 22:
        return quad(lorentz, -1.0, -inf, weight="sin", wvar=1.5)
    if i == 23:
        return quad(lorentz, 1.5, inf, weight="sin", wvar=0.0)
    if i == 24:
        return quad(lorentz, -inf, -1.0, weight="sin", wvar=0.0)
    if i == 25:
        return quad(lorentz, 2.0, inf, weight="cos", wvar=0.0)
    if i == 26:
        return quad(lorentz, -inf, -1.5, weight="cos", wvar=0.0)
    if i == 27:
        return quad(exp_shift, 0.0, 3.0, weight="cauchy", wvar=1.2)
    if i == 28:
        return quad(one, 0.0, 2.0, weight="cauchy", wvar=1.0)
    if i == 29:
        return quad(lorentz, -2.0, 4.0, weight="cauchy", wvar=0.5)
    if i == 30:
        return quad(one, 0.0, 1.0, weight="cauchy", wvar=1e-6)
    if i == 31:
        return quad(sq, 0.0, 2.0, weight="cauchy", wvar=-1.0)
    if i == 32:
        return quad(sq, 0.0, 2.0, weight="cauchy", wvar=5.0)
    if i == 33:
        return quad(exp_shift, 3.0, 0.0, weight="cauchy", wvar=1.2)
    if i == 34:
        return quad(sq, 0.0, 2.0, weight="cauchy", wvar=1.0, maxp1=0)
    if i == 35:
        return quad(f_exp_poly, 0.5, 2.5, weight="alg", wvar=(-0.9, -0.9))
    if i == 36:
        return quad(f_exp_poly, -1.5, 2.5, weight="alg", wvar=(-0.75, 0.25))
    if i == 37:
        return quad(f_exp_poly, 0.5, 2.5, weight="alg-loga", wvar=(0.0, -0.5))
    if i == 38:
        return quad(f_exp_poly, 0.5, 2.5, weight="alg-logb", wvar=(-0.5, 0.0))
    if i == 39:
        return quad(f_exp_poly, 0.5, 2.5, weight="alg-log", wvar=(0.0, 0.0))
    if i == 40:
        return quad(f_exp_poly, 0.5, 2.5, weight="alg-log", wvar=(-0.8, 0.3))
    if i == 41:
        return quad(f_exp_poly, 2.5, 0.5, weight="alg", wvar=(-0.7, 0.2))
    if i == 42:
        return quad(f_exp_poly, 2.5, 0.5, weight="alg-loga", wvar=(-0.7, 0.2))
    if i == 43:
        return quad(f_exp_poly, 2.5, 0.5, weight="alg-logb", wvar=(-0.7, 0.2))
    if i == 44:
        return quad(f_exp_poly, 2.5, 0.5, weight="alg-log", wvar=(-0.7, 0.2))
    if i == 45:
        return quad(tail4, 0.0, 2.0, args=(1.5,), weight="alg", wvar=(-0.5, -0.5))
    if i == 46:
        return quad(sq, 0.0, 2.0, weight="alg", wvar=(0.5, 0.5), maxp1=0)
    if i == 47:
        return quad(lorentz, 0.0, 5.0, weight="cos", wvar=5.0, limit=1)
    if i == 48:
        return quad(lorentz, 0.5, inf, weight="cos", wvar=15.0, limlst=3)
    if i == 49:
        return quad(tail4, -inf, 0.9, args=(1.9,), weight="sin", wvar=30.0, limit=3)
    if i == 50:
        return quad(inv_1px, 0.0, inf, weight="cos", wvar=2.0, epsabs=1e-14)
    if i == 51:
        return quad(lorentz, 0.0, 3.0, weight="cauchy", wvar=1.2, limit=1)
    if i == 52:
        return quad(one, 0.0, 2.0, weight="cauchy", wvar=1.0, epsabs=0.0, epsrel=1e-8)
    if i == 53:
        w = (-0.5, -0.5)
        return quad(cos30, 0.0, 2.0, weight="alg", wvar=w, limit=2)
    if i == 54:
        return quad(sq, 0.0, 1.0, weight="alg", wvar=(0.5, 0.5), epsabs=-1.0, epsrel=1e-30)
    return quad(inv_1px, 0.0, inf, weight="cos", wvar=2.0)


def main():
    ids = [
        "cos_tiny_wvar",
        "sin_tiny_wvar",
        "cos_neg_wvar",
        "sin_neg_wvar",
        "cos_rev_neg_wvar",
        "sin_rev_neg_wvar",
        "cos_high_freq",
        "sin_high_freq",
        "cos_fin_zero_wvar",
        "sin_fin_zero_wvar",
        "eq_cos",
        "eq_sin",
        "eq_cauchy",
        "eq_alg",
        "cos_maxp1_1_vs_50",
        "qawf_cos_pos_inf",
        "qawf_sin_pos_inf_neg_wvar",
        "qawf_cos_neg_inf_neg_wvar",
        "qawf_sin_neg_inf_neg_wvar",
        "qawf_cos_neg_inf_pos_b",
        "qawf_sin_neg_a_pos_inf",
        "qawf_cos_rev_pos_inf",
        "qawf_sin_rev_neg_inf",
        "qawf_sin_zero_wvar_pos",
        "qawf_sin_zero_wvar_neg",
        "qawf_cos_zero_wvar_card76_pos",
        "qawf_cos_zero_wvar_card76_neg",
        "cauchy_asym",
        "cauchy_sym_default",
        "cauchy_lorentz",
        "cauchy_near_end",
        "cauchy_outside_left",
        "cauchy_outside_right",
        "cauchy_rev_inside",
        "cauchy_maxp1_0",
        "alg_neg9_neg9",
        "alg_neg75_pos25",
        "alg_loga_0_neg5",
        "alg_logb_neg5_0",
        "alg_log_0_0",
        "alg_log_neg8_pos3",
        "alg_rev_asym",
        "alg_loga_rev",
        "alg_logb_rev",
        "alg_log_rev",
        "alg_args",
        "alg_maxp1_0",
        "err_qawo_lim1",
        "err_qawf_limlst",
        "err_qawf_cycle",
        "err_qawf_slow_eps14",
        "err_qawc_lim1",
        "err_qawc_sym_zero",
        "err_qaws_lim2",
        "err_alg_epsneg",
        "qawf_slow_inv_1px",
    ]
    for i in range(len(ids)):
        cid = ids[i].copy()
        try:
            r = run_case(i)
            print(f"CASE\t{cid}\tOK\t{hex_f64(r[0])}\t{hex_f64(r[1])}")
        except IntegrationError as err:
            msg = err.message.replace("\n", "|")
            print(f"CASE\t{cid}\tERR\tIntegrationError\t{msg}")
"#;

/// Ordered list of 48 weighted `quad` success case IDs (`run_case(0..=46)` and `55`).
const WEIGHT_OK_CASES: &[&str] = &[
    "cos_tiny_wvar",
    "sin_tiny_wvar",
    "cos_neg_wvar",
    "sin_neg_wvar",
    "cos_rev_neg_wvar",
    "sin_rev_neg_wvar",
    "cos_high_freq",
    "sin_high_freq",
    "cos_fin_zero_wvar",
    "sin_fin_zero_wvar",
    "eq_cos",
    "eq_sin",
    "eq_cauchy",
    "eq_alg",
    "cos_maxp1_1_vs_50",
    "qawf_cos_pos_inf",
    "qawf_sin_pos_inf_neg_wvar",
    "qawf_cos_neg_inf_neg_wvar",
    "qawf_sin_neg_inf_neg_wvar",
    "qawf_cos_neg_inf_pos_b",
    "qawf_sin_neg_a_pos_inf",
    "qawf_cos_rev_pos_inf",
    "qawf_sin_rev_neg_inf",
    "qawf_sin_zero_wvar_pos",
    "qawf_sin_zero_wvar_neg",
    "qawf_cos_zero_wvar_card76_pos",
    "qawf_cos_zero_wvar_card76_neg",
    "cauchy_asym",
    "cauchy_sym_default",
    "cauchy_lorentz",
    "cauchy_near_end",
    "cauchy_outside_left",
    "cauchy_outside_right",
    "cauchy_rev_inside",
    "cauchy_maxp1_0",
    "alg_neg9_neg9",
    "alg_neg75_pos25",
    "alg_loga_0_neg5",
    "alg_logb_neg5_0",
    "alg_log_0_0",
    "alg_log_neg8_pos3",
    "alg_rev_asym",
    "alg_loga_rev",
    "alg_logb_rev",
    "alg_log_rev",
    "alg_args",
    "alg_maxp1_0",
    "qawf_slow_inv_1px",
];

/// Ordered list of 8 weighted `quad` `IntegrationError` case IDs matching `run_case(47..=54)`.
const WEIGHT_ERR_CASES: &[&str] = &[
    "err_qawo_lim1",
    "err_qawf_limlst",
    "err_qawf_cycle",
    "err_qawf_slow_eps14",
    "err_qawc_lim1",
    "err_qawc_sym_zero",
    "err_qaws_lim2",
    "err_alg_epsneg",
];

/// Invalid weighted `quad` calls expected to panic with `SciPy`'s `ValueError` message.
const WEIGHT_PANIC_CASES: &[(&str, &str)] = &[
    (
        "panic_cos_full_inf",
        "quad(lorentz, -inf, inf, weight=\"cos\", wvar=2.0)",
    ),
    (
        "panic_cauchy_inf",
        "quad(lorentz, 0.0, inf, weight=\"cauchy\", wvar=2.0)",
    ),
    (
        "panic_cauchy_at_a",
        "quad(sq, 0.0, 2.0, weight=\"cauchy\", wvar=0.0)",
    ),
    (
        "panic_cauchy_at_b",
        "quad(sq, 0.0, 2.0, weight=\"cauchy\", wvar=2.0)",
    ),
    (
        "panic_alg_lt_neg1",
        "quad(sq, 0.0, 2.0, weight=\"alg\", wvar=(-1.5, 0.0))",
    ),
    (
        "panic_alg_eq_neg1",
        "quad(sq, 0.0, 2.0, weight=\"alg\", wvar=(0.0, -1.0))",
    ),
    (
        "panic_qawf_epsabs0",
        "quad(lorentz, 0.0, inf, weight=\"sin\", wvar=2.0, epsabs=0.0)",
    ),
    (
        "panic_cos_tight",
        "quad(sq, 0.0, 2.0, weight=\"cos\", wvar=2.0, epsabs=0.0, epsrel=1e-30)",
    ),
    (
        "panic_cos_maxp1_0",
        "quad(sq, 0.0, 2.0, weight=\"cos\", wvar=2.0, maxp1=0)",
    ),
    (
        "panic_sin_limlst_2",
        "quad(lorentz, 0.0, inf, weight=\"sin\", wvar=2.0, limlst=2)",
    ),
    (
        "panic_alg_limit_1",
        "quad(sq, 0.0, 2.0, weight=\"alg-log\", wvar=(0.5, 0.5), limit=1)",
    ),
    (
        "panic_cos_limit_0",
        "quad(sq, 0.0, 2.0, weight=\"cos\", wvar=2.0, limit=0)",
    ),
    (
        "panic_sin_inf_limit_0",
        "quad(lorentz, 0.0, inf, weight=\"sin\", wvar=2.0, limit=0)",
    ),
    (
        "panic_cauchy_limit_0_fast",
        "quad(sq, 0.0, 2.0, weight=\"cauchy\", wvar=1.0, limit=0)",
    ),
    (
        "panic_cauchy_limit_0_sub",
        "quad(peak, 0.0, 2.0, weight=\"cauchy\", wvar=1.0, limit=0)",
    ),
];

/// Checks one panicking weighted `quad` call against `manifest["cases"][case]["message"]`.
fn check_weight_panic(manifest: &Value, case: &str, call: &str) -> Result<(), String> {
    let want_msg = manifest["cases"][case]["message"]
        .as_str()
        .ok_or_else(|| format!("missing exception message for `{case}`"))?;
    let program = format!(
        "from math import inf\nfrom integrate import IntegrationError, quad\n\n\n\
         def lorentz(x: f64) -> f64:\n    return 1.0 / (1.0 + x * x)\n\n\n\
         def sq(x: f64) -> f64:\n    return x * x\n\n\n\
         def peak(x: f64) -> f64:\n    d = x - 0.3\n    return 1.0 / (1.0 + 100.0 * d * d)\n\n\n\
         def main() -> Raises[None, IntegrationError]:\n    print({call})\n"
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

/// Differential checks for `quad` with `weight=` (`cos`, `sin`, `cauchy`, `alg`, `alg-loga`,
/// `alg-logb`, `alg-log`) against `quad_weights.json`.
#[test]
fn quad_weights_match_scipy_and_mpmath() {
    let manifest = load_manifest("quad_weights.json").expect("load quad_weights.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{QUAD_WEIGHTS_PROGRAM}");
    let stdout = run_baryon("integrate-quad-weights", &program).expect("run quad_weights program");
    let map = parse_cases(&stdout).expect("parse quad_weights cases");

    let mut results = Vec::new();
    for &case in WEIGHT_OK_CASES {
        check_quad_ok(&mut results, &map, &manifest, case, true, 1e-10, 1e-8);
    }
    for &case in WEIGHT_ERR_CASES {
        check_quad_err(&mut results, &map, &manifest, case);
    }
    assert_oracle_results("integrate_quad_weights", KNOWN_QUAD_WEIGHTS, &results);
}

/// Invalid-argument checks for weighted `quad`, isolating known bugs `1.9.800` and `1.9.801`.
#[test]
fn quad_weights_invalid_inputs_panic() {
    let manifest = load_manifest("quad_weights.json").expect("load quad_weights.json");
    let mut results = Vec::new();
    for &(case, call) in WEIGHT_PANIC_CASES {
        results.push((case.to_owned(), check_weight_panic(&manifest, case, call)));
    }
    assert_oracle_results(
        "integrate_quad_weights_panics",
        KNOWN_WEIGHT_PANICS,
        &results,
    );
}
