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
        r#"from optimize import least_squares


def f_52(x: Array[f64, 1]) -> Array[f64, 1]:
    return Array([1e52 * (x[0] - 1.0), 1e52 * (x[1] + 2.0)])


def j_52(x: Array[f64, 1]) -> Array[f64, 2]:
    return Array([[1e52, 0.0], [0.0, 1e52]])


def main() -> Raises[None, ValueError]:
    r = least_squares(f_52, Array([0.0, 0.0]), jac=j_52, max_nfev=20)
    print(r.status, r.success, r.nfev, r.njev, r.cost, r.x)
"#,
        "1 True 3 3 0.0 [ 1. -2.]\n",
    )
    .unwrap();
}
