//! Baryon driver program executed by `optimize::errors_panics` panic-specification tests.

/// Baryon program dispatching every invalid-input panic path across all `optimize` entry points.
pub(super) const PANIC_PROGRAM: &str = r#"import math
import sys
from optimize import curve_fit, least_squares, minimize, minimize_scalar, newton
from optimize import brenth, brentq


def line(x: f64) -> f64:
    return x - 1.0


def res2(p: Array[f64, 1]) -> Array[f64, 1]:
    return Array([p[0] - 1.0, p[1] - 2.0])


def bad_jac2(p: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[1.0, 0.0]])


def res3(p: Array[f64, 1]) -> Array[f64, 1]:
    return Array([p[0] - 1.0, p[1] - 2.0, p[0] + p[1]])


def bowl(p: Array[f64, 1]) -> f64:
    return p[0] * p[0] + p[1] * p[1]


def model_line(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * x + p[1]


def model_bad_len(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return Array([p[0] * x[0]])


def main() -> Raises[None, ValueError | RuntimeError]:
    args = sys.argv
    case = args[1].copy()
    x5 = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y5 = Array([1.0, 3.0, 5.0, 7.0, 9.0])

    if case == "zeros_xtol_zero":
        print(brentq(line, 0.0, 2.0, xtol=0.0))
    elif case == "zeros_xtol_neg":
        print(brenth(line, 0.0, 2.0, xtol=-1e-3))
    elif case == "zeros_xtol_nan":
        print(brentq(line, 0.0, 2.0, xtol=math.nan))
    elif case == "zeros_rtol_small":
        print(brentq(line, 0.0, 2.0, rtol=1e-16))
    elif case == "zeros_rtol_nan":
        print(brentq(line, 0.0, 2.0, rtol=math.nan))
    elif case == "zeros_maxiter_neg":
        print(brentq(line, 0.0, 2.0, maxiter=-1))
    elif case == "newton_tol_zero":
        print(newton(line, 1.5, tol=0.0))
    elif case == "newton_tol_neg":
        print(newton(line, 1.5, tol=-0.5))
    elif case == "newton_tol_nan":
        print(newton(line, 1.5, tol=math.nan))
    elif case == "newton_maxiter_zero":
        print(newton(line, 1.5, maxiter=0))
    elif case == "newton_maxiter_neg":
        print(newton(line, 1.5, maxiter=-2))
    elif case == "newton_x1_eq_x0":
        print(newton(line, 1.5, x1=1.5))
    elif case == "ms_brent_xtol_neg":
        r = minimize_scalar(line, xtol=-1.0)
        print(r.x)
    elif case == "ms_brent_tol_neg":
        r = minimize_scalar(line, tol=-1e-3)
        print(r.x)
    elif case == "ms_brent_xtol_nan":
        r = minimize_scalar(line, xtol=math.nan)
        print(r.x)
    elif case == "ms_bracket_len0":
        empty_br: list[f64] = []
        r = minimize_scalar(line, empty_br)
        print(r.x)
    elif case == "ms_bracket_len1":
        r = minimize_scalar(line, [1.0])
        print(r.x)
    elif case == "ms_bracket_len4":
        r = minimize_scalar(line, [0.0, 1.0, 2.0, 3.0])
        print(r.x)
    elif case == "ms_bracket_order":
        r = minimize_scalar(line, [0.0, 3.0, 2.0])
        print(r.x)
    elif case == "ms_bracket_equal_ends":
        r = minimize_scalar(line, [0.0, 0.0, 2.0])
        print(r.x)
    elif case == "ms_bounded_inf":
        r = minimize_scalar(line, bounds=(0.0, math.inf))
        print(r.x)
    elif case == "ms_bounded_nan":
        r = minimize_scalar(line, bounds=(math.nan, 1.0))
        print(r.x)
    elif case == "ms_bounded_reversed":
        r = minimize_scalar(line, bounds=(2.0, 1.0))
        print(r.x)
    elif case == "nm_simplex_shape_n_n":
        s1: Array[f64, 2] = Array.zeros((2, 2))
        r_nm = minimize(bowl, Array([1.0, 2.0]), method="Nelder-Mead", initial_simplex=s1)
        print(r_nm.fun)
    elif case == "nm_simplex_inconsistent_x0":
        s2: Array[f64, 2] = Array.zeros((4, 3))
        r_nm = minimize(bowl, Array([1.0, 2.0]), method="Nelder-Mead", initial_simplex=s2)
        print(r_nm.fun)
    elif case == "nm_bounds_empty":
        r_nm = minimize(
            bowl, Array([1.0, 2.0]), method="Nelder-Mead", bounds=(Array.zeros(0), Array.zeros(0))
        )
        print(r_nm.fun)
    elif case == "nm_bounds_len":
        r_nm = minimize(
            bowl,
            Array([1.0, 2.0]),
            method="Nelder-Mead",
            bounds=(Array([0.0, 0.0, 0.0]), Array([2.0, 2.0])),
        )
        print(r_nm.fun)
    elif case == "nm_bounds_inverted":
        r_nm = minimize(
            bowl,
            Array([1.0, 2.0]),
            method="Nelder-Mead",
            bounds=(Array([2.0, 0.0]), Array([1.0, 2.0])),
        )
        print(r_nm.fun)
    elif case == "lsq_ftol_low":
        r_lsq = least_squares(res3, Array([0.0, 0.0]), method="lm", ftol=1e-20)
        print(r_lsq.cost)
    elif case == "lsq_ftol_nan":
        r_lsq = least_squares(res3, Array([0.0, 0.0]), method="lm", ftol=math.nan)
        print(r_lsq.cost)
    elif case == "lsq_xtol_zero":
        r_lsq = least_squares(res3, Array([0.0, 0.0]), method="lm", xtol=0.0)
        print(r_lsq.cost)
    elif case == "lsq_gtol_neg":
        r_lsq = least_squares(res3, Array([0.0, 0.0]), method="lm", gtol=-1.0)
        print(r_lsq.cost)
    elif case == "lsq_max_nfev_zero":
        r_lsq = least_squares(res3, Array([0.0, 0.0]), method="lm", max_nfev=0)
        print(r_lsq.cost)
    elif case == "lsq_max_nfev_neg":
        r_lsq = least_squares(res3, Array([0.0, 0.0]), method="lm", max_nfev=-2)
        print(r_lsq.cost)
    elif case == "lsq_m_lt_n":
        r_lsq = least_squares(res2, Array([0.0, 0.0, 0.0]), method="lm")
        print(r_lsq.cost)
    elif case == "cf_n_gt_m":
        p0_3 = Array([1.0, 1.0, 1.0])
        popt, _ = curve_fit(model_line, Array([0.0, 1.0]), Array([1.0, 2.0]), p0_3)
        print(popt[0])
    elif case == "cf_sigma_bad_len":
        popt, _ = curve_fit(model_line, x5, y5, Array([1.0, 1.0]), sigma=Array([0.1, 0.2]))
        print(popt[0])
    elif case == "cf_model_bad_len":
        popt, _ = curve_fit(model_bad_len, x5, y5, Array([1.0, 1.0]))
        print(popt[0])
    elif case == "trf_bounds_len":
        r_trf = least_squares(
            res2, Array([0.0, 0.0]), bounds=(Array([0.0]), Array([1.0, 1.0, 2.0]))
        )
        print(r_trf.cost)
    elif case == "trf_bounds_eq":
        r_trf = least_squares(
            res2, Array([1.0, 1.0]), bounds=(Array([1.0, 0.0]), Array([1.0, 2.0]))
        )
        print(r_trf.cost)
    elif case == "trf_bounds_inv":
        r_trf = least_squares(
            res2, Array([1.0, 1.0]), bounds=(Array([2.0, 0.0]), Array([1.0, 2.0]))
        )
        print(r_trf.cost)
    elif case == "trf_bounds_nan":
        r_trf = least_squares(
            res2, Array([0.0, 0.0]), bounds=(Array([math.nan, 0.0]), Array([1.0, 1.0]))
        )
        print(r_trf.cost)
    elif case == "trf_x0_oob":
        r_trf = least_squares(
            res2, Array([-1.0, 0.5]), bounds=(Array([0.0, 0.0]), Array([1.0, 1.0]))
        )
        print(r_trf.cost)
    elif case == "trf_xscale_zero":
        r_trf = least_squares(res2, Array([0.0, 0.0]), x_scale=Array([0.0, 1.0]))
        print(r_trf.cost)
    elif case == "trf_xscale_inf":
        r_trf = least_squares(res2, Array([0.0, 0.0]), x_scale=Array([math.inf, 1.0]))
        print(r_trf.cost)
    elif case == "trf_xscale_len":
        r_trf = least_squares(res2, Array([0.0, 0.0]), x_scale=Array([1.0, 2.0, 3.0]))
        print(r_trf.cost)
    elif case == "trf_tols_low":
        r_trf = least_squares(res2, Array([0.0, 0.0]), ftol=1e-20, xtol=1e-20, gtol=1e-20)
        print(r_trf.cost)
    elif case == "trf_tols_none":
        r_trf = least_squares(res2, Array([0.0, 0.0]), ftol=None, xtol=None, gtol=None)
        print(r_trf.cost)
    elif case == "trf_max_nfev_zero":
        r_trf = least_squares(res2, Array([0.0, 0.0]), max_nfev=0)
        print(r_trf.cost)
    elif case == "trf_fscale_zero":
        r_trf = least_squares(res2, Array([0.0, 0.0]), f_scale=0.0)
        print(r_trf.cost)
    elif case == "trf_fscale_nan":
        r_trf = least_squares(res2, Array([0.0, 0.0]), f_scale=math.nan)
        print(r_trf.cost)
    elif case == "trf_jac_bad_shape":
        r_trf = least_squares(res2, Array([0.0, 0.0]), jac=bad_jac2)
        print(r_trf.cost)
"#;
