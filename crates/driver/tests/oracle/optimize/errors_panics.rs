//! Runtime panic and compile-error specification tests for `optimize` (`roadmap 3.20.1`–`3.20.3`,
//! `3.20.6`, [`docs/reference/optimize.md`](../../../../../docs/reference/optimize.md)).

use super::run_panic_dispatch;
use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `optimize` invalid-input panics and compile errors.
const KNOWN_ERRORS_PANICS: &[KnownMismatch] = &[];

/// Baryon program dispatching every invalid-input panic path across all `optimize` entry points.
const PANIC_PROGRAM: &str = r#"import math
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

/// Compile-time rejection cases `(case_id, source, expected_stderr_substring)`.
const COMPILE_CASES: &[(&str, &str, &str)] = &[
    (
        "compile.full_output_var",
        "from optimize import brentq\n\
         def f(x: f64) -> f64:\n    return x\n\
         def main() -> Raises[None, ValueError | RuntimeError]:\n    \
         flag = True\n    print(brentq(f, -1.0, 1.0, full_output=flag))\n",
        "must be written as a literal",
    ),
    (
        "compile.root_scalar_toms748",
        "from optimize import root_scalar\n\
         def f(x: f64) -> f64:\n    return x\n\
         def main() -> Raises[None, ValueError]:\n    \
         print(root_scalar(f, method=\"toms748\", bracket=(-1.0, 1.0)).root)\n",
        "not one of the listed values",
    ),
    (
        "compile.newton_fprime2_only",
        "from optimize import newton\n\
         def f(x: f64) -> f64:\n    return x\n\
         def main() -> Raises[None, RuntimeError]:\n    \
         print(newton(f, 1.0, fprime2=f))\n",
        "no overload of `newton` takes these arguments",
    ),
    (
        "compile.minimize_scalar_brent_bounds",
        "from optimize import minimize_scalar\n\
         def f(x: f64) -> f64:\n    return x * x\n\
         def main() -> Raises[None, ValueError | RuntimeError]:\n    \
         print(minimize_scalar(f, bounds=(0.0, 1.0), method=\"brent\").x)\n",
        "has no parameter `bounds`",
    ),
    (
        "compile.minimize_scalar_golden_bounds",
        "from optimize import minimize_scalar\n\
         def f(x: f64) -> f64:\n    return x * x\n\
         def main() -> Raises[None, ValueError | RuntimeError]:\n    \
         print(minimize_scalar(f, bounds=(0.0, 1.0), method=\"golden\").x)\n",
        "has no parameter `bounds`",
    ),
    (
        "compile.minimize_scalar_unknown_method",
        "from optimize import minimize_scalar\n\
         def f(x: f64) -> f64:\n    return x * x\n\
         def main() -> Raises[None, ValueError | RuntimeError]:\n    \
         print(minimize_scalar(f, method=\"other\").x)\n",
        "not one of the listed values",
    ),
    (
        "compile.minimize_bfgs",
        "from optimize import minimize\n\
         def f(p: Array[f64, 1]) -> f64:\n    return p[0] * p[0]\n\
         def main():\n    print(minimize(f, Array([1.0]), method=\"BFGS\").fun)\n",
        "not one of the listed values",
    ),
    (
        "compile.least_squares_dogbox",
        "from optimize import least_squares\n\
         def f(p: Array[f64, 1]) -> Array[f64, 1]:\n    return p\n\
         def main() -> Raises[None, ValueError]:\n    \
         print(least_squares(f, Array([1.0]), method=\"dogbox\").cost)\n",
        "not one of the listed values",
    ),
    (
        "compile.least_squares_trf_bad_loss",
        "from optimize import least_squares\n\
         def f(p: Array[f64, 1]) -> Array[f64, 1]:\n    return p\n\
         def main() -> Raises[None, ValueError]:\n    \
         print(least_squares(f, Array([1.0]), loss=\"bad\").cost)\n",
        "not one of the listed values",
    ),
    (
        "compile.least_squares_trf_bad_solver",
        "from optimize import least_squares\n\
         def f(p: Array[f64, 1]) -> Array[f64, 1]:\n    return p\n\
         def main() -> Raises[None, ValueError]:\n    \
         print(least_squares(f, Array([1.0]), tr_solver=\"lsmr\").cost)\n",
        "not one of the listed values",
    ),
    (
        "compile.least_squares_lm_bounds",
        "from optimize import least_squares\n\
         def f(p: Array[f64, 1]) -> Array[f64, 1]:\n    return p.copy()\n\
         def main() -> Raises[None, ValueError]:\n    \
         b = (Array([0.0]), Array([2.0]))\n    \
         print(least_squares(f, Array([1.0]), method=\"lm\", bounds=b).cost)\n",
        "has no parameter `bounds`",
    ),
    (
        "compile.least_squares_lm_jac",
        "from optimize import least_squares\n\
         def f(p: Array[f64, 1]) -> Array[f64, 1]:\n    return p.copy()\n\
         def j(p: Array[f64, 1]) -> Array[f64, 2]:\n    return Array([[1.0]])\n\
         def main() -> Raises[None, ValueError]:\n    \
         print(least_squares(f, Array([1.0]), method=\"lm\", jac=j).cost)\n",
        "has no parameter `jac`",
    ),
];

/// Expected runtime panic cases `(case_id, expected_stderr_substring)`.
const PANIC_CASES: &[(&str, &str)] = &[
    ("zeros_xtol_zero", "xtol too small"),
    ("zeros_xtol_neg", "xtol too small"),
    ("zeros_xtol_nan", "xtol too small"),
    ("zeros_rtol_small", "rtol too small"),
    ("zeros_rtol_nan", "rtol too small"),
    ("zeros_maxiter_neg", "maxiter must be >= 0"),
    ("newton_tol_zero", "tol too small"),
    ("newton_tol_neg", "tol too small"),
    ("newton_tol_nan", "tol too small"),
    ("newton_maxiter_zero", "maxiter must be greater than 0"),
    ("newton_maxiter_neg", "maxiter must be greater than 0"),
    ("newton_x1_eq_x0", "x1 and x0 must be different"),
    ("ms_brent_xtol_neg", "tolerance should be >= 0"),
    ("ms_brent_tol_neg", "tolerance should be >= 0"),
    ("ms_brent_xtol_nan", "tolerance should be >= 0"),
    (
        "ms_bracket_len0",
        "Bracketing interval must be length 2 or 3 sequence.",
    ),
    (
        "ms_bracket_len1",
        "Bracketing interval must be length 2 or 3 sequence.",
    ),
    (
        "ms_bracket_len4",
        "Bracketing interval must be length 2 or 3 sequence.",
    ),
    ("ms_bracket_order", "(xa < xb) and (xb < xc)"),
    ("ms_bracket_equal_ends", "(xa < xb) and (xb < xc)"),
    (
        "ms_bounded_inf",
        "Optimization bounds must be finite scalars.",
    ),
    (
        "ms_bounded_nan",
        "Optimization bounds must be finite scalars.",
    ),
    (
        "ms_bounded_reversed",
        "The lower bound exceeds the upper bound.",
    ),
    (
        "nm_simplex_shape_n_n",
        "`initial_simplex` should be an array of shape (N+1,N)",
    ),
    (
        "nm_simplex_inconsistent_x0",
        "Size of `initial_simplex` is not consistent with `x0`",
    ),
    (
        "lsq_ftol_low",
        "All tolerances must be higher than machine epsilon",
    ),
    (
        "lsq_ftol_nan",
        "All tolerances must be higher than machine epsilon",
    ),
    (
        "lsq_xtol_zero",
        "All tolerances must be higher than machine epsilon",
    ),
    (
        "lsq_gtol_neg",
        "All tolerances must be higher than machine epsilon",
    ),
    (
        "lsq_max_nfev_zero",
        "`max_nfev` must be None or positive integer.",
    ),
    (
        "lsq_max_nfev_neg",
        "`max_nfev` must be None or positive integer.",
    ),
    (
        "lsq_m_lt_n",
        "Method 'lm' doesn't work when the number of residuals is less than",
    ),
    ("cf_n_gt_m", "m == 1 or n <= m, many"),
    ("cf_sigma_bad_len", "`sigma` has incorrect shape."),
    (
        "cf_model_bad_len",
        "the model gave {len(fitted)} values for {len(ydata)}",
    ),
    (
        "trf_bounds_len",
        "Inconsistent shapes between bounds and `x0`.",
    ),
    (
        "trf_bounds_eq",
        "Each lower bound must be strictly less than each upper bound.",
    ),
    (
        "trf_bounds_inv",
        "Each lower bound must be strictly less than each upper bound.",
    ),
    (
        "trf_bounds_nan",
        "Initial guess is outside of provided bounds",
    ),
    ("trf_x0_oob", "Initial guess is outside of provided bounds"),
    (
        "trf_xscale_zero",
        "`x_scale` must be 'jac' or array_like with positive numbers.",
    ),
    (
        "trf_xscale_inf",
        "`x_scale` must be 'jac' or array_like with positive numbers.",
    ),
    (
        "trf_xscale_len",
        "Inconsistent shapes between `x_scale` and `x0`.",
    ),
    (
        "trf_tols_low",
        "At least one of the tolerances must be higher than machine epsilon",
    ),
    (
        "trf_tols_none",
        "At least one of the tolerances must be higher than machine epsilon",
    ),
    (
        "trf_max_nfev_zero",
        "`max_nfev` must be None or positive integer.",
    ),
    ("trf_fscale_zero", "`f_scale` must be positive and finite."),
    ("trf_fscale_nan", "`f_scale` must be positive and finite."),
    (
        "trf_jac_bad_shape",
        "The return value of `jac` has wrong shape: expected",
    ),
];

/// Checks compile-time rejections for literal overloads, unsupported methods, and mismatched args.
fn check_compile_errors(results: &mut Vec<(String, Result<(), String>)>) {
    for (case, src, expected_substr) in COMPILE_CASES {
        let outcome = (|| -> Result<(), String> {
            let pkg_name = format!("optimize-{}", case.replace('.', "-"));
            let dir = package(&pkg_name, &[("main.byn", src)]).map_err(|e| e.to_string())?;
            let (out, _) = baryon_build(&dir).map_err(|e| e.to_string())?;
            if out.status.success() {
                return Err(format!("{case}: expected compile failure, succeeded"));
            }
            let err = stderr(&out);
            if !err.contains(expected_substr) {
                return Err(format!("{case}: expected `{expected_substr}` in:\n{err}"));
            }
            Ok(())
        })();
        results.push(((*case).to_owned(), outcome));
    }
}

/// Verifies invalid-input panics and overload/literal compile errors across `optimize`.
#[test]
fn optimize_panics_and_compile_errors_match_spec() {
    let mut results = run_panic_dispatch("optimize-panics", PANIC_PROGRAM, PANIC_CASES);
    check_compile_errors(&mut results);
    assert_oracle_results("optimize::errors_panics", KNOWN_ERRORS_PANICS, &results);
}
