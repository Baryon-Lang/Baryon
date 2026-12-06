//! Differential oracle panic tests for FITPACK `splrep`, `splev`, `UnivariateSpline`,
//! `InterpolatedUnivariateSpline`, and `LSQUnivariateSpline` against `SciPy` (`1.18.1`).

use super::{load_manifest, run_panic_dispatch};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for FITPACK error panics.
const KNOWN_FITPACK_PANICS: &[KnownMismatch] = &[];

/// Baryon panic dispatch program covering all 31 `fitpack.json["panics"]` inputs plus 2
/// documented FITPACK panics (`doc_us_derived_set_s` and `doc_us_bad_bbox`).
const FITPACK_PANICS_PROGRAM: &str = r#"from math import nan, sin
import sys
from interpolate import (
    InterpolatedUnivariateSpline,
    LSQUnivariateSpline,
    UnivariateSpline,
    splev,
    splrep,
)


def main():
    args = sys.argv
    case = args[1].copy()
    x6 = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
    y6 = Array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0])
    x5 = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y5 = Array([1.0, 2.0, 0.0, 1.0, 2.0])
    if case == "splrep_dec_x":
        x_dec = Array([0.0, 2.0, 1.0, 3.0, 4.0, 5.0])
        print(len(splrep(x_dec, y6)[0]))
    elif case == "splrep_neg_s":
        print(len(splrep(x6, y6, s=-1.0)[0]))
    elif case == "splrep_bad_xb":
        print(len(splrep(x6, y6, xb=0.5)[0]))
    elif case == "splrep_bad_xe":
        print(len(splrep(x6, y6, xe=4.5)[0]))
    elif case == "splrep_bad_t":
        x10: Array[f64, 1] = Array.zeros(10)
        y10: Array[f64, 1] = Array.zeros(10)
        for i in range(10):
            xi = f64(i)
            x10[i] = xi
            y10[i] = sin(xi)
        print(len(splrep(x10, y10, t=Array([0.5, 0.6]))[0]))
    elif case == "splrep_task_m1_no_t":
        print(len(splrep(x6, y6, task=-1)[0]))
    elif case == "splrep_bad_task":
        print(len(splrep(x6, y6, task=2)[0]))
    elif case == "splrep_k6":
        print(len(splrep(x6, y6, k=6)[0]))
    elif case == "splrep_m_le_k":
        print(len(splrep(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0, 0.0]))[0]))
    elif case == "splrep_len_y":
        print(len(splrep(x6, y6[:5].copy())[0]))
    elif case == "splrep_len_w":
        print(len(splrep(x6, y6, w=Array.ones(5))[0]))
    elif case == "splev_der_gt_k":
        tck6 = splrep(x6, y6)
        print(splev(1.0, tck6, der=4))
    elif case == "splev_der_neg":
        tck6 = splrep(x6, y6)
        print(splev(1.0, tck6, der=-1))
    elif case == "splev_bad_ext":
        tck6 = splrep(x6, y6)
        print(splev(1.0, tck6, ext=4))
    elif case == "splev_ext2_oob":
        tck6 = splrep(x6, y6)
        print(splev(7.0, tck6, ext=2))
    elif case == "splev_small_c":
        tck6 = splrep(x6, y6)
        t6 = tck6[0].copy()
        c6 = tck6[1][:2].copy()
        k6 = tck6[2]
        print(splev(1.0, (t6, c6, k6)))
    elif case == "us_dec_x":
        x_dec = Array([0.0, 2.0, 1.0, 3.0, 4.0])
        print(UnivariateSpline(x_dec, y5)(1.0))
    elif case == "us_dup_x_s0":
        x_dup = Array([0.0, 1.0, 1.0, 3.0, 4.0])
        print(UnivariateSpline(x_dup, y5, s=0.0)(1.0))
    elif case == "us_len_y":
        print(UnivariateSpline(x6, y6[:5].copy())(1.0))
    elif case == "us_len_w":
        print(UnivariateSpline(x6, y6, w=Array.ones(5))(1.0))
    elif case == "us_bad_k":
        print(UnivariateSpline(x6, y6, k=0)(1.0))
    elif case == "us_neg_s":
        print(UnivariateSpline(x6, y6, s=-0.5)(1.0))
    elif case == "us_bad_ext":
        print(UnivariateSpline(x6, y6, ext=4)(1.0))
    elif case == "us_nan_chk":
        y_nan = Array([1.0, nan, 0.0, 1.0, 2.0])
        print(UnivariateSpline(x5, y_nan, check_finite=True)(1.0))
    elif case == "us_m_le_k":
        print(UnivariateSpline(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0, 0.0]))(1.0))
    elif case == "ius_dup_x":
        x_dup = Array([0.0, 1.0, 1.0, 3.0, 4.0])
        print(InterpolatedUnivariateSpline(x_dup, y5)(1.0))
    elif case == "lsq_dec_t":
        print(LSQUnivariateSpline(x6, y6, Array([4.0, 2.0]))(1.0))
    elif case == "lsq_fpchec":
        print(LSQUnivariateSpline(x6, y6, Array([0.5, 0.6]))(1.0))
    elif case == "us_roots_k2":
        print(len(UnivariateSpline(x6, y6, k=2).roots()))
    elif case == "us_ders_oob":
        print(len(UnivariateSpline(x6, y6).derivatives(6.0)))
    elif case == "us_der_gt_k":
        print(UnivariateSpline(x6, y6).derivative(4)(1.0))
    elif case == "doc_us_derived_set_s":
        sp = UnivariateSpline(x6, y6).derivative(1)
        sp.set_smoothing_factor(1.0)
        print(sp(1.0))
    elif case == "doc_us_bad_bbox":
        print(UnivariateSpline(x6, y6, bbox=[1.0, 4.0])(2.0))
"#;

/// Returns the expected stderr substring for a FITPACK panic case.
///
/// Accounts for `ROADMAP.md` Idea `I.28` (`assert` prints source expressions literally instead
/// of evaluating f-strings) and the documented `fpchec` first-sentence trim in
/// `docs/reference/fitpack-splines.md`, while asserting `SciPy`'s manifest message contains the
/// substring.
fn expected_fitpack_panic_needle<'a>(key: &str, raw: &'a str) -> &'a str {
    let needle = match key {
        "splrep_k6" => Some("Given degree of the spline (k="),
        "splrep_len_w" => Some(" is not equal to m="),
        "splev_der_gt_k" | "splev_der_neg" => Some("<=k="),
        "splev_bad_ext" => Some(" not in (0, 1, 2, 3) "),
        "us_bad_ext" => Some("Unknown extrapolation mode "),
        "us_der_gt_k" => Some("Order of derivative (n = "),
        "lsq_fpchec" => Some("The input parameters have been rejected by fpchec."),
        _ => None,
    };
    if let Some(sub) = needle {
        assert!(
            raw.contains(sub),
            "manifest message for `{key}` no longer contains `{sub}`"
        );
        sub
    } else {
        raw
    }
}

/// Verifies FITPACK functions and spline classes panic on invalid inputs (`fitpack.json` and
/// documented FITPACK behavior).
#[test]
fn fitpack_invalid_inputs_panic() {
    let manifest = load_manifest("fitpack.json").expect("load fitpack.json");
    let panic_map = manifest["panics"].as_object().expect("panics object");
    let manifest_keys = [
        "splrep_dec_x",
        "splrep_neg_s",
        "splrep_bad_xb",
        "splrep_bad_xe",
        "splrep_bad_t",
        "splrep_task_m1_no_t",
        "splrep_bad_task",
        "splrep_k6",
        "splrep_m_le_k",
        "splrep_len_y",
        "splrep_len_w",
        "splev_der_gt_k",
        "splev_der_neg",
        "splev_bad_ext",
        "splev_ext2_oob",
        "splev_small_c",
        "us_dec_x",
        "us_dup_x_s0",
        "us_len_y",
        "us_len_w",
        "us_bad_k",
        "us_neg_s",
        "us_bad_ext",
        "us_nan_chk",
        "us_m_le_k",
        "ius_dup_x",
        "lsq_dec_t",
        "lsq_fpchec",
        "us_roots_k2",
        "us_ders_oob",
        "us_der_gt_k",
    ];
    assert_eq!(
        manifest_keys.len(),
        panic_map.len(),
        "fitpack panic case list out of sync with manifest"
    );

    let mut cases: Vec<(&str, &str)> = manifest_keys
        .iter()
        .map(|&key| {
            let raw = panic_map[key]["message"]
                .as_str()
                .expect("panic message string");
            (key, expected_fitpack_panic_needle(key, raw))
        })
        .collect();
    cases.push((
        "doc_us_derived_set_s",
        "a spline made by derivative or antiderivative has no data to fit",
    ));
    cases.push((
        "doc_us_bad_bbox",
        "Error on entry, no approximation returned.",
    ));

    let results = run_panic_dispatch("interp_fitpack_panics", FITPACK_PANICS_PROGRAM, &cases);
    assert_oracle_results(
        "interpolate::fitpack_panics",
        KNOWN_FITPACK_PANICS,
        &results,
    );
}
