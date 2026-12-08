//! Differential oracle tests for `Array.interp` (`roadmap 3.21.1`) against `numpy.interp`
//! (`2.5.5`).

use super::{
    BARYON_HEX_HELPERS, check_array_bits, load_manifest, parse_cases, run_baryon,
    run_panic_dispatch,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches in `Array.interp`.
const KNOWN_ARRAY_INTERP: &[KnownMismatch] = &[];

/// Known differential mismatches for `Array.interp` error panics.
const KNOWN_ARRAY_INTERP_PANICS: &[KnownMismatch] = &[];

/// Baryon program exercising `Array.interp` across unsorted queries, duplicate `xp`, boundary
/// points, `left=`/`right=`, `period=` wraparound, `NaN`/`Inf`, and empty `x`.
const ARRAY_INTERP_PROGRAM: &str = r#"from math import inf, nan


def emit(tag: str, arr: Array[f64, 1]):
    print(f"CASE\t{tag}\t{arr.size}\t{hex_arr(arr)}")


def main():
    xp = Array([0.0, 1.0, 2.5, 4.0, 7.0])
    fp = Array([1.0, 3.0, -2.0, 0.5, 10.0])
    x_u = Array([7.5, -2.0, 4.0, 0.3, 9.0, 2.0, 0.0, -0.0, 6.9, 1.0, 7.0, nan, inf, -inf])
    emit("unsorted_default", Array.interp(x_u, xp, fp))
    emit("unsorted_lr", Array.interp(x_u, xp, fp, left=-5.5, right=12.25))
    emit("unsorted_left_only", Array.interp(x_u, xp, fp, left=nan))
    emit("unsorted_right_only", Array.interp(x_u, xp, fp, right=-inf))

    xp_dup = Array([0.0, 1.0, 1.0, 2.0])
    fp_dup = Array([10.0, 20.0, 30.0, 40.0])
    q_dup = Array([-0.5, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5])
    emit("dup_interior", Array.interp(q_dup, xp_dup, fp_dup))

    xp_de = Array([0.0, 0.0, 1.0, 2.0, 2.0])
    fp_de = Array([1.0, 2.0, 3.0, 4.0, 5.0])
    emit("dup_ends", Array.interp(q_dup, xp_de, fp_de))

    q_s = Array([nan, -inf, inf, 1.9, 2.0, 2.1])
    emit("single_default", Array.interp(q_s, Array([2.0]), Array([8.0])))
    emit("single_lr", Array.interp(q_s, Array([2.0]), Array([8.0]), left=-3.0, right=11.0))

    xp_p = Array([2.0, 0.5, 1.5, 0.0, 1.0])
    fp_p = Array([20.0, 5.0, 15.0, 0.0, 10.0])
    q_p = Array([-3.5, -0.5, -1e-17, 0.0, 1.25, 3.0, 6.2, 15.75, nan])
    emit("period_pos", Array.interp(q_p, xp_p, fp_p, period=3.0))
    emit("period_neg_lr", Array.interp(q_p, xp_p, fp_p, left=-99.0, right=99.0, period=-3.0))
    emit("period_inf_queries", Array.interp(Array([inf, -inf, nan]), xp_p, fp_p, period=3.0))
    emit(
        "period_single",
        Array.interp(Array([nan, -1.0, 2.0, 5.0]), Array([2.0]), Array([8.0]), period=3.0),
    )
    emit(
        "period_dup_wrap",
        Array.interp(
            Array([0.0, 0.5, 1.0, 1.5, 2.0]),
            Array([0.0, 1.0, 2.0, 3.0]),
            Array([10.0, 20.0, 30.0, 40.0]),
            period=2.0,
        ),
    )
    emit(
        "period_infinite",
        Array.interp(Array([-1.0, 0.5, 2.0]), Array([0.0, 1.0]), Array([1.0, 2.0]), period=inf),
    )

    emit(
        "inf_fp",
        Array.interp(Array([0.0, 0.25, 0.5, 1.0]), Array([0.0, 1.0]), Array([inf, inf])),
    )
    emit(
        "inf_mixed_fp",
        Array.interp(Array([0.0, 0.5, 1.0]), Array([0.0, 1.0]), Array([inf, -inf])),
    )
    empty_x: Array[f64, 1] = Array.zeros(0)
    emit("empty_x", Array.interp(empty_x, xp, fp))
"#;

/// Panic dispatch program for invalid `Array.interp` inputs.
const ARRAY_INTERP_PANIC_PROGRAM: &str = r#"import sys


def main():
    args = sys.argv
    case = args[1].copy()
    if case == "empty_xp":
        empty_xp: Array[f64, 1] = Array.zeros(0)
        empty_fp: Array[f64, 1] = Array.zeros(0)
        print(Array.interp(Array([0.0]), empty_xp, empty_fp)[0])
    elif case == "len_mismatch":
        print(Array.interp(Array([0.0]), Array([0.0, 1.0]), Array([1.0]))[0])
    elif case == "period_zero":
        print(Array.interp(Array([0.0]), Array([0.0, 1.0]), Array([1.0, 2.0]), period=0.0)[0])
"#;

/// Verifies bit-for-bit agreement between `Array.interp` and `numpy.interp` across all array
/// cases in `array_interp.json`.
#[test]
fn array_interp_matches_numpy() {
    let manifest = load_manifest("array_interp.json").expect("load array_interp.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{ARRAY_INTERP_PROGRAM}");
    let stdout = run_baryon("interp_array_interp", &program).expect("run array_interp oracle");
    let map = parse_cases(&stdout).expect("parse array_interp output");

    let keys: Vec<String> = manifest["arrays"]
        .as_object()
        .expect("arrays object")
        .keys()
        .cloned()
        .collect();
    let mut results = Vec::with_capacity(keys.len());
    for key in &keys {
        check_array_bits(&mut results, &map, &manifest, key);
    }
    assert_oracle_results("interpolate::array_interp", KNOWN_ARRAY_INTERP, &results);
}

/// Verifies `Array.interp` panics with `NumPy`'s `ValueError` messages on invalid inputs.
#[test]
fn array_interp_invalid_inputs_panic() {
    let manifest = load_manifest("array_interp.json").expect("load array_interp.json");
    let cases = [
        (
            "empty_xp",
            manifest["panics"]["empty_xp"]["message"]
                .as_str()
                .expect("msg"),
        ),
        (
            "len_mismatch",
            manifest["panics"]["len_mismatch"]["message"]
                .as_str()
                .expect("msg"),
        ),
        (
            "period_zero",
            manifest["panics"]["period_zero"]["message"]
                .as_str()
                .expect("msg"),
        ),
    ];
    let results = run_panic_dispatch(
        "interp_array_interp_panics",
        ARRAY_INTERP_PANIC_PROGRAM,
        &cases,
    );
    assert_oracle_results(
        "interpolate::array_interp_panics",
        KNOWN_ARRAY_INTERP_PANICS,
        &results,
    );
}
