//! Runtime panic and compile-error specification tests for `optimize` (`roadmap 3.20.1`–`3.20.3`,
//! `3.20.6`, `3.20.7`, [`docs/reference/optimize.md`](../../../../../docs/reference/optimize.md)).

use super::errors_panics_program::PANIC_PROGRAM;
use super::run_panic_dispatch;
use crate::harness::{baryon_build, package, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `optimize` invalid-input panics and compile errors.
const KNOWN_ERRORS_PANICS: &[KnownMismatch] = &[];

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
        "compile.minimize_powell",
        "from optimize import minimize\n\
         def f(p: Array[f64, 1]) -> f64:\n    return p[0] * p[0]\n\
         def main():\n    print(minimize(f, Array([1.0]), method=\"Powell\").fun)\n",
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
    (
        "compile.minimize_nelder_mead_jac",
        "from optimize import minimize\n\
         def f(p: Array[f64, 1]) -> f64:\n    return p[0] * p[0]\n\
         def g(p: Array[f64, 1]) -> Array[f64, 1]:\n    return Array([2.0 * p[0]])\n\
         def main():\n    print(minimize(f, Array([1.0]), method=\"Nelder-Mead\", jac=g).fun)\n",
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
    ("nm_bounds_empty", "`lb` and `ub` must be non-empty."),
    (
        "nm_bounds_len",
        "The number of bounds is not compatible with the length of `x0`.",
    ),
    (
        "nm_bounds_inverted",
        "An upper bound is less than the corresponding lower bound.",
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
    (
        "cf_n_gt_m",
        "The number of func parameters=3 must not exceed the number of data points=2",
    ),
    ("cf_sigma_bad_len", "`sigma` has incorrect shape."),
    ("cf_model_bad_len", "the model gave 1 values for 5"),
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
