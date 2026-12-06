//! Differential oracle tests for `UnivariateSpline`, `InterpolatedUnivariateSpline`, and
//! `LSQUnivariateSpline` (`roadmap 3.21.4`) against `scipy.interpolate` (`1.18.1`).

use super::{
    BARYON_HEX_HELPERS, check_array_bits, check_array_linux_bits, check_eq, check_scalar_bits,
    check_scalar_tol, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for FITPACK spline classes.
const KNOWN_FITPACK_CLASSES: &[KnownMismatch] = &[];

/// Baryon program exercising `UnivariateSpline`, `InterpolatedUnivariateSpline`, and
/// `LSQUnivariateSpline` across `k=1..5`, `ext=0..3`, `bbox`, `set_smoothing_factor`,
/// `derivatives`, `roots`, `derivative`, `antiderivative`, `integral`, and documented
/// differences (`get_residual()` NaN on derived splines and degree > 5 `integral`).
const FITPACK_CLASSES_PROGRAM: &str = r#"from math import fabs, isnan
from interpolate import InterpolatedUnivariateSpline, LSQUnivariateSpline, UnivariateSpline


def emit_arr(tag: str, arr: Array[f64, 1]):
    print(f"CASE\t{tag}\t{arr.size}\t{hex_arr(arr)}")


def emit_val(tag: str, val: f64):
    print(f"CASE\t{tag}\t{hex_f64(val)}")


def emit_list(tag: str, vals: list[f64]):
    emit_arr(tag, Array(vals))


def run_us_degree(k_deg: int, x: Array[f64, 1], y: Array[f64, 1], w: Array[f64, 1]):
    us = UnivariateSpline(x, y, w=w, k=k_deg, s=2.0, ext=3)
    emit_arr(f"us_k{k_deg}_knots", us.get_knots())
    emit_arr(f"us_k{k_deg}_coeffs", us.get_coeffs())
    emit_val(f"us_k{k_deg}_res", us.get_residual())
    emit_arr(f"us_k{k_deg}_ders", us.derivatives(3.3))
    emit_arr(
        f"us_k{k_deg}_eval",
        Array(
            [
                us(-1.0),
                us(3.3),
                us(10.0),
                us(-1.0, 1),
                us(-1.0, 0, 0),
                us(-1.0, 0, 1),
                us.integral(-1.0, 10.0),
                us.integral(7.0, 1.5),
                us.integral(2.0, 2.0),
                us.integral(-3.0, -1.0),
            ]
        ),
    )
    d1 = us.derivative(1)
    a1 = us.antiderivative(1)
    emit_arr(
        f"us_k{k_deg}_derived",
        Array(
            [
                d1(-1.0),
                d1(3.3),
                us.derivative(0)(-1.0),
                us.derivative(-1)(-1.0),
                a1(-1.0),
                a1(3.3),
                us.antiderivative(0)(-1.0),
                us.antiderivative(-1)(-1.0),
            ]
        ),
    )


def run_ius_lsq_degree(k_deg: int, x: Array[f64, 1], y: Array[f64, 1], w: Array[f64, 1]):
    ius = InterpolatedUnivariateSpline(x, y, w=w, bbox=[-0.5, 9.5], k=k_deg, ext=1)
    emit_arr(f"ius_k{k_deg}_coeffs", ius.get_coeffs())
    emit_arr(
        f"ius_k{k_deg}_eval",
        Array([ius(x[0]), ius(x[10]), ius(3.3), ius(-1.0), ius.integral(0.0, 8.73)]),
    )
    lsq = LSQUnivariateSpline(x, y, Array([2.0, 5.0]), w=w, bbox=[-0.5, 9.5], k=k_deg, ext=0)
    emit_arr(f"lsq_k{k_deg}_coeffs", lsq.get_coeffs())
    emit_val(f"lsq_k{k_deg}_res", lsq.get_residual())
    ders = lsq.derivatives(3.3)
    ev: list[f64] = [lsq(-1.0), lsq(3.3), lsq.integral(0.0, 8.73)]
    for j in range(len(ders)):
        ev.append(ders[j])
    emit_arr(f"lsq_k{k_deg}_eval", Array(ev))


def main():
    n = 30
    x: Array[f64, 1] = Array.zeros(n)
    y: Array[f64, 1] = Array.zeros(n)
    w: Array[f64, 1] = Array.zeros(n)
    for i in range(n):
        xi = 0.3 * f64(i) + 0.01 * f64((i * 7) % 5)
        x[i] = xi
        y[i] = xi * (xi - 4.0) * (xi - 8.0) / 10.0 + 0.3 * f64(((i * 13) % 7) - 3) / 3.0
        w[i] = 1.0 + 0.5 * f64((i * 3) % 4) / 3.0

    for k_deg in [1, 2, 3, 4, 5]:
        run_us_degree(k_deg, x, y, w)
    for k_deg in [1, 2, 3, 5]:
        run_ius_lsq_degree(k_deg, x, y, w)

    us_seq = UnivariateSpline(x, y, w=w)
    seq: list[f64] = [us_seq(4.0), us_seq.get_residual(), f64(len(us_seq.get_knots()))]
    us_seq.set_smoothing_factor(1000000.0)
    seq.append(us_seq(4.0))
    seq.append(us_seq.get_residual())
    seq.append(f64(len(us_seq.get_knots())))
    us_seq.set_smoothing_factor(0.5)
    seq.append(us_seq(4.0))
    seq.append(us_seq.get_residual())
    seq.append(f64(len(us_seq.get_knots())))
    us_seq.set_smoothing_factor(0.0)
    seq.append(us_seq(4.0))
    seq.append(us_seq.get_residual())
    seq.append(f64(len(us_seq.get_knots())))
    emit_arr("us_set_s_seq", Array(seq))

    xr: Array[f64, 1] = Array.zeros(15)
    y3r: Array[f64, 1] = Array.zeros(15)
    yqr: Array[f64, 1] = Array.zeros(15)
    yzr: Array[f64, 1] = Array.zeros(15)
    for j in range(15):
        xv = 0.25 * f64(j)
        xr[j] = xv
        y3r[j] = (xv - 1.1) * (xv - 1.4) * (xv - 1.7)
        yqr[j] = (xv - 0.6) * (xv - 2.8)
    emit_list("roots_3in1", UnivariateSpline(xr, y3r, s=0.0).roots())
    emit_list("roots_quad", UnivariateSpline(xr, yqr, s=1e-12).roots())
    emit_list("roots_zero", UnivariateSpline(xr, yzr, s=0.0).roots())

    x8: Array[f64, 1] = Array.zeros(8)
    y8: Array[f64, 1] = Array.zeros(8)
    for j in range(8):
        xv = 0.5 * f64(j)
        x8[j] = xv
        y8[j] = (xv - 0.5) * (xv - 1.5) * (xv - 2.5)
    emit_list("roots_single", UnivariateSpline(x8, y8, s=100.0).roots())
    lsq_k5 = LSQUnivariateSpline(x, y, Array([2.0, 5.0]), k=5)
    emit_list("roots_lsq_d2", lsq_k5.derivative(2).roots())

    empty_t: Array[f64, 1] = Array.zeros(0)
    lsq_empty = LSQUnivariateSpline(x, y, empty_t, k=3)
    emit_arr("lsq_empty_t_coeffs", lsq_empty.get_coeffs())
    emit_arr("lsq_empty_t_knots", lsq_empty.get_knots())

    # Documented differences (fitpack-splines.md):
    # 1. Derived spline has get_residual() == nan
    # 2. integral() works for degree > 5 (here k=5 -> antiderivative(2) has k=7)
    us_k5 = UnivariateSpline(x, y, k=5, s=1000000.0)
    a2_k5 = us_k5.antiderivative(2)
    doc_nan_ok = isnan(a2_k5.get_residual())
    print(f"CASE\tdoc_derived_residual_nan\t{'true' if doc_nan_ok else 'false'}")
    emit_val("k7_antideriv_diff", a2_k5.integral(1.0, 7.0))
"#;

/// Verifies `UnivariateSpline`, `InterpolatedUnivariateSpline`, and `LSQUnivariateSpline`
/// against `SciPy` (`fitpack.json`) and checks documented FITPACK differences.
#[test]
fn fitpack_classes_match_scipy() {
    let manifest = load_manifest("fitpack.json").expect("load fitpack.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{FITPACK_CLASSES_PROGRAM}");
    let stdout =
        run_baryon("interp_fitpack_classes", &program).expect("run fitpack_classes oracle");
    let map = parse_cases(&stdout).expect("parse fitpack_classes output");
    let mut results = Vec::new();

    for key in manifest["arrays"]
        .as_object()
        .expect("arrays object")
        .keys()
    {
        if key.starts_with("splrep_") || key.starts_with("splev_") {
            continue;
        }
        if key.starts_with("roots_") {
            check_array_linux_bits(&mut results, &map, &manifest, key, 1e-13, 1e-14);
        } else {
            check_array_bits(&mut results, &map, &manifest, key);
        }
    }
    for key in manifest["scalars"]
        .as_object()
        .expect("scalars object")
        .keys()
    {
        if key == "k7_antideriv_diff" {
            check_scalar_tol(&mut results, &map, &manifest, key, 1e-13, 1e-13);
        } else {
            check_scalar_bits(&mut results, &map, &manifest, key);
        }
    }
    check_eq(&mut results, &map, "doc_derived_residual_nan", "true");

    assert_oracle_results(
        "interpolate::fitpack_classes",
        KNOWN_FITPACK_CLASSES,
        &results,
    );
}
