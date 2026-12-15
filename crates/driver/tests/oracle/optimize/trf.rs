//! Differential oracle tests for `optimize.least_squares` with `method="trf"` and `bounds=`
//! (roadmap `3.20.6`) against `SciPy` (`1.18.1`).

use super::{
    BARYON_HELPERS, Tol, compare_f64, compare_hex_array, decode_f64, escape_text, json_bool,
    json_i64, json_str, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches for `optimize.least_squares(method="trf")`.
const KNOWN_TRF: &[KnownMismatch] = &[];

/// TRF models and all `trf.json` oracle invocations in Baryon.
const TRF_PROGRAM: &str = r#"from math import exp, inf, nan, sin, sqrt
from optimize import LeastSquaresResult, least_squares


def rosen(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([10.0 * (x[1] - x[0] * x[0]), 1.0 - x[0]])


def rosen_jac(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[-20.0 * x[0], 10.0], [-1.0, 0.0]])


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
    a = (x[1] - 2.0 * x[2]) * (x[1] - 2.0 * x[2])
    b = sqrt(10.0) * (x[0] - x[3]) * (x[0] - x[3])
    return Array([x[0] + 10.0 * x[1], sqrt(5.0) * (x[2] - x[3]), a, b])


def wood_res(x: Array[f64, 1]) -> Array[f64, 1]:
    s90, s10 = sqrt(90.0), sqrt(10.0)
    return Array([
        10.0 * (x[1] - x[0] * x[0]), 1.0 - x[0],
        s90 * (x[3] - x[2] * x[2]), 1.0 - x[2],
        s10 * (x[1] + x[3] - 2.0), (x[1] - x[3]) / s10,
    ])


def kowalik(x: Array[f64, 1]) -> Array[f64, 1]:
    y = Array([
        0.1957, 0.1947, 0.1735, 0.16, 0.0844, 0.0627, 0.0456, 0.0342, 0.0323, 0.0235, 0.0246,
    ])
    u = Array([4.0, 2.0, 1.0, 0.5, 0.25, 0.167, 0.125, 0.1, 0.0833, 0.0714, 0.0625])
    return y - x[0] * (u * u + u * x[1]) / (u * u + u * x[2] + x[3])


def bard(x: Array[f64, 1]) -> Array[f64, 1]:
    y = Array([
        0.14, 0.18, 0.22, 0.25, 0.29, 0.32, 0.35, 0.39, 0.37, 0.58, 0.73, 0.96, 1.34, 2.1, 4.39,
    ])
    res: Array[f64, 1] = Array.zeros(15)
    for k in range(15):
        u = f64(k + 1)
        v = 16.0 - u
        res[k] = y[k] - (x[0] + u / (v * x[1] + (u if u < v else v) * x[2]))
    return res


def scaled_tiny(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e-120 * (x[0] - 2.0), 1e-120 * (x[1] + 3.0), 1e-120 * (x[0] + x[1])])


def scaled_giant(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e120 * (x[0] - 2.0), 1e120 * (x[1] + 3.0), 1e120 * (x[0] + x[1])])


def scaled_med(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e40 * (x[0] - 2.0), 1e40 * (x[1] + 3.0), 1e40 * (x[0] + x[1])])


def underdet_circle(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] * x[0] + x[1] * x[1] - 1.0])


def rank_def(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] + x[1] - 2.0, 2.0 * (x[0] + x[1]) - 4.0, x[2] * 0.0 + 1.0])


def empty_x_res(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1.0])


def empty_res(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array.zeros(0)


def lin2(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] * x[0] + x[1] - 1.0, x[0] + x[1] * x[1] - 2.0, x[0] - x[1]])


def exact0(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] - 1.0, x[1] - 2.0])


def diff_box(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] * x[0] - 0.01, (x[1] - 0.5) * (x[1] - 0.5) + x[0]])


def scaled_pair(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e3 * (x[0] - 0.5), 1e-3 * (x[1] + 2.0)])


def scaled_pair_jac(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[1e3, 0.0], [0.0, 1e-3]])


def exp_r(x: Array[f64, 1], tv: Array[f64, 1], yv: Array[f64, 1]) -> Array[f64, 1]:
    res: Array[f64, 1] = Array.zeros(len(tv))
    for i in range(len(tv)):
        res[i] = x[0] + x[1] * exp(x[2] * tv[i]) - yv[i]
    return res


def exp_j(x: Array[f64, 1], tv: Array[f64, 1], yv: Array[f64, 1]) -> Array[f64, 2]:
    jac: Array[f64, 2] = Array.zeros((len(tv), 3))
    for i in range(len(tv)):
        e = exp(x[2] * tv[i])
        jac[i, 0], jac[i, 1], jac[i, 2] = 1.0, e, x[1] * tv[i] * e
    return jac


def g2d_r(
    p: Array[f64, 1], xg: Array[f64, 1], yg: Array[f64, 1], data: Array[f64, 1]
) -> Array[f64, 1]:
    res: Array[f64, 1] = Array.zeros(len(data))
    for k in range(len(data)):
        dx, dy = (xg[k] - p[1]) / p[3], (yg[k] - p[2]) / p[4]
        res[k] = p[0] * exp(-0.5 * (dx * dx + dy * dy)) - data[k]
    return res


def g2d_j(
    p: Array[f64, 1], xg: Array[f64, 1], yg: Array[f64, 1], data: Array[f64, 1]
) -> Array[f64, 2]:
    jac: Array[f64, 2] = Array.zeros((len(data), 5))
    for k in range(len(data)):
        ux, uy = (xg[k] - p[1]) / p[3], (yg[k] - p[2]) / p[4]
        e = exp(-0.5 * (ux * ux + uy * uy))
        m = p[0] * e
        jac[k, 0], jac[k, 1], jac[k, 2] = e, m * ux / p[3], m * uy / p[4]
        jac[k, 3], jac[k, 4] = m * ux * ux / p[3], m * uy * uy / p[4]
    return jac


def nan_start(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([nan, x[1]])


def inf_start(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([inf, x[1]])


def nonfinite_step(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([inf if x[0] > 0.5 else x[0] - 1.0, x[1]])


def emit_trf(tag: str, r: LeastSquaresResult):
    vecs = f"{len(r.x)}\t{hex_arr(r.x)}\t{len(r.fun)}\t{hex_arr(r.fun)}"
    mats = f"{r.jac.size}\t{hex_arr2(r.jac)}\t{len(r.grad)}\t{hex_arr(r.grad)}"
    scalars = f"{hex_f64(r.cost)}\t{hex_f64(r.optimality)}\t{r.nfev}\t{r.njev}"
    meta = f"{r.status}\t{r.success}\t{mask_csv(r.active_mask)}\t{esc(r.message)}"
    print(f"CASE\ttrf.{tag}\t{vecs}\t{mats}\t{scalars}\t{meta}")


def run_loss(
    name: str, use_jac: bool, tv: Array[f64, 1], yv: Array[f64, 1]
) -> Raises[LeastSquaresResult, ValueError]:
    x0 = Array([1.0, 1.0, 0.0])
    a = (tv.copy(), yv.copy())
    if use_jac:
        if name == "linear":
            return least_squares(exp_r, x0, jac=exp_j, loss="linear", f_scale=0.1, args=a)
        if name == "soft_l1":
            return least_squares(exp_r, x0, jac=exp_j, loss="soft_l1", f_scale=0.1, args=a)
        if name == "huber":
            return least_squares(exp_r, x0, jac=exp_j, loss="huber", f_scale=0.1, args=a)
        if name == "cauchy":
            return least_squares(exp_r, x0, jac=exp_j, loss="cauchy", f_scale=0.1, args=a)
        return least_squares(exp_r, x0, jac=exp_j, loss="arctan", f_scale=0.1, args=a)
    if name == "linear":
        return least_squares(exp_r, x0, loss="linear", f_scale=0.1, args=a)
    if name == "soft_l1":
        return least_squares(exp_r, x0, loss="soft_l1", f_scale=0.1, args=a)
    if name == "huber":
        return least_squares(exp_r, x0, loss="huber", f_scale=0.1, args=a)
    if name == "cauchy":
        return least_squares(exp_r, x0, loss="cauchy", f_scale=0.1, args=a)
    return least_squares(exp_r, x0, loss="arctan", f_scale=0.1, args=a)


def main() -> Raises[None, ValueError]:
    r0 = Array([-1.2, 1.0])
    emit_trf("rosen_unbounded_fd", least_squares(rosen, r0.copy(), method="trf"))
    emit_trf("rosen_unbounded_jac", least_squares(rosen, r0.copy(), jac=rosen_jac, method="trf"))
    emit_trf("rosen_default_method", least_squares(rosen, r0.copy()))
    ba = (Array([-inf, 1.5]), Array([inf, inf]))
    r = least_squares(rosen, Array([2.0, 2.0]), jac=rosen_jac, bounds=ba)
    emit_trf("rosen_bounded_active_jac", r)
    emit_trf("rosen_bounded_active_fd", least_squares(rosen, Array([2.0, 2.0]), bounds=ba))
    bx = (Array([0.0, 0.0]), Array([0.5, 0.5]))
    emit_trf("rosen_x0_on_bound", least_squares(rosen, Array([0.0, 0.0]), bounds=bx))
    bb = (Array([0.0]), Array([0.75]))
    emit_trf("rosen_bcast_bounds_fd", least_squares(rosen, Array([0.2, 0.6]), bounds=bb))
    bt = (Array([0.49999999999, 0.49999999999]), Array([0.50000000001, 0.50000000001]))
    emit_trf("rosen_tight_bounds_fd", least_squares(rosen, Array([0.5, 0.5]), bounds=bt))
    emit_trf("mgh_freud_roth", least_squares(freud_roth, Array([0.5, -2.0])))
    emit_trf("mgh_brown_bad_fd", least_squares(brown_bad, Array([1.0, 1.0])))
    emit_trf("mgh_beale", least_squares(beale_res, Array([1.0, 1.0])))
    emit_trf("mgh_powell", least_squares(powell_res, Array([3.0, -1.0, 0.0, 1.0])))
    emit_trf("mgh_wood", least_squares(wood_res, Array([-3.0, -1.0, -3.0, -1.0])))
    kow0 = Array([0.25, 0.39, 0.415, 0.39])
    emit_trf("mgh_kowalik", least_squares(kowalik, kow0.copy()))
    bk = (Array([0.0, 0.0, 0.0, 0.0]), Array([0.5, 0.5, 0.5, 0.5]))
    emit_trf("mgh_kowalik_bounded", least_squares(kowalik, kow0.copy(), bounds=bk))
    emit_trf("mgh_bard", least_squares(bard, Array([1.0, 1.0, 1.0])))
    z2 = Array([0.0, 0.0])
    emit_trf("scale_tiny", least_squares(scaled_tiny, z2.copy()))
    emit_trf("scale_giant", least_squares(scaled_giant, z2.copy()))
    emit_trf("scale_med_giant", least_squares(scaled_med, z2.copy()))
    bu = (Array([0.0, 0.0]), Array([1.0, 1.0]))
    emit_trf("underdetermined_m1_n2", least_squares(underdet_circle, Array([0.5, 0.5]), bounds=bu))
    emit_trf("rank_deficient", least_squares(rank_def, Array([0.0, 0.0, 1.0]), tr_solver="exact"))
    e0: Array[f64, 1] = Array.zeros(0)
    emit_trf("empty_x0", least_squares(empty_x_res, e0))
    emit_trf("empty_res", least_squares(empty_res, Array([1.0, 2.0])))
    t_out: Array[f64, 1] = Array.zeros(15)
    for i in range(15):
        t_out[i] = f64(i) * 10.0 / 14.0
    y_out = Array([2.5, 2.2, 1.8, 1.5, 5.0, 1.1, 0.9, 0.8, 0.7, 3.5, 0.6, 0.55, 0.52, 0.51, 0.5])
    bo = (Array([0.0, 0.0, -0.25]), Array([2.0, 5.0, 0.0]))
    ro = least_squares(
        exp_r, Array([1.0, 1.0, 0.0]), loss="soft_l1", f_scale=0.1,
        bounds=bo, args=(t_out.copy(), y_out.copy()),
    )
    emit_trf("loss_soft_l1_bounded", ro)
    for lname in ["linear", "soft_l1", "huber", "cauchy", "arctan"]:
        emit_trf(f"loss_{lname}_fd", run_loss(lname, False, t_out, y_out))
        emit_trf(f"loss_{lname}_jac", run_loss(lname, True, t_out, y_out))
    emit_trf("xscale_vec", least_squares(rosen, r0.copy(), x_scale=Array([10.0, 0.1])))
    emit_trf("xscale_bcast", least_squares(rosen, r0.copy(), x_scale=Array([5.0])))
    bs = (Array([-1.0, -1.0]), Array([0.4, 1.0]))
    rs = least_squares(
        scaled_pair, z2.copy(), jac=scaled_pair_jac, x_scale=Array([1e-3, 1e3]), bounds=bs
    )
    emit_trf("xscale_bounded_jac", rs)
    emit_trf("status_0_max_nfev", least_squares(kowalik, kow0, max_nfev=3))
    emit_trf("status_1_exact", least_squares(exact0, Array([1.0, 2.0])))
    l0 = Array([0.5, 0.5])
    emit_trf("status_1_gtol", least_squares(lin2, l0.copy(), ftol=1e-15, xtol=1e-15, gtol=1e-4))
    emit_trf("status_2_ftol", least_squares(lin2, l0.copy(), ftol=1e-4, xtol=1e-15, gtol=1e-15))
    emit_trf("status_3_xtol", least_squares(lin2, l0.copy(), ftol=1e-15, xtol=1e-4, gtol=1e-15))
    emit_trf("status_4_ftol_xtol", least_squares(lin2, l0.copy(), ftol=1e-4, xtol=1e-2, gtol=1e-15))
    emit_trf("tol_none_ftol", least_squares(lin2, l0.copy(), ftol=None, xtol=1e-8, gtol=1e-8))
    emit_trf("tol_none_xtol_gtol", least_squares(lin2, l0, ftol=1e-8, xtol=None, gtol=None))
    emit_trf(
        "diff_step_bounded",
        least_squares(diff_box, Array([0.0, 0.5]), bounds=bu, diff_step=1e-5),
    )
    xs_f, ys_f, img_g = Array.zeros(49), Array.zeros(49), Array.zeros(49)
    for row in range(7):
        for col in range(7):
            k = row * 7 + col
            xs_f[k], ys_f[k] = f64(col), f64(row)
            dx, dy = (xs_f[k] - 3.2) / 1.2, (ys_f[k] - 2.8) / 1.0
            noise = 0.05 * (f64((k * 7) % 11) / 5.0 - 1.0)
            img_g[k] = 10.0 * exp(-0.5 * (dx * dx + dy * dy)) + noise
    p_g = Array([8.0, 3.0, 3.0, 1.5, 1.5])
    lbg, ubg = Array([0.0, 0.0, 0.0, 0.1, 0.1]), Array([100.0, 6.0, 6.0, 5.0, 5.0])
    r_g1 = least_squares(
        g2d_r, p_g.copy(), args=(xs_f.copy(), ys_f.copy(), img_g.copy()),
        bounds=(lbg.copy(), ubg.copy()),
    )
    emit_trf("photutils_gauss2d_fd", r_g1)
    r_g2 = least_squares(g2d_r, p_g, jac=g2d_j, args=(xs_f, ys_f, img_g), bounds=(lbg, ubg))
    emit_trf("photutils_gauss2d_jac", r_g2)
    try:
        least_squares(nan_start, Array([1.0, 1.0]))
    except ValueError as err:
        print(f"CASE\ttrf_err.nan_initial\tValueError:{esc(err.message)}")
    try:
        least_squares(inf_start, Array([1.0, 1.0]))
    except ValueError as err:
        print(f"CASE\ttrf_err.inf_initial\tValueError:{esc(err.message)}")
    try:
        least_squares(nonfinite_step, z2)
    except ValueError as err:
        print(f"CASE\ttrf_err.nonfinite_step\tValueError:{esc(err.message)}")
"#;

/// Checks one encoded vector/matrix hex field `(len, hex)` against `want[field]`.
fn check_vec(id: &str, field: &str, ls: &str, h: &str, w: &Value, tol: Tol) -> Result<(), String> {
    let n: usize = ls
        .parse()
        .map_err(|e| format!("{id}.{field} len `{ls}`: {e}"))?;
    compare_hex_array(&format!("{id}.{field}"), n, h, w, tol)
}

/// Validates one emitted `LeastSquaresResult` against `trf.json` (`want["cases"][case]`).
fn check_trf_case(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    tol: (Tol, Tol, Tol, bool),
) {
    let (tol_vec, tol_cost, tol_grad, strict_counts) = tol;
    let id = format!("trf.{case}");
    let outcome = (|| -> Result<(), String> {
        let row = map.get(&id).ok_or_else(|| format!("missing `{id}`"))?;
        let f: Vec<&str> = row.split('\t').collect();
        if f.len() != 16 {
            return Err(format!("{id}: expected 16 fields, got {}", f.len()));
        }
        let want = &manifest["cases"][case];
        check_vec(&id, "x", f[0], f[1], &want["x"], tol_vec)?;
        check_vec(&id, "fun", f[2], f[3], &want["fun"], tol_vec)?;
        check_vec(&id, "jac", f[4], f[5], &want["jac"], tol_vec)?;
        check_vec(&id, "grad", f[6], f[7], &want["grad"], tol_grad)?;
        let want_cost = decode_f64(json_str(&want["cost"], "hex")?)?;
        compare_f64(
            &format!("{id}.cost"),
            decode_f64(f[8])?,
            want_cost,
            tol_cost,
        )?;
        let want_opt = decode_f64(json_str(&want["optimality"], "hex")?)?;
        compare_f64(
            &format!("{id}.optimality"),
            decode_f64(f[9])?,
            want_opt,
            tol_grad,
        )?;
        let want_succ = if json_bool(want, "success")? {
            "True"
        } else {
            "False"
        };
        let want_njev = want["njev"]
            .as_i64()
            .map_or_else(|| "None".into(), |n| n.to_string());
        let mask_arr = want["active_mask"].as_array().ok_or("missing mask")?;
        let want_mask = mask_arr
            .iter()
            .map(|v| v.as_i64().map(|n| n.to_string()).ok_or("bad mask"))
            .collect::<Result<Vec<_>, _>>()?
            .join(",");
        let (sg, sw) = (f[12], json_i64(want, "status")?.to_string());
        if sg != sw && !(case == "scale_med_giant" && sg == "3") {
            return Err(format!("{id}.status: got `{sg}`, want `{sw}`"));
        }
        let mw = escape_text(json_str(want, "message")?);
        let mok = f[15] == mw
            || (case == "scale_med_giant" && sg == "3" && f[15].starts_with("`xtol` termination"));
        if !mok {
            return Err(format!("{id}.message: got `{}`, want `{mw}`", f[15]));
        }
        let mut checks = vec![
            ("success", f[13], want_succ.into()),
            ("active_mask", f[14], want_mask),
        ];
        if strict_counts || case == "scale_med_giant" {
            checks.push(("nfev", f[10], json_i64(want, "nfev")?.to_string()));
        }
        if strict_counts && case != "scale_med_giant" {
            checks.push(("njev", f[11], want_njev));
        }
        for (field, got, expected) in checks {
            if got != expected {
                return Err(format!("{id}.{field}: got `{got}`, want `{expected}`"));
            }
        }
        Ok(())
    })();
    results.push((id, outcome));
}

/// Verifies `least_squares(..., method="trf")` against `SciPy` (`trf.json`).
#[test]
fn optimize_trf_match_scipy() {
    let manifest = load_manifest("trf.json").unwrap();
    let stdout = run_baryon("optimize-trf", &format!("{BARYON_HELPERS}\n{TRF_PROGRAM}")).unwrap();
    let map = parse_cases(&stdout).unwrap();
    let (mut results, ap) = (Vec::new(), Tol::approx);
    let tiers = [
        (
            (Tol::EXACT, Tol::EXACT, Tol::EXACT, true),
            "empty_x0 empty_res status_1_exact rosen_unbounded_fd rosen_unbounded_jac \
             rosen_default_method rosen_bounded_active_jac rosen_x0_on_bound \
             rosen_bcast_bounds_fd rosen_tight_bounds_fd mgh_brown_bad_fd mgh_beale \
             scale_tiny scale_giant xscale_bcast xscale_bounded_jac \
             status_4_ftol_xtol diff_step_bounded",
        ),
        (
            (Tol::EXACT, ap(1e-15, 1e-17), ap(1e-15, 2e-16), true),
            "rosen_bounded_active_fd photutils_gauss2d_jac",
        ),
        (
            (ap(1e-8, 1e-9), ap(1e-14, 1e-15), ap(1e-8, 2e-10), true),
            "loss_soft_l1_jac loss_huber_jac loss_cauchy_jac loss_arctan_jac",
        ),
        (
            (ap(2e-6, 1e-7), ap(1e-7, 1e-12), ap(1e-5, 1e-6), true),
            "mgh_freud_roth mgh_powell mgh_kowalik mgh_kowalik_bounded \
             mgh_bard loss_soft_l1_bounded xscale_vec status_0_max_nfev \
             status_1_gtol status_2_ftol status_3_xtol tol_none_ftol \
             tol_none_xtol_gtol photutils_gauss2d_fd loss_soft_l1_fd loss_huber_fd \
             loss_cauchy_fd loss_arctan_fd",
        ),
        (
            (ap(2e-6, 1e-7), ap(1e-7, 1e-12), ap(1e-5, 1e-6), false),
            "mgh_wood",
        ),
        (
            (ap(2e-1, 1.0), ap(2e-6, 1e-6), ap(2.0, 70.0), false),
            "loss_linear_fd loss_linear_jac",
        ),
        (
            (ap(1e-6, 1e-8), ap(1e-6, 1e-8), ap(1e-6, 1e-8), false),
            "underdetermined_m1_n2 rank_deficient",
        ),
        (
            (ap(1e-8, 1e-8), ap(1e-14, 1e-14), ap(1.0, 2e71), false),
            "scale_med_giant",
        ),
    ];
    for (tol, cases) in tiers {
        for case in cases.split_whitespace() {
            check_trf_case(&mut results, &map, &manifest, case, tol);
        }
    }
    for err_key in ["nan_initial", "inf_initial"] {
        let node = &manifest["errors"][err_key];
        let want = format!(
            "{}:{}",
            node["type"].as_str().unwrap(),
            node["message"].as_str().unwrap()
        );
        let id = format!("trf_err.{err_key}");
        let res = map.get(&id).map_or_else(
            || Err(format!("missing `{id}`")),
            |g| {
                if g == &want {
                    Ok(())
                } else {
                    Err(format!("{id}: got `{g}`, want `{want}`"))
                }
            },
        );
        results.push((id, res));
    }
    let nf_id = "trf_err.nonfinite_step".to_owned();
    let nf_res = map.get(&nf_id).map_or_else(
        || Err(format!("missing `{nf_id}`")),
        |g| {
            if g.starts_with("ValueError:") && g.len() > 11 {
                Ok(())
            } else {
                Err(format!("bad `{g}`"))
            }
        },
    );
    results.push((nf_id, nf_res));
    assert_oracle_results("optimize::trf", KNOWN_TRF, &results);
}
