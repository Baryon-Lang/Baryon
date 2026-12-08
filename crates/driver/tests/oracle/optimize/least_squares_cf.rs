//! Differential oracle tests for `optimize.least_squares(method="lm")` and `optimize.curve_fit`
//! (roadmap `3.20.2`) against `SciPy` (`1.18.1`).

use super::{
    BARYON_HELPERS, Tol, check_text_eq, compare_f64, compare_hex_array, decode_f64, escape_text,
    json_bool, json_i64, json_str, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches for `least_squares` and `curve_fit`.
const KNOWN_LSQ_CF: &[KnownMismatch] = &[];

/// Shared residual models and `least_squares` invocations in Baryon.
const LSQ_PROGRAM: &str = r#"from math import exp, inf, nan, sin, sqrt
from optimize import LeastSquaresResult, curve_fit, least_squares


def freud_roth(x: Array[f64, 1]) -> Array[f64, 1]:
    f0 = -13.0 + x[0] + ((5.0 - x[1]) * x[1] - 2.0) * x[1]
    f1 = -29.0 + x[0] + ((x[1] + 1.0) * x[1] - 14.0) * x[1]
    return Array([f0, f1])


def brown_bad(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] - 1e6, x[1] - 2e-6, x[0] * x[1] - 2.0])


def beale_res(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([
        1.5 - x[0] * (1.0 - x[1]),
        2.25 - x[0] * (1.0 - x[1] * x[1]),
        2.625 - x[0] * (1.0 - x[1] * x[1] * x[1]),
    ])


def powell_res(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([
        x[0] + 10.0 * x[1],
        sqrt(5.0) * (x[2] - x[3]),
        (x[1] - 2.0 * x[2]) * (x[1] - 2.0 * x[2]),
        sqrt(10.0) * ((x[0] - x[3]) * (x[0] - x[3])),
    ])


def wood_res(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([
        10.0 * (x[1] - x[0] * x[0]),
        1.0 - x[0],
        sqrt(90.0) * (x[3] - x[2] * x[2]),
        1.0 - x[2],
        sqrt(10.0) * (x[1] + x[3] - 2.0),
        (x[1] - x[3]) / sqrt(10.0),
    ])


def kowalik(x: Array[f64, 1]) -> Array[f64, 1]:
    y = Array([
        0.1957, 0.1947, 0.1735, 0.1600, 0.0844, 0.0627, 0.0456, 0.0342, 0.0323, 0.0235, 0.0246,
    ])
    u = Array([4.0, 2.0, 1.0, 0.5, 0.25, 0.167, 0.125, 0.1, 0.0833, 0.0714, 0.0625])
    return y - x[0] * (u * u + u * x[1]) / (u * u + u * x[2] + x[3])


def bard(x: Array[f64, 1]) -> Array[f64, 1]:
    y = Array([
        0.14, 0.18, 0.22, 0.25, 0.29, 0.32, 0.35, 0.39, 0.37, 0.58, 0.73, 0.96, 1.34, 2.10, 4.39,
    ])
    res: Array[f64, 1] = Array.zeros(15)
    for k in range(15):
        u = f64(k + 1)
        v = 16.0 - u
        w = u if u < v else v
        res[k] = y[k] - (x[0] + u / (v * x[1] + w * x[2]))
    return res


def scaled_tiny(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e-120 * (x[0] - 2.0), 1e-120 * (x[1] + 3.0), 1e-120 * (x[0] + x[1])])


def scaled_giant(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e120 * (x[0] - 2.0), 1e120 * (x[1] + 3.0), 1e120 * (x[0] + x[1])])


def lin2(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] * x[0] + x[1] - 1.0, x[0] + x[1] * x[1] - 2.0, x[0] - x[1]])


def exact0(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] - 1.0, x[1] - 2.0])


def rank_def(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] + x[1] - 2.0, 2.0 * (x[0] + x[1]) - 4.0, x[2] * 0.0 + 1.0])


def exp_fit_lsq(p: Array[f64, 1], t: Array[f64, 1], y: Array[f64, 1]) -> Array[f64, 1]:
    res: Array[f64, 1] = Array.zeros(len(t))
    for i in range(len(t)):
        res[i] = p[0] * exp(-p[1] * t[i]) + p[2] - y[i]
    return res


def nan_start(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([nan, x[1]])


def inf_start(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([inf, x[1]])


def emit_lsq(tag: str, r: LeastSquaresResult):
    vecs = f"{len(r.x)}\t{hex_arr(r.x)}\t{len(r.fun)}\t{hex_arr(r.fun)}"
    mats = f"{r.jac.size}\t{hex_arr2(r.jac)}\t{len(r.grad)}\t{hex_arr(r.grad)}"
    scalars = f"{hex_f64(r.cost)}\t{hex_f64(r.optimality)}\t{r.nfev}\t{r.njev}"
    meta = f"{r.status}\t{r.success}\t{mask_csv(r.active_mask)}\t{esc(r.message)}"
    print(f"CASE\tlsq.{tag}\t{vecs}\t{mats}\t{scalars}\t{meta}")
"#;

/// `curve_fit` models and `main` driver running both `least_squares` and `curve_fit` suites.
const CF_AND_MAIN_PROGRAM: &str = r#"
def poly_scaled(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] + p[1] * (x * 1e-4) + p[2] * (x * 1e2) + p[3] * (x * x)


def exp_model(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    out: Array[f64, 1] = Array.zeros(len(x))
    for i in range(len(x)):
        out[i] = p[0] * exp(-p[1] * x[i]) + p[2]
    return out


def gauss_model(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    out: Array[f64, 1] = Array.zeros(len(x))
    for i in range(len(x)):
        z = (x[i] - p[1]) / p[2]
        out[i] = p[0] * exp(-0.5 * z * z)
    return out


def line_model(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x + p[1]


def singular_model(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return (p[0] + p[1]) * x


def emit_cf(tag: str, popt: Array[f64, 1], pcov: Array[f64, 2]):
    print(f"CASE\tcf.{tag}\t{len(popt)}\t{hex_arr(popt)}\t{pcov.size}\t{hex_arr2(pcov)}")


def main() -> Raises[None, ValueError | RuntimeError]:
    eps = 2.220446049250313e-16
    t_exp: Array[f64, 1] = Array.zeros(10)
    y_exp: Array[f64, 1] = Array.zeros(10)
    s_exp: Array[f64, 1] = Array.zeros(10)
    for i in range(10):
        t_exp[i] = 0.2 * f64(i)
        y_exp[i] = 2.5 * exp(-0.7 * t_exp[i]) + 0.3 + 0.01 * sin(f64(i))
        s_exp[i] = 0.02 + 0.005 * t_exp[i]

    emit_lsq("mgh_freud_roth", least_squares(freud_roth, Array([0.5, -2.0]), method="lm"))
    emit_lsq("mgh_brown_bad", least_squares(brown_bad, Array([1.0, 1.0]), method="lm"))
    emit_lsq("mgh_beale", least_squares(beale_res, Array([1.0, 1.0]), method="lm"))
    emit_lsq("mgh_powell", least_squares(powell_res, Array([3.0, -1.0, 0.0, 1.0]), method="lm"))
    emit_lsq("mgh_wood", least_squares(wood_res, Array([-3.0, -1.0, -3.0, -1.0]), method="lm"))
    emit_lsq("mgh_kowalik", least_squares(kowalik, Array([0.25, 0.39, 0.415, 0.39]), method="lm"))
    emit_lsq("mgh_bard", least_squares(bard, Array([1.0, 1.0, 1.0]), method="lm"))
    emit_lsq("scale_dwarf", least_squares(scaled_tiny, Array([0.0, 0.0]), method="lm"))
    emit_lsq("scale_giant", least_squares(scaled_giant, Array([0.0, 0.0]), method="lm"))
    k_fit = least_squares(kowalik, Array([0.25, 0.39, 0.415, 0.39]), method="lm", max_nfev=3)
    emit_lsq("status_0_max_nfev", k_fit)
    emit_lsq("status_1_exact_zero", least_squares(exact0, Array([1.0, 2.0]), method="lm"))
    l_p = Array([0.5, 0.5])
    r = least_squares(lin2, l_p, method="lm", ftol=1e-15, xtol=1e-15, gtol=1e-4)
    emit_lsq("status_1_gtol", r)
    r = least_squares(lin2, l_p, method="lm", ftol=1e-4, xtol=1e-15, gtol=1e-15)
    emit_lsq("status_2_ftol", r)
    r = least_squares(lin2, l_p, method="lm", ftol=1e-15, xtol=1e-4, gtol=1e-15)
    emit_lsq("status_3_xtol", r)
    r = least_squares(lin2, l_p, method="lm", ftol=1e-4, xtol=1e-2, gtol=1e-15)
    emit_lsq("status_4_ftol_xtol", r)
    r = least_squares(lin2, l_p, method="lm", ftol=eps, xtol=eps, gtol=eps)
    emit_lsq("tol_at_eps", r)
    r = least_squares(lin2, Array([0.0, 0.0]), method="lm", diff_step=1e-4)
    emit_lsq("diff_step_zero_x0", r)
    r = least_squares(lin2, Array([0.1, -0.2]), method="lm", diff_step=1e-4)
    emit_lsq("diff_step_small_x0", r)
    r = least_squares(lin2, Array([-5.0, 0.0]), method="lm", diff_step=1e-6)
    emit_lsq("diff_step_neg_large", r)
    r = least_squares(lin2, Array([1.0, 2.0]), method="lm", diff_step=1e-18)
    emit_lsq("diff_step_tiny_fallback", r)
    emit_lsq("rank_def_collinear", least_squares(rank_def, Array([0.0, 0.0, 1.0]), method="lm"))
    exp_args = (t_exp.copy(), y_exp.copy())
    r = least_squares(exp_fit_lsq, Array([1.0, 1.0, 0.0]), method="lm", args=exp_args)
    emit_lsq("trans_exp", r)

    try:
        least_squares(nan_start, Array([1.0, 1.0]), method="lm")
    except ValueError as err:
        print(f"CASE\tlsq_err.nan_initial\tValueError:{esc(err.message)}")
    try:
        least_squares(inf_start, Array([1.0, 1.0]), method="lm")
    except ValueError as err:
        print(f"CASE\tlsq_err.inf_initial\tValueError:{esc(err.message)}")

    x_qr: Array[f64, 1] = Array.zeros(12)
    y_qr: Array[f64, 1] = Array.zeros(12)
    for i in range(12):
        x_qr[i] = 0.5 + 0.375 * f64(i)
    y_true = poly_scaled(x_qr, Array([1.0, 2.0, 0.5, -0.3]))
    for i in range(12):
        y_qr[i] = y_true[i] + 0.02 * (f64((i * i * 7) % 11) / 5.0 - 1.0)
    p, c = curve_fit(poly_scaled, x_qr, y_qr, Array([1.0, 1.0, 1.0, 1.0]))
    emit_cf("pivot4_plain", p, c)

    x5 = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y5 = Array([1.1, 2.9, 5.2, 7.1, 8.8])
    s5 = Array([0.1, 0.2, 0.1, 0.3, 0.2])
    p, c = curve_fit(line_model, x5, y5, Array([1.0, 1.0]), sigma=s5, absolute_sigma=False)
    emit_cf("line_sigma_rel", p, c)
    p, c = curve_fit(line_model, x5, y5, Array([1.0, 1.0]), sigma=10.0 * s5, absolute_sigma=False)
    emit_cf("line_sigma10x_rel", p, c)
    p, c = curve_fit(line_model, x5, y5, Array([1.0, 1.0]), sigma=s5, absolute_sigma=True)
    emit_cf("line_sigma_abs", p, c)

    x2 = Array([0.0, 1.0])
    y2 = Array([1.0, 3.0])
    p0_2 = Array([1.0, 1.0])
    p, c = curve_fit(line_model, x2, y2, p0_2, absolute_sigma=False)
    emit_cf("m_eq_n_rel", p, c)
    p, c = curve_fit(line_model, x2, y2, p0_2, sigma=Array([0.5, 0.5]), absolute_sigma=True)
    emit_cf("m_eq_n_abs", p, c)

    y5_ex = 2.0 * x5 + 1.0
    p, c = curve_fit(line_model, x5, y5_ex, Array([1.0, 1.0]), absolute_sigma=False)
    emit_cf("exact_zero_rel", p, c)
    p, c = curve_fit(line_model, x5, y5_ex, Array([1.0, 1.0]), sigma=s5, absolute_sigma=True)
    emit_cf("exact_zero_abs", p, c)
    p, c = curve_fit(singular_model, x5, 2.0 * x5, Array([1.0, 1.0]))
    emit_cf("singular_jac", p, c)
    p, c = curve_fit(line_model, x5, y5, Array([1.0, 1.0]), epsfcn=1e-8, factor=10.0)
    emit_cf("custom_epsfcn_factor", p, c)
    p, c = curve_fit(exp_model, t_exp, y_exp, Array([1.0, 1.0, 0.0]), sigma=s_exp)
    emit_cf("trans_exp_sigma", p, c)

    x_g: Array[f64, 1] = Array.zeros(15)
    y_g: Array[f64, 1] = Array.zeros(15)
    s_g: Array[f64, 1] = Array.zeros(15)
    for i in range(15):
        x_g[i] = -2.0 + 5.0 * f64(i) / 14.0
        s_g[i] = 0.05 + 0.01 * f64(i % 4)
    yg_true = gauss_model(x_g, Array([4.0, 0.5, 1.2]))
    for i in range(15):
        y_g[i] = yg_true[i] + 0.02 * (f64((i * i * 5) % 9) / 4.0 - 1.0)
    p, c = curve_fit(gauss_model, x_g, y_g, Array([3.0, 0.2, 1.0]), sigma=s_g, absolute_sigma=True)
    emit_cf("trans_gauss", p, c)

    try:
        curve_fit(exp_model, t_exp, y_exp, Array([1.0, 1.0, 0.0]), maxfev=5)
    except RuntimeError as err:
        print(f"CASE\tcf_err.maxfev_hit\tRuntimeError:{esc(err.message)}")
    try:
        curve_fit(line_model, x5, y5, Array([1.0, 1.0]), factor=0.0)
    except RuntimeError as err:
        print(f"CASE\tcf_err.improper_factor0\tRuntimeError:{esc(err.message)}")
    try:
        curve_fit(line_model, x5, y5, Array([1.0, 1.0]), ftol=0.0, xtol=0.0, gtol=0.0)
    except RuntimeError as err:
        print(f"CASE\tcf_err.tol_zero_info6\tRuntimeError:{esc(err.message)}")
"#;

/// Checks one encoded vector field `(len, hex)` against `want[field]`.
fn check_vec_field(
    full_id: &str,
    field_name: &str,
    len_str: &str,
    hex_str: &str,
    want: &Value,
    tol: Tol,
) -> Result<(), String> {
    let n: usize = len_str
        .parse()
        .map_err(|err| format!("{full_id}.{field_name} len `{len_str}`: {err}"))?;
    compare_hex_array(&format!("{full_id}.{field_name}"), n, hex_str, want, tol)
}

/// Checks one `LeastSquaresResult` payload against `manifest["least_squares"][case]`.
fn check_lsq_case(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    vec_tol: Tol,
    cost_tol: Tol,
    grad_tol: Tol,
) {
    let full_id = format!("lsq.{case}");
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(&full_id)
            .ok_or_else(|| format!("missing output line for `{full_id}`"))?;
        let f: Vec<&str> = payload.split('\t').collect();
        if f.len() != 16 {
            return Err(format!("{full_id}: expected 16 fields, got {}", f.len()));
        }
        let want = &manifest["least_squares"][case];
        check_vec_field(&full_id, "x", f[0], f[1], &want["x"], vec_tol)?;
        check_vec_field(&full_id, "fun", f[2], f[3], &want["fun"], vec_tol)?;
        check_vec_field(&full_id, "jac", f[4], f[5], &want["jac"], vec_tol)?;
        check_vec_field(&full_id, "grad", f[6], f[7], &want["grad"], grad_tol)?;
        compare_f64(
            &format!("{full_id}.cost"),
            decode_f64(f[8])?,
            decode_f64(json_str(&want["cost"], "hex")?)?,
            cost_tol,
        )?;
        compare_f64(
            &format!("{full_id}.optimality"),
            decode_f64(f[9])?,
            decode_f64(json_str(&want["optimality"], "hex")?)?,
            grad_tol,
        )?;
        let want_succ = if json_bool(want, "success")? {
            "True"
        } else {
            "False"
        };
        let want_mask = want["active_mask"]
            .as_array()
            .ok_or_else(|| format!("{full_id}: missing active_mask"))?
            .iter()
            .map(|v| {
                v.as_i64()
                    .map(|n| n.to_string())
                    .ok_or_else(|| format!("{full_id}: bad active_mask elem"))
            })
            .collect::<Result<Vec<_>, String>>()?
            .join(",");
        let checks = [
            ("nfev", f[10], json_i64(want, "nfev")?.to_string()),
            ("njev", f[11], "None".to_owned()),
            ("status", f[12], json_i64(want, "status")?.to_string()),
            ("success", f[13], want_succ.to_owned()),
            ("active_mask", f[14], want_mask),
            ("message", f[15], escape_text(json_str(want, "message")?)),
        ];
        for (field, got, expected) in checks {
            if got != expected {
                return Err(format!("{full_id}.{field}: got `{got}`, want `{expected}`"));
            }
        }
        Ok(())
    })();
    results.push((full_id, outcome));
}

/// Checks one `curve_fit` `(popt, pcov)` output line against `manifest["curve_fit"][case]`.
fn check_cf_case(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    popt_tol: Tol,
    pcov_tol: Tol,
) {
    let full_id = format!("cf.{case}");
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(&full_id)
            .ok_or_else(|| format!("missing output line for `{full_id}`"))?;
        let f: Vec<&str> = payload.split('\t').collect();
        if f.len() != 4 {
            return Err(format!("{full_id}: expected 4 fields, got {}", f.len()));
        }
        let want = &manifest["curve_fit"][case];
        check_vec_field(&full_id, "popt", f[0], f[1], &want["popt"], popt_tol)?;
        check_vec_field(&full_id, "pcov", f[2], f[3], &want["pcov"], pcov_tol)?;
        Ok(())
    })();
    results.push((full_id, outcome));
}

/// Verifies `least_squares(method="lm")` and `curve_fit(method="lm")` against `SciPy`
/// (`least_squares_cf.json`).
#[test]
fn optimize_least_squares_and_curve_fit_match_scipy() {
    let manifest = load_manifest("least_squares_cf.json").unwrap();
    let program = format!("{BARYON_HELPERS}\n{LSQ_PROGRAM}{CF_AND_MAIN_PROGRAM}");
    let stdout = run_baryon("optimize-lsq-cf", &program).unwrap();
    let map = parse_cases(&stdout).unwrap();
    let mut results = Vec::new();

    let grad_tol = Tol::approx(1e-11, 1e-12);
    for case in [
        "mgh_freud_roth",
        "mgh_brown_bad",
        "mgh_beale",
        "mgh_powell",
        "mgh_wood",
        "mgh_kowalik",
        "mgh_bard",
        "scale_dwarf",
        "scale_giant",
        "status_0_max_nfev",
        "status_1_exact_zero",
        "status_1_gtol",
        "status_2_ftol",
        "status_3_xtol",
        "status_4_ftol_xtol",
        "tol_at_eps",
        "diff_step_zero_x0",
        "diff_step_small_x0",
        "diff_step_neg_large",
        "diff_step_tiny_fallback",
        "rank_def_collinear",
    ] {
        let cost_tol = if case == "status_1_exact_zero" {
            Tol::EXACT
        } else {
            Tol::approx(1e-14, 1e-15)
        };
        check_lsq_case(
            &mut results,
            &map,
            &manifest,
            case,
            Tol::EXACT,
            cost_tol,
            grad_tol,
        );
    }

    let trans_tol = Tol::approx(1e-11, 1e-12);
    check_lsq_case(
        &mut results,
        &map,
        &manifest,
        "trans_exp",
        trans_tol,
        trans_tol,
        trans_tol,
    );

    for err_key in ["nan_initial", "inf_initial"] {
        let node = &manifest["lsq_errors"][err_key];
        let want = format!(
            "{}:{}",
            node["type"].as_str().unwrap(),
            node["message"].as_str().unwrap()
        );
        check_text_eq(&mut results, &map, &format!("lsq_err.{err_key}"), &want);
    }

    let pcov_tol = Tol::approx(1e-11, 1e-13);
    for case in [
        "pivot4_plain",
        "line_sigma_rel",
        "line_sigma10x_rel",
        "line_sigma_abs",
        "m_eq_n_rel",
        "m_eq_n_abs",
        "exact_zero_rel",
        "exact_zero_abs",
        "singular_jac",
        "custom_epsfcn_factor",
    ] {
        check_cf_case(&mut results, &map, &manifest, case, Tol::EXACT, pcov_tol);
    }

    for case in ["trans_exp_sigma", "trans_gauss"] {
        check_cf_case(&mut results, &map, &manifest, case, trans_tol, trans_tol);
    }

    for err_key in ["maxfev_hit", "improper_factor0", "tol_zero_info6"] {
        let node = &manifest["cf_errors"][err_key];
        let want = format!(
            "{}:{}",
            node["type"].as_str().unwrap(),
            node["message"].as_str().unwrap()
        );
        check_text_eq(&mut results, &map, &format!("cf_err.{err_key}"), &want);
    }

    assert_oracle_results("optimize::least_squares_cf", KNOWN_LSQ_CF, &results);
}
