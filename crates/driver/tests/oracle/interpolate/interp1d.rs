//! Differential oracle tests for `interp1d` (`roadmap 3.21.6`) against
//! `scipy.interpolate.interp1d` (`1.18.1`).

use super::{
    BARYON_HEX_HELPERS, check_array_bits, check_array_tol, load_manifest, parse_cases, run_baryon,
    run_panic_dispatch,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `interp1d` numeric checks.
const KNOWN_INTERP1D: &[KnownMismatch] = &[];

/// Known differential mismatches for `interp1d` panic checks.
const KNOWN_INTERP1D_PANICS: &[KnownMismatch] = &[];

/// Baryon program exercising all `interp1d` string kinds, integer orders `0..=5`, fill modes,
/// halfway ties, large-float midpoints, 1-ULP edges, duplicates, signed zero, `±inf`, unsorted
/// `NaN` stability, `n == 1`, and `NaN`/`Inf` inside spline inputs.
const INTERP1D_PROGRAM: &str = r#"from math import inf, nan
from interpolate import interp1d


def emit_a(tag: str, vals: Array[f64, 1]):
    print(f"CASE\t{tag}\t{len(vals)}\t{hex_arr(vals)}")


def eval_all(f: interp1d, qs: Array[f64, 1]) -> Array[f64, 1]:
    out: Array[f64, 1] = Array.zeros(len(qs))
    for i in range(len(qs)):
        out[i] = f(qs[i])
    return out


def nextafter_f64(val: f64, up: bool) -> f64:
    bits = Array.frombuffer(Array([val]).tobytes(), u64)
    if val == 0.0:
        bits[0] = u64(1) if up else ((u64(1) << u64(63)) | u64(1))
    elif up:
        bits[0] = bits[0] + u64(1) if val > 0.0 else bits[0] - u64(1)
    else:
        bits[0] = bits[0] - u64(1) if val > 0.0 else bits[0] + u64(1)
    return Array.frombuffer(bits.tobytes(), f64)[0]


def run_kinds(x: Array[f64, 1], y: Array[f64, 1], qx: Array[f64, 1]):
    str_kinds = [
        "linear",
        "nearest",
        "nearest-up",
        "previous",
        "next",
        "zero",
        "slinear",
        "quadratic",
        "cubic",
    ]
    for kind in str_kinds:
        tag = kind.replace("-", "_")
        emit_a(f"kind_{tag}_nan", eval_all(interp1d(x, y, kind=kind, bounds_error=False), qx))
        emit_a(
            f"kind_{tag}_fill_s",
            eval_all(interp1d(x, y, kind=kind, bounds_error=False, fill_value=-9.5), qx),
        )
        emit_a(
            f"kind_{tag}_fill_t",
            eval_all(interp1d(x, y, kind=kind, bounds_error=False, fill_value=(-1.25, 4.75)), qx),
        )
        emit_a(
            f"kind_{tag}_extrap",
            eval_all(interp1d(x, y, kind=kind, fill_value="extrapolate"), qx),
        )

    for k in range(6):
        emit_a(
            f"int_k{k}_fill_s",
            eval_all(interp1d(x, y, kind=k, bounds_error=False, fill_value=-3.0), qx),
        )
        emit_a(
            f"int_k{k}_fill_t",
            eval_all(interp1d(x, y, kind=k, bounds_error=False, fill_value=(-2.0, 5.0)), qx),
        )
        emit_a(
            f"int_k{k}_extrap",
            eval_all(interp1d(x, y, kind=k, fill_value="extrapolate"), qx),
        )

    f_def = interp1d(x, y)
    emit_a("default_inbounds", eval_all(f_def, Array([0.0, 0.9, 2.0, 5.5, nan])))


def run_edges_and_sorting(x: Array[f64, 1], y: Array[f64, 1], qx: Array[f64, 1]):
    xh = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    yh = Array([10.0, 20.0, 30.0, 40.0, 50.0])
    qh = Array([0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0])
    emit_a("nearest_halfway", eval_all(interp1d(xh, yh, kind="nearest"), qh))
    emit_a("nearest_up_halfway", eval_all(interp1d(xh, yh, kind="nearest-up"), qh))

    ql = Array([1.0e308, 1.3e308, 1.35e308, 1.4e308, 1.7e308])
    emit_a("nearest_large", eval_all(interp1d(Array([1e308, 1.7e308]), Array([1.0, 2.0]), kind="nearest"), ql))
    emit_a("nearest_up_large", eval_all(interp1d(Array([1e308, 1.7e308]), Array([1.0, 2.0]), kind="nearest-up"), ql))

    q_edge = Array([
        nextafter_f64(1.0, False),
        1.0,
        nextafter_f64(1.0, True),
        nextafter_f64(2.0, False),
        2.0,
        nextafter_f64(2.0, True),
    ])
    x_dup = Array([0.0, 1.0, 1.0, 2.0, 2.0, 3.0])
    y_dup = Array([1.0, 2.0, 5.0, 3.0, 8.0, 4.0])
    q_dup = Array([0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0])
    q_dup_e = Array([-0.5, 1.0, 2.0, 3.5])
    for kind in ["linear", "nearest", "nearest-up", "previous", "next"]:
        tag = kind.replace("-", "_")
        fe = interp1d(Array([0.0, 1.0, 2.0, 3.0]), Array([10.0, 20.0, 30.0, 40.0]), kind=kind)
        emit_a(f"edge_ulp_{tag}", eval_all(fe, q_edge))
        emit_a(f"dup_{tag}", eval_all(interp1d(x_dup, y_dup, kind=kind), q_dup))
        emit_a(f"dup_extrap_{tag}", eval_all(interp1d(x_dup, y_dup, kind=kind, fill_value="extrapolate"), q_dup_e))

    emit_a(
        "prev_signed_zero",
        eval_all(
            interp1d(Array([-0.0, 0.0, 1.0]), Array([1.0, 2.0, 3.0]), kind="previous"),
            Array([-0.0, 0.0, nextafter_f64(0.0, True)]),
        ),
    )
    emit_a(
        "next_signed_zero",
        eval_all(
            interp1d(Array([-1.0, 0.0, 0.0]), Array([1.0, 2.0, 3.0]), kind="next"),
            Array([nextafter_f64(0.0, False), -0.0, 0.0]),
        ),
    )
    emit_a(
        "prev_dup_ninf",
        eval_all(
            interp1d(Array([-inf, -inf, 1.0]), Array([10.0, 20.0, 30.0]), kind="previous"),
            Array([-inf, 0.0, 1.0]),
        ),
    )
    emit_a(
        "next_dup_pinf",
        eval_all(
            interp1d(Array([0.0, inf, inf]), Array([10.0, 20.0, 30.0]), kind="next"),
            Array([0.0, 1.0, inf]),
        ),
    )

    xu = Array([2.0, nan, 1.0, 2.0, nan, 0.0, 1.0, -1.0])
    yu = Array([20.0, 91.0, 10.0, 21.0, 92.0, 0.0, 11.0, -10.0])
    f_uns = interp1d(xu, yu, kind="linear", bounds_error=False)
    emit_a("unsorted_nan_x", f_uns.x)
    emit_a("unsorted_nan_y", f_uns.y)

    xu2 = Array([3.0, 0.0, 2.0, 1.0, 4.0])
    yu2 = Array([9.0, 0.0, 4.0, 1.0, 16.0])
    emit_a(
        "unsorted_cubic",
        eval_all(
            interp1d(xu2, yu2, kind="cubic", fill_value="extrapolate"),
            Array([-0.5, 0.5, 1.5, 2.5, 3.5, 4.5]),
        ),
    )
    emit_a(
        "assume_sorted_quad",
        eval_all(interp1d(x, y, kind="quadratic", assume_sorted=True, fill_value="extrapolate"), qx),
    )


def run_single_and_nonfinite():
    q1 = Array([0.0, 1.0, 2.0, nan])
    for kind in ["linear", "nearest", "nearest-up", "previous", "next", "zero"]:
        tag = kind.replace("-", "_")
        emit_a(
            f"n1_{tag}_fill",
            eval_all(interp1d(Array([1.0]), Array([5.0]), kind=kind, bounds_error=False, fill_value=-7.0), q1),
        )
        emit_a(
            f"n1_{tag}_extrap",
            eval_all(interp1d(Array([1.0]), Array([5.0]), kind=kind, fill_value="extrapolate"), q1),
        )
    emit_a(
        "n1_k0_nan_x",
        eval_all(
            interp1d(Array([nan]), Array([5.0]), kind=0, bounds_error=False, fill_value=-7.0),
            Array([-1.0, 0.0, nan]),
        ),
    )
    emit_a(
        "n1_k0_inf_x",
        eval_all(
            interp1d(Array([inf]), Array([5.0]), kind=0, bounds_error=False, fill_value=-7.0),
            Array([-1.0, inf, nan]),
        ),
    )

    q_ni = Array([-1.0, 0.5, 1.5, 2.5, 4.0, inf, nan])
    emit_a(
        "zero_all_nan_x",
        eval_all(
            interp1d(Array([nan, nan]), Array([1.0, 2.0]), kind="zero", bounds_error=False),
            Array([0.0, nan]),
        ),
    )
    emit_a(
        "zero_one_nan_x",
        eval_all(
            interp1d(Array([0.0, nan, 2.0]), Array([1.0, 2.0, 3.0]), kind="zero", bounds_error=False),
            Array([-1.0, 0.5, 1.5, 3.0, nan]),
        ),
    )
    emit_a(
        "slinear_one_nan_x",
        eval_all(
            interp1d(Array([0.0, nan, 2.0]), Array([1.0, 2.0, 3.0]), kind="slinear", bounds_error=False),
            Array([-1.0, 0.5, 1.5, 3.0, nan]),
        ),
    )
    emit_a(
        "zero_inf_x",
        eval_all(
            interp1d(Array([0.0, 1.0, inf]), Array([1.0, 2.0, 3.0]), kind="zero", fill_value="extrapolate"),
            Array([-1.0, 0.5, 1.5, inf]),
        ),
    )
    emit_a(
        "slinear_inf_x",
        eval_all(
            interp1d(Array([0.0, 1.0, inf]), Array([1.0, 2.0, 3.0]), kind="slinear", fill_value="extrapolate"),
            Array([-1.0, 0.5, 1.5, inf]),
        ),
    )
    emit_a(
        "zero_nan_y",
        eval_all(
            interp1d(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, nan, 0.0, 3.0]), kind="zero"),
            Array([0.5, 1.5, 2.5]),
        ),
    )
    emit_a(
        "slinear_nan_y",
        eval_all(
            interp1d(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, nan, 0.0, 3.0]), kind="slinear"),
            Array([0.5, 1.5, 2.5]),
        ),
    )
    emit_a(
        "cubic_one_nan_x",
        eval_all(
            interp1d(Array([0.0, nan, 2.0, 3.0]), Array([1.0, 2.0, 0.0, 3.0]), kind="cubic", bounds_error=False, fill_value=-9.0),
            q_ni,
        ),
    )
    emit_a(
        "cubic_one_nan_y",
        eval_all(
            interp1d(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, nan, 0.0, 3.0]), kind="cubic", bounds_error=False, fill_value=-9.0),
            q_ni,
        ),
    )
    emit_a(
        "cubic_inf_x",
        eval_all(
            interp1d(Array([0.0, 1.0, 2.0, inf]), Array([1.0, 2.0, 0.0, 3.0]), kind="cubic", bounds_error=False, fill_value=-9.0),
            q_ni,
        ),
    )
    emit_a(
        "cubic_inf_y",
        eval_all(
            interp1d(Array([0.0, 1.0, 2.0, 3.0]), Array([1.0, inf, 0.0, 3.0]), kind="cubic", bounds_error=False, fill_value=-9.0),
            q_ni,
        ),
    )
    emit_a(
        "linear_inf_extrap",
        eval_all(
            interp1d(Array([0.0, 1.0, 2.0]), Array([1.0, 1.0, 3.0]), kind="linear", fill_value="extrapolate"),
            Array([-inf, 0.5, inf, nan]),
        ),
    )
    emit_a(
        "linear_one_nan_x_np",
        eval_all(
            interp1d(Array([0.0, 2.0, nan]), Array([1.0, 3.0, 2.0]), kind="linear", bounds_error=False),
            Array([-1.0, 0.5, 1.5, 3.0, nan]),
        ),
    )


def main():
    x = Array([0.0, 0.5, 1.3, 2.0, 3.1, 4.0, 5.5])
    y = Array([1.2, -0.4, 2.7, 0.9, -1.5, 3.1, 0.2])
    qx = Array([-1.2, -0.0, 0.0, 0.25, 0.5, 0.9, 1.3, 1.65, 2.0, 2.55, 3.1, 3.55, 4.0, 4.75, 5.5, 6.8, nan])
    run_kinds(x, y, qx)
    run_edges_and_sorting(x, y, qx)
    run_single_and_nonfinite()
"#;

/// Single Baryon program dispatching `interp1d` panic cases by CLI argument.
const INTERP1D_PANICS_PROGRAM: &str = r#"from math import nan
from sys import argv
from interpolate import interp1d


def main():
    case = argv[1].copy()
    x4 = Array([0.0, 1.0, 2.0, 3.0])
    y4 = Array([1.0, 2.0, 0.0, 3.0])
    empty: Array[f64, 1] = Array.zeros(0)

    if case == "len_mismatch":
        print(interp1d(Array([0.0, 1.0]), Array([1.0, 2.0, 3.0]))(0.5))
    elif case == "len_mismatch_empty":
        print(interp1d(empty, Array([1.0]))(0.5))
    elif case == "empty_linear":
        print(interp1d(empty, empty)(0.5))
    elif case == "empty_assume_sorted":
        print(interp1d(empty, empty, assume_sorted=True)(0.5))
    elif case == "bad_kind_str":
        print(interp1d(x4, y4, kind="bogus")(0.5))
    elif case == "bad_kind_len_mismatch":
        print(interp1d(Array([0.0]), Array([1.0, 2.0]), kind="bogus")(0.5))
    elif case == "neg_k":
        print(interp1d(x4, y4, kind=-1)(0.5))
    elif case == "neg_k_len_mismatch":
        print(interp1d(Array([0.0]), Array([1.0, 2.0]), kind=-1)(0.5))
    elif case == "extrap_bounds_linear":
        print(interp1d(x4, y4, bounds_error=True, fill_value="extrapolate")(0.5))
    elif case == "extrap_bounds_prev":
        print(interp1d(x4, y4, kind="previous", bounds_error=True, fill_value="extrapolate")(0.5))
    elif case == "extrap_bounds_next":
        print(interp1d(x4, y4, kind="next", bounds_error=True, fill_value="extrapolate")(0.5))
    elif case == "extrap_bounds_cubic":
        print(interp1d(x4, y4, kind="cubic", bounds_error=True, fill_value="extrapolate")(0.5))
    elif case == "bad_fill_str":
        print(interp1d(x4, y4, bounds_error=False, fill_value="nope")(-1.0))
    elif case == "below_msg":
        print(interp1d(x4, y4)(-0.5))
    elif case == "above_msg":
        print(interp1d(x4, y4)(3.5))
    elif case == "n1_slinear":
        print(interp1d(Array([1.0]), Array([5.0]), kind="slinear")(1.0))
    elif case == "n1_k1":
        print(interp1d(Array([1.0]), Array([5.0]), kind=1)(1.0))
    elif case == "n2_quadratic":
        print(interp1d(Array([0.0, 1.0]), Array([1.0, 2.0]), kind="quadratic")(0.5))
    elif case == "n3_cubic":
        print(interp1d(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0, 3.0]), kind="cubic")(1.0))
    elif case == "n2_k2":
        print(interp1d(Array([0.0, 1.0]), Array([1.0, 2.0]), kind=2)(0.5))
    elif case == "n4_k4":
        print(interp1d(x4, y4, kind=4)(1.0))
    elif case == "all_nan_x_quadratic":
        print(interp1d(Array([nan, nan, nan]), Array([1.0, 2.0, 3.0]), kind="quadratic")(1.0))
    elif case == "all_nan_x_cubic":
        print(interp1d(Array([nan, nan, nan, nan]), y4, kind="cubic")(1.0))
    elif case == "one_nan_x_cubic_n3":
        print(interp1d(Array([0.0, nan, 2.0]), Array([1.0, 2.0, 3.0]), kind="cubic")(1.0))
    elif case == "dup_x_zero":
        print(interp1d(Array([0.0, 1.0, 1.0, 2.0]), y4, kind="zero")(1.0))
    elif case == "dup_x_slinear":
        print(interp1d(Array([0.0, 1.0, 1.0, 2.0]), y4, kind="slinear")(1.0))
    elif case == "dup_x_cubic":
        print(interp1d(Array([0.0, 1.0, 1.0, 2.0]), y4, kind="cubic")(1.0))
    elif case == "dup_x_cubic_nan_y":
        print(interp1d(Array([0.0, 1.0, 1.0, 2.0]), Array([1.0, nan, 0.0, 3.0]), kind="cubic")(1.0))
    elif case == "one_nan_x_cubic_oob":
        print(interp1d(Array([0.0, nan, 2.0, 3.0]), y4, kind="cubic")(-1.0))
    else:
        assert False, f"unknown case {case}"
"#;

/// Checks bit-exact IEEE-754 hex output for every `interp1d.json["arrays"]` case.
#[test]
fn interp1d_matches_scipy() {
    let manifest = load_manifest("interp1d.json").expect("load interp1d.json");
    let source = format!("{BARYON_HEX_HELPERS}\n{INTERP1D_PROGRAM}");
    let stdout = run_baryon("interp_interp1d", &source).expect("run interp_interp1d");
    let map = parse_cases(&stdout).expect("parse CASE lines");
    let arrays = manifest["arrays"]
        .as_object()
        .expect("arrays object in interp1d.json");

    let mut results = Vec::with_capacity(arrays.len());
    for key in arrays.keys() {
        let uses_dgbsv = key.starts_with("kind_quadratic_")
            || key.starts_with("kind_cubic_")
            || key.starts_with("int_k2_")
            || key.starts_with("int_k3_")
            || key.starts_with("int_k4_")
            || key.starts_with("int_k5_")
            || key == "unsorted_cubic"
            || key == "assume_sorted_quad";
        if uses_dgbsv {
            // OpenBLAS selects dgbsv kernels per CPU (SkylakeX vs Haswell FMA rounding),
            // matching `bspline_make.rs` (`check_array_tol(..., 1e-13, 1e-14)`).
            check_array_tol(&mut results, &map, &manifest, key, 1e-13, 1e-14);
        } else {
            check_array_bits(&mut results, &map, &manifest, key);
        }
    }
    assert_oracle_results("interpolate::interp1d", KNOWN_INTERP1D, &results);
}

/// Maps each `interp1d.json["panics"]` key to its expected panic needle, using an invariant
/// literal substring where Baryon's `assert` prints raw f-string source (`ROADMAP.md` Idea
/// `I.28`).
fn expected_panic_needle<'a>(key: &str, raw: &'a str) -> &'a str {
    let needle = match key {
        "bad_kind_str" => Some("is unsupported: Use fitpack routines for other types."),
        "bad_fill_str" => Some("could not convert string to float:"),
        "below_msg" | "one_nan_x_cubic_oob" => {
            Some("in x_new is below the interpolation range's minimum")
        }
        "above_msg" => Some("in x_new is above the interpolation range's maximum"),
        "n2_quadratic" | "n3_cubic" | "n2_k2" | "n4_k4" | "one_nan_x_cubic_n3" => {
            Some("The number of derivatives at boundaries does not match:")
        }
        _ => None,
    };
    if let Some(sub) = needle {
        assert!(
            raw.contains(sub),
            "manifest message for `{key}` no longer contains `{sub}`: {raw}"
        );
        sub
    } else {
        raw.trim()
    }
}

/// Checks `interp1d` validation and out-of-bounds panics against `interp1d.json["panics"]`.
#[test]
fn interp1d_panics_match_scipy() {
    let manifest = load_manifest("interp1d.json").expect("load interp1d.json");
    let panic_map = manifest["panics"]
        .as_object()
        .expect("panics object in interp1d.json");

    let cases: Vec<(&str, &str)> = panic_map
        .iter()
        .map(|(key, value)| {
            let raw = value["message"].as_str().expect("panic message string");
            (key.as_str(), expected_panic_needle(key, raw))
        })
        .collect();

    let results = run_panic_dispatch("interp_interp1d_panics", INTERP1D_PANICS_PROGRAM, &cases);
    assert_oracle_results(
        "interpolate::interp1d_panics",
        KNOWN_INTERP1D_PANICS,
        &results,
    );
}
