//! Differential oracle tests for bounded `optimize.minimize(..., method="Nelder-Mead")`
//! (roadmap `3.20.7`) against `SciPy` (`1.18.1`).

use super::nelder_mead::check_nelder_result;
use super::{BARYON_HELPERS, Tol, load_manifest, parse_cases, run_baryon};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for bounded `minimize(..., method="Nelder-Mead")`.
const KNOWN_NELDER_MEAD_BOUNDS: &[KnownMismatch] = &[];

/// Baryon program exercising bounded `Nelder-Mead` across interior boxes, active bounds,
/// out-of-bounds `x0` and `initial_simplex`, half-infinite bounds, equal bounds, length-1
/// broadcast, `NaN` bounds, limits, and `centroid_symmetry`.
const BOUNDED_NM_PROGRAM: &str = r#"from math import exp, inf, nan
from optimize import MinimizeResult, minimize


def rosen(p: Array[f64, 1], a: f64, b: f64) -> f64:
    t1 = a - p[0]
    t2 = p[1] - p[0] * p[0]
    return t1 * t1 + b * t2 * t2


def bowl3(p: Array[f64, 1]) -> f64:
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2 + (p[2] - 3.0) ** 2


def img_field(px: f64, py: f64) -> f64:
    d1 = ((px - 12.34) ** 2 + (py - 15.67) ** 2) / (1.8 ** 2)
    d2 = ((px - 13.2) ** 2 + (py - 16.1) ** 2) / (1.2 ** 2)
    return exp(-0.5 * d1) + 0.05 * exp(-0.5 * d2)


def centroid_sym(p: Array[f64, 1]) -> f64:
    cx = p[0]
    cy = p[1]
    total = 0.0
    for dy in range(-3, 4):
        for dx in range(-3, 4):
            if dy > 0 or (dy == 0 and dx > 0):
                fx = f64(dx)
                fy = f64(dy)
                diff = img_field(cx + fx, cy + fy) - img_field(cx - fx, cy - fy)
                total += diff * diff
    return total


def emit(tag: str, r: MinimizeResult):
    head = f"{len(r.x)}\t{hex_arr(r.x)}\t{hex_f64(r.fun)}\t{r.nit}\t{r.nfev}"
    meta = f"{r.status}\t{r.success}\t{esc(r.message)}"
    sim = f"{r.final_simplex.size}\t{hex_arr2(r.final_simplex)}"
    vals = f"{len(r.final_values)}\t{hex_arr(r.final_values)}"
    print(f"CASE\t{tag}\t{head}\t{meta}\t{sim}\t{vals}")


def main():
    emit(
        "bounded_rosen_interior",
        minimize(
            rosen,
            Array([0.0, 0.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([-2.0, -2.0]), Array([2.0, 2.0])),
        ),
    )
    emit(
        "bounded_rosen_active",
        minimize(
            rosen,
            Array([0.0, 0.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([-1.0, -1.0]), Array([0.7, 0.6])),
        ),
    )
    emit(
        "bounded_oob_x0",
        minimize(
            rosen,
            Array([-5.0, 5.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([-1.5, -1.5]), Array([2.0, 2.0])),
        ),
    )
    sim_oob = Array([
        [2.0, -2.0, 3.0],
        [4.5, -2.0, 3.0],
        [0.0, -5.0, 5.0],
        [1.0, 1.0, -1.0],
    ])
    emit(
        "bounded_oob_simplex_reflect",
        minimize(
            bowl3,
            Array([0.0, 0.0, 0.0]),
            method="Nelder-Mead",
            bounds=(Array([-0.5, -3.0, 0.0]), Array([1.5, -1.0, 4.0])),
            initial_simplex=sim_oob,
        ),
    )
    emit(
        "bounded_half_inf",
        minimize(
            rosen,
            Array([5.0, 5.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([1.2, -inf]), Array([inf, 1.2])),
        ),
    )
    emit(
        "bounded_eq_partial",
        minimize(
            rosen,
            Array([0.0, 0.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([0.5, -2.0]), Array([0.5, 2.0])),
        ),
    )
    emit(
        "bounded_eq_all",
        minimize(
            rosen,
            Array([0.0, 0.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([0.5, 0.25]), Array([0.5, 0.25])),
        ),
    )
    emit(
        "bounded_bcast_len1",
        minimize(
            rosen,
            Array([0.0, 0.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([0.0]), Array([2.0])),
        ),
    )
    emit(
        "bounded_nan_lb",
        minimize(
            rosen,
            Array([0.0, 0.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([nan, 0.0]), Array([2.0, 2.0])),
        ),
    )
    emit(
        "bounded_nan_ub",
        minimize(
            rosen,
            Array([0.0, 0.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([0.0, 0.0]), Array([nan, 2.0])),
        ),
    )
    emit(
        "bounded_hit_maxfev",
        minimize(
            rosen,
            Array([-1.2, 1.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([-2.0, -2.0]), Array([2.0, 2.0])),
            maxfev=20,
        ),
    )
    emit(
        "bounded_hit_maxiter",
        minimize(
            rosen,
            Array([-1.2, 1.0]),
            args=(1.0, 100.0),
            method="Nelder-Mead",
            bounds=(Array([-2.0, -2.0]), Array([2.0, 2.0])),
            maxiter=15,
        ),
    )
    emit(
        "bounded_centroid_sym",
        minimize(
            centroid_sym,
            Array([12.0, 15.0]),
            method="Nelder-Mead",
            bounds=(Array([0.0, 0.0]), Array([24.0, 24.0])),
        ),
    )
"#;

/// Verifies bounded `minimize(..., method="Nelder-Mead")` against `SciPy` (`nelder_mead.json`).
#[test]
fn optimize_nelder_mead_bounds_matches_scipy() {
    let manifest = load_manifest("nelder_mead.json").unwrap();
    let program = format!("{BARYON_HELPERS}\n{BOUNDED_NM_PROGRAM}");
    let stdout = run_baryon("optimize-nelder-mead-bounds", &program).unwrap();
    let map = parse_cases(&stdout).unwrap();
    let mut results = Vec::new();

    for case in [
        "bounded_rosen_interior",
        "bounded_rosen_active",
        "bounded_oob_x0",
        "bounded_oob_simplex_reflect",
        "bounded_half_inf",
        "bounded_eq_partial",
        "bounded_eq_all",
        "bounded_bcast_len1",
        "bounded_nan_lb",
        "bounded_nan_ub",
        "bounded_hit_maxfev",
        "bounded_hit_maxiter",
    ] {
        check_nelder_result(&mut results, &map, &manifest, case, Tol::EXACT);
    }

    check_nelder_result(
        &mut results,
        &map,
        &manifest,
        "bounded_centroid_sym",
        Tol::approx(1e-10, 1e-10),
    );

    assert_oracle_results(
        "optimize::nelder_mead_bounds",
        KNOWN_NELDER_MEAD_BOUNDS,
        &results,
    );
}
