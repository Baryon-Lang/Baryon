//! Differential oracle tests for FITPACK `splrep` and `splev` (`roadmap 3.21.4`) against
//! `scipy.interpolate` (`1.18.1`).

use super::{BARYON_HEX_HELPERS, check_array_bits, load_manifest, parse_cases, run_baryon};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `splrep` and `splev`.
const KNOWN_FITPACK_EVAL: &[KnownMismatch] = &[];

/// Baryon program exercising `splrep` (`k=1..5`, `s=0`, `s=2`, weighted default `s`, `s=1e6`
/// polynomial `ier=-2`, wider `xb`/`xe`, explicit and empty `t=`, duplicate `x`, `ier=3`) and
/// `splev` (`der=0..k`, `ext=0..3`, exact endpoints, `NaN` across `der` and `ext`).
const FITPACK_EVAL_PROGRAM: &str = r#"from math import fabs, nan
from interpolate import splev, splrep


def emit_arr(tag: str, arr: Array[f64, 1]):
    print(f"CASE\t{tag}\t{arr.size}\t{hex_arr(arr)}")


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
        tck0 = splrep(x, y, k=k_deg, s=0.0)
        emit_arr(f"splrep_k{k_deg}_s0_t", tck0[0])
        emit_arr(f"splrep_k{k_deg}_s0_c", tck0[1])
        tcks = splrep(x, y, w=w, k=k_deg, s=2.0)
        emit_arr(f"splrep_k{k_deg}_s2_t", tcks[0])
        emit_arr(f"splrep_k{k_deg}_s2_c", tcks[1])
        vals: list[f64] = []
        for pt in [-0.5, 0.0, 3.3, 8.73, 9.5]:
            for d in [0, k_deg]:
                for e in [0, 1, 3]:
                    vals.append(splev(pt, tcks, d, e))
        emit_arr(f"splrep_k{k_deg}_splev", Array(vals))

    tck_wdef = splrep(x, y, w=w)
    tck_poly = splrep(x, y, s=1000000.0)
    tck_wide = splrep(x, y, xb=-1.0, xe=10.0, s=1.0)
    tck_lsq = splrep(x, y, w=w, t=Array([2.0, 5.0]), task=-1)
    empty_t: Array[f64, 1] = Array.zeros(0)
    tck_lsq_empty = splrep(x, y, w=w, t=empty_t, task=-1)
    emit_arr("splrep_wdef_t", tck_wdef[0])
    emit_arr("splrep_wdef_c", tck_wdef[1])
    emit_arr("splrep_poly_t", tck_poly[0])
    emit_arr("splrep_poly_c", tck_poly[1])
    emit_arr("splrep_wide_t", tck_wide[0])
    emit_arr("splrep_wide_c", tck_wide[1])
    emit_arr("splrep_lsq_t", tck_lsq[0])
    emit_arr("splrep_lsq_c", tck_lsq[1])
    emit_arr("splrep_lsq_empty_t", tck_lsq_empty[0])
    emit_arr("splrep_lsq_empty_c", tck_lsq_empty[1])

    x_dup = Array([0.0, 1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    y_dup = Array([0.0, 1.0, 1.4, 2.0, 1.5, 1.0, 0.5, 0.0])
    tck_dup = splrep(x_dup, y_dup, s=1.0)
    emit_arr("splrep_dup_t", tck_dup[0])
    emit_arr("splrep_dup_c", tck_dup[1])

    x_i3: Array[f64, 1] = Array.zeros(20)
    y_i3: Array[f64, 1] = Array.zeros(20)
    step_i3 = 10.0 / 19.0
    for j in range(20):
        xj = f64(j) * step_i3
        x_i3[j] = xj
        y_i3[j] = fabs(xj - 5.0) + 1e-8 * f64(((j * 5) % 3) - 1)
    tck_i3 = splrep(x_i3, y_i3, s=1e-13)
    emit_arr("splrep_ier3_t", tck_i3[0])
    emit_arr("splrep_ier3_c", tck_i3[1])

    nan_vals: list[f64] = []
    for e in [0, 1, 2, 3]:
        for d in [0, 1, 3]:
            nan_vals.append(splev(nan, tck_wdef, d, e))
    emit_arr("splev_nan", Array(nan_vals))

    tw = tck_wdef[0].copy()
    end_vals: list[f64] = []
    for d in range(4):
        end_vals.append(splev(tw[3], tck_wdef, d))
    for d in range(4):
        end_vals.append(splev(tw[len(tw) - 4], tck_wdef, d))
    emit_arr("splev_endpoints", Array(end_vals))
"#;

/// Verifies bit-for-bit agreement between FITPACK `splrep`/`splev` and `SciPy` (`fitpack.json`).
#[test]
fn fitpack_splrep_and_splev_match_scipy() {
    let manifest = load_manifest("fitpack.json").expect("load fitpack.json");
    let program = format!("{BARYON_HEX_HELPERS}\n{FITPACK_EVAL_PROGRAM}");
    let stdout = run_baryon("interp_fitpack_eval", &program).expect("run fitpack_eval oracle");
    let map = parse_cases(&stdout).expect("parse fitpack_eval output");
    let mut results = Vec::new();

    for key in manifest["arrays"]
        .as_object()
        .expect("arrays object")
        .keys()
    {
        if key.starts_with("splrep_") || key.starts_with("splev_") {
            check_array_bits(&mut results, &map, &manifest, key);
        }
    }

    assert_oracle_results("interpolate::fitpack_eval", KNOWN_FITPACK_EVAL, &results);
}
