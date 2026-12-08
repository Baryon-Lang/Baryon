//! Differential oracle tests for `make_lsq_spline` and `make_smoothing_spline`
//! (`roadmap 3.21.3`) against `scipy.interpolate` (`1.18.1`).

use super::{
    BARYON_HEX_HELPERS, check_array_bits, check_array_tol, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `make_lsq_spline` and `make_smoothing_spline`.
const KNOWN_BSPLINE_FIT: &[KnownMismatch] = &[];

/// Baryon program exercising `make_lsq_spline` (`k=0,1,2,3,5`, `qr` vs `norm-eq`, weights,
/// minimal `m=k+1`, repeated `x`) and `make_smoothing_spline` (`n=5`, `n=20`, GCV `lam=None`,
/// explicit `lam=`, weights).
const BSPLINE_FIT_PROGRAM: &str = r#"from math import sin
from interpolate import make_lsq_spline, make_smoothing_spline


def emit_arr(tag: str, arr: Array[f64, 1]):
    print(f"CASE\t{tag}\t{arr.size}\t{hex_arr(arr)}")


def run_lsq_case(
    k_deg: int, inner: Array[f64, 1], x: Array[f64, 1], y: Array[f64, 1], w: Array[f64, 1]
):
    m = len(x)
    t: Array[f64, 1] = Array.zeros(2 * (k_deg + 1) + len(inner))
    for j in range(k_deg + 1):
        t[j] = x[0]
        t[len(t) - 1 - j] = x[m - 1]
    for j in range(len(inner)):
        t[k_deg + 1 + j] = inner[j]
    for meth in ["qr", "norm-eq"]:
        sp_u = make_lsq_spline(x, y, t, k_deg, method=meth)
        sp_w = make_lsq_spline(x, y, t, k_deg, w, method=meth)
        emit_arr(f"lsq_k{k_deg}_{meth}_c", sp_u.c)
        emit_arr(f"lsq_k{k_deg}_{meth}_wc", sp_w.c)
        emit_arr(
            f"lsq_k{k_deg}_{meth}_eval",
            Array([sp_w(-0.5), sp_w(2.2), sp_w(2.2, 1), sp_w.integrate(-0.5, 7.0)]),
        )


def run_lsq():
    x = Array([0.0, 0.3, 0.9, 1.1, 1.8, 2.4, 3.1, 3.7, 4.4, 5.0, 5.8, 6.5])
    y: Array[f64, 1] = Array.zeros(12)
    for i in range(12):
        y[i] = sin(x[i]) + 0.15 * x[i] * x[i] - 0.5
    w = Array([0.5, 1.0, 2.0, 0.8, 1.5, 1.2, 3.0, 0.7, 1.0, 2.5, 0.9, 1.8])
    run_lsq_case(0, Array([2.0, 4.5]), x, y, w)
    run_lsq_case(1, Array([1.5, 3.5, 5.0]), x, y, w)
    run_lsq_case(2, Array([2.0, 4.2]), x, y, w)
    run_lsq_case(3, Array([1.8, 3.6, 5.2]), x, y, w)
    run_lsq_case(5, Array([2.5, 4.5]), x, y, w)

    xmin = Array([0.0, 1.0, 2.5, 4.0])
    ymin = Array([1.0, -1.0, 2.0, 0.5])
    tmin = Array([0.0, 0.0, 0.0, 0.0, 4.0, 4.0, 4.0, 4.0])
    sp_mq = make_lsq_spline(xmin, ymin, tmin, 3, method="qr")
    sp_mn = make_lsq_spline(xmin, ymin, tmin, 3, method="norm-eq")
    emit_arr("lsq_min_qr_c", sp_mq.c)
    emit_arr("lsq_min_ne_c", sp_mn.c)

    xdup = Array([0.0, 0.5, 0.5, 1.5, 2.0, 2.0, 2.0, 3.0, 4.0])
    ydup = Array([1.0, 2.0, 2.6, 0.5, -1.0, -0.4, -0.8, 1.5, 2.0])
    tdup = Array([0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 4.0, 4.0, 4.0])
    sp_dq = make_lsq_spline(xdup, ydup, tdup, 3, method="qr")
    emit_arr("lsq_dup_qr_c", sp_dq.c)


def emit_sm5(
    tag: str, x: Array[f64, 1], y: Array[f64, 1], w: Array[f64, 1] | None, lam: f64 | None
):
    sp = make_smoothing_spline(x, y, w, lam)
    emit_arr(f"sm_{tag}_c", sp.c)
    emit_arr(
        f"sm_{tag}_eval",
        Array([sp(0.0), sp(2.1), sp(2.1, 1), sp(2.1, 2), sp.integrate(-0.5, 5.5)]),
    )


def emit_sm20(
    tag: str, x: Array[f64, 1], y: Array[f64, 1], w: Array[f64, 1] | None, lam: f64 | None
):
    sp = make_smoothing_spline(x, y, w, lam)
    emit_arr(f"sm_{tag}_c", sp.c)
    emit_arr(
        f"sm_{tag}_eval",
        Array([sp(0.5), sp(2.2), sp(2.2, 1), sp.derivative(1)(1.5), sp.integrate(0.0, 4.0)]),
    )


def run_smoothing():
    x5 = Array([0.0, 0.4, 1.5, 3.2, 5.0])
    y5 = Array([1.0, -0.5, 2.0, 0.2, 3.0])
    w5 = Array([1.0, 2.0, 0.5, 3.0, 1.5])
    emit_sm5("n5_gcv", x5, y5, None, None)
    emit_sm5("n5_wgcv", x5, y5, w5, None)
    emit_sm5("n5_lam0", x5, y5, None, 0.0)
    emit_sm5("n5_lam05", x5, y5, w5, 0.5)
    emit_sm5("n5_lam1e5", x5, y5, None, 100000.0)

    x20: Array[f64, 1] = Array.zeros(20)
    y20: Array[f64, 1] = Array.zeros(20)
    w20: Array[f64, 1] = Array.zeros(20)
    for i in range(20):
        fi = f64(i)
        xv = 0.2 * fi + 0.05 * f64((i * 3) % 4)
        x20[i] = xv
        d = xv - 2.0
        y20[i] = 0.1 * d * d * d - 0.5 * xv + 0.4 * f64(((i * 7) % 5) - 2) / 2.0
        w20[i] = 0.8 + 0.4 * f64((i * 5) % 3)
    emit_sm20("n20_gcv", x20, y20, None, None)
    emit_sm20("n20_wgcv", x20, y20, w20, None)
    emit_sm20("n20_lam0", x20, y20, w20, 0.0)
    emit_sm20("n20_lam2", x20, y20, w20, 2.0)
    emit_sm20("n20_lam1e6", x20, y20, None, 1000000.0)


def main():
    run_lsq()
    run_smoothing()
"#;

/// Verifies `make_lsq_spline` and `make_smoothing_spline` against `SciPy` (`bsplines.json`).
#[test]
fn bspline_fit_matches_scipy() {
    let manifest = load_manifest("bsplines.json").expect("load bsplines.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{BSPLINE_FIT_PROGRAM}");
    let stdout = run_baryon("interp_bspline_fit", &program).expect("run bspline_fit oracle");
    let map = parse_cases(&stdout).expect("parse bspline_fit output");
    let mut results = Vec::new();

    for key in manifest["arrays"]
        .as_object()
        .expect("arrays object")
        .keys()
    {
        if !(key.starts_with("lsq_") || key.starts_with("sm_")) {
            continue;
        }
        if key.contains("_gcv_") || key.contains("_wgcv_") {
            // Documented OpenBLAS ddot AVX-512 vs non-AVX-512 tolerance (1e-5 GCV search).
            check_array_tol(&mut results, &map, &manifest, key, 1e-4, 1e-5);
        } else if key.contains("_qr_") {
            check_array_bits(&mut results, &map, &manifest, key);
        } else if key.contains("_norm-eq_") {
            // OpenBLAS Haswell non-FMA vs Baryon FMA `dpbtf2` (`cond(A^T A) ~ 1e3`).
            check_array_tol(&mut results, &map, &manifest, key, 1e-12, 1e-13);
        } else if key.contains("_lam1e5_") {
            // `cond(X + 1e5 * E) = 1.52e6`: OpenBLAS non-FMA vs Baryon FMA `dgbtf2`.
            check_array_tol(&mut results, &map, &manifest, key, 1e-10, 1e-11);
        } else if key.contains("_lam1e6_") {
            // `cond(X + 1e6 * wE) = 2.82e9`: OpenBLAS non-FMA vs Baryon FMA `dgbtf2`.
            check_array_tol(&mut results, &map, &manifest, key, 1e-7, 1e-7);
        } else {
            // Remaining smoothing `solve_banded` cases run on well-conditioned matrices.
            check_array_tol(&mut results, &map, &manifest, key, 1e-13, 1e-14);
        }
    }

    assert_oracle_results("interpolate::bspline_fit", KNOWN_BSPLINE_FIT, &results);
}
