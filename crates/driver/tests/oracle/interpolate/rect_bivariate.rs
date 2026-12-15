//! Differential oracle tests for `RectBivariateSpline` (`roadmap 3.21.7`) against
//! `scipy.interpolate.RectBivariateSpline` (`1.18.1`).

use super::{
    BARYON_HEX_HELPERS, check_array_bits, check_eq, check_scalar_bits, load_manifest, parse_cases,
    run_baryon, run_panic_dispatch,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `RectBivariateSpline` numeric checks.
const KNOWN_RECT_BIVARIATE: &[KnownMismatch] = &[];

/// Known differential mismatches for `RectBivariateSpline` panic checks.
const KNOWN_RECT_BIVARIATE_PANICS: &[KnownMismatch] = &[];

/// Baryon program exercising `RectBivariateSpline` across degrees `1..=5`, minimal and `8x6`
/// grids, wide `bbox`, scalar `__call__`, overloaded `ev` (scalar, 1-D, 2-D, broadcasting,
/// empty), clamping/`Inf`/`NaN`, `(dx, dy)` derivatives, and `integral`.
const RECT_BIVARIATE_PROGRAM: &str = r#"from math import cos, inf, nan, sin
from interpolate import RectBivariateSpline


def emit_s(tag: str, val: f64):
    print(f"CASE\t{tag}\t{hex_f64(val)}")


def emit_a1(tag: str, arr: Array[f64, 1]):
    print(f"CASE\t{tag}\t{len(arr)}\t{hex_arr(arr)}")


def emit_a2(tag: str, arr: Array[f64, 2]):
    rows = arr.shape[0]
    cols = arr.shape[1]
    flat: Array[f64, 1] = Array.zeros(rows * cols)
    for i in range(rows):
        for j in range(cols):
            flat[i * cols + j] = arr[i, j]
    print(f"CASE\t{tag}\t{len(flat)}\t{hex_arr(flat)}")


def make_grid(mx: int, my: int) -> tuple[Array[f64, 1], Array[f64, 1], Array[f64, 2]]:
    x: Array[f64, 1] = Array.zeros(mx)
    y: Array[f64, 1] = Array.zeros(my)
    for i in range(mx):
        x[i] = 0.4 * f64(i) + 0.03 * f64((i * 7) % 5)
    for j in range(my):
        y[j] = -1.5 + 0.6 * f64(j) + 0.02 * f64((j * 5) % 4)
    z: Array[f64, 2] = Array.zeros((mx, my))
    for i in range(mx):
        for j in range(my):
            xi = x[i]
            yj = y[j]
            z[i, j] = sin(xi) * cos(0.7 * yj) + 0.1 * xi * yj - 0.05 * (yj * yj)
    return (x, y, z)


def col_2d(vals: Array[f64, 1]) -> Array[f64, 2]:
    out: Array[f64, 2] = Array.zeros((len(vals), 1))
    for i in range(len(vals)):
        out[i, 0] = vals[i]
    return out


def row_2d(vals: Array[f64, 1]) -> Array[f64, 2]:
    out: Array[f64, 2] = Array.zeros((1, len(vals)))
    for j in range(len(vals)):
        out[0, j] = vals[j]
    return out


def run_fits_and_bbox(
    x8: Array[f64, 1], y6: Array[f64, 1], z86: Array[f64, 2]
):
    for kx in range(1, 6):
        for ky in range(1, 6):
            rbs = RectBivariateSpline(x8, y6, z86, kx=kx, ky=ky, s=0.0)
            tx, ty = rbs.get_knots()
            tag = f"grid8x6_k{kx}x{ky}"
            emit_a1(f"{tag}_tx", tx)
            emit_a1(f"{tag}_ty", ty)
            emit_a1(f"{tag}_c", rbs.get_coeffs())
            emit_s(f"{tag}_fp", rbs.get_residual())
            emit_s(f"{tag}_call", rbs(1.23, 0.45))
            emit_s(f"{tag}_ev_s", rbs.ev(1.23, 0.45))

            xm, ym, zm = make_grid(kx + 1, ky + 1)
            rbs_min = RectBivariateSpline(xm, ym, zm, kx=kx, ky=ky, s=0.0)
            txm, tym = rbs_min.get_knots()
            mtag = f"min_k{kx}x{ky}"
            emit_a1(f"{mtag}_tx", txm)
            emit_a1(f"{mtag}_ty", tym)
            emit_a1(f"{mtag}_c", rbs_min.get_coeffs())
            emit_s(f"{mtag}_eval", rbs_min.ev(xm[0] + 0.15, ym[0] + 0.25))

    rbs_bbox = RectBivariateSpline(
        x8, y6, z86, bbox=[-1.0, 5.0, -3.0, 3.0], kx=3, ky=2, s=0.0
    )
    txb, tyb = rbs_bbox.get_knots()
    emit_a1("bbox_wide_tx", txb)
    emit_a1("bbox_wide_ty", tyb)
    emit_a1("bbox_wide_c", rbs_bbox.get_coeffs())
    emit_s("bbox_wide_in_oob", rbs_bbox.ev(-0.5, -2.5))
    emit_s("bbox_wide_out_low", rbs_bbox.ev(-2.0, -4.0))
    emit_s("bbox_wide_at_min", rbs_bbox.ev(-1.0, -3.0))
    emit_s("bbox_wide_out_high", rbs_bbox.ev(5.5, 4.0))
    emit_s("int_wide_bbox", rbs_bbox.integral(-10.0, 10.0, -10.0, 10.0))


def run_eval_clamp_integral(
    x8: Array[f64, 1], y6: Array[f64, 1], z86: Array[f64, 2]
):
    rbs3 = RectBivariateSpline(x8, y6, z86, kx=3, ky=3, s=0.0)
    emit_s("call_grid_true_s", rbs3(1.1, 0.3, grid=True))
    emit_s("call_grid_false_s", rbs3(1.1, 0.3, grid=False))
    emit_a1(
        "ev_1d_same",
        rbs3.ev(Array([0.2, 1.1, 2.5, 0.7]), Array([-1.0, 0.0, 0.5, -0.3])),
    )
    emit_a1("ev_1d_bcast_x1", rbs3.ev(Array([1.1]), Array([-1.0, 0.3, 1.2])))
    emit_a1("ev_1d_bcast_y1", rbs3.ev(Array([0.2, 1.1, 2.5]), Array([0.3])))
    emit_a2(
        "ev_2d_same",
        rbs3.ev(Array([[0.5, 1.0], [1.5, 2.0]]), Array([[-0.5, 0.0], [0.5, 1.0]])),
    )
    qx = Array([0.2, 1.1, 2.5])
    qy = Array([-1.0, 0.3, 1.2, 1.5])
    emit_a2("ev_2d_outer", rbs3.ev(col_2d(qx), row_2d(qy)))
    emit_a2("ev_nodes_3x3", rbs3.ev(col_2d(x8), row_2d(y6)))

    empty1: Array[f64, 1] = Array.zeros(0)
    out_empty1 = rbs3.ev(empty1, Array([0.3]), dx=10, dy=0)
    print(f"CASE\tev_1d_empty\t{len(out_empty1)}")
    out_empty2 = rbs3.ev(Array.zeros((0, 1)), Array.zeros((1, 2)), dx=10, dy=0)
    print(f"CASE\tev_2d_empty\t{out_empty2.shape[0]}x{out_empty2.shape[1]}")

    xb = x8[0]
    xe = x8[len(x8) - 1]
    yb = y6[0]
    ye = y6[len(y6) - 1]
    emit_s("clamp_low_low", rbs3.ev(xb - 2.0, yb - 2.0))
    emit_s("clamp_at_min", rbs3.ev(xb, yb))
    emit_s("clamp_high_high", rbs3.ev(xe + 2.0, ye + 2.0))
    emit_s("clamp_at_max", rbs3.ev(xe, ye))
    emit_s("clamp_dx1_dy0_low", rbs3.ev(xb - 2.0, 0.0, dx=1, dy=0))
    emit_s("clamp_dx1_dy0_min", rbs3.ev(xb, 0.0, dx=1, dy=0))
    emit_s("clamp_dx1_dy1_high", rbs3.ev(xe + 2.0, ye + 2.0, dx=1, dy=1))
    emit_s("clamp_dx1_dy1_max", rbs3.ev(xe, ye, dx=1, dy=1))
    emit_s("inf_pos", rbs3.ev(inf, 0.0))
    emit_s("inf_neg", rbs3.ev(-inf, -inf))
    emit_s("nan_x", rbs3.ev(nan, 0.0))
    emit_s("nan_y", rbs3.ev(1.0, nan))
    emit_s("nan_dx1", rbs3.ev(nan, 0.0, dx=1, dy=0))
    znan = Array.fill((4, 4), nan)
    g4 = Array([0.0, 1.0, 2.0, 3.0])
    emit_s("z_nan_residual", RectBivariateSpline(g4, g4, znan).get_residual())

    emit_s("int_full", rbs3.integral(xb, xe, yb, ye))
    emit_s("int_sub", rbs3.integral(0.3, 2.1, -0.8, 0.7))
    emit_s("int_wider", rbs3.integral(xb - 5.0, xe + 5.0, yb - 5.0, ye + 5.0))
    emit_s("int_rev_x", rbs3.integral(2.1, 0.3, -0.8, 0.7))
    emit_s("int_rev_y", rbs3.integral(0.3, 2.1, 0.7, -0.8))
    emit_s("int_rev_both", rbs3.integral(2.1, 0.3, 0.7, -0.8))
    emit_s("int_zero_x", rbs3.integral(1.0, 1.0, -0.8, 0.7))
    emit_s("int_outside", rbs3.integral(xe + 1.0, xe + 3.0, yb, ye))
    emit_s("int_nan", rbs3.integral(nan, 2.0, -0.8, 0.7))
    emit_s("int_zero_x_nan_y", rbs3.integral(1.0, 1.0, nan, 0.7))


def run_derivatives(
    x8: Array[f64, 1], y6: Array[f64, 1], z86: Array[f64, 2]
):
    px1d = Array([0.2, 1.23, 2.5])
    py1d = Array([1.1, 0.12, -0.9])
    px2d = Array([[0.5], [1.5]])
    py2d = Array([[-0.5, 0.5]])
    for pair in [(1, 1), (1, 3), (2, 3), (3, 3), (5, 4)]:
        kx = pair[0]
        ky = pair[1]
        rbs_d = RectBivariateSpline(x8, y6, z86, kx=kx, ky=ky, s=0.0)
        for dx in range(kx):
            for dy in range(ky):
                tag = f"deriv_k{kx}x{ky}_dx{dx}_dy{dy}"
                emit_s(f"{tag}_s", rbs_d(1.23, 0.12, dx=dx, dy=dy))
                emit_a1(f"{tag}_1d", rbs_d.ev(px1d, py1d, dx=dx, dy=dy))
                emit_a2(f"{tag}_2d", rbs_d.ev(px2d, py2d, dx=dx, dy=dy))


def main():
    x8, y6, z86 = make_grid(8, 6)
    run_fits_and_bbox(x8, y6, z86)
    run_eval_clamp_integral(x8, y6, z86)
    run_derivatives(x8, y6, z86)
"#;

/// Single Baryon program dispatching `RectBivariateSpline` panic cases by CLI argument.
const RECT_BIVARIATE_PANICS_PROGRAM: &str = r#"from math import inf, nan
from sys import argv
from interpolate import RectBivariateSpline


def main():
    case = argv[1].copy()
    x4 = Array([0.0, 1.0, 2.0, 3.0])
    z4 = Array.zeros((4, 4))
    rbs3 = RectBivariateSpline(x4, x4, z4, kx=3, ky=3, s=0.0)

    if case == "x_dup":
        print(RectBivariateSpline(Array([0.0, 1.0, 1.0, 2.0]), x4, z4).fp)
    elif case == "x_dec":
        print(RectBivariateSpline(Array([0.0, 2.0, 1.0, 3.0]), x4, z4).fp)
    elif case == "y_dup":
        print(RectBivariateSpline(x4, Array([0.0, 1.0, 1.0, 2.0]), z4).fp)
    elif case == "y_dec":
        print(RectBivariateSpline(x4, Array([0.0, 2.0, 1.0, 3.0]), z4).fp)
    elif case == "x_nan":
        print(RectBivariateSpline(Array([0.0, nan, 2.0, 3.0]), x4, z4).fp)
    elif case == "y_nan":
        print(RectBivariateSpline(x4, Array([0.0, 1.0, nan, 3.0]), z4).fp)
    elif case == "z_shape_x":
        print(RectBivariateSpline(x4, x4, Array.zeros((5, 4))).fp)
    elif case == "z_shape_y":
        print(RectBivariateSpline(x4, x4, Array.zeros((4, 5))).fp)
    elif case == "bbox_len_2":
        print(RectBivariateSpline(x4, x4, z4, bbox=[0.0, 3.0]).fp)
    elif case == "s_neg":
        print(RectBivariateSpline(x4, x4, z4, s=-1.0).fp)
    elif case == "s_nan":
        print(RectBivariateSpline(x4, x4, z4, s=nan).fp)
    elif case == "x_len_eq_kx":
        print(RectBivariateSpline(Array([0.0, 1.0, 2.0]), x4, Array.zeros((3, 4)), kx=3, ky=3).fp)
    elif case == "y_len_eq_ky":
        print(RectBivariateSpline(x4, Array([0.0, 1.0, 2.0]), Array.zeros((4, 3)), kx=3, ky=3).fp)
    elif case == "kx_0":
        print(RectBivariateSpline(x4, x4, z4, kx=0).fp)
    elif case == "kx_6":
        x8 = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
        print(RectBivariateSpline(x8, x8, Array.zeros((8, 8)), kx=6).fp)
    elif case == "ky_0":
        print(RectBivariateSpline(x4, x4, z4, ky=0).fp)
    elif case == "ky_6":
        x8 = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
        print(RectBivariateSpline(x8, x8, Array.zeros((8, 8)), ky=6).fp)
    elif case == "bbox_xb_gt_x0":
        print(RectBivariateSpline(x4, x4, z4, bbox=[0.5, 3.0, 0.0, 3.0]).fp)
    elif case == "bbox_xe_lt_xm1":
        print(RectBivariateSpline(x4, x4, z4, bbox=[0.0, 2.5, 0.0, 3.0]).fp)
    elif case == "bbox_yb_gt_y0":
        print(RectBivariateSpline(x4, x4, z4, bbox=[0.0, 3.0, 0.5, 3.0]).fp)
    elif case == "bbox_ye_lt_ym1":
        print(RectBivariateSpline(x4, x4, z4, bbox=[0.0, 3.0, 0.0, 2.5]).fp)
    elif case == "call_dx_eq_kx":
        print(rbs3(1.0, 0.0, dx=3, dy=0, grid=True))
    elif case == "call_dy_eq_ky":
        print(rbs3(1.0, 0.0, dx=0, dy=3, grid=True))
    elif case == "call_dx_neg":
        print(rbs3(1.0, 0.0, dx=-1, dy=0, grid=True))
    elif case == "call_grid_false_dx_eq_kx":
        print(rbs3(1.0, 0.0, dx=3, dy=0, grid=False))
    elif case == "ev_s_dx_eq_kx":
        print(rbs3.ev(1.0, 0.0, dx=3, dy=0))
    elif case == "ev_1d_dy_neg":
        print(len(rbs3.ev(Array([1.0]), Array([0.0]), dx=0, dy=-1)))
    elif case == "ev_1d_mismatch":
        print(len(rbs3.ev(Array([1.0, 2.0, 3.0]), Array([0.0, 1.0]))))
    elif case == "ev_2d_mismatch":
        print(rbs3.ev(Array.zeros((2, 3)), Array.zeros((2, 2))).size)
    elif case == "s_pos":
        print(RectBivariateSpline(x4, x4, z4, s=0.5).fp)
    elif case == "s_inf":
        print(RectBivariateSpline(x4, x4, z4, s=inf).fp)
    else:
        assert False, f"unknown case {case}"
"#;

/// Maps each `rect_bivariate.json["panics"]` key to the expected panic needle, taking the first
/// line for multi-line FITPACK `ier=10` messages and an invariant literal substring where
/// Baryon's `assert` prints raw f-string source (`ROADMAP.md` Idea `I.28`).
fn expected_panic_needle<'a>(key: &str, raw: &'a str) -> &'a str {
    let needle = match key {
        "kx_0" | "kx_6" | "ky_0" | "ky_6" | "bbox_xb_gt_x0" | "bbox_xe_lt_xm1"
        | "bbox_yb_gt_y0" | "bbox_ye_lt_ym1" => Some("Error on entry, no approximation returned."),
        "ev_1d_mismatch" | "ev_2d_mismatch" => {
            Some("shape mismatch: objects cannot be broadcast to a single shape.")
        }
        _ => None,
    };
    if let Some(sub) = needle {
        assert!(
            raw.contains(sub),
            "manifest message for `{key}` no longer contains `{sub}`"
        );
        sub
    } else {
        raw.trim()
    }
}

/// Checks bit-exact IEEE-754 hex output for `RectBivariateSpline` against `rect_bivariate.json`.
#[test]
fn rect_bivariate_matches_scipy() {
    let manifest = load_manifest("rect_bivariate.json").expect("load rect_bivariate.json");
    let source = format!("{BARYON_HEX_HELPERS}\n{RECT_BIVARIATE_PROGRAM}");
    let stdout = run_baryon("interp_rect_bivariate", &source).expect("run interp_rect_bivariate");
    let map = parse_cases(&stdout).expect("parse CASE lines");
    let mut results = Vec::new();

    for kx in 1..=5 {
        for ky in 1..=5 {
            for suffix in ["tx", "ty", "c"] {
                let key = format!("grid8x6_k{kx}x{ky}_{suffix}");
                check_array_bits(&mut results, &map, &manifest, &key);
                let mkey = format!("min_k{kx}x{ky}_{suffix}");
                check_array_bits(&mut results, &map, &manifest, &mkey);
            }
            for suffix in ["fp", "call", "ev_s"] {
                let key = format!("grid8x6_k{kx}x{ky}_{suffix}");
                check_scalar_bits(&mut results, &map, &manifest, &key);
            }
            let eval_key = format!("min_k{kx}x{ky}_eval");
            check_scalar_bits(&mut results, &map, &manifest, &eval_key);
        }
    }

    for key in ["bbox_wide_tx", "bbox_wide_ty", "bbox_wide_c"] {
        check_array_bits(&mut results, &map, &manifest, key);
    }
    for key in [
        "bbox_wide_in_oob",
        "bbox_wide_out_low",
        "bbox_wide_at_min",
        "bbox_wide_out_high",
        "int_wide_bbox",
    ] {
        check_scalar_bits(&mut results, &map, &manifest, key);
    }

    for key in [
        "ev_1d_same",
        "ev_1d_bcast_x1",
        "ev_1d_bcast_y1",
        "ev_2d_same",
        "ev_2d_outer",
        "ev_nodes_3x3",
    ] {
        check_array_bits(&mut results, &map, &manifest, key);
    }
    check_eq(&mut results, &map, "ev_1d_empty", "0");
    check_eq(&mut results, &map, "ev_2d_empty", "0x2");

    for key in [
        "call_grid_true_s",
        "call_grid_false_s",
        "clamp_low_low",
        "clamp_at_min",
        "clamp_high_high",
        "clamp_at_max",
        "clamp_dx1_dy0_low",
        "clamp_dx1_dy0_min",
        "clamp_dx1_dy1_high",
        "clamp_dx1_dy1_max",
        "inf_pos",
        "inf_neg",
        "nan_x",
        "nan_y",
        "nan_dx1",
        "z_nan_residual",
        "int_full",
        "int_sub",
        "int_wider",
        "int_rev_x",
        "int_rev_y",
        "int_rev_both",
        "int_zero_x",
        "int_outside",
        "int_nan",
        "int_zero_x_nan_y",
    ] {
        check_scalar_bits(&mut results, &map, &manifest, key);
    }

    for (kx, ky) in [(1, 1), (1, 3), (2, 3), (3, 3), (5, 4)] {
        for dx in 0..kx {
            for dy in 0..ky {
                let tag = format!("deriv_k{kx}x{ky}_dx{dx}_dy{dy}");
                check_scalar_bits(&mut results, &map, &manifest, &format!("{tag}_s"));
                check_array_bits(&mut results, &map, &manifest, &format!("{tag}_1d"));
                check_array_bits(&mut results, &map, &manifest, &format!("{tag}_2d"));
            }
        }
    }

    assert_oracle_results(
        "interpolate::rect_bivariate",
        KNOWN_RECT_BIVARIATE,
        &results,
    );
}

/// Checks `RectBivariateSpline` validation and derivative panics against `rect_bivariate.json`.
#[test]
fn rect_bivariate_panics_match_scipy() {
    let manifest = load_manifest("rect_bivariate.json").expect("load rect_bivariate.json");
    let panic_map = manifest["panics"]
        .as_object()
        .expect("panics object in rect_bivariate.json");

    let manifest_keys = [
        "x_dup",
        "x_dec",
        "y_dup",
        "y_dec",
        "x_nan",
        "y_nan",
        "z_shape_x",
        "z_shape_y",
        "bbox_len_2",
        "s_neg",
        "s_nan",
        "x_len_eq_kx",
        "y_len_eq_ky",
        "kx_0",
        "kx_6",
        "ky_0",
        "ky_6",
        "bbox_xb_gt_x0",
        "bbox_xe_lt_xm1",
        "bbox_yb_gt_y0",
        "bbox_ye_lt_ym1",
        "call_dx_eq_kx",
        "call_dy_eq_ky",
        "call_dx_neg",
        "call_grid_false_dx_eq_kx",
        "ev_s_dx_eq_kx",
        "ev_1d_dy_neg",
        "ev_1d_mismatch",
        "ev_2d_mismatch",
    ];
    assert_eq!(manifest_keys.len(), panic_map.len());

    let mut cases: Vec<(&str, &str)> = manifest_keys
        .iter()
        .map(|&key| {
            let raw = panic_map[key]["message"]
                .as_str()
                .expect("panic message string");
            (key, expected_panic_needle(key, raw))
        })
        .collect();
    cases.push(("s_pos", "smoothing s > 0 is not built yet"));
    cases.push(("s_inf", "smoothing s > 0 is not built yet"));

    let results = run_panic_dispatch(
        "interp_rect_bivariate_panics",
        RECT_BIVARIATE_PANICS_PROGRAM,
        &cases,
    );
    assert_oracle_results(
        "interpolate::rect_bivariate_panics",
        KNOWN_RECT_BIVARIATE_PANICS,
        &results,
    );
}
