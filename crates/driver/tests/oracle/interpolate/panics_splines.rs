//! Differential oracle panic tests for `CubicSpline`, `PchipInterpolator`,
//! `Akima1DInterpolator`, `PPoly`, `BSpline`, `make_interp_spline`, `make_lsq_spline`, and
//! `make_smoothing_spline` against `SciPy` (`1.18.1`).

use super::{load_manifest, run_panic_dispatch};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `CubicSpline`, Hermite, and `PPoly` error panics.
const KNOWN_CUBIC_PPOLY_PANICS: &[KnownMismatch] = &[];

/// Known differential mismatches for `BSpline`, `make_interp_spline`, `make_lsq_spline`, and
/// `make_smoothing_spline` error panics.
const KNOWN_BSPLINE_PANICS: &[KnownMismatch] = &[
    KnownMismatch {
        case: "mis_singular",
        roadmap: "1.9.901",
        summary: "collocation_matrix writes out of bounds on Schoenberg-Whitney violation",
    },
    KnownMismatch {
        case: "lsq_oob_unclamped",
        roadmap: "1.9.902",
        summary: "make_lsq_spline checks t[len(t)-k] instead of t[len(t)-k-1], crashing in de_boor",
    },
    KnownMismatch {
        case: "lsq_nc_gt_m_qr",
        roadmap: "1.9.903",
        summary: "make_lsq_spline qr misses m >= nc check, crashing out of bounds in _qr_solve",
    },
    KnownMismatch {
        case: "sm_bad_w_len",
        roadmap: "1.9.904",
        summary: "make_smoothing_spline misses len(w) == n check, crashing OOB in _penalty",
    },
    KnownMismatch {
        case: "sm_w_too_long",
        roadmap: "1.9.904",
        summary: "make_smoothing_spline misses len(w) == n check, ignoring extra weights",
    },
    KnownMismatch {
        case: "sm_nan_y_lam",
        roadmap: "1.9.905",
        summary: "make_smoothing_spline lacks isfinite check on y with explicit lam, returning NaN",
    },
    KnownMismatch {
        case: "sm_inf_y_lam",
        roadmap: "1.9.905",
        summary: "make_smoothing_spline lacks isfinite check on y with explicit lam, returning NaN",
    },
    KnownMismatch {
        case: "sm_inf_w",
        roadmap: "1.9.905",
        summary: "make_smoothing_spline lacks isfinite check on w, failing later in GCV Cholesky",
    },
];

/// Returns the expected stderr substring for a cubic/hermite/ppoly panic case.
///
/// Baryon's `assert` prints its message argument as literal source text (`ROADMAP.md` Idea
/// `I.28`, `docs/reference/errors.md#panics`) rather than evaluating f-strings or joining
/// parenthesized literals. For those guards, assert that `SciPy`'s manifest message contains
/// an invariant literal substring and match on that substring.
fn expected_cubic_panic_needle<'a>(key: &str, want_msg: &'a str) -> &'a str {
    let needle = match key {
        "cs_bad_bc" => Some(" is not allowed."),
        "cs_per_mismatch" => Some("The first and last `y` point along axis 0 must be identical"),
        "akima_bad_method" => Some(" is unsupported."),
        _ => None,
    };
    if let Some(sub) = needle {
        assert!(
            want_msg.contains(sub),
            "manifest message for `{key}` no longer contains `{sub}`"
        );
        sub
    } else {
        want_msg
    }
}

/// Returns the expected stderr substring for a `BSpline`/`make_*_spline` panic case,
/// accounting for `ROADMAP.md` Idea `I.28` literal-source assert messages.
fn expected_bspline_panic_needle<'a>(key: &str, want_msg: &'a str) -> &'a str {
    let needle = match key {
        "bs_few_knots" => Some("Need at least "),
        "bs_neg_nu" => Some("Cannot do derivative order nu= "),
        "bs_der_gt_k" => Some("Order of derivative (n = "),
        "bs_der_mult_k" => {
            Some("The spline has internal repeated knots and is not differentiable ")
        }
        "mis_len_mismatch" => Some("Shapes of x ("),
        "mis_bad_bc" => Some("Unknown boundary condition : "),
        "mis_n2_k3" => Some("The number of derivatives at boundaries does not match: "),
        "mis_oob_base" | "lsq_oob_base" => Some("Out of bounds w/ x = "),
        "lsq_sw_norm_eq" => Some("-th leading minor not positive definite"),
        "lsq_bad_method" => Some("Unknown method ='"),
        _ => None,
    };
    if let Some(sub) = needle {
        assert!(
            want_msg.contains(sub),
            "manifest message for `{key}` no longer contains `{sub}`"
        );
        sub
    } else {
        want_msg
    }
}

/// Baryon panic dispatch program covering all 14 `cubic_ppoly.json["panics"]` inputs.
const CUBIC_PPOLY_PANICS_PROGRAM: &str = r#"from math import inf, nan
import sys
from interpolate import Akima1DInterpolator, CubicSpline, PPoly, PchipInterpolator


def main():
    args = sys.argv
    case = args[1].copy()
    if case == "cs_too_few":
        print(CubicSpline(Array([0.0]), Array([1.0]))(0.5))
    elif case == "cs_len_mismatch":
        print(CubicSpline(Array([0.0, 1.0]), Array([1.0, 2.0, 3.0]))(0.5))
    elif case == "cs_nan_x":
        print(CubicSpline(Array([0.0, nan]), Array([1.0, 2.0]))(0.5))
    elif case == "cs_inf_y":
        print(CubicSpline(Array([0.0, 1.0]), Array([1.0, inf]))(0.5))
    elif case == "cs_dup_x":
        print(CubicSpline(Array([0.0, 1.0, 1.0]), Array([1.0, 2.0, 3.0]))(0.5))
    elif case == "cs_dec_x":
        print(CubicSpline(Array([0.0, 2.0, 1.0]), Array([1.0, 2.0, 3.0]))(0.5))
    elif case == "cs_bad_bc":
        print(CubicSpline(Array([0.0, 1.0]), Array([1.0, 2.0]), bc_type="bad")(0.5))
    elif case == "cs_per_mismatch":
        print(
            CubicSpline(
                Array([0.0, 1.0, 2.0]), Array([1.0, 2.0, 1.1]), bc_type="periodic"
            )(0.5)
        )
    elif case == "pchip_too_few":
        print(PchipInterpolator(Array([0.0]), Array([1.0]))(0.5))
    elif case == "akima_bad_method":
        print(
            Akima1DInterpolator(
                Array([0.0, 1.0]), Array([1.0, 2.0]), method="bad"
            )(0.5)
        )
    elif case == "ppoly_order0":
        c0: Array[f64, 2] = Array.zeros((0, 1))
        print(PPoly(c0, Array([0.0, 1.0]))(0.5))
    elif case == "ppoly_one_bp":
        c1: Array[f64, 2] = Array.zeros((2, 0))
        print(PPoly(c1, Array([0.0]))(0.5))
    elif case == "ppoly_col_mismatch":
        c2: Array[f64, 2] = Array.zeros((3, 2))
        print(PPoly(c2, Array([0.0, 1.0]))(0.5))
    elif case == "ppoly_neg_nu":
        c3: Array[f64, 2] = Array.ones((2, 1))
        print(PPoly(c3, Array([0.0, 1.0]))(0.5, -1))
"#;

/// Baryon panic dispatch program covering all 37 `bsplines.json["panics"]` inputs.
const BSPLINE_PANICS_PROGRAM: &str = r#"from math import inf, nan
import sys
from interpolate import (
    BSpline,
    make_interp_spline,
    make_lsq_spline,
    make_smoothing_spline,
)


def main():
    args = sys.argv
    case = args[1].copy()
    x5 = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y5 = Array([1.0, 2.0, 0.0, 1.0, 3.0])
    y5b = Array([1.0, 2.0, 0.0, 1.0, 2.0])
    if case == "bs_neg_k":
        print(BSpline(Array([0.0, 1.0]), Array([1.0]), -1)(0.5))
    elif case == "bs_few_knots":
        print(BSpline(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0]), 1)(0.5))
    elif case == "bs_dec_knots":
        print(BSpline(Array([0.0, 1.0, 0.5, 2.0]), Array([1.0, 2.0]), 1)(0.5))
    elif case == "bs_flat_base":
        t = Array([0.0, 1.0, 1.0, 1.0, 1.0, 2.0])
        print(BSpline(t, Array([1.0, 2.0, 3.0]), 2)(1.0))
    elif case == "bs_nan_knot":
        print(BSpline(Array([0.0, nan, 1.0, 2.0]), Array([1.0, 2.0]), 1)(0.5))
    elif case == "bs_few_c":
        print(BSpline(Array([0.0, 0.0, 1.0, 1.0]), Array([1.0]), 1)(0.5))
    elif case == "bs_neg_nu":
        print(BSpline(Array([0.0, 0.0, 1.0, 1.0]), Array([1.0, 2.0]), 1)(0.5, -1))
    elif case == "bs_der_gt_k":
        print(
            BSpline(Array([0.0, 0.0, 1.0, 1.0]), Array([1.0, 2.0]), 1)
            .derivative(2)(0.5)
        )
    elif case == "bs_der_mult_k":
        t = Array([0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0])
        c = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
        print(BSpline(t, c, 2).derivative(1)(0.5))
    elif case == "mis_len_mismatch":
        print(make_interp_spline(Array([0.0, 1.0]), Array([1.0, 2.0, 3.0]))(0.5))
    elif case == "mis_dup_x":
        x = Array([0.0, 1.0, 1.0, 2.0])
        print(make_interp_spline(x, Array([1.0, 2.0, 3.0, 4.0]))(0.5))
    elif case == "mis_dec_x":
        x = Array([0.0, 2.0, 1.0, 3.0])
        print(make_interp_spline(x, Array([1.0, 2.0, 0.0, 1.0]))(0.5))
    elif case == "mis_bad_bc":
        x = Array([0.0, 1.0, 2.0, 3.0])
        y = Array([1.0, 2.0, 0.0, 1.0])
        print(make_interp_spline(x, y, bc_type="bad")(0.5))
    elif case == "mis_per_mismatch":
        x = Array([0.0, 1.0, 2.0, 3.0])
        y = Array([1.0, 2.0, 0.0, 1.5])
        print(make_interp_spline(x, y, bc_type="periodic")(0.5))
    elif case == "mis_per_with_t":
        x = Array([0.0, 1.0, 2.0, 3.0])
        y = Array([1.0, 2.0, 0.0, 1.0])
        t = Array([0.0, 0.0, 0.0, 0.0, 3.0, 3.0, 3.0, 3.0])
        print(make_interp_spline(x, y, k=3, t=t, bc_type="periodic")(0.5))
    elif case == "mis_k0_with_t":
        x = Array([0.0, 1.0, 2.0])
        y = Array([1.0, 2.0, 0.0])
        t = Array([0.0, 1.0, 2.0, 2.0])
        print(make_interp_spline(x, y, k=0, t=t)(0.5))
    elif case == "mis_n2_k3":
        print(make_interp_spline(Array([0.0, 1.0]), Array([1.0, 2.0]), k=3)(0.5))
    elif case == "mis_oob_base":
        t = Array([0.0, 0.0, 0.0, 0.0, 2.0, 3.0, 3.0, 3.0, 4.0])
        print(make_interp_spline(x5, y5b, k=3, t=t)(0.5))
    elif case == "mis_singular":
        x = Array([0.0, 0.1, 0.2, 0.3, 0.4, 3.0])
        y = Array([1.0, 2.0, 0.0, 1.0, 2.0, 3.0])
        t = Array([0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0])
        print(make_interp_spline(x, y, k=3, t=t)(0.5))
    elif case == "lsq_few_x":
        x = Array([0.0, 1.0, 2.0])
        y = Array([1.0, 2.0, 0.0])
        t = Array([0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0])
        print(make_lsq_spline(x, y, t, k=3)(0.5))
    elif case == "lsq_neg_k":
        print(make_lsq_spline(Array([0.0, 1.0]), Array([1.0, 2.0]), Array([0.0, 1.0]), k=-1)(0.5))
    elif case == "lsq_dec_t":
        x = Array([0.0, 1.0, 2.0, 3.0])
        y = Array([1.0, 2.0, 0.0, 1.0])
        t = Array([0.0, 2.0, 1.0, 3.0])
        print(make_lsq_spline(x, y, t, k=1)(0.5))
    elif case == "lsq_oob_base":
        t = Array([0.0, 0.0, 0.0, 0.0, 2.0, 3.0, 3.0, 3.0, 4.0])
        print(make_lsq_spline(x5, y5b, t, k=3)(0.5))
    elif case == "lsq_oob_unclamped":
        t = Array([0.0, 0.0, 0.0, 0.0, 2.0, 3.0, 4.0, 5.0, 6.0])
        print(make_lsq_spline(x5, y5b, t, k=3)(0.5))
    elif case == "lsq_nc_gt_m_qr":
        t = Array([0.0, 0.0, 0.0, 0.0, 1.5, 2.5, 4.0, 4.0, 4.0, 4.0])
        print(make_lsq_spline(x5, y5b, t, k=3, method="qr")(0.5))
    elif case == "lsq_sw_norm_eq":
        x = Array([0.0, 0.1, 0.2, 0.3, 0.4, 4.0])
        y = Array([1.0, 2.0, 0.0, 1.0, 2.0, 3.0])
        t = Array([0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0, 4.0, 4.0, 4.0])
        print(make_lsq_spline(x, y, t, k=3, method="norm-eq")(0.5))
    elif case == "lsq_bad_method":
        x = Array([0.0, 1.0, 2.0, 3.0])
        y = Array([1.0, 2.0, 0.0, 1.0])
        t = Array([0.0, 0.0, 3.0, 3.0])
        print(make_lsq_spline(x, y, t, 1, method="lu")(0.5))
    elif case == "sm_few_pts":
        x = Array([0.0, 1.0, 2.0, 3.0])
        y = Array([1.0, 2.0, 0.0, 1.0])
        print(make_smoothing_spline(x, y)(0.5))
    elif case == "sm_dup_x":
        x = Array([0.0, 1.0, 1.0, 3.0, 4.0])
        print(make_smoothing_spline(x, y5)(0.5))
    elif case == "sm_nonpos_w":
        w = Array([1.0, 1.0, 0.0, 1.0, 1.0])
        print(make_smoothing_spline(x5, y5, w=w)(0.5))
    elif case == "sm_neg_lam":
        print(make_smoothing_spline(x5, y5, lam=-0.5)(0.5))
    elif case == "sm_bad_w_len":
        print(make_smoothing_spline(x5, y5, w=Array([1.0, 1.0]))(0.5))
    elif case == "sm_w_too_long":
        print(make_smoothing_spline(x5, y5, w=Array.ones(7))(0.5))
    elif case == "sm_nan_y_lam":
        yn = Array([1.0, nan, 0.0, 1.0, 3.0])
        print(make_smoothing_spline(x5, yn, lam=0.5)(0.5))
    elif case == "sm_inf_y_lam":
        yi = Array([1.0, inf, 0.0, 1.0, 3.0])
        print(make_smoothing_spline(x5, yi, lam=0.5)(0.5))
    elif case == "sm_inf_w":
        wi = Array([1.0, 1.0, inf, 1.0, 1.0])
        print(make_smoothing_spline(x5, y5, w=wi)(0.5))
    elif case == "sm_ill_posed":
        xi = Array([0.0, 1e-10, 2e-10, 1.0, 2.0])
        yi = Array([0.0, 1.0, 0.0, 1.0, 0.0])
        print(make_smoothing_spline(xi, yi)(0.5))
"#;

/// Verifies `CubicSpline`, `PchipInterpolator`, `Akima1DInterpolator`, and `PPoly` invalid inputs
/// panic with `SciPy`'s `ValueError`/`NotImplementedError` messages (`cubic_ppoly.json`).
#[test]
fn cubic_ppoly_invalid_inputs_panic() {
    let manifest = load_manifest("cubic_ppoly.json").expect("load cubic_ppoly.json");
    let panic_map = manifest["panics"].as_object().expect("panics object");
    let keys = [
        "cs_too_few",
        "cs_len_mismatch",
        "cs_nan_x",
        "cs_inf_y",
        "cs_dup_x",
        "cs_dec_x",
        "cs_bad_bc",
        "cs_per_mismatch",
        "pchip_too_few",
        "akima_bad_method",
        "ppoly_order0",
        "ppoly_one_bp",
        "ppoly_col_mismatch",
        "ppoly_neg_nu",
    ];
    assert_eq!(
        keys.len(),
        panic_map.len(),
        "cubic_ppoly panic case list out of sync with manifest"
    );
    let cases: Vec<(&str, &str)> = keys
        .iter()
        .map(|&key| {
            let msg = panic_map[key]["message"]
                .as_str()
                .expect("panic message string");
            (key, expected_cubic_panic_needle(key, msg))
        })
        .collect();
    let results = run_panic_dispatch(
        "interp_cubic_ppoly_panics",
        CUBIC_PPOLY_PANICS_PROGRAM,
        &cases,
    );
    assert_oracle_results(
        "interpolate::cubic_ppoly_panics",
        KNOWN_CUBIC_PPOLY_PANICS,
        &results,
    );
}

/// Verifies `BSpline`, `make_interp_spline`, `make_lsq_spline`, and `make_smoothing_spline`
/// invalid inputs panic with `SciPy`'s error messages (`bsplines.json`).
#[test]
fn bspline_invalid_inputs_panic() {
    let manifest = load_manifest("bsplines.json").expect("load bsplines.json");
    let panic_map = manifest["panics"].as_object().expect("panics object");
    let keys = [
        "bs_neg_k",
        "bs_few_knots",
        "bs_dec_knots",
        "bs_flat_base",
        "bs_nan_knot",
        "bs_few_c",
        "bs_neg_nu",
        "bs_der_gt_k",
        "bs_der_mult_k",
        "mis_len_mismatch",
        "mis_dup_x",
        "mis_dec_x",
        "mis_bad_bc",
        "mis_per_mismatch",
        "mis_per_with_t",
        "mis_k0_with_t",
        "mis_n2_k3",
        "mis_oob_base",
        "mis_singular",
        "lsq_few_x",
        "lsq_neg_k",
        "lsq_dec_t",
        "lsq_oob_base",
        "lsq_oob_unclamped",
        "lsq_nc_gt_m_qr",
        "lsq_sw_norm_eq",
        "lsq_bad_method",
        "sm_few_pts",
        "sm_dup_x",
        "sm_nonpos_w",
        "sm_neg_lam",
        "sm_bad_w_len",
        "sm_w_too_long",
        "sm_nan_y_lam",
        "sm_inf_y_lam",
        "sm_inf_w",
        "sm_ill_posed",
    ];
    assert_eq!(
        keys.len(),
        panic_map.len(),
        "bsplines panic case list out of sync with manifest"
    );
    let cases: Vec<(&str, &str)> = keys
        .iter()
        .map(|&key| {
            let msg = panic_map[key]["message"]
                .as_str()
                .expect("panic message string");
            (key, expected_bspline_panic_needle(key, msg))
        })
        .collect();
    let results = run_panic_dispatch("interp_bspline_panics", BSPLINE_PANICS_PROGRAM, &cases);
    assert_oracle_results(
        "interpolate::bspline_panics",
        KNOWN_BSPLINE_PANICS,
        &results,
    );
}
