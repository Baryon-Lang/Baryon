//! Differential oracle tests for `BSpline` and `make_interp_spline` (`roadmap 3.21.3`) against
//! `scipy.interpolate` (`1.18.1`).

use super::{
    BARYON_HEX_HELPERS, check_array_bits, check_array_tol, check_eq, check_scalar_tol,
    load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `BSpline` and `make_interp_spline`.
const KNOWN_BSPLINE_MAKE: &[KnownMismatch] = &[];

/// Baryon program exercising `BSpline` (`k=0..5`, repeated interior knots, non-clamped knots,
/// `nu > k+1`, `NaN`, `integrate`, `derivative`/`antiderivative`, extra `c` entries) and
/// `make_interp_spline` (`k=0..5`, minimal counts, skewed knots, `bc_type=`, custom `t=`, and
/// periodic full and Woodbury solves).
const BSPLINE_MAKE_PROGRAM: &str = r#"from math import fabs, nan
from interpolate import BSpline, make_interp_spline


def emit_arr(tag: str, arr: Array[f64, 1]):
    print(f"CASE\t{tag}\t{arr.size}\t{hex_arr(arr)}")


def emit_val(tag: str, val: f64):
    print(f"CASE\t{tag}\t{hex_f64(val)}")


def run_bspline():
    t0 = Array([0.0, 1.0, 2.5, 4.0])
    c0 = Array([2.0, -1.5, 3.5])
    b0 = BSpline(t0, c0, 0)
    b0_no = BSpline(t0, c0, 0, extrapolate=False)
    q0 = Array([-0.5, 0.0, 1.0, 2.4, 2.5, 4.0, 5.0, nan])
    v0: list[f64] = []
    for i in range(len(q0)):
        v0.append(b0(q0[i]))
    for i in range(len(q0)):
        v0.append(b0_no(q0[i]))
    v0.append(b0(1.5, 1))
    v0.append(b0(nan, 2))
    v0.append(b0.integrate(0.5, 3.0))
    v0.append(b0.integrate(3.0, 0.5))
    v0.append(b0_no.integrate(-1.0, 5.0))
    v0.append(b0.antiderivative(1)(3.2))
    emit_arr("bs_k0", Array(v0))

    t3m = Array([0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0])
    c3m = Array([1.0, -0.5, 2.0, 0.5, -1.0, 1.5, 3.0, -2.0, 0.25])
    b3m = BSpline(t3m, c3m, 3)
    b3m_no = BSpline(t3m, c3m, 3, extrapolate=False)
    q3m = Array([-0.4, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5])
    v3m: list[f64] = []
    for i in range(len(q3m)):
        v3m.append(b3m(q3m[i]))
    for i in range(len(q3m)):
        v3m.append(b3m_no(q3m[i]))
    for i in range(len(q3m)):
        v3m.append(b3m(q3m[i], 1))
    for i in range(len(q3m)):
        v3m.append(b3m(q3m[i], 2))
    v3m.append(b3m(nan, 4))
    v3m.append(b3m(nan, 5))
    v3m.append(b3m_no(10.0, 5))
    v3m.append(b3m.integrate(-1.0, 4.0))
    v3m.append(b3m_no.integrate(-1.0, 4.0))
    v3m.append(b3m.integrate(2.5, 0.5))
    v3m.append(b3m_no.integrate(nan, 1.0))
    v3m.append(b3m.integrate(nan, 1.0))
    v3m.append(b3m.derivative(0)(1.3))
    v3m.append(b3m.antiderivative(0)(1.3))
    emit_arr("bs_k3_mult", Array(v3m))

    t3d = Array([0.0, 0.0, 0.0, 0.0, 1.5, 1.5, 3.0, 3.0, 3.0, 3.0])
    c3d = Array([0.5, 1.5, -1.0, 2.0, 0.0, 3.0])
    b3d = BSpline(t3d, c3d, 3)
    emit_arr(
        "bs_k3_dbl_der",
        Array([b3d.derivative(1)(1.5), b3d.derivative(2)(1.5), b3d.antiderivative(2)(2.2)]),
    )

    t2nc = Array([-1.0, 0.0, 0.5, 1.5, 2.5, 3.0, 4.0, 5.0])
    c2nc = Array([1.0, -2.0, 0.5, 3.0, -1.0])
    b2nc = BSpline(t2nc, c2nc, 2, extrapolate=False)
    v2nc: list[f64] = []
    for t in [-0.5, 0.5, 1.5, 3.0, 4.0]:
        v2nc.append(b2nc(t))
    v2nc.append(b2nc(4.0, 0, True))
    v2nc.append(b2nc.integrate(0.0, 3.5))
    v2nc.append(b2nc.integrate(3.5, 0.0))
    emit_arr("bs_k2_nc", Array(v2nc))

    t5 = Array([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.2, 2.5, 4.0, 4.0, 4.0, 4.0, 4.0, 4.0])
    c5 = Array([1.0, -0.5, 0.25, 2.0, -1.5, 0.75, -0.25, 1.25])
    b5 = BSpline(t5, c5, 5)
    v5: list[f64] = []
    for nu in range(7):
        v5.append(b5(1.7, nu))
    v5.append(b5.derivative(3)(1.7))
    v5.append(b5.antiderivative(1)(3.1))
    v5.append(b5.integrate(-0.5, 4.5))
    emit_arr("bs_k5", Array(v5))

    t_pad = Array([0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0])
    c_pad = Array([1.0, 2.0, -1.0, 0.5, 99.0, 88.0, 77.0])
    b_pad = BSpline(t_pad, c_pad, 2)
    emit_arr(
        "bs_extra_c_le_t",
        Array([b_pad(0.8), b_pad.derivative(1)(0.8), b_pad.antiderivative(1)(0.8)]),
    )
    c_long = Array([1.0, 2.0, -1.0, 0.5, 99.0, 88.0, 77.0, 66.0, 55.0])
    b_long = BSpline(t_pad, c_long, 2)
    doc_ok = fabs(b_long.derivative(1)(0.8) - b_pad.derivative(1)(0.8)) < 1e-14
    print(f"CASE\tdoc_c_longer_than_t\t{'true' if doc_ok else 'false'}")


def run_make_interp():
    for k_deg in range(6):
        pts = 2 if k_deg <= 1 else k_deg + 1
        xm: Array[f64, 1] = Array.zeros(pts)
        ym: Array[f64, 1] = Array.zeros(pts)
        for i in range(pts):
            fi = f64(i)
            xm[i] = 0.1 * fi * fi + 0.5 * fi
            sign = 1.0 if i % 2 == 0 else -1.0
            ym[i] = sign * (fi + 1.0) * 0.5 + 0.2 * fi
        sp = make_interp_spline(xm, ym, k_deg)
        emit_arr(f"mis_min_k{k_deg}_t", sp.t)
        emit_arr(f"mis_min_k{k_deg}_c", sp.c)
        mid = 0.5 * (xm[0] + xm[pts - 1])
        qs = Array([-0.2, xm[0], mid, xm[pts - 1], xm[pts - 1] + 0.3])
        ev: list[f64] = []
        for i in range(5):
            ev.append(sp(qs[i]))
        ev.append(sp.integrate(xm[0] - 0.1, xm[pts - 1] + 0.1))
        emit_arr(f"mis_min_k{k_deg}_eval", Array(ev))

    x_sk = Array([0.0, 0.05, 0.2, 1.5, 1.6, 5.0, 12.0, 12.5])
    y_sk = Array([1.0, 1.3, 0.4, -2.0, -1.8, 3.0, 0.5, 1.0])
    for k_deg in [0, 1, 2, 3, 5]:
        sp = make_interp_spline(x_sk, y_sk, k_deg, check_finite=False)
        emit_arr(f"mis_sk_k{k_deg}_c", sp.c)
        vals: list[f64] = []
        for t in [-0.5, 0.1, 1.55, 8.0, 13.0]:
            vals.append(sp(t))
        emit_arr(f"mis_sk_k{k_deg}_vals", Array(vals))
    for bc in ["clamped", "natural"]:
        sp = make_interp_spline(x_sk, y_sk, 3, bc_type=bc)
        emit_arr(f"mis_sk_{bc}_c", sp.c)
        emit_val(f"mis_sk_{bc}_int", sp.integrate(-1.0, 15.0))

    t_cust = Array([-1.0, -0.5, 0.0, 0.1, 0.8, 1.55, 3.0, 8.0, 12.5, 13.5, 14.5])
    sp_c = make_interp_spline(x_sk, y_sk, 2, t=t_cust)
    emit_arr("mis_cust_t_c", sp_c.c)
    cv: list[f64] = []
    for t in [-0.5, 0.0, 1.55, 8.0, 12.5, 13.5]:
        cv.append(sp_c(t))
    cv.append(sp_c.integrate(0.0, 12.5))
    emit_arr("mis_cust_t_vals", Array(cv))

    sp_p1 = make_interp_spline(x_sk, y_sk, 1, bc_type="periodic")
    emit_arr("mis_per_k1", Array([sp_p1(-1.0), sp_p1(0.1), sp_p1(14.0)]))

    for k_deg in [2, 3, 4, 5]:
        sp_w = make_interp_spline(x_sk, y_sk, k_deg, bc_type="periodic")
        wv: list[f64] = []
        for t in [-15.0, -0.3, 0.1, 5.0, 12.5, 25.3]:
            wv.append(sp_w(t))
        wv.append(sp_w(2.5, 1))
        wv.append(sp_w.derivative(1)(-3.0))
        wv.append(sp_w.antiderivative(1)(13.0))
        wv.append(sp_w.integrate(-5.0, 30.0))
        wv.append(sp_w.integrate(30.0, -5.0))
        wv.append(sp_w.integrate(1.0, 1.0))
        wv.append(sp_w.integrate(-5.0, 30.0, extrapolate=False))
        emit_arr(f"mis_per_w_k{k_deg}", Array(wv))

        x_few = x_sk[:k_deg].copy()
        y_few = y_sk[:k_deg].copy()
        y_few[k_deg - 1] = y_few[0]
        sp_f = make_interp_spline(x_few, y_few, k_deg, bc_type="periodic")
        emit_arr(
            f"mis_per_f_k{k_deg}",
            Array(
                [
                    sp_f(-0.2),
                    sp_f(0.1),
                    sp_f(x_few[k_deg - 1] + 0.4),
                    sp_f.integrate(-1.0, 4.0),
                ]
            ),
        )


def main():
    run_bspline()
    run_make_interp()
"#;

/// Verifies `BSpline` and `make_interp_spline` against `SciPy` (`bsplines.json`).
#[test]
fn bspline_and_make_interp_match_scipy() {
    let manifest = load_manifest("bsplines.json").expect("load bsplines.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{BSPLINE_MAKE_PROGRAM}");
    let stdout = run_baryon("interp_bspline_make", &program).expect("run bspline_make oracle");
    let map = parse_cases(&stdout).expect("parse bspline_make output");
    let mut results = Vec::new();

    for key in manifest["arrays"]
        .as_object()
        .expect("arrays object")
        .keys()
    {
        if !(key.starts_with("bs_") || key.starts_with("mis_")) {
            continue;
        }
        if key.starts_with("bs_") || key.ends_with("_t") {
            check_array_bits(&mut results, &map, &manifest, key);
        } else {
            // OpenBLAS selects dgbsv kernels per CPU (SkylakeX vs Haswell FMA rounding).
            check_array_tol(&mut results, &map, &manifest, key, 1e-13, 1e-14);
        }
    }
    for key in manifest["scalars"]
        .as_object()
        .expect("scalars object")
        .keys()
    {
        if key.starts_with("mis_") {
            check_scalar_tol(&mut results, &map, &manifest, key, 1e-13, 1e-14);
        }
    }
    check_eq(&mut results, &map, "doc_c_longer_than_t", "true");

    assert_oracle_results("interpolate::bspline_make", KNOWN_BSPLINE_MAKE, &results);
}
