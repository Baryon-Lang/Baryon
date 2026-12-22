//! `optimize.minimize` by `L-BFGS-B` where the objective, its gradient or a step is NaN (roadmap
//! 1.9.1108 and 1.9.2036), built and run.

use super::examples::prints;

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

/// A trial point accepted with a NaN objective, and a NaN gradient, which makes a NaN trial point,
/// stop `L-BFGS-B` with status 3, back at the last finite point (roadmap 1.9.1108 and 1.9.2036).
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
        "[0.] 4.0 3 False ABNORMAL: THE FUNCTION VALUE IS NaN\n\
         [0.] 4.0 3 False ABNORMAL: A TRIAL POINT IS NaN\n",
    )
    .unwrap();
}

/// A trial point outside the objective's domain, where it is NaN, is stepped back from, so the
/// run ends at the minimum as `SciPy`'s does, in as many calls (roadmap 1.9.2036, issue #1937);
/// where the search cannot step back it fails at the start, whose value it reports.
#[test]
fn lbfgsb_steps_back_from_a_nan_trial_value() {
    prints(
        "minimize-lbfgsb-nan-recovers",
        r#"from math import nan, sqrt
from optimize import minimize


def root(x: Array[f64, 1]) -> f64:
    """A minimum at 0.2475 of a function of the square root of x."""
    if x[0] < 0.0:
        return nan
    distance = sqrt(x[0]) - 0.5
    return distance * distance + 0.01 * x[0] * x[0]


def root_jac(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1.0 - 0.5 / sqrt(x[0]) + 0.02 * x[0]])


def main() -> Raises[None, ValueError]:
    r = minimize(root, Array([3.0]), method="L-BFGS-B", jac=root_jac)
    print(f"{r.x[0]:.5f} {r.fun:.6f} {r.status} {r.success} {r.nfev}")
    for start in [1.0371191225964351, 3.0, 10.0, 0.5]:
        r = minimize(root, Array([start]), method="L-BFGS-B")
        print(f"{r.x[0]:.5f} {r.fun:.6f} {r.status} {r.success} {r.nfev}")
"#,
        "0.24754 0.000619 0 True 63\n0.24754 0.000619 0 True 54\n\
         0.24754 0.000619 0 True 126\n0.24754 0.000619 0 True 88\n\
         0.50000 0.045393 2 False 36\n",
    )
    .unwrap();
}

/// At a bound where the slope is infinite and the value finite, `L-BFGS-B` goes on to the minimum
/// between (roadmap 1.9.1383, issue #2019): it stopped with status 3. `SciPy` 1.18.1 reports
/// success at the bound itself, whose value is 0.25.
#[test]
fn lbfgsb_steps_back_from_an_infinite_slope() {
    prints(
        "minimize-lbfgsb-infinite-slope",
        r#"from math import sqrt
from optimize import minimize


def root(x: Array[f64, 1]) -> f64:
    distance = sqrt(x[0]) - 0.5
    return distance * distance + 0.01 * x[0] * x[0]


def root_jac(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1.0 - 0.5 / sqrt(x[0]) + 0.02 * x[0]])


def main() -> Raises[None, ValueError]:
    ends = (Array([0.0]), Array([10.0]))
    for start in [3.0, 1.0, 10.0]:
        r = minimize(root, Array([start]), method="L-BFGS-B", jac=root_jac, bounds=ends)
        print(f"{r.x[0]:.5f} {r.fun:.6f} {r.status} {r.success}")
"#,
        "0.24754 0.000619 0 True\n0.24754 0.000619 0 True\n0.24754 0.000619 0 True\n",
    )
    .unwrap();
}
