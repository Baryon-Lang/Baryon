//! `least_squares(method="trf")` where `SciPy` itself overflows or stalls, each kept finite here
//! by a guard that acts only when the overflow happens, so every other case keeps `SciPy`'s
//! bits ([the differences page](../../../../docs/reference/optimize-differences.md)).

use super::examples::prints;

/// A start on bounds near the largest `f64` stays finite and inside them (roadmap 1.9.1114,
/// Neon's issue #1532): the midpoint `0.5 * (lb + ub)` overflowed to `inf`, and the shift
/// `ub - 1e-10 * |ub|` at `ub = -f64::MAX` to `-inf`, so `SciPy` and this port both answered
/// at an infinity, outside finite bounds.
#[test]
fn starts_near_the_largest_float_stay_finite() {
    prints(
        "least-squares-huge-bounds",
        r#"from optimize import least_squares
from math import inf


def f_bounded(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1.0 / (1.0 + abs(x[0]))])


def j_bounded(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[-1.0 / ((1.0 + abs(x[0])) * (1.0 + abs(x[0])))]])


def main() -> Raises[None, ValueError]:
    # 1. Finite tight bounds near f64::MAX: 0.5 * (lb + ub) overflows to +inf > ub
    r1 = least_squares(
        f_bounded,
        Array([1.0e308]),
        jac=j_bounded,
        bounds=(Array([1.0e308]), Array([1.000000000000001e308])),
        max_nfev=10,
    )
    print("tight_jac:", r1.status, r1.success, r1.x, r1.active_mask)

    # 2. One-sided (-inf, -f64::MAX] with x0 = ub: ub - rstep*|ub| overflows to -inf
    r2 = least_squares(
        f_bounded,
        Array([-1.7976931348623157e308]),
        jac=j_bounded,
        bounds=(Array([-inf]), Array([-1.7976931348623157e308])),
        max_nfev=10,
    )
    print("onesided_jac:", r2.status, r2.success, r2.x, r2.active_mask)

    # 3. Finite-difference mode probes at +/-inf -> spurious SVD ValueError
    try:
        r3 = least_squares(
            f_bounded,
            Array([1.0e308]),
            bounds=(Array([1.0e308]), Array([1.000000000000001e308])),
            max_nfev=10,
        )
        print("tight_fd:", r3.status, r3.success, r3.x)
    except ValueError as e:
        print("tight_fd ValueError:", e)
"#,
        "tight_jac: 1 True [1.e+308] [-1]\nonesided_jac: 1 True [-1.79769313e+308] [1]\n\
         tight_fd: 1 True [1.e+308]\n",
    )
    .unwrap();
}

/// A singular value past about 5.6e51 converges (roadmap 1.9.1115, Neon's issue #1533):
/// `denom ** 3` in Moré's secular derivative overflowed, the derivative became 0 and the
/// radius NaN, and `SciPy` and this port both stalled at the start for every evaluation.
#[test]
fn huge_singular_values_converge() {
    prints(
        "least-squares-huge-singular-values",
        r"from optimize import least_squares


def f_52(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e52 * (x[0] - 1.0), 1e52 * (x[1] + 2.0)])


def j_52(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[1e52, 0.0], [0.0, 1e52]])


def main() -> Raises[None, ValueError]:
    r = least_squares(f_52, Array([0.0, 0.0]), jac=j_52, max_nfev=20)
    print(r.status, r.success, r.nfev, r.njev, r.cost, r.x)
",
        "1 True 3 3 0.0 [ 1. -2.]\n",
    )
    .unwrap();
}

/// A robust loss that is not finite for finite residuals raises `ValueError` (roadmap
/// 1.9.1117, Neon's issue #1535): `f_scale = 1e300` squared overflows, and `soft_l1` of a
/// residual of 1e200 squares it past `f64`, and `f_scale = 1e-300` squared underflows to 0 and
/// divides by it. `SciPy` raises for each too; this port went on with a NaN or infinite cost and
/// returned a status, or failed in the SVD of a NaN Jacobian.
#[test]
fn a_loss_that_overflows_raises() {
    prints(
        "least-squares-loss-overflow",
        r#"from optimize import least_squares


def f_lin(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] - 1.0, x[1] + 2.0])


def j_lin(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[1.0, 0.0], [0.0, 1.0]])


def f_big(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e200 * (x[0] - 1.0), x[1] + 2.0])


def j_big(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[1e200, 0.0], [0.0, 1.0]])


def fit(case: int) -> Raises[None, ValueError]:
    if case == 0:
        r = least_squares(f_lin, Array([0.0, 0.0]), jac=j_lin, loss="soft_l1", f_scale=1e300)
        print(r.status)
    elif case == 1:
        s = least_squares(f_lin, Array([0.0, 0.0]), jac=j_lin, loss="soft_l1", f_scale=1e-300)
        print(s.status)
    else:
        t = least_squares(f_big, Array([0.0, 0.0]), jac=j_big, loss="soft_l1")
        print(t.status)


def main():
    for case in range(3):
        try:
            fit(case)
        except ValueError as error:
            print(error.message)
"#,
        "The robust loss of the residuals is not finite.\n"
            .repeat(3)
            .as_str(),
    )
    .unwrap();
}

/// Residuals that stay NaN after a finite start shrink the radius until the step is nothing,
/// and `trf` then stops at `x0` with status -3, where `SciPy` calls `fun` with a NaN `x` and
/// reports success (roadmap 1.9.1116, Neon's issue #1534). The radius shrinks to nothing in 513
/// calls, which the default `max_nfev` of 200 would cut short with status 0.
#[test]
fn residuals_that_stay_nan_end_in_failure() {
    prints(
        "least-squares-nan-residuals",
        r#"import math
from optimize import least_squares


def f_guard_nan(x: Array[f64, 1]) -> Array[f64, 1]:
    if x[0] == 0.0 and x[1] == 0.0:
        return Array([-1.0, -2.0])
    if math.isnan(x[0]) or math.isnan(x[1]):
        print("fun invoked with NaN:", x)
        return Array([0.0, 0.0])
    return Array([math.nan, math.nan])


def j_id(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[1.0, 0.0], [0.0, 1.0]])


def main() -> Raises[None, ValueError]:
    r = least_squares(f_guard_nan, Array([0.0, 0.0]), jac=j_id, max_nfev=1000)
    print("result:", r.status, r.success, r.nfev, r.njev, r.cost, r.optimality, r.x)
"#,
        "result: -3 False 513 1 2.5 2.0 [0. 0.]\n",
    )
    .unwrap();
}

/// A step into a region where the residuals are NaN is retried smaller, as in `SciPy`, which
/// gives the same status, `nfev` and `x` (roadmap 1.9.1116).
#[test]
fn a_step_into_nan_residuals_is_retried() {
    prints(
        "least-squares-nan-retry",
        r"import math
from optimize import least_squares


def guarded(x: Array[f64, 1]) -> Array[f64, 1]:
    if x[0] > 1.2:
        return Array([math.nan])
    return Array([math.exp(x[0]) - math.e])


def main() -> Raises[None, ValueError]:
    r = least_squares(guarded, Array([-1.0]))
    print(r.status, r.success, r.nfev, round(r.x[0], 12))
",
        "1 True 9 1.0\n",
    )
    .unwrap();
}

/// A trial point holding a NaN is called as `SciPy` calls it. Here the giant scale overflows
/// the first step into NaN and `fun` answers zeros there, which `SciPy` accepts as a success
/// at a NaN `x` before its SVD fails; `trf` stops at `x0` with status -3 instead (roadmap
/// 1.9.1116). NaN residuals at such a point run out the evaluations with status 0, as in
/// `SciPy`; the oracle case `trf.scale_giant` checks that.
#[test]
fn finite_residuals_at_a_nan_trial_point_end_in_failure() {
    prints(
        "least-squares-nan-point",
        r"import math
from optimize import least_squares


def giant(x: Array[f64, 1]) -> Array[f64, 1]:
    if math.isnan(x[0]) or math.isnan(x[1]):
        return Array([0.0, 0.0, 0.0])
    return Array([1e120 * (x[0] - 2.0), 1e120 * (x[1] + 3.0), 1e120 * (x[0] + x[1])])


def main() -> Raises[None, ValueError]:
    r = least_squares(giant, Array([0.0, 0.0]))
    print(r.status, r.success, r.nfev, r.x)
",
        "-3 False 2 [0. 0.]\n",
    )
    .unwrap();
}

/// A Jacobian that is not finite, from `jac`, from the loss of huge residuals or from a step
/// that overflows, raises `SciPy`'s error, and `TRFLSQFitter` raises `AstroPy`'s; both said the
/// decomposition "did not converge" (roadmap 1.9.1395, Neon's issue #2038).
#[test]
fn a_jacobian_that_is_not_finite_raises_scipys_error() {
    let finite = "array must not contain infs or NaNs\n".repeat(4);
    prints(
        "least-squares-non-finite-jacobian",
        r#"import math
from astrobaryon.modeling.fitting import NonFiniteValueError, TRFLSQFitter
from astrobaryon.modeling.models import Gaussian1D
from optimize import least_squares


def pair(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] - 1.0, x[0] + 1.0])


def nan_jacobian(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[math.nan], [1.0]])


def huge(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] * 1e200, x[0] - 1.0])


def tiny(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] * 1e-308])


def shifted(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([x[0] - 1.0])


def fit(which: int) -> Raises[f64, ValueError]:
    if which == 0:
        found = least_squares(pair, Array([0.0]), jac=nan_jacobian)
        return found.x[0]
    if which == 1:
        found = least_squares(huge, Array([1.0]), loss="arctan", f_scale=1.0)
        return found.x[0]
    if which == 2:
        found = least_squares(
            tiny, Array([-1e308]), bounds=(Array([-1e308]), Array([1e308]))
        )
        return found.x[0]
    found = least_squares(shifted, Array([0.0]), diff_step=math.inf)
    return found.x[0]


def main():
    for which in range(4):
        try:
            print(fit(which))
        except ValueError as error:
            print(error.message)
    try:
        fitter = TRFLSQFitter()
        x = Array([-2.0, -1.0, 0.0, 1.0, 2.0])
        y = Array([0.1, 1.2, 3.0, 1.2, 0.1])
        model = Gaussian1D(amplitude=2.0, mean=0.0, stddev=1.0)
        print(fitter(model, x, y, estimate_jacobian=True, epsilon=math.inf).amplitude)
    except NonFiniteValueError as error:
        print("NonFinite", error.message[:53])
    except ValueError as error:
        print("Value", error.message)
"#,
        &format!("{finite}NonFinite Objective function has encountered a non-finite value\n"),
    )
    .unwrap();
}

/// A Jacobian of a thousand rows or more is made square before it is decomposed (roadmap 4.7.42):
/// fits just below and above that, and of 20,000 residuals, free or stopped by a bound, end where
/// `SciPy`'s do, and so do those with a parameter that changes nothing, whose column of zeros the
/// reduction leaves to `svd`.
#[test]
fn fits_of_many_residuals_end_where_scipys_do() {
    prints(
        "least-squares-tall",
        r#"from math import exp, sin
from optimize import least_squares


def decay(p: Array[f64, 1], n: int) -> Array[f64, 1]:
    """Residuals of `a exp(-b t) + c`; a fourth parameter changes nothing."""
    out: Array[f64, 1] = Array.zeros(n)
    for k in range(n):
        t = 4.0 * f64(k) / f64(n)
        seen = 3.0 * exp(-1.3 * t) + 0.5 + 0.05 * sin(f64(37 * k % 101))
        out[k] = p[0] * exp(-p[1] * t) + p[2] - seen
    return out


def main() -> Raises[None, ValueError]:
    for start in [Array([1.0, 1.0, 0.0]), Array([1.0, 1.0, 0.0, 2.0])]:
        low = start * 0.0 - 1.0
        high = start * 0.0 + 2.5
        for n in [990, 1010, 20000]:
            free = least_squares(decay, start, args=(n,))
            held = least_squares(decay, start, bounds=(low.copy(), high.copy()), args=(n,))
            for fit in [free, held]:
                print(n, f"{fit.cost:.6f}", end="")
                for value in fit.x:
                    print(f" {value:.5f}", end="")
                print()
"#,
        "990 0.615577 2.99907 1.29958 0.49994\n\
         990 6.992832 2.50000 1.13712 0.53012\n\
         1010 0.628333 2.99909 1.29958 0.49993\n\
         1010 7.133836 2.50000 1.13709 0.53010\n\
         20000 12.441901 2.99996 1.29997 0.49993\n\
         20000 140.645469 2.50000 1.13587 0.52930\n\
         990 0.615577 2.99907 1.29958 0.49994 2.00000\n\
         990 6.992832 2.50000 1.13710 0.53011 2.00000\n\
         1010 0.628333 2.99909 1.29958 0.49993 2.00000\n\
         1010 7.133836 2.50000 1.13707 0.53009 2.00000\n\
         20000 12.441901 2.99996 1.29997 0.49993 2.00000\n\
         20000 140.645469 2.50000 1.13585 0.52929 2.00000\n",
    )
    .unwrap();
}
