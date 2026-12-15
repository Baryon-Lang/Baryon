//! Baryon driver program executed by `optimize::lbfgsb` differential oracle tests.

/// Baryon program exercising `L-BFGS-B` (finite-difference and analytic `jac`), bounds forms,
/// fixed bounds, stopping rules, abnormal line search, 6-D Rosenbrock, `centroid_symmetry`,
/// and `ValueError` validation.
pub(super) const LBFGSB_PROGRAM: &str = r#"from math import exp, inf, nan
from optimize import LbfgsbResult, minimize


def rosen2(p: Array[f64, 1], a: f64, b: f64) -> f64:
    t1 = a - p[0]
    t2 = p[1] - p[0] * p[0]
    return t1 * t1 + b * t2 * t2


def rosen2_jac(p: Array[f64, 1], a: f64, b: f64) -> Array[f64, 1]:
    return Array([
        -4.0 * b * p[0] * (p[1] - p[0] * p[0]) - 2.0 * (a - p[0]),
        2.0 * b * (p[1] - p[0] * p[0]),
    ])


def rosen_plain(p: Array[f64, 1]) -> f64:
    return rosen2(p, 1.0, 100.0)


def rosen_plain_jac(p: Array[f64, 1]) -> Array[f64, 1]:
    return rosen2_jac(p, 1.0, 100.0)


def rosen_nd(p: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(p) - 1):
        t1 = 1.0 - p[i]
        t2 = p[i + 1] - p[i] * p[i]
        total += t1 * t1 + 100.0 * t2 * t2
    return total


def bowl3(p: Array[f64, 1]) -> f64:
    return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2 + (p[2] - 3.0) ** 2


def bowl3_jac(p: Array[f64, 1]) -> Array[f64, 1]:
    return Array([2.0 * (p[0] - 1.0), 2.0 * (p[1] + 2.0), 2.0 * (p[2] - 3.0)])


def quad1(p: Array[f64, 1]) -> f64:
    return (p[0] - 3.0) ** 2 + 1.5


def quad1_jac(p: Array[f64, 1]) -> Array[f64, 1]:
    return Array([2.0 * (p[0] - 3.0)])


def empty0(p: Array[f64, 1]) -> f64:
    return 3.5


def empty0_jac(p: Array[f64, 1]) -> Array[f64, 1]:
    return Array.zeros(0)


def nonsmooth_fun(p: Array[f64, 1]) -> f64:
    val = (p[0] - 1.0) ** 2 + (p[1] - 1.0) ** 2
    if p[0] > 0.1 or p[1] > 0.1:
        val += 100.0
    return val


def nonsmooth_jac(p: Array[f64, 1]) -> Array[f64, 1]:
    return Array([2.0 * (p[0] - 1.0), 2.0 * (p[1] - 1.0)])


def img_and_deriv(px: f64, py: f64) -> tuple[f64, f64, f64]:
    e1 = exp(-0.5 * (((px - 12.34) ** 2 + (py - 15.67) ** 2) / (1.8 ** 2)))
    d1x = e1 * (-(px - 12.34) / (1.8 ** 2))
    d1y = e1 * (-(py - 15.67) / (1.8 ** 2))
    e2 = 0.05 * exp(-0.5 * (((px - 13.2) ** 2 + (py - 16.1) ** 2) / (1.2 ** 2)))
    d2x = e2 * (-(px - 13.2) / (1.2 ** 2))
    d2y = e2 * (-(py - 16.1) / (1.2 ** 2))
    return (e1 + e2, d1x + d2x, d1y + d2y)


def centroid_sym_fun(p: Array[f64, 1]) -> f64:
    cx = p[0]
    cy = p[1]
    total = 0.0
    for dy in range(-3, 4):
        for dx in range(-3, 4):
            if dy > 0 or (dy == 0 and dx > 0):
                vp, _, _ = img_and_deriv(cx + f64(dx), cy + f64(dy))
                vm, _, _ = img_and_deriv(cx - f64(dx), cy - f64(dy))
                diff = vp - vm
                total += diff * diff
    return total


def centroid_sym_jac(p: Array[f64, 1]) -> Array[f64, 1]:
    cx = p[0]
    cy = p[1]
    gx = 0.0
    gy = 0.0
    for dy in range(-3, 4):
        for dx in range(-3, 4):
            if dy > 0 or (dy == 0 and dx > 0):
                vp, dxp, dyp = img_and_deriv(cx + f64(dx), cy + f64(dy))
                vm, dxm, dym = img_and_deriv(cx - f64(dx), cy - f64(dy))
                diff = vp - vm
                gx += 2.0 * diff * (dxp - dxm)
                gy += 2.0 * diff * (dyp - dym)
    return Array([gx, gy])


def emit(tag: str, r: LbfgsbResult):
    head = f"{len(r.x)}\t{hex_arr(r.x)}\t{len(r.jac)}\t{hex_arr(r.jac)}\t{hex_f64(r.fun)}"
    tail = f"{r.nit}\t{r.nfev}\t{r.njev}\t{r.status}\t{r.success}\t{esc(r.message)}"
    print(f"CASE\t{tag}\t{head}\t{tail}")


def main() -> Raises[None, ValueError]:
    x_rosen = Array([-1.2, 1.0])
    emit("rosen_unconstrained_fd", minimize(rosen_plain, x_rosen, method="L-BFGS-B"))
    emit(
        "rosen_unconstrained_jac",
        minimize(rosen_plain, x_rosen, method="l-bfgs-b", jac=rosen_plain_jac),
    )
    emit(
        "rosen_args_jac",
        minimize(rosen2, Array([0.0, -0.5]), args=(1.5, 50.0), method="L-BFGS-B", jac=rosen2_jac),
    )
    emit(
        "rosen_box_interior_fd",
        minimize(
            rosen_plain,
            x_rosen,
            method="L-BFGS-B",
            bounds=(Array([-2.0, -2.0]), Array([2.0, 2.0])),
        ),
    )
    emit(
        "rosen_active_bound_fd",
        minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            bounds=(Array([-1.0, -1.0]), Array([0.7, 0.6])),
        ),
    )
    emit(
        "rosen_active_bound_jac",
        minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            jac=rosen_plain_jac,
            bounds=(Array([-1.0, -1.0]), Array([0.7, 0.6])),
        ),
    )
    emit(
        "rosen_oob_x0_jac",
        minimize(
            rosen_plain,
            Array([-5.0, 5.0]),
            method="L-BFGS-B",
            jac=rosen_plain_jac,
            bounds=(Array([-1.5, -1.5]), Array([2.0, 2.0])),
        ),
    )
    emit(
        "rosen_bcast_bounds_fd",
        minimize(rosen_plain, x_rosen, method="L-BFGS-B", bounds=(Array([0.0]), Array([0.75]))),
    )
    emit("bowl_3d_unconstrained_fd", minimize(bowl3, Array([0.0, 0.0, 0.0]), method="L-BFGS-B"))
    emit(
        "bowl_3d_bounded_active_jac",
        minimize(
            bowl3,
            Array([0.0, 0.0, 0.0]),
            method="L-BFGS-B",
            jac=bowl3_jac,
            bounds=(Array([-inf, -1.5, -1.0]), Array([0.5, inf, 2.5])),
        ),
    )
    emit("quad_1d_unconstrained_fd", minimize(quad1, Array([0.0]), method="L-BFGS-B"))
    emit(
        "quad_1d_active_jac",
        minimize(
            quad1,
            Array([0.0]),
            method="L-BFGS-B",
            jac=quad1_jac,
            bounds=(Array([-2.0]), Array([2.0])),
        ),
    )
    emit("0d_empty_fd", minimize(empty0, Array.zeros(0), method="L-BFGS-B"))
    emit("0d_empty_jac", minimize(empty0, Array.zeros(0), method="L-BFGS-B", jac=empty0_jac))
    emit(
        "all_fixed_fd",
        minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            bounds=(Array([0.5, 0.25]), Array([0.5, 0.25])),
        ),
    )
    emit(
        "all_fixed_jac",
        minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            jac=rosen_plain_jac,
            bounds=(Array([0.5, 0.25]), Array([0.5, 0.25])),
        ),
    )
    emit(
        "partial_fixed_fd",
        minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            bounds=(Array([0.5, -2.0]), Array([0.5, 2.0])),
        ),
    )
    emit(
        "partial_fixed_jac",
        minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            jac=rosen_plain_jac,
            bounds=(Array([0.5, -2.0]), Array([0.5, 2.0])),
        ),
    )
    emit(
        "half_infinite_fd",
        minimize(
            rosen_plain,
            Array([5.0, 5.0]),
            method="L-BFGS-B",
            bounds=(Array([1.2, -inf]), Array([inf, 1.2])),
        ),
    )
    emit(
        "nan_lb_fd",
        minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            bounds=(Array([nan, 0.0]), Array([2.0, 2.0])),
        ),
    )
    emit(
        "nan_lb_jac",
        minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            jac=rosen_plain_jac,
            bounds=(Array([nan, 0.0]), Array([2.0, 2.0])),
        ),
    )
    emit(
        "hit_maxiter",
        minimize(rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, maxiter=5),
    )
    emit(
        "hit_maxfun_jac",
        minimize(rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, maxfun=8),
    )
    emit("hit_maxfun_fd", minimize(rosen_plain, x_rosen, method="L-BFGS-B", maxfun=15))
    emit(
        "maxcor_3",
        minimize(rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, maxcor=3),
    )
    emit(
        "maxcor_0",
        minimize(rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, maxcor=0),
    )
    emit(
        "ftol_neg",
        minimize(rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, ftol=-1.0),
    )
    emit(
        "maxls_1",
        minimize(rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, maxls=1),
    )
    emit(
        "tol_1e_12",
        minimize(rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, tol=1e-12),
    )
    emit(
        "tol_and_explicit_gtol",
        minimize(
            rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, tol=1e-12, gtol=1e-4
        ),
    )
    emit("eps_1e_6", minimize(rosen_plain, x_rosen, method="L-BFGS-B", eps=1e-6))
    emit(
        "abnormal_nonsmooth",
        minimize(nonsmooth_fun, Array([0.0, 0.0]), method="L-BFGS-B", jac=nonsmooth_jac),
    )
    emit(
        "rosen_6d_bounded_fd",
        minimize(
            rosen_nd,
            Array([-1.2, 1.0, -0.5, 0.8, 0.2, -0.1]),
            method="L-BFGS-B",
            bounds=(
                Array([-2.0, -2.0, 0.1, -2.0, -2.0, -2.0]),
                Array([0.9, 2.0, 2.0, 2.0, 0.5, 2.0]),
            ),
            maxcor=4,
        ),
    )
    emit(
        "centroid_symmetry_fd",
        minimize(
            centroid_sym_fun,
            Array([12.0, 15.0]),
            method="L-BFGS-B",
            bounds=(Array([0.0, 0.0]), Array([24.0, 24.0])),
        ),
    )
    emit(
        "centroid_symmetry_jac",
        minimize(
            centroid_sym_fun,
            Array([12.0, 15.0]),
            method="L-BFGS-B",
            jac=centroid_sym_jac,
            bounds=(Array([0.0, 0.0]), Array([24.0, 24.0])),
        ),
    )

    try:
        r0 = minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            bounds=(Array([2.0, 0.0]), Array([1.0, 2.0])),
        )
        print(f"CASE\terr_infeasible_lb_gt_ub\tNONE\t{r0.status}")
    except ValueError as err:
        print(f"CASE\terr_infeasible_lb_gt_ub\t{esc(err.message)}")
    try:
        r1 = minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            bounds=(Array([0.0, 0.0, 0.0]), Array([2.0, 2.0])),
        )
        print(f"CASE\terr_bounds_bad_len\tNONE\t{r1.status}")
    except ValueError as err:
        print(f"CASE\terr_bounds_bad_len\t{esc(err.message)}")
    try:
        r2 = minimize(
            rosen_plain,
            Array([0.0, 0.0]),
            method="L-BFGS-B",
            bounds=(Array.zeros(0), Array.zeros(0)),
        )
        print(f"CASE\terr_bounds_empty\tNONE\t{r2.status}")
    except ValueError as err:
        print(f"CASE\terr_bounds_empty\t{esc(err.message)}")
    try:
        r3 = minimize(rosen_plain, x_rosen, method="L-BFGS-B", jac=rosen_plain_jac, maxls=0)
        print(f"CASE\terr_maxls_zero\tNONE\t{r3.status}")
    except ValueError as err:
        print(f"CASE\terr_maxls_zero\t{esc(err.message)}")
"#;
