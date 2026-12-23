//! Differential oracle tests for `integrate.fixed_quad`, `integrate.dblquad` and
//! `integrate.tplquad` against `scipy.integrate` (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HEX_HELPERS, check_quad_err, check_quad_ok, decode_f64, load_manifest, parse_cases,
    run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;

/// Known differential mismatches for `fixed_quad`, `dblquad` and `tplquad`.
const KNOWN_MULTI: &[KnownMismatch] = &[];

/// Baryon program exercising `fixed_quad`, `dblquad` and `tplquad` against `multi.json`.
const MULTI_PROGRAM: &str = r#"from math import cos, exp, inf, pi, sin, sqrt
from integrate import IntegrationError, dblquad, fixed_quad, tplquad


def x8(x: f64) -> f64:
    return x ** 8


def cos_fn(x: f64) -> f64:
    return cos(x)


def exp_fn(x: f64) -> f64:
    return exp(x)


def x2(x: f64) -> f64:
    return x * x


def id_fn(x: f64) -> f64:
    return x


def lin_args(x: f64, s: f64, o: f64) -> f64:
    return s * x + o


def mixed_args(x: f64, s: f64, k: i64, fl: bool) -> f64:
    return (-s if fl else s) * cos(f64(k) * x)


def xy2(y: f64, x: f64) -> f64:
    return x * y * y


def one2(y: f64, x: f64) -> f64:
    return 1.0 + 0.0 * (x + y)


def axy(y: f64, x: f64, a: f64) -> f64:
    return a * x * y


def two_minus_x(x: f64) -> f64:
    return 2.0 - x


def x_plus_2y(y: f64, x: f64) -> f64:
    return x + 2.0 * y


def one_plus_x(x: f64) -> f64:
    return 1.0 + x


def asym2(y: f64, x: f64) -> f64:
    return 10.0 * y + x


def xy(y: f64, x: f64) -> f64:
    return x * y


def gauss2(y: f64, x: f64) -> f64:
    return exp(-(x * x + y * y))


def exp_sum2(y: f64, x: f64) -> f64:
    return exp(x + y)


def exp_neg_y_x(y: f64, x: f64) -> f64:
    return exp(-y) * x


def sin_cos2(y: f64, x: f64) -> f64:
    return sin(x) * cos(y)


def div2(y: f64, x: f64) -> f64:
    return 1.0 / (y * sqrt(y)) + 0.0 * x


def xyz(z: f64, y: f64, x: f64) -> f64:
    return x * y * z


def sxyz(z: f64, y: f64, x: f64, s: f64) -> f64:
    return s * x * y * z


def one_minus_2x(x: f64) -> f64:
    return 1.0 - 2.0 * x


def one_minus_x_2y(x: f64, y: f64) -> f64:
    return 1.0 - x - 2.0 * y


def asym3(z: f64, y: f64, x: f64) -> f64:
    return 100.0 * z + 10.0 * y + x


def q_asym(x: f64, y: f64) -> f64:
    return 0.25 * x + 0.5 * y


def r_asym(x: f64, y: f64) -> f64:
    return 1.0 + x + 2.0 * y


def zero1(x: f64) -> f64:
    return 0.0 * x


def one1(x: f64) -> f64:
    return 1.0 + 0.0 * x


def zero2(x: f64, y: f64) -> f64:
    return 0.0 * (x + y)


def one2_b(x: f64, y: f64) -> f64:
    return 1.0 + 0.0 * (x + y)


def gauss3(z: f64, y: f64, x: f64) -> f64:
    return exp(-(x * x + y * y + z * z))


def exp_sum3(z: f64, y: f64, x: f64) -> f64:
    return exp(-(x + y + z))


def div3(z: f64, y: f64, x: f64) -> f64:
    return 1.0 / (z * sqrt(z)) + 0.0 * (x + y)


def emit_fq(cid: str, val: f64):
    print(f"CASE\t{cid}\tFQ\t{hex_f64(val)}")


def emit_ok(cid: str, res: tuple[f64, f64]):
    print(f"CASE\t{cid}\tOK\t{hex_f64(res[0])}\t{hex_f64(res[1])}")


def emit_err(cid: str, err: IntegrationError):
    msg = err.message.replace("\n", "|")
    print(f"CASE\t{cid}\tERR\tIntegrationError\t{msg}")


def sin_fn(x: f64) -> f64:
    return sin(x)


def main():
    emit_fq("fq_x8_n4", fixed_quad(x8, 0.0, 1.0, n=4))
    emit_fq("fq_x8_n5", fixed_quad(x8, 0.0, 1.0, n=5))
    emit_fq("fq_cos_n4", fixed_quad(cos_fn, 0.0, pi / 2.0, n=4))
    emit_fq("fq_cos_n5", fixed_quad(cos_fn, 0.0, pi / 2.0, n=5))
    emit_fq("fq_exp_n1", fixed_quad(exp_fn, -1.0, 2.0, n=1))
    emit_fq("fq_exp_n2", fixed_quad(exp_fn, -1.0, 2.0, n=2))
    emit_fq("fq_exp_n8", fixed_quad(exp_fn, -1.0, 2.0, n=8))
    emit_fq("fq_exp_n16", fixed_quad(exp_fn, -1.0, 2.0, n=16))
    emit_fq("fq_exp_n32", fixed_quad(exp_fn, -2.5, 1.5, n=32))
    emit_fq("fq_rev_x2", fixed_quad(x2, 2.0, 0.0, n=5))
    emit_fq("fq_eq_x2", fixed_quad(x2, 2.5, 2.5, n=5))
    emit_fq("fq_args_lin", fixed_quad(lin_args, 0.0, 3.0, (2.0, -1.5), n=3))
    emit_fq("fq_args_mixed", fixed_quad(mixed_args, 0.0, 1.5, (2.5, 3, True), n=10))

    try:
        emit_ok("d_box_xy2", dblquad(xy2, 0, 2, 0, 1))
    except IntegrationError as err:
        emit_err("d_box_xy2", err)
    try:
        emit_ok("d_var_trig", dblquad(one2, 0.0, pi / 4.0, sin_fn, cos_fn))
    except IntegrationError as err:
        emit_err("d_var_trig", err)
    try:
        emit_ok("d_var_args1", dblquad(axy, 0.0, 1.0, id_fn, two_minus_x, args=(1.0,)))
    except IntegrationError as err:
        emit_err("d_var_args1", err)
    try:
        emit_ok("d_var_args3", dblquad(axy, 0.0, 1.0, id_fn, two_minus_x, args=(3.0,)))
    except IntegrationError as err:
        emit_err("d_var_args3", err)
    try:
        emit_ok("d_mixed_cf", dblquad(x_plus_2y, 0.0, 1.0, id_fn, 2.0))
    except IntegrationError as err:
        emit_err("d_mixed_cf", err)
    try:
        emit_ok("d_mixed_fc", dblquad(x_plus_2y, 0.0, 1.0, 0.0, one_plus_x))
    except IntegrationError as err:
        emit_err("d_mixed_fc", err)
    try:
        emit_ok("d_asym_order", dblquad(asym2, 0.0, 2.0, 0.0, one_plus_x))
    except IntegrationError as err:
        emit_err("d_asym_order", err)
    try:
        emit_ok("d_rev_outer", dblquad(xy, 2.0, 0.0, 1.0, 3.0))
    except IntegrationError as err:
        emit_err("d_rev_outer", err)
    try:
        emit_ok("d_rev_inner", dblquad(xy, 0.0, 2.0, 3.0, 1.0))
    except IntegrationError as err:
        emit_err("d_rev_inner", err)
    try:
        emit_ok("d_rev_both", dblquad(xy, 2.0, 0.0, 3.0, 1.0))
    except IntegrationError as err:
        emit_err("d_rev_both", err)
    try:
        emit_ok("d_zero_outer", dblquad(xy, 1.5, 1.5, 0.0, 2.0))
    except IntegrationError as err:
        emit_err("d_zero_outer", err)
    try:
        emit_ok("d_zero_inner", dblquad(xy, 0.0, 1.0, id_fn, id_fn))
    except IntegrationError as err:
        emit_err("d_zero_inner", err)
    try:
        emit_ok("d_inf_gauss_full", dblquad(gauss2, -inf, inf, -inf, inf))
    except IntegrationError as err:
        emit_err("d_inf_gauss_full", err)
    try:
        emit_ok("d_inf_gauss_quad", dblquad(gauss2, 0.0, inf, 0.0, inf))
    except IntegrationError as err:
        emit_err("d_inf_gauss_quad", err)
    try:
        emit_ok("d_inf_ninf_zero", dblquad(exp_sum2, -inf, 0.0, -inf, 0.0))
    except IntegrationError as err:
        emit_err("d_inf_ninf_zero", err)
    try:
        emit_ok("d_inf_mixed", dblquad(exp_neg_y_x, 0.0, 2.0, id_fn, inf))
    except IntegrationError as err:
        emit_err("d_inf_mixed", err)
    try:
        emit_ok("d_tol_tight", dblquad(sin_cos2, 0.0, 1.0, 0.0, 1.0, epsabs=1e-11, epsrel=1e-11))
    except IntegrationError as err:
        emit_err("d_tol_tight", err)
    try:
        emit_ok("d_err_div", dblquad(div2, 0.0, 1.0, 0.0, 1.0))
    except IntegrationError as err:
        emit_err("d_err_div", err)

    try:
        emit_ok("t_box_xyz", tplquad(xyz, 1, 2, 2, 3, 0, 1))
    except IntegrationError as err:
        emit_err("t_box_xyz", err)
    try:
        emit_ok("t_tetra", tplquad(xyz, 0.0, 1.0, 0.0, one_minus_2x, 0.0, one_minus_x_2y))
    except IntegrationError as err:
        emit_err("t_tetra", err)
    try:
        emit_ok("t_asym_order", tplquad(asym3, 0.0, 1.0, id_fn, one_plus_x, q_asym, r_asym))
    except IntegrationError as err:
        emit_err("t_asym_order", err)
    try:
        emit_ok("t_all_cb_args", tplquad(sxyz, 0.0, 1.0, zero1, one1, zero2, one2_b, args=(2.5,)))
    except IntegrationError as err:
        emit_err("t_all_cb_args", err)
    try:
        emit_ok("t_rev_all", tplquad(xyz, 2.0, 1.0, 3.0, 2.0, 1.0, 0.0))
    except IntegrationError as err:
        emit_err("t_rev_all", err)
    try:
        emit_ok("t_rev_mid", tplquad(xyz, 1.0, 2.0, 3.0, 2.0, 0.0, 1.0))
    except IntegrationError as err:
        emit_err("t_rev_mid", err)
    try:
        emit_ok("t_zero_outer", tplquad(xyz, 1.0, 1.0, 0.0, 2.0, 0.0, 3.0))
    except IntegrationError as err:
        emit_err("t_zero_outer", err)
    try:
        emit_ok("t_zero_inner", tplquad(xyz, 0.0, 1.0, 0.0, 1.0, 2.0, 2.0))
    except IntegrationError as err:
        emit_err("t_zero_inner", err)
    try:
        emit_ok("t_inf_gauss_oct", tplquad(gauss3, 0.0, inf, 0.0, inf, 0.0, inf))
    except IntegrationError as err:
        emit_err("t_inf_gauss_oct", err)
    try:
        emit_ok("t_tol_custom", tplquad(exp_sum3, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, epsabs=1e-6, epsrel=1e-6))
    except IntegrationError as err:
        emit_err("t_tol_custom", err)
    try:
        emit_ok("t_err_div", tplquad(div3, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0))
    except IntegrationError as err:
        emit_err("t_err_div", err)
"#;

/// Checks one `fixed_quad` case within `1e-14` relative of `SciPy` (`special.roots_legendre`
/// matches `SciPy`'s nodes and weights within a few ULP).
fn check_fq_ok(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &std::collections::BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    key: &str,
) {
    let info = &manifest["fixed_quad"][key];
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let val_hex = payload
            .strip_prefix("FQ\t")
            .ok_or_else(|| format!("expected FQ payload, got `{payload}`"))?;
        let got = decode_f64(val_hex)?;
        let want_hex = info["value_hex"]
            .as_str()
            .ok_or_else(|| format!("missing value_hex for `{key}`"))?;
        let want = decode_f64(want_hex)?;
        let tol = 1e-14 * want.abs().max(1.0);
        if (got - want).abs() > tol {
            return Err(format!(
                "mismatch vs SciPy: got {got:?}, want {want:?} (diff {:.3e} > {tol:.3e})",
                (got - want).abs()
            ));
        }
        if let Some(mp_hex) = info["mpmath_hex"].as_str() {
            let exact = decode_f64(mp_hex)?;
            let g_err = (got - exact).abs();
            let s_err = (want - exact).abs();
            // `fixed_quad` should match `mpmath` at least as closely as SciPy (within 1e-14).
            if g_err > s_err.max(1e-14 * exact.abs().max(1.0)) + 1e-14 {
                return Err(format!(
                    "got {got:?} farther from mpmath {exact:?} than SciPy {want:?}"
                ));
            }
        }
        Ok(())
    })();
    results.push((case.to_owned(), outcome));
}

/// Checks `fixed_quad`, `dblquad` and `tplquad` against `SciPy 1.18.1` and `mpmath 1.4.1`.
#[test]
fn integrate_multi_matches_scipy() {
    let manifest = load_manifest("multi.json").expect("load multi.json");
    let source = format!("{BARYON_HEX_HELPERS}\n{MULTI_PROGRAM}");
    let stdout = run_baryon("oracle-integrate-multi", &source).expect("run multi program");
    let map = parse_cases(&stdout).expect("parse emitted cases");
    let mut results = Vec::new();

    for key in [
        "x8_n4",
        "x8_n5",
        "cos_n4",
        "cos_n5",
        "exp_n1",
        "exp_n2",
        "exp_n8",
        "exp_n16",
        "exp_n32",
        "rev_x2",
        "eq_x2",
        "args_lin",
        "args_mixed",
    ] {
        check_fq_ok(&mut results, &map, &manifest, &format!("fq_{key}"), key);
    }

    let dbl_sub = serde_json::json!({ "cases": manifest["dblquad"] });
    for key in [
        "box_xy2",
        "var_trig",
        "var_args1",
        "var_args3",
        "mixed_cf",
        "mixed_fc",
        "asym_order",
        "rev_outer",
        "rev_inner",
        "rev_both",
        "zero_outer",
        "zero_inner",
        "inf_gauss_full",
        "inf_gauss_quad",
        "inf_ninf_zero",
        "inf_mixed",
        "tol_tight",
    ] {
        let mut one = Vec::new();
        check_quad_ok(
            &mut one,
            &map_strip(&map, "d_"),
            &dbl_sub,
            key,
            true,
            1e-11,
            1e-7,
        );
        for (_, r) in one {
            results.push((format!("d_{key}"), r));
        }
    }
    let mut dbl_err = Vec::new();
    check_quad_err(&mut dbl_err, &map_strip(&map, "d_"), &dbl_sub, "err_div");
    for (_, r) in dbl_err {
        results.push(("d_err_div".to_owned(), r));
    }

    let tpl_sub = serde_json::json!({ "cases": manifest["tplquad"] });
    for key in [
        "box_xyz",
        "tetra",
        "asym_order",
        "all_cb_args",
        "rev_all",
        "rev_mid",
        "zero_outer",
        "zero_inner",
        "inf_gauss_oct",
        "tol_custom",
    ] {
        let mut one = Vec::new();
        check_quad_ok(
            &mut one,
            &map_strip(&map, "t_"),
            &tpl_sub,
            key,
            true,
            1e-11,
            1e-5,
        );
        for (_, r) in one {
            results.push((format!("t_{key}"), r));
        }
    }
    let mut tpl_err = Vec::new();
    check_quad_err(&mut tpl_err, &map_strip(&map, "t_"), &tpl_sub, "err_div");
    for (_, r) in tpl_err {
        results.push(("t_err_div".to_owned(), r));
    }

    assert_oracle_results("integrate_multi", KNOWN_MULTI, &results);
}

/// Copies keys starting with `prefix` into a map without that prefix for `check_quad_*`.
fn map_strip(
    map: &std::collections::BTreeMap<String, String>,
    prefix: &str,
) -> std::collections::BTreeMap<String, String> {
    map.iter()
        .filter_map(|(k, v)| k.strip_prefix(prefix).map(|s| (s.to_owned(), v.clone())))
        .collect()
}
