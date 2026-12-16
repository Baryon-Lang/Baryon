//! `optimize.minimize` with `method="Nelder-Mead"` (roadmap 3.20.3), built and run: Rosenbrock's
//! function with two constants from three starts, plain and adaptive, and a three-variable bowl
//! give `SciPy` 1.18.1's `x`, `fun`, `nit`, `nfev`, `status`, `message` and last simplex value
//! to the last bit, with `tol`, `maxiter`, `maxfev`, `xatol`, `fatol`, `adaptive` and
//! `initial_simplex`, and when the calls or iterations run out. The functions use `+ - * /`
//! alone, which round alike on every platform, and no two points of a simplex tie, so the order
//! `SciPy`'s `argsort` gives equal values cannot matter. The expected lines were printed by this
//! script:
//!
//! ```text
//! import warnings; warnings.simplefilter("ignore")
//! import numpy as np
//! from scipy.optimize import minimize
//! def rosen(p,a): return (a-p[0])*(a-p[0])+100.0*(p[1]-p[0]*p[0])*(p[1]-p[0]*p[0])
//! def bowl(p): return ((p[0]-1.0)*(p[0]-1.0)+2.0*(p[1]+0.5)*(p[1]+0.5)
//!     +3.0*(p[2]-2.0)*(p[2]-2.0)+p[0]*p[2])
//! def show(r): print(*[repr(float(v)) for v in r.x],repr(float(r.fun)),r.nit,r.nfev,r.status,
//!     r.success,r.message,repr(float(r.final_simplex[1][-1])))
//! for a in (1.0,2.0):
//!     for x0 in ((-1.2,1.0),(0.0,0.0),(3.0,-2.0)):
//!         show(minimize(rosen,np.array(x0),args=(a,),method="Nelder-Mead"))
//!         show(minimize(rosen,np.array(x0),args=(a,),method="Nelder-Mead",
//!             options={"adaptive":True,"xatol":1e-8,"fatol":1e-8}))
//! start=np.array((-1.2,1.0))
//! show(minimize(rosen,start,args=(1.0,),method="Nelder-Mead",options={"maxfev":50}))
//! show(minimize(rosen,start,args=(1.0,),method="Nelder-Mead",options={"maxiter":30}))
//! show(minimize(rosen,start,args=(1.0,),method="nelder-mead",tol=1e-10))
//! show(minimize(rosen,start,args=(1.0,),method="Nelder-Mead",
//!     options={"initial_simplex":np.array([[0.0,0.0],[1.5,0.0],[0.0,2.5]])}))
//! show(minimize(bowl,np.array((0.0,0.0,0.0)),method="Nelder-Mead"))
//! show(minimize(bowl,np.array((5.0,5.0,-5.0)),method="Nelder-Mead",
//!     options={"adaptive":True,"maxiter":40,"maxfev":60}))
//! ```
//!
//! Then an empty start, which `SciPy` stops before any call, the panics for an
//! `initial_simplex` of the wrong shape, and the compile error for a method not built.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const MINIMA: &str = r#"from optimize import MinimizeResult, minimize


def rosen(p: Array[f64, 1], a: f64) -> f64:
    return (a - p[0]) * (a - p[0]) + 100.0 * (p[1] - p[0] * p[0]) * (p[1] - p[0] * p[0])


def bowl(p: Array[f64, 1]) -> f64:
    first = (p[0] - 1.0) * (p[0] - 1.0) + 2.0 * (p[1] + 0.5) * (p[1] + 0.5)
    return first + 3.0 * (p[2] - 2.0) * (p[2] - 2.0) + p[0] * p[2]


def show(r: MinimizeResult):
    last = r.final_values[len(r.final_values) - 1]
    if len(r.x) == 2:
        print(r.x[0], r.x[1], r.fun, r.nit, r.nfev, r.status, r.success, r.message, last)
    else:
        print(r.x[0], r.x[1], r.x[2], r.fun, r.nit, r.nfev, r.status, r.success, r.message, last)


def main():
    for a in [1.0, 2.0]:
        for x0 in [Array([-1.2, 1.0]), Array([0.0, 0.0]), Array([3.0, -2.0])]:
            show(minimize(rosen, x0, (a,), method="Nelder-Mead"))
            show(minimize(rosen, x0, (a,), method="Nelder-Mead", adaptive=True, xatol=1e-8, fatol=1e-8))
    start = Array([-1.2, 1.0])
    show(minimize(rosen, start, (1.0,), method="Nelder-Mead", maxfev=50))
    show(minimize(rosen, start, (1.0,), method="Nelder-Mead", maxiter=30))
    show(minimize(rosen, start, (1.0,), method="nelder-mead", tol=1e-10))
    simplex = Array([[0.0, 0.0], [1.5, 0.0], [0.0, 2.5]])
    show(minimize(rosen, start, (1.0,), method="Nelder-Mead", initial_simplex=simplex))
    show(minimize(bowl, Array([0.0, 0.0, 0.0]), method="Nelder-Mead"))
    show(minimize(bowl, Array([5.0, 5.0, -5.0]), method="Nelder-Mead", adaptive=True, maxiter=40, maxfev=60))
"#;

/// [`MINIMA`] prints what `SciPy` prints.
#[test]
fn nelder_mead_gives_scipys_bits() {
    let expected = concat!(
        "1.0000220217835696 1.0000422197517715 8.177661197416674e-10 85 159 0 True \
         Optimization terminated successfully. 1.1229296958589735e-09\n",
        "0.9999999991878143 0.9999999984419192 1.0990889519195732e-18 117 219 0 True \
         Optimization terminated successfully. 1.634106571198285e-17\n",
        "1.0000043858986165 1.0000106409916478 3.686176915175908e-10 79 146 0 True \
         Optimization terminated successfully. 2.022491119655418e-09\n",
        "1.0000000014249906 1.00000000277125 2.650458998741964e-18 110 206 0 True Optimization \
         terminated successfully. 1.092577768899449e-17\n",
        "0.9999042224658161 0.9998102342209894 9.490217359178657e-09 71 138 0 True \
         Optimization terminated successfully. 2.130019074174374e-08\n",
        "1.0000000026092202 1.0000000051030928 8.138534703197679e-18 103 200 0 True \
         Optimization terminated successfully. 3.054159612081315e-17\n",
        "2.0000069420090396 4.000027048892285 9.991521214381182e-11 107 205 0 True \
         Optimization terminated successfully. 4.458623634501027e-10\n",
        "2.0000000008441767 4.000000003262155 2.0248486667857216e-18 137 262 0 True \
         Optimization terminated successfully. 1.4097617243491826e-17\n",
        "1.9999933408853043 3.9999740464089806 9.096859076326806e-11 106 202 0 True \
         Optimization terminated successfully. 2.8126666415179156e-10\n",
        "2.000000000981844 4.000000004032387 2.0667508631260906e-18 134 255 0 True \
         Optimization terminated successfully. 1.0293738503090859e-17\n",
        "2.0000061940022538 4.000025447940146 8.350965274269542e-11 88 169 0 True Optimization \
         terminated successfully. 2.874512526936815e-10\n",
        "1.9999999989467758 3.9999999958533308 1.5478889129991547e-18 117 226 0 True \
         Optimization terminated successfully. 6.2752943611433966e-18\n",
        "-0.1432260704040481 0.03051691055297004 1.3169722556967705 26 50 1 False Maximum \
         number of function evaluations has been exceeded. 1.7348143864721068\n",
        "0.0958748674392781 -0.01650817394257719 0.8834920990568899 30 57 2 False Maximum \
         number of iterations has been exceeded. 1.1595037512273787\n",
        "0.9999999999758507 0.9999999999517273 5.832585581384833e-22 132 249 0 True \
         Optimization terminated successfully. 6.75882815892442e-22\n",
        "1.000011427876294 1.0000218003802295 2.420050053521065e-10 79 146 0 True Optimization \
         terminated successfully. 1.4348867780737397e-09\n",
        "4.7721062288768814e-05 -0.4999511373054166 1.999993841482553 1.0000000068723165 149 \
         280 0 True Optimization terminated successfully. 1.000000018585914\n",
        "-0.3366936413008581 -1.071068863055979 2.6054989606039385 2.6616212248242523 36 60 1 \
         False Maximum number of function evaluations has been exceeded. 6.148504043806266\n",
    );
    prints("minimize", MINIMA, expected).unwrap();
}

/// The function the other tests call, with `main` left for each test to write.
const HEADER: &str = r"from optimize import minimize


def level(p: Array[f64, 1]) -> f64:
    return 1.0


";

/// An empty start gets no calls at all: `SciPy`'s limit of 200 calls a variable is 0.
#[test]
fn an_empty_start_stops_at_once() {
    let program = format!(
        "{HEADER}def main():\n    empty: Array[f64, 1] = Array.zeros(0)\n    found = \
         minimize(level, empty, method=\"Nelder-Mead\")\n    print(len(found.x), found.fun, \
         found.nit, found.nfev, found.status, found.success, found.message)\n"
    );
    let expected = "0 inf 1 0 1 False Maximum number of function evaluations has been exceeded.\n";
    prints("minimize-empty", &program, expected).unwrap();
}

/// Calls with an `initial_simplex` of the wrong shape, each with the report it stops with,
/// where `SciPy` raises `ValueError` with the same message (decision 0065 point 3).
const BAD_INPUT: [(&str, &str); 2] = [
    (
        "Array.zeros((2, 2))",
        "panic: assertion failed: rows == columns + 1, \"`initial_simplex` should be an array \
         of shape (N+1,N)\"\n  --> <std>/optimize_minimize.byn:219:9\n",
    ),
    (
        "Array.zeros((4, 3))",
        "panic: assertion failed: columns == n, \"Size of `initial_simplex` is not consistent \
         with `x0`\"\n  --> <std>/optimize_minimize.byn:220:9\n",
    ),
];

/// Each simplex of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn a_simplex_of_the_wrong_shape_panics() {
    for (index, (simplex, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!(
            "{HEADER}def main():\n    simplex: Array[f64, 2] = {simplex}\n    found = \
             minimize(level, Array([1.0, 2.0]), method=\"Nelder-Mead\", \
             initial_simplex=simplex)\n    print(found.fun)\n"
        );
        let directory = package(
            &format!("minimize-panic-{index}"),
            &[("main.byn", &program)],
        )
        .unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{simplex}");
        assert_eq!(panic_report(&run), *report, "{simplex}");
    }
}

/// A method not built, such as `"BFGS"`, is not one of the listed literals.
#[test]
fn a_method_not_built_is_a_compile_error() {
    let program = format!(
        "{HEADER}def main():\n    found = minimize(level, Array([1.0, 2.0]), \
         method=\"BFGS\")\n    print(found.fun)\n"
    );
    let directory = package("minimize-bfgs", &[("main.byn", &program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    let expected = concat!(
        "error: `\"BFGS\"` is not a `method` that `minimize` takes\n",
        " --> main.byn:9:55\n",
        "  |\n",
        "9 |     found = minimize(level, Array([1.0, 2.0]), method=\"BFGS\")\n",
        "  |                                                       ^^^^^^ not one of the listed \
         values\n",
        "  = note: `method` takes \"Nelder-Mead\", \"nelder-mead\", \"L-BFGS-B\", \"l-bfgs-b\"\n\n",
    );
    assert_eq!(stderr(&output), expected);
}

/// Bounded `method="Nelder-Mead"` prints `SciPy` 1.18.1's `x`, `fun`, `nit`, `nfev`, `status`,
/// `success` and `message` to the bit for interior, active-bound and clamped starts.
#[test]
fn bounded_nelder_mead_gives_scipys_bits() {
    let program = r#"from optimize import MinimizeResult, minimize


def rosen(p: Array[f64, 1], a: f64) -> f64:
    return (a - p[0]) * (a - p[0]) + 100.0 * (p[1] - p[0] * p[0]) * (p[1] - p[0] * p[0])


def show(r: MinimizeResult):
    print(r.x[0], r.x[1], r.fun, r.nit, r.nfev, r.status, r.success, r.message)


def main():
    b_int = (Array([-2.0, -2.0]), Array([2.0, 2.0]))
    show(minimize(rosen, Array([-1.2, 1.0]), (1.0,), method="Nelder-Mead", bounds=b_int))
    b_act = (Array([-1.0, -1.0]), Array([0.7, 0.6]))
    show(minimize(rosen, Array([0.0, 0.0]), (1.0,), method="Nelder-Mead", bounds=b_act))
    b_oob = (Array([-1.5, -1.5]), Array([2.0, 2.0]))
    show(minimize(rosen, Array([-5.0, 5.0]), (1.0,), method="Nelder-Mead", bounds=b_oob))
"#;
    let expected = concat!(
        "1.0000220217835696 1.0000422197517715 8.177661197416674e-10 85 159 0 True \
         Optimization terminated successfully.\n",
        "0.6999989795048184 0.49005514033977937 0.09000093230368844 63 116 0 True \
         Optimization terminated successfully.\n",
        "-1.5 2.0 12.5 2 5 0 True Optimization terminated successfully.\n",
    );
    prints("minimize-nm-bounds", program, expected).unwrap();
}

/// Inverted bounds on `method="Nelder-Mead"` panic with status 101 and `SciPy`'s message.
#[test]
fn bounded_nelder_mead_inverted_bounds_panics() {
    let program = format!(
        "{HEADER}def main():\n    b = (Array([1.0, 0.0]), Array([0.0, 1.0]))\n    \
         r = minimize(level, Array([0.0, 0.0]), method=\"Nelder-Mead\", bounds=b)\n    \
         print(r.x[0])\n"
    );
    let directory = package("minimize-nm-bad-bounds", &[("main.byn", &program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(run.status.code(), Some(101));
    let report = concat!(
        "panic: assertion failed: not infeasible, \"An upper bound is less than the \
         corresponding lower bound.\"\n",
        "  --> <std>/optimize_minimize_bounds.byn:103:5\n",
    );
    assert_eq!(panic_report(&run), report);
}

/// `method="L-BFGS-B"` (finite-difference, analytic `jac`, fixed bounds and `ValueError` checks)
/// builds and reproduces `SciPy` 1.18.1's outputs.
#[test]
fn lbfgsb_fd_jac_fixed_and_errors() {
    let program = r#"from optimize import LbfgsbResult, minimize


def rosen(p: Array[f64, 1], a: f64) -> f64:
    return (a - p[0]) * (a - p[0]) + 100.0 * (p[1] - p[0] * p[0]) * (p[1] - p[0] * p[0])


def rosen_jac(p: Array[f64, 1], a: f64) -> Array[f64, 1]:
    return Array([
        -400.0 * p[0] * (p[1] - p[0] * p[0]) - 2.0 * (a - p[0]),
        200.0 * (p[1] - p[0] * p[0]),
    ])


def bowl(p: Array[f64, 1]) -> f64:
    return (p[0] - 2.0) ** 2 + 2.0 * (p[1] + 1.0) ** 2 + 3.0 * (p[2] - 0.5) ** 2


def bowl_jac(p: Array[f64, 1]) -> Array[f64, 1]:
    return Array([2.0 * (p[0] - 2.0), 4.0 * (p[1] + 1.0), 6.0 * (p[2] - 0.5)])


def show(r: LbfgsbResult):
    if len(r.x) == 2:
        print(
            r.x[0], r.x[1], r.fun, r.jac[0], r.jac[1], r.nit, r.nfev, r.njev,
            r.status, r.success, r.message,
        )
    else:
        print(
            r.x[0], r.x[1], r.x[2], r.fun, r.jac[0], r.jac[1], r.jac[2],
            r.nit, r.nfev, r.njev, r.status, r.success, r.message,
        )


def main() -> Raises[None, ValueError]:
    b_bowl = (Array([-1.0, -0.5, -1.0]), Array([1.5, 2.0, 1.0]))
    show(minimize(bowl, Array([0.0, 0.0, 0.0]), method="L-BFGS-B", bounds=b_bowl))
    show(minimize(bowl, Array([0.0, 0.0, 0.0]), method="L-BFGS-B", jac=bowl_jac, bounds=b_bowl))
    show(minimize(rosen, Array([0.0, -0.5]), (1.5,), method="L-BFGS-B", jac=rosen_jac))
    b_fix = (Array([0.5, 0.25]), Array([0.5, 0.25]))
    show(minimize(rosen, Array([0.0, 0.0]), (1.0,), method="L-BFGS-B", bounds=b_fix))
    try:
        bad = (Array([1.0, 0.0, 0.0]), Array([0.0, 1.0, 1.0]))
        minimize(bowl, Array([0.0, 0.0, 0.0]), method="L-BFGS-B", bounds=bad)
    except ValueError as err:
        print("ERR:", err.message)
    try:
        minimize(bowl, Array([0.0, 0.0, 0.0]), method="L-BFGS-B", maxls=0)
    except ValueError as err:
        print("ERR:", err.message)
"#;
    let expected = concat!(
        "1.5 -0.5 0.49999999482529717 0.7500000000000001 -1.0000000111022302 \
         2.0000000111022302 0.0 3 16 4 0 True CONVERGENCE: NORM OF PROJECTED GRADIENT <= PGTOL\n",
        "1.5 -0.5 0.5 0.75 -1.0 2.0 0.0 3 4 4 0 True CONVERGENCE: NORM OF PROJECTED GRADIENT \
         <= PGTOL\n",
        "1.4999999845781105 2.2499999534536297 2.457140455600004e-16 1.375774961069096e-07 \
         -5.6140425641615366e-08 27 35 35 0 True CONVERGENCE: NORM OF PROJECTED GRADIENT <= \
         PGTOL\n",
        "0.5 0.25 0.25 nan nan 0 1 0 0 True All independent variables were fixed by bounds.\n",
        "ERR: An upper bound is less than the corresponding lower bound.\n",
        "ERR: maxls must be positive.\n",
    );
    prints("minimize-lbfgsb", program, expected).unwrap();
}

/// Bounds no value meets, a lower bound of `+inf` or an upper bound of `-inf`, raise
/// `ValueError` (roadmap 1.9.1107, Neon's issue #1525). Before, the finite-difference path
/// took `(-inf, -inf)` for a fixed coordinate, packed the free ones out of place and moved the
/// fixed `x[0] = 1.0` to 0; `SciPy` fails on such bounds with a `KeyError`.
#[test]
fn lbfgsb_bounds_no_value_meets_raise() {
    let program = r#"from math import inf
from optimize import minimize


def quad3(x: Array[f64, 1]) -> f64:
    return (x[0] - 5.0) ** 2 + (x[2] - 2.0) ** 2


def quad3_jac(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([2.0 * (x[0] - 5.0), 0.0, 2.0 * (x[2] - 2.0)])


def run(lb: Array[f64, 1], ub: Array[f64, 1], analytic: bool) -> Raises[None, ValueError]:
    if analytic:
        r = minimize(quad3, Array([99.0, -5.0, 0.5]), method="L-BFGS-B", jac=quad3_jac,
                     bounds=(lb.copy(), ub.copy()))
        print(r.x)
    else:
        s = minimize(quad3, Array([99.0, -5.0, 0.5]), method="L-BFGS-B",
                     bounds=(lb.copy(), ub.copy()))
        print(s.x)


def main():
    for analytic in [False, True]:
        try:
            run(Array([1.0, -inf, 0.0]), Array([1.0, -inf, 5.0]), analytic)
        except ValueError as error:
            print("ERR:", error.message)
        try:
            run(Array([1.0, inf, 0.0]), Array([1.0, inf, 5.0]), analytic)
        except ValueError as error:
            print("ERR:", error.message)
"#;
    let error = "ERR: A lower bound of +inf or an upper bound of -inf leaves no value.\n";
    prints("minimize-lbfgsb-empty-bounds", program, &error.repeat(4)).unwrap();
}

/// A NaN or infinite `eps` raises `ValueError` (roadmap 1.9.1109, Neon's issue #1527), as
/// `least_squares` refuses a non-finite `diff_step`. `SciPy` takes a NaN step for the distance
/// to a bound, finds a gradient of 0 and reports success at `x0`.
#[test]
fn lbfgsb_non_finite_eps_raises() {
    let program = r#"from math import inf, nan
from optimize import minimize


def bowl(x: Array[f64, 1]) -> f64:
    return (x[0] - 1.0) ** 2 + (x[1] - 1.0) ** 2


def run(eps: f64) -> Raises[None, ValueError]:
    bounds = (Array([-1.0, -1.0]), Array([2.0, 2.0]))
    r = minimize(bowl, Array([0.0, 0.0]), method="L-BFGS-B", bounds=bounds, eps=eps)
    print(r.success)


def main():
    for eps in [nan, inf, -inf]:
        try:
            run(eps)
        except ValueError as error:
            print("ERR:", error.message)
"#;
    prints(
        "minimize-lbfgsb-eps",
        program,
        "ERR: `eps` must be finite, got nan\nERR: `eps` must be finite, got inf\n\
         ERR: `eps` must be finite, got -inf\n",
    )
    .unwrap();
}

/// `L-BFGS-B` reports failure on NaN, where `SciPy` reports success (roadmap 1.9.1108, Neon's
/// issue #1526): a NaN objective at `x0`, and an infinite trial value whose line-search step
/// comes out NaN and goes back to the start. An objective that truly falls to `-inf`, at
/// `1e10` or within one line search, still ends as `SciPy` ends it.
#[test]
fn lbfgsb_fails_on_nan_and_keeps_minus_infinity() {
    let program = r#"from math import exp, inf, nan
from optimize import minimize

def nan_fun(x: Array[f64, 1]) -> f64:
    return nan

def zero_jac(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([0.0])

def neg_exp(x: Array[f64, 1]) -> f64:
    return -exp(x[0])

def neg_exp_jac(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([-exp(x[0])])

def neginf_mid(x: Array[f64, 1]) -> f64:
    if x[0] > 0.5:
        return -inf
    return (x[0] - 2.0) ** 2

def inf_mid(x: Array[f64, 1]) -> f64:
    if x[0] > 0.5:
        return inf
    return (x[0] - 2.0) ** 2

def quad_m2_jac(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([2.0 * (x[0] - 2.0)])

def main() -> Raises[None, ValueError]:
    r1 = minimize(nan_fun, Array([0.0]), method="L-BFGS-B", jac=zero_jac)
    print("nan@x0 :", r1.x, r1.fun, r1.status, r1.success, r1.message)

    r2 = minimize(neg_exp, Array([0.0]), method="L-BFGS-B", jac=neg_exp_jac)
    print("-exp   :", r2.x, r2.fun, r2.jac, r2.status, r2.success, r2.message)

    r3 = minimize(neginf_mid, Array([0.0]), method="L-BFGS-B", jac=quad_m2_jac)
    print("-inf ls:", r3.x, r3.fun, r3.jac, r3.status, r3.success, r3.message)

    r4 = minimize(inf_mid, Array([0.0]), method="L-BFGS-B")
    print("+inf ls:", r4.x, r4.fun, r4.jac, r4.status, r4.success, r4.message)
"#;
    prints(
        "minimize-lbfgsb-nan",
        program,
        "nan@x0 : [0.] nan 3 False ABNORMAL: THE FUNCTION VALUE IS NaN\n\
         -exp   : [1.e+10] -inf [-inf] 0 True CONVERGENCE: RELATIVE REDUCTION OF F <= FACTR*EPSMCH\n\
         -inf ls: [1.] -inf [-2.] 0 True CONVERGENCE: RELATIVE REDUCTION OF F <= FACTR*EPSMCH\n\
         +inf ls: [0.] 4.0 [-3.99999998] 3 False ABNORMAL: THE LINE SEARCH STEP IS NaN\n",
    )
    .unwrap();
}

/// A NaN objective at a trial point stops `L-BFGS-B` there, and a NaN gradient, which makes a
/// NaN trial point, stops it back at the start, each with status 3 (roadmap 1.9.1108).
#[test]
fn lbfgsb_fails_on_a_nan_trial_value_or_point() {
    prints(
        "minimize-lbfgsb-nan-trial",
        r#"from math import nan
from optimize import minimize


def nan_mid(x: Array[f64, 1]) -> f64:
    if x[0] > 0.5:
        return nan
    return (x[0] - 2.0) ** 2


def quad_jac(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([2.0 * (x[0] - 2.0)])


def nan_jac(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([nan])


def main() -> Raises[None, ValueError]:
    r = minimize(nan_mid, Array([0.0]), method="L-BFGS-B", jac=quad_jac)
    print(r.x, r.fun, r.status, r.success, r.message)
    r = minimize(nan_mid, Array([0.0]), method="L-BFGS-B", jac=nan_jac)
    print(r.x, r.fun, r.status, r.success, r.message)
"#,
        "[1.] nan 3 False ABNORMAL: THE FUNCTION VALUE IS NaN\n\
         [0.] 4.0 3 False ABNORMAL: A TRIAL POINT IS NaN\n",
    )
    .unwrap();
}
