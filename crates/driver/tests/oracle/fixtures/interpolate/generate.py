"""Deterministic fixture generator for the `interpolate` oracle differential suite.

Covers roadmap 3.21.1-3.21.4 (`Array.interp`, `CubicSpline`, `PchipInterpolator`,
`Akima1DInterpolator`, `PPoly`, `BSpline`, `make_interp_spline`, `make_lsq_spline`,
`make_smoothing_spline`, `splrep`, `splev`, `UnivariateSpline`, `LSQUnivariateSpline`,
`InterpolatedUnivariateSpline`), excluding 3.21.5 (`RegularGridInterpolator`, `interpn`).

Run with:
    PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 --with scipy==1.18.1 --with mpmath==1.4.1 python3 generate.py
"""

from __future__ import annotations

import json
import math
import struct
import warnings
from pathlib import Path
from typing import Any, Callable

import mpmath as mp
import numpy as np
import scipy
import scipy.interpolate as SI

HERE = Path(__file__).resolve().parent
mp.mp.dps = 50


def f64_hex(value: float) -> str:
    """Returns the 16-char lowercase little-endian IEEE-754 hex of `value`."""
    return struct.pack("<d", float(value)).hex()


def arr_hex(arr: Any) -> str:
    """Returns lowercase little-endian IEEE-754 hex bytes for a 1-D or C-order float64 array."""
    buf = np.ascontiguousarray(arr, dtype="<f8")
    return buf.tobytes().hex()


def scalar_rec(value: float) -> dict[str, Any]:
    """Serializes one float64 deterministically using hex and finite/repr metadata."""
    val = float(value)
    return {
        "hex": f64_hex(val),
        "is_finite": math.isfinite(val),
        "repr": repr(val),
    }


def array_rec(arr: Any) -> dict[str, Any]:
    """Serializes a float64 array deterministically as shape + flat length + LE hex bytes."""
    buf = np.ascontiguousarray(arr, dtype="<f8")
    return {
        "shape": list(buf.shape),
        "len": int(buf.size),
        "hex": buf.tobytes().hex(),
    }


def capture_err(fn: Callable[[], Any]) -> dict[str, Any]:
    """Runs `fn` expecting an exception, returning exception type and message."""
    try:
        res = fn()
    except Exception as exc:
        return {
            "kind": "exception",
            "exc_type": type(exc).__name__,
            "message": str(exc),
        }
    return {
        "kind": "unexpected_ok",
        "repr": repr(res),
    }


def write_json(name: str, payload: dict[str, Any]) -> None:
    """Writes `payload` deterministically as sorted, indented UTF-8 JSON."""
    path = HERE / name
    text = json.dumps(payload, indent=2, sort_keys=True, allow_nan=False) + "\n"
    path.write_text(text, encoding="utf-8")


# ---------------------------------------------------------------------------
# 3.21.1: Array.interp vs numpy.interp
# ---------------------------------------------------------------------------


def build_array_interp_manifest() -> dict[str, Any]:
    """Builds `array_interp.json` for `Array.interp` vs `numpy.interp`."""
    arrays: dict[str, Any] = {}

    xp = np.array([0.0, 1.0, 2.5, 4.0, 7.0])
    fp = np.array([1.0, 3.0, -2.0, 0.5, 10.0])

    # Unsorted queries, boundaries, -0.0, nan, inf, -inf
    x_unsorted = np.array(
        [7.5, -2.0, 4.0, 0.3, 9.0, 2.0, 0.0, -0.0, 6.9, 1.0, 7.0, math.nan, math.inf, -math.inf]
    )
    arrays["unsorted_default"] = array_rec(np.interp(x_unsorted, xp, fp))
    arrays["unsorted_lr"] = array_rec(np.interp(x_unsorted, xp, fp, left=-5.5, right=12.25))
    arrays["unsorted_left_only"] = array_rec(np.interp(x_unsorted, xp, fp, left=math.nan))
    arrays["unsorted_right_only"] = array_rec(np.interp(x_unsorted, xp, fp, right=-math.inf))

    # Duplicate xp (interior and endpoints)
    xp_dup = np.array([0.0, 1.0, 1.0, 2.0])
    fp_dup = np.array([10.0, 20.0, 30.0, 40.0])
    q_dup = np.array([-0.5, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5])
    arrays["dup_interior"] = array_rec(np.interp(q_dup, xp_dup, fp_dup))

    xp_dup_ends = np.array([0.0, 0.0, 1.0, 2.0, 2.0])
    fp_dup_ends = np.array([1.0, 2.0, 3.0, 4.0, 5.0])
    arrays["dup_ends"] = array_rec(np.interp(q_dup, xp_dup_ends, fp_dup_ends))

    # Single sample point (with defaults, custom left/right, nan/inf queries)
    q_single = np.array([math.nan, -math.inf, math.inf, 1.9, 2.0, 2.1])
    arrays["single_default"] = array_rec(np.interp(q_single, np.array([2.0]), np.array([8.0])))
    arrays["single_lr"] = array_rec(
        np.interp(q_single, np.array([2.0]), np.array([8.0]), left=-3.0, right=11.0)
    )

    # Periodic wraparound: unsorted xp, negative/multiple periods, negative period, ignored left/right
    xp_unsort = np.array([2.0, 0.5, 1.5, 0.0, 1.0])
    fp_unsort = np.array([20.0, 5.0, 15.0, 0.0, 10.0])
    q_per = np.array([-3.5, -0.5, -1e-17, 0.0, 1.25, 3.0, 6.2, 15.75, math.nan])
    arrays["period_pos"] = array_rec(np.interp(q_per, xp_unsort, fp_unsort, period=3.0))
    arrays["period_neg_lr"] = array_rec(
        np.interp(q_per, xp_unsort, fp_unsort, left=-99.0, right=99.0, period=-3.0)
    )
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", RuntimeWarning)
        arrays["period_inf_queries"] = array_rec(
            np.interp(np.array([math.inf, -math.inf, math.nan]), xp_unsort, fp_unsort, period=3.0)
        )
    arrays["period_single"] = array_rec(
        np.interp(np.array([math.nan, -1.0, 2.0, 5.0]), np.array([2.0]), np.array([8.0]), period=3.0)
    )
    arrays["period_dup_wrap"] = array_rec(
        np.interp(
            np.array([0.0, 0.5, 1.0, 1.5, 2.0]),
            np.array([0.0, 1.0, 2.0, 3.0]),
            np.array([10.0, 20.0, 30.0, 40.0]),
            period=2.0,
        )
    )
    arrays["period_infinite"] = array_rec(
        np.interp(np.array([-1.0, 0.5, 2.0]), np.array([0.0, 1.0]), np.array([1.0, 2.0]), period=math.inf)
    )

    # Infinite fp fallbacks and empty x
    arrays["inf_fp"] = array_rec(
        np.interp(
            np.array([0.0, 0.25, 0.5, 1.0]),
            np.array([0.0, 1.0]),
            np.array([math.inf, math.inf]),
        )
    )
    arrays["inf_mixed_fp"] = array_rec(
        np.interp(
            np.array([0.0, 0.5, 1.0]),
            np.array([0.0, 1.0]),
            np.array([math.inf, -math.inf]),
        )
    )
    arrays["empty_x"] = array_rec(np.interp(np.array([]), xp, fp))

    panics = {
        "empty_xp": capture_err(lambda: np.interp(np.array([0.0]), np.array([]), np.array([]))),
        "len_mismatch": capture_err(
            lambda: np.interp(np.array([0.0]), np.array([0.0, 1.0]), np.array([1.0]))
        ),
        "period_zero": capture_err(
            lambda: np.interp(
                np.array([0.0]), np.array([0.0, 1.0]), np.array([1.0, 2.0]), period=0.0
            )
        ),
    }

    return {
        "numpy_version": np.__version__,
        "arrays": arrays,
        "panics": panics,
    }


# ---------------------------------------------------------------------------
# 3.21.2: CubicSpline, PchipInterpolator, Akima1DInterpolator, PPoly
# ---------------------------------------------------------------------------


def build_cubic_ppoly_manifest() -> dict[str, Any]:
    """Builds `cubic_ppoly.json`."""
    scalars: dict[str, Any] = {}
    arrays: dict[str, Any] = {}

    # 1. CubicSpline across all bc_type, minimal lengths n=2,3,4, and skewed knots
    x2 = np.array([0.0, 2.5])
    y2_gen = np.array([1.25, -3.75])
    y2_per = np.array([1.25, 1.25])
    q2 = np.array([-0.5, 0.0, 1.25, 2.5, 4.0])
    for bc in ["not-a-knot", "clamped", "natural", "periodic"]:
        y_use = y2_per if bc == "periodic" else y2_gen
        cs = SI.CubicSpline(x2, y_use, bc_type=bc)
        arrays[f"cs_n2_{bc}_c"] = array_rec(cs.c)
        arrays[f"cs_n2_{bc}_vals"] = array_rec([cs(t) for t in q2])
        scalars[f"cs_n2_{bc}_int"] = scalar_rec(cs.integrate(-0.5, 3.5))

    x3 = np.array([0.0, 0.7, 3.2])
    y3_gen = np.array([2.0, -1.5, 0.5])
    y3_per = np.array([2.0, -1.5, 2.0])
    q3 = np.array([-0.4, 0.0, 0.35, 0.7, 1.9, 3.2, 4.5])
    for bc in ["not-a-knot", "clamped", "natural", "periodic"]:
        y_use = y3_per if bc == "periodic" else y3_gen
        cs = SI.CubicSpline(x3, y_use, bc_type=bc)
        arrays[f"cs_n3_{bc}_c"] = array_rec(cs.c)
        arrays[f"cs_n3_{bc}_vals"] = array_rec([cs(t) for t in q3])
        arrays[f"cs_n3_{bc}_d1"] = array_rec([cs(t, 1) for t in q3])
        scalars[f"cs_n3_{bc}_int_rev"] = scalar_rec(cs.integrate(4.0, -0.5))

    x4 = np.array([-1.0, 0.2, 1.7, 3.0])
    y4_gen = np.array([0.5, -2.0, 1.5, -0.25])
    y4_per = np.array([0.5, -2.0, 1.5, 0.5])
    q4 = np.array([-2.0, -1.0, 0.2, 1.0, 1.7, 3.0, 4.5])
    for bc in ["not-a-knot", "clamped", "natural", "periodic"]:
        y_use = y4_per if bc == "periodic" else y4_gen
        cs = SI.CubicSpline(x4, y_use, bc_type=bc)
        arrays[f"cs_n4_{bc}_c"] = array_rec(cs.c)
        arrays[f"cs_n4_{bc}_vals"] = array_rec([cs(t) for t in q4])
        arrays[f"cs_n4_{bc}_d2"] = array_rec([cs(t, 2) for t in q4])

    # Skewed knots triggering tridiagonal row swaps + boundary continuity
    x_skew = np.array([0.0, 1.0, 2.0, 1002.0, 1003.0, 1003.01, 1050.0])
    y_skew_gen = np.array([1.0, -2.0, 3.0, -1.0, 2.5, 0.5, -3.0])
    y_skew_per = np.array([1.0, -2.0, 3.0, -1.0, 2.5, 0.5, 1.0])
    q_skew = np.array([-5.0, 0.0, 1.0, 2.0, 500.0, 1002.0, 1003.005, 1050.0, 1100.0])
    for bc in ["not-a-knot", "clamped", "natural", "periodic"]:
        y_use = y_skew_per if bc == "periodic" else y_skew_gen
        cs = SI.CubicSpline(x_skew, y_use, bc_type=bc)
        arrays[f"cs_skew_{bc}_c"] = array_rec(cs.c)
        arrays[f"cs_skew_{bc}_vals"] = array_rec([cs(t) for t in q_skew])
        arrays[f"cs_skew_{bc}_d1"] = array_rec([cs(t, 1) for t in q_skew])
        arrays[f"cs_skew_{bc}_d2"] = array_rec([cs(t, 2) for t in q_skew])
        scalars[f"cs_skew_{bc}_int_oob"] = scalar_rec(cs.integrate(-10.0, 1100.0))
        scalars[f"cs_skew_{bc}_int_rev"] = scalar_rec(cs.integrate(1040.0, 0.5))

    # Periodic extrapolate overrides & multi-period integration
    cs_per = SI.CubicSpline(x4, y4_per, bc_type="periodic")
    cs_per_false = SI.CubicSpline(x4, y4_per, bc_type="periodic", extrapolate=False)
    cs_per_true = SI.CubicSpline(x4, y4_per, bc_type="periodic", extrapolate=True)
    arrays["cs_per_ext_modes"] = array_rec(
        [
            cs_per(-5.5),
            cs_per(10.25),
            cs_per(-5.5, 0, False),
            cs_per(-5.5, 0, True),
            cs_per_false(-1.5),
            cs_per_false(1.0),
            cs_per_false(3.5),
            cs_per_true(-1.5),
            cs_per_true(3.5),
        ]
    )
    scalars["cs_per_int_neg_multi"] = scalar_rec(cs_per.integrate(-9.5, 11.25))
    scalars["cs_per_int_rev_multi"] = scalar_rec(cs_per.integrate(11.25, -9.5))
    scalars["cs_per_int_same"] = scalar_rec(cs_per.integrate(2.5, 2.5))
    scalars["cs_per_int_false_oob"] = scalar_rec(cs_per.integrate(-2.0, 4.0, extrapolate=False))

    # Derivative/antiderivative chain + mpmath exact cubic reproduction
    cs_main = SI.CubicSpline(x4, y4_gen, bc_type="not-a-knot")
    d1 = cs_main.derivative(1)
    d4 = cs_main.derivative(4)
    a2 = cs_main.antiderivative(2)
    arrays["cs_chain"] = array_rec(
        [
            cs_main.derivative(0)(0.8),
            cs_main.derivative(-1)(0.8),
            cs_main.antiderivative(0)(0.8),
            cs_main.antiderivative(-1)(0.8),
            d1(0.8),
            d4(0.8),
            a2(2.5),
            a2.derivative(2)(2.5),
            d1.integrate(0.5, 2.5),
        ]
    )

    # Exact cubic polynomial check against mpmath
    x_poly = np.array([-1.5, -0.2, 0.8, 1.9, 3.3])
    y_poly = 2.0 * x_poly**3 - 3.0 * x_poly**2 + x_poly - 5.0
    cs_poly = SI.CubicSpline(x_poly, y_poly, bc_type="not-a-knot")
    mp_poly_int = mp.quad(lambda t: 2 * t**3 - 3 * t**2 + t - 5, [mp.mpf("-1.5"), mp.mpf("3.3")])
    scalars["cs_poly_exact_val"] = scalar_rec(cs_poly(1.25))
    scalars["cs_poly_exact_int"] = scalar_rec(cs_poly.integrate(-1.5, 3.3))
    scalars["mp_poly_int"] = scalar_rec(float(mp_poly_int))

    # 2. PchipInterpolator & Akima1DInterpolator
    for n, xs, ys in [
        (2, np.array([0.0, 2.0]), np.array([1.0, -3.0])),
        (3, np.array([0.0, 0.5, 3.0]), np.array([1.0, 4.0, 2.0])),
        (4, np.array([0.0, 1.0, 2.0, 5.0]), np.array([0.0, 2.0, 2.0, -1.0])),
        (
            8,
            np.array([0.0, 0.3, 1.0, 1.5, 2.0, 2.1, 4.0, 6.0]),
            np.array([0.0, 0.0, 0.0, 2.5, 2.5, 2.5, 0.5, 0.5]),
        ),
        (5, np.array([0.0, 1.0, 2.0, 3.0, 4.0]), np.array([1.0, 3.0, 5.0, 7.0, 9.0])),
        (5, np.array([0.0, 1.0, 2.0, 3.0, 4.0]), np.array([2.0, 2.0, 2.0, 2.0, 2.0])),
    ]:
        tag = f"n{n}_v{int(abs(ys[1]) * 10)}_{int(xs[-1] * 10)}"
        qs = np.array([-0.5, xs[0], 0.5 * (xs[0] + xs[1]), xs[-1], xs[-1] + 0.7])
        pchip = SI.PchipInterpolator(xs, ys)
        akima = SI.Akima1DInterpolator(xs, ys, method="akima")
        makima = SI.Akima1DInterpolator(xs, ys, method="makima")
        akima_ext = SI.Akima1DInterpolator(xs, ys, method="akima", extrapolate=True)
        pchip_noext = SI.PchipInterpolator(xs, ys, extrapolate=False)
        arrays[f"pchip_{tag}"] = array_rec([pchip(t) for t in qs] + [pchip(t, 1) for t in qs])
        arrays[f"pchip_noext_{tag}"] = array_rec([pchip_noext(t) for t in qs])
        arrays[f"akima_{tag}"] = array_rec([akima(t) for t in qs] + [akima(t, 1) for t in qs])
        arrays[f"makima_{tag}"] = array_rec([makima(t) for t in qs] + [makima(t, 1) for t in qs])
        arrays[f"akima_ext_{tag}"] = array_rec([akima_ext(t) for t in qs])
        scalars[f"pchip_int_{tag}"] = scalar_rec(pchip.integrate(xs[-1] + 0.2, xs[0] - 0.3))
        scalars[f"akima_int_in_{tag}"] = scalar_rec(akima.integrate(xs[0], xs[-1]))
        scalars[f"akima_int_oob_{tag}"] = scalar_rec(akima.integrate(xs[0] - 0.5, xs[-1]))

    # 3. PPoly: orders 1..5, repeated breakpoints, derivative/antiderivative/integrate, NaN/Inf
    for k_ord in [1, 2, 3, 5]:
        rng_x = np.array([0.0, 1.2, 2.5])
        c_ord = np.array(
            [[(r + 1) * 0.5 - 0.3 * j for j in range(2)] for r in range(k_ord)],
            dtype=np.float64,
        )
        p = SI.PPoly(c_ord, rng_x)
        p_no = SI.PPoly(c_ord, rng_x, extrapolate=False)
        q_p = np.array([-0.5, 0.0, 0.7, 1.2, 2.0, 2.5, 3.2, math.nan])
        arrays[f"ppoly_k{k_ord}_vals"] = array_rec(
            [p(t) for t in q_p] + [p_no(t) for t in q_p] + [p(1.5, nu) for nu in range(k_ord + 2)]
        )
        arrays[f"ppoly_k{k_ord}_int"] = array_rec(
            [
                p.integrate(0.2, 2.3),
                p.integrate(2.3, 0.2),
                p.integrate(1.5, 1.5),
                p.integrate(-0.5, 3.0),
                p_no.integrate(-0.5, 3.0),
                p_no.integrate(5.0, 5.0),
                p.derivative(1)(1.5),
                p.antiderivative(1)(2.0),
                p.antiderivative(2).derivative(2)(2.0),
            ]
        )

    c_rep = np.array([[1.0, 2.0, -1.5], [0.5, -1.0, 3.0], [2.0, 0.0, 1.0]])
    x_rep = np.array([0.0, 1.0, 1.0, 2.5])
    p_rep = SI.PPoly(c_rep, x_rep)
    arrays["ppoly_rep_bp"] = array_rec(
        [
            p_rep(0.0),
            p_rep(0.5),
            p_rep(1.0),
            p_rep(1.5),
            p_rep(2.5),
            p_rep.integrate(0.0, 2.5),
            p_rep.antiderivative(1)(2.0),
            p_rep.derivative(1)(1.0),
        ]
    )

    panics = {
        "cs_too_few": capture_err(lambda: SI.CubicSpline([0.0], [1.0])),
        "cs_len_mismatch": capture_err(lambda: SI.CubicSpline([0.0, 1.0], [1.0, 2.0, 3.0])),
        "cs_nan_x": capture_err(lambda: SI.CubicSpline([0.0, math.nan], [1.0, 2.0])),
        "cs_inf_y": capture_err(lambda: SI.CubicSpline([0.0, 1.0], [1.0, math.inf])),
        "cs_dup_x": capture_err(lambda: SI.CubicSpline([0.0, 1.0, 1.0], [1.0, 2.0, 3.0])),
        "cs_dec_x": capture_err(lambda: SI.CubicSpline([0.0, 2.0, 1.0], [1.0, 2.0, 3.0])),
        "cs_bad_bc": capture_err(lambda: SI.CubicSpline([0.0, 1.0], [1.0, 2.0], bc_type="bad")),
        "cs_per_mismatch": capture_err(
            lambda: SI.CubicSpline([0.0, 1.0, 2.0], [1.0, 2.0, 1.1], bc_type="periodic")
        ),
        "pchip_too_few": capture_err(lambda: SI.PchipInterpolator([0.0], [1.0])),
        "akima_bad_method": capture_err(
            lambda: SI.Akima1DInterpolator([0.0, 1.0], [1.0, 2.0], method="bad")
        ),
        "ppoly_order0": capture_err(lambda: SI.PPoly(np.zeros((0, 1)), np.array([0.0, 1.0]))),
        "ppoly_one_bp": capture_err(lambda: SI.PPoly(np.zeros((2, 0)), np.array([0.0]))),
        "ppoly_col_mismatch": capture_err(
            lambda: SI.PPoly(np.zeros((3, 2)), np.array([0.0, 1.0]))
        ),
        "ppoly_neg_nu": capture_err(
            lambda: SI.PPoly(np.ones((2, 1)), np.array([0.0, 1.0]))(0.5, -1)
        ),
    }

    return {
        "scipy_version": scipy.__version__,
        "scalars": scalars,
        "arrays": arrays,
        "panics": panics,
    }


# ---------------------------------------------------------------------------
# 3.21.3: BSpline, make_interp_spline, make_lsq_spline, make_smoothing_spline
# ---------------------------------------------------------------------------


def build_bsplines_manifest() -> dict[str, Any]:
    """Builds `bsplines.json`."""
    scalars: dict[str, Any] = {}
    arrays: dict[str, Any] = {}

    # 1. BSpline directly: k = 0, 1, 2, 3, 5, repeated interior knots, non-clamped, nu > k+1, nan
    t0 = np.array([0.0, 1.0, 2.5, 4.0])
    c0 = np.array([2.0, -1.5, 3.5])
    b0 = SI.BSpline(t0, c0, 0)
    b0_no = SI.BSpline(t0, c0, 0, extrapolate=False)
    q0 = np.array([-0.5, 0.0, 1.0, 2.4, 2.5, 4.0, 5.0, math.nan])
    arrays["bs_k0"] = array_rec(
        [b0(t) for t in q0]
        + [b0_no(t) for t in q0]
        + [
            b0(1.5, 1),
            b0(math.nan, 2),
            b0.integrate(0.5, 3.0),
            b0.integrate(3.0, 0.5),
            b0_no.integrate(-1.0, 5.0),
            b0.antiderivative(1)(3.2),
        ]
    )

    # k=3 with double and triple interior knots (multiplicity < k and == k)
    t3_mult = np.array([0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0])
    c3_mult = np.array([1.0, -0.5, 2.0, 0.5, -1.0, 1.5, 3.0, -2.0, 0.25])
    b3_mult = SI.BSpline(t3_mult, c3_mult, 3)
    b3_mult_no = SI.BSpline(t3_mult, c3_mult, 3, extrapolate=False)
    q3m = np.array([-0.4, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5])
    arrays["bs_k3_mult"] = array_rec(
        [b3_mult(t) for t in q3m]
        + [b3_mult_no(t) for t in q3m]
        + [b3_mult(t, 1) for t in q3m]
        + [b3_mult(t, 2) for t in q3m]
        + [
            b3_mult(math.nan, 4),
            b3_mult(math.nan, 5),
            b3_mult_no(10.0, 5),
            b3_mult.integrate(-1.0, 4.0),
            b3_mult_no.integrate(-1.0, 4.0),
            b3_mult.integrate(2.5, 0.5),
            b3_mult_no.integrate(math.nan, 1.0),
            b3_mult.integrate(math.nan, 1.0),
            b3_mult.derivative(0)(1.3),
            b3_mult.antiderivative(0)(1.3),
        ]
    )
    # Derivative across double knot (multiplicity 2 < 3) works for nu=1, 2
    t3_dbl = np.array([0.0, 0.0, 0.0, 0.0, 1.5, 1.5, 3.0, 3.0, 3.0, 3.0])
    c3_dbl = np.array([0.5, 1.5, -1.0, 2.0, 0.0, 3.0])
    b3_dbl = SI.BSpline(t3_dbl, c3_dbl, 3)
    arrays["bs_k3_dbl_der"] = array_rec(
        [b3_dbl.derivative(1)(1.5), b3_dbl.derivative(2)(1.5), b3_dbl.antiderivative(2)(2.2)]
    )

    # Non-clamped k=2 and k=5 BSpline
    t2_nc = np.array([-1.0, 0.0, 0.5, 1.5, 2.5, 3.0, 4.0, 5.0])
    c2_nc = np.array([1.0, -2.0, 0.5, 3.0, -1.0])
    b2_nc = SI.BSpline(t2_nc, c2_nc, 2, extrapolate=False)
    arrays["bs_k2_nc"] = array_rec(
        [b2_nc(t) for t in [-0.5, 0.5, 1.5, 3.0, 4.0]]
        + [b2_nc(4.0, 0, True), b2_nc.integrate(0.0, 3.5), b2_nc.integrate(3.5, 0.0)]
    )

    t5 = np.array([0.0] * 6 + [1.2, 2.5] + [4.0] * 6)
    c5 = np.array([1.0, -0.5, 0.25, 2.0, -1.5, 0.75, -0.25, 1.25])
    b5 = SI.BSpline(t5, c5, 5)
    arrays["bs_k5"] = array_rec(
        [b5(1.7, nu) for nu in range(7)]
        + [b5.derivative(3)(1.7), b5.antiderivative(1)(3.1), b5.integrate(-0.5, 4.5)]
    )

    # Extra c entries (len(c) > len(t) documented difference only tested on derivative truncation;
    # here test n < len(c) <= len(t), where SciPy & Baryon agree)
    t_pad = np.array([0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0])
    c_pad = np.array([1.0, 2.0, -1.0, 0.5, 99.0, 88.0, 77.0])
    b_pad = SI.BSpline(t_pad, c_pad, 2)
    arrays["bs_extra_c_le_t"] = array_rec(
        [b_pad(0.8), b_pad.derivative(1)(0.8), b_pad.antiderivative(1)(0.8)]
    )

    # 2. make_interp_spline: k=0..5 minimal point counts, bc_types, custom t, periodic
    for k_deg, pts in [
        (0, 2),
        (1, 2),
        (2, 3),
        (3, 4),
        (4, 5),
        (5, 6),
    ]:
        xm = np.array([0.1 * i * i + 0.5 * i for i in range(pts)])
        ym = np.array([((-1.0) ** i) * (i + 1) * 0.5 + 0.2 * i for i in range(pts)])
        sp = SI.make_interp_spline(xm, ym, k=k_deg)
        arrays[f"mis_min_k{k_deg}_t"] = array_rec(sp.t)
        arrays[f"mis_min_k{k_deg}_c"] = array_rec(sp.c)
        arrays[f"mis_min_k{k_deg}_eval"] = array_rec(
            [sp(t) for t in [-0.2, xm[0], 0.5 * (xm[0] + xm[-1]), xm[-1], xm[-1] + 0.3]]
            + [sp.integrate(xm[0] - 0.1, xm[-1] + 0.1)]
        )

    # Skewed x with k=0,1,2,3,5, clamped, natural, custom t
    x_sk = np.array([0.0, 0.05, 0.2, 1.5, 1.6, 5.0, 12.0, 12.5])
    y_sk = np.array([1.0, 1.3, 0.4, -2.0, -1.8, 3.0, 0.5, 1.0])
    for k_deg in [0, 1, 2, 3, 5]:
        sp = SI.make_interp_spline(x_sk, y_sk, k=k_deg, check_finite=False)
        arrays[f"mis_sk_k{k_deg}_c"] = array_rec(sp.c)
        arrays[f"mis_sk_k{k_deg}_vals"] = array_rec([sp(t) for t in [-0.5, 0.1, 1.55, 8.0, 13.0]])
    for bc in ["clamped", "natural"]:
        sp = SI.make_interp_spline(x_sk, y_sk, k=3, bc_type=bc)
        arrays[f"mis_sk_{bc}_c"] = array_rec(sp.c)
        scalars[f"mis_sk_{bc}_int"] = scalar_rec(sp.integrate(-1.0, 15.0))

    # Custom non-clamped knot vector t
    t_custom = np.array([-1.0, -0.5, 0.0, 0.1, 0.8, 1.55, 3.0, 8.0, 12.5, 13.5, 14.5])
    sp_cust = SI.make_interp_spline(x_sk, y_sk, k=2, t=t_custom)
    arrays["mis_cust_t_c"] = array_rec(sp_cust.c)
    arrays["mis_cust_t_vals"] = array_rec(
        [sp_cust(t) for t in [-0.5, 0.0, 1.55, 8.0, 12.5, 13.5]] + [sp_cust.integrate(0.0, 12.5)]
    )

    # Periodic B-splines: k=1 (extrapolate=True in SciPy), k=2..5 both n<=k and n>k
    sp_p1 = SI.make_interp_spline(x_sk, y_sk, k=1, bc_type="periodic")
    arrays["mis_per_k1"] = array_rec([sp_p1(-1.0), sp_p1(0.1), sp_p1(14.0)])

    for k_deg in [2, 3, 4, 5]:
        # n > k (Woodbury)
        sp_w = SI.make_interp_spline(x_sk, y_sk, k=k_deg, bc_type="periodic")
        arrays[f"mis_per_w_k{k_deg}"] = array_rec(
            [sp_w(t) for t in [-15.0, -0.3, 0.1, 5.0, 12.5, 25.3]]
            + [sp_w(2.5, 1), sp_w.derivative(1)(-3.0), sp_w.antiderivative(1)(13.0)]
            + [
                sp_w.integrate(-5.0, 30.0),
                sp_w.integrate(30.0, -5.0),
                sp_w.integrate(1.0, 1.0),
                sp_w.integrate(-5.0, 30.0, extrapolate=False),
            ]
        )
        # n <= k (full matrix)
        x_few = x_sk[:k_deg]
        y_few = y_sk[:k_deg].copy()
        y_few[-1] = y_few[0]
        sp_f = SI.make_interp_spline(x_few, y_few, k=k_deg, bc_type="periodic")
        arrays[f"mis_per_f_k{k_deg}"] = array_rec(
            [sp_f(-0.2), sp_f(0.1), sp_f(x_few[-1] + 0.4), sp_f.integrate(-1.0, 4.0)]
        )

    # 3. make_lsq_spline: k=0,1,2,3,5, qr vs norm-eq, repeated x, minimal m=k+1, weights
    x_lsq = np.array([0.0, 0.3, 0.9, 1.1, 1.8, 2.4, 3.1, 3.7, 4.4, 5.0, 5.8, 6.5])
    y_lsq = np.sin(x_lsq) + 0.15 * x_lsq * x_lsq - 0.5
    w_lsq = np.array([0.5, 1.0, 2.0, 0.8, 1.5, 1.2, 3.0, 0.7, 1.0, 2.5, 0.9, 1.8])
    for k_deg, inner in [
        (0, [2.0, 4.5]),
        (1, [1.5, 3.5, 5.0]),
        (2, [2.0, 4.2]),
        (3, [1.8, 3.6, 5.2]),
        (5, [2.5, 4.5]),
    ]:
        t_lsq = np.array([x_lsq[0]] * (k_deg + 1) + inner + [x_lsq[-1]] * (k_deg + 1))
        for meth in ["qr", "norm-eq"]:
            sp_u = SI.make_lsq_spline(x_lsq, y_lsq, t_lsq, k=k_deg, method=meth)
            sp_w = SI.make_lsq_spline(x_lsq, y_lsq, t_lsq, k=k_deg, w=w_lsq, method=meth)
            arrays[f"lsq_k{k_deg}_{meth}_c"] = array_rec(sp_u.c)
            arrays[f"lsq_k{k_deg}_{meth}_wc"] = array_rec(sp_w.c)
            arrays[f"lsq_k{k_deg}_{meth}_eval"] = array_rec(
                [sp_w(-0.5), sp_w(2.2), sp_w(2.2, 1), sp_w.integrate(-0.5, 7.0)]
            )

    # Minimal m = k + 1 with k = 3
    x_min_lsq = np.array([0.0, 1.0, 2.5, 4.0])
    y_min_lsq = np.array([1.0, -1.0, 2.0, 0.5])
    t_min_lsq = np.array([0.0, 0.0, 0.0, 0.0, 4.0, 4.0, 4.0, 4.0])
    arrays["lsq_min_qr_c"] = array_rec(
        SI.make_lsq_spline(x_min_lsq, y_min_lsq, t_min_lsq, k=3, method="qr").c
    )
    arrays["lsq_min_ne_c"] = array_rec(
        SI.make_lsq_spline(x_min_lsq, y_min_lsq, t_min_lsq, k=3, method="norm-eq").c
    )

    # Repeated x with method="qr"
    x_dup_lsq = np.array([0.0, 0.5, 0.5, 1.5, 2.0, 2.0, 2.0, 3.0, 4.0])
    y_dup_lsq = np.array([1.0, 2.0, 2.6, 0.5, -1.0, -0.4, -0.8, 1.5, 2.0])
    t_dup_lsq = np.array([0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 4.0, 4.0, 4.0])
    arrays["lsq_dup_qr_c"] = array_rec(
        SI.make_lsq_spline(x_dup_lsq, y_dup_lsq, t_dup_lsq, k=3, method="qr").c
    )

    # 4. make_smoothing_spline: n=5 minimal, n=15 skewed, GCV lam=None vs explicit lam, weights
    x_sm5 = np.array([0.0, 0.4, 1.5, 3.2, 5.0])
    y_sm5 = np.array([1.0, -0.5, 2.0, 0.2, 3.0])
    w_sm5 = np.array([1.0, 2.0, 0.5, 3.0, 1.5])
    for label, w_arg, lam_arg in [
        ("n5_gcv", None, None),
        ("n5_wgcv", w_sm5, None),
        ("n5_lam0", None, 0.0),
        ("n5_lam05", w_sm5, 0.5),
        ("n5_lam1e5", None, 1e5),
    ]:
        sp = SI.make_smoothing_spline(x_sm5, y_sm5, w=w_arg, lam=lam_arg)
        arrays[f"sm_{label}_c"] = array_rec(sp.c)
        arrays[f"sm_{label}_eval"] = array_rec(
            [sp(0.0), sp(2.1), sp(2.1, 1), sp(2.1, 2), sp.integrate(-0.5, 5.5)]
        )

    i_sm = np.arange(20)
    x_sm20 = 0.2 * i_sm + 0.05 * ((i_sm * 3) % 4)
    y_sm20 = 0.1 * (x_sm20 - 2.0) ** 3 - 0.5 * x_sm20 + 0.4 * (((i_sm * 7) % 5) - 2) / 2.0
    w_sm20 = 0.8 + 0.4 * ((i_sm * 5) % 3)
    for label, w_arg, lam_arg in [
        ("n20_gcv", None, None),
        ("n20_wgcv", w_sm20, None),
        ("n20_lam0", w_sm20, 0.0),
        ("n20_lam2", w_sm20, 2.0),
        ("n20_lam1e6", None, 1e6),
    ]:
        sp = SI.make_smoothing_spline(x_sm20, y_sm20, w=w_arg, lam=lam_arg)
        arrays[f"sm_{label}_c"] = array_rec(sp.c)
        arrays[f"sm_{label}_eval"] = array_rec(
            [sp(0.5), sp(2.2), sp(2.2, 1), sp.derivative(1)(1.5), sp.integrate(0.0, 4.0)]
        )

    # Error / panic cases
    panics = {
        "bs_neg_k": capture_err(lambda: SI.BSpline([0.0, 1.0], [1.0], -1)),
        "bs_few_knots": capture_err(lambda: SI.BSpline([0.0, 1.0, 2.0], [1.0, 2.0], 1)),
        "bs_dec_knots": capture_err(lambda: SI.BSpline([0.0, 1.0, 0.5, 2.0], [1.0, 2.0], 1)),
        "bs_flat_base": capture_err(
            lambda: SI.BSpline([0.0, 1.0, 1.0, 1.0, 1.0, 2.0], [1.0, 2.0, 3.0], 2)
        ),
        "bs_nan_knot": capture_err(lambda: SI.BSpline([0.0, math.nan, 1.0, 2.0], [1.0, 2.0], 1)),
        "bs_few_c": capture_err(lambda: SI.BSpline([0.0, 0.0, 1.0, 1.0], [1.0], 1)),
        "bs_neg_nu": capture_err(lambda: SI.BSpline([0.0, 0.0, 1.0, 1.0], [1.0, 2.0], 1)(0.5, -1)),
        "bs_der_gt_k": capture_err(
            lambda: SI.BSpline([0.0, 0.0, 1.0, 1.0], [1.0, 2.0], 1).derivative(2)
        ),
        "bs_der_mult_k": capture_err(
            lambda: SI.BSpline(
                [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0],
                [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                2,
            ).derivative(1)
        ),
        "mis_len_mismatch": capture_err(
            lambda: SI.make_interp_spline([0.0, 1.0], [1.0, 2.0, 3.0])
        ),
        "mis_dup_x": capture_err(
            lambda: SI.make_interp_spline([0.0, 1.0, 1.0, 2.0], [1.0, 2.0, 3.0, 4.0])
        ),
        "mis_dec_x": capture_err(
            lambda: SI.make_interp_spline([0.0, 2.0, 1.0, 3.0], [1.0, 2.0, 0.0, 1.0])
        ),
        "mis_bad_bc": capture_err(
            lambda: SI.make_interp_spline([0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 0.0, 1.0], bc_type="bad")
        ),
        "mis_per_mismatch": capture_err(
            lambda: SI.make_interp_spline(
                [0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 0.0, 1.5], bc_type="periodic"
            )
        ),
        "mis_per_with_t": capture_err(
            lambda: SI.make_interp_spline(
                [0.0, 1.0, 2.0, 3.0],
                [1.0, 2.0, 0.0, 1.0],
                k=3,
                t=[0.0, 0.0, 0.0, 0.0, 3.0, 3.0, 3.0, 3.0],
                bc_type="periodic",
            )
        ),
        "mis_k0_with_t": capture_err(
            lambda: SI.make_interp_spline(
                [0.0, 1.0, 2.0], [1.0, 2.0, 0.0], k=0, t=[0.0, 1.0, 2.0, 2.0]
            )
        ),
        "mis_n2_k3": capture_err(lambda: SI.make_interp_spline([0.0, 1.0], [1.0, 2.0], k=3)),
        "mis_oob_base": capture_err(
            lambda: SI.make_interp_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0],
                [1.0, 2.0, 0.0, 1.0, 2.0],
                k=3,
                t=[0.0, 0.0, 0.0, 0.0, 2.0, 3.0, 3.0, 3.0, 4.0],
            )
        ),
        "mis_singular": capture_err(
            lambda: SI.make_interp_spline(
                [0.0, 0.1, 0.2, 0.3, 0.4, 3.0],
                [1.0, 2.0, 0.0, 1.0, 2.0, 3.0],
                k=3,
                t=[0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0],
            )
        ),
        "lsq_few_x": capture_err(
            lambda: SI.make_lsq_spline(
                [0.0, 1.0, 2.0], [1.0, 2.0, 0.0], [0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0], k=3
            )
        ),
        "lsq_neg_k": capture_err(
            lambda: SI.make_lsq_spline([0.0, 1.0], [1.0, 2.0], [0.0, 1.0], k=-1)
        ),
        "lsq_dec_t": capture_err(
            lambda: SI.make_lsq_spline([0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 0.0, 1.0], [0.0, 2.0, 1.0, 3.0], k=1)
        ),
        "lsq_oob_base": capture_err(
            lambda: SI.make_lsq_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0],
                [1.0, 2.0, 0.0, 1.0, 2.0],
                t=[0.0, 0.0, 0.0, 0.0, 2.0, 3.0, 3.0, 3.0, 4.0],
                k=3,
            )
        ),
        "lsq_oob_unclamped": capture_err(
            lambda: SI.make_lsq_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0],
                [1.0, 2.0, 0.0, 1.0, 2.0],
                t=[0.0, 0.0, 0.0, 0.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                k=3,
            )
        ),
        "lsq_nc_gt_m_qr": capture_err(
            lambda: SI.make_lsq_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0],
                [1.0, 2.0, 0.0, 1.0, 2.0],
                t=[0.0, 0.0, 0.0, 0.0, 1.5, 2.5, 4.0, 4.0, 4.0, 4.0],
                k=3,
                method="qr",
            )
        ),
        "lsq_sw_norm_eq": capture_err(
            lambda: SI.make_lsq_spline(
                [0.0, 0.1, 0.2, 0.3, 0.4, 4.0],
                [1.0, 2.0, 0.0, 1.0, 2.0, 3.0],
                t=[0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0, 4.0, 4.0, 4.0],
                k=3,
                method="norm-eq",
            )
        ),
        "lsq_bad_method": capture_err(
            lambda: SI.make_lsq_spline(
                [0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 0.0, 1.0], [0.0, 0.0, 3.0, 3.0], 1, method="lu"
            )
        ),
        "sm_few_pts": capture_err(
            lambda: SI.make_smoothing_spline([0.0, 1.0, 2.0, 3.0], [1.0, 2.0, 0.0, 1.0])
        ),
        "sm_dup_x": capture_err(
            lambda: SI.make_smoothing_spline([0.0, 1.0, 1.0, 3.0, 4.0], [1.0, 2.0, 0.0, 1.0, 3.0])
        ),
        "sm_nonpos_w": capture_err(
            lambda: SI.make_smoothing_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 0.0, 1.0, 3.0], w=[1.0, 1.0, 0.0, 1.0, 1.0]
            )
        ),
        "sm_neg_lam": capture_err(
            lambda: SI.make_smoothing_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 0.0, 1.0, 3.0], lam=-0.5
            )
        ),
        "sm_bad_w_len": capture_err(
            lambda: SI.make_smoothing_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 0.0, 1.0, 3.0], w=[1.0, 1.0]
            )
        ),
        "sm_w_too_long": capture_err(
            lambda: SI.make_smoothing_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 0.0, 1.0, 3.0], w=[1.0] * 7
            )
        ),
        "sm_nan_y_lam": capture_err(
            lambda: SI.make_smoothing_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0], [1.0, math.nan, 0.0, 1.0, 3.0], lam=0.5
            )
        ),
        "sm_inf_y_lam": capture_err(
            lambda: SI.make_smoothing_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0], [1.0, math.inf, 0.0, 1.0, 3.0], lam=0.5
            )
        ),
        "sm_inf_w": capture_err(
            lambda: SI.make_smoothing_spline(
                [0.0, 1.0, 2.0, 3.0, 4.0],
                [1.0, 2.0, 0.0, 1.0, 3.0],
                w=[1.0, 1.0, math.inf, 1.0, 1.0],
            )
        ),
        "sm_ill_posed": capture_err(
            lambda: SI.make_smoothing_spline(
                [0.0, 1e-10, 2e-10, 1.0, 2.0], [0.0, 1.0, 0.0, 1.0, 0.0]
            )
        ),
    }

    return {
        "scipy_version": scipy.__version__,
        "scalars": scalars,
        "arrays": arrays,
        "panics": panics,
    }


# ---------------------------------------------------------------------------
# 3.21.4: FITPACK (splrep, splev, UnivariateSpline, LSQ..., Interpolated...)
# ---------------------------------------------------------------------------


def build_fitpack_manifest() -> dict[str, Any]:
    """Builds `fitpack.json`."""
    scalars: dict[str, Any] = {}
    arrays: dict[str, Any] = {}

    i = np.arange(30)
    x = 0.3 * i + 0.01 * ((i * 7) % 5)
    y = x * (x - 4.0) * (x - 8.0) / 10.0 + 0.3 * (((i * 13) % 7) - 3) / 3.0
    w = 1.0 + 0.5 * ((i * 3) % 4) / 3.0

    # 1. splrep across k=1..5, s=0, s=0.5, s=1e6 (ier=-2), weighted default s, explicit t & empty t, wider xb/xe
    for k_deg in [1, 2, 3, 4, 5]:
        tck0 = SI.splrep(x, y, k=k_deg, s=0.0)
        arrays[f"splrep_k{k_deg}_s0_t"] = array_rec(tck0[0])
        arrays[f"splrep_k{k_deg}_s0_c"] = array_rec(tck0[1])
        tcks = SI.splrep(x, y, w=w, k=k_deg, s=2.0)
        arrays[f"splrep_k{k_deg}_s2_t"] = array_rec(tcks[0])
        arrays[f"splrep_k{k_deg}_s2_c"] = array_rec(tcks[1])
        arrays[f"splrep_k{k_deg}_splev"] = array_rec(
            [SI.splev(pt, tcks, der=d, ext=e) for pt in [-0.5, 0.0, 3.3, 8.73, 9.5] for d in [0, k_deg] for e in [0, 1, 3]]
        )

    # Default weighted s (m - sqrt(2*m)) and huge s (ier=-2 polynomial)
    tck_wdef = SI.splrep(x, y, w=w)
    tck_poly = SI.splrep(x, y, s=1e6)
    tck_wide = SI.splrep(x, y, xb=-1.0, xe=10.0, s=1.0)
    tck_lsq = SI.splrep(x, y, w=w, t=np.array([2.0, 5.0]), task=-1)
    tck_lsq_empty = SI.splrep(x, y, w=w, t=np.array([]), task=-1)
    arrays["splrep_wdef_t"] = array_rec(tck_wdef[0])
    arrays["splrep_wdef_c"] = array_rec(tck_wdef[1])
    arrays["splrep_poly_t"] = array_rec(tck_poly[0])
    arrays["splrep_poly_c"] = array_rec(tck_poly[1])
    arrays["splrep_wide_t"] = array_rec(tck_wide[0])
    arrays["splrep_wide_c"] = array_rec(tck_wide[1])
    arrays["splrep_lsq_t"] = array_rec(tck_lsq[0])
    arrays["splrep_lsq_c"] = array_rec(tck_lsq[1])
    arrays["splrep_lsq_empty_t"] = array_rec(tck_lsq_empty[0])
    arrays["splrep_lsq_empty_c"] = array_rec(tck_lsq_empty[1])

    # Duplicate x in splrep with s > 0
    x_dup = np.array([0.0, 1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    y_dup = np.array([0.0, 1.0, 1.4, 2.0, 1.5, 1.0, 0.5, 0.0])
    tck_dup = SI.splrep(x_dup, y_dup, s=1.0)
    arrays["splrep_dup_t"] = array_rec(tck_dup[0])
    arrays["splrep_dup_c"] = array_rec(tck_dup[1])

    # ier=3 warning suppressed case (returns SciPy's spline without warning)
    step_i3 = 10.0 / 19.0
    x_ier3 = np.arange(20) * step_i3
    y_ier3 = np.abs(x_ier3 - 5.0) + 1e-8 * (((np.arange(20) * 5) % 3) - 1)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", RuntimeWarning)
        tck_ier3 = SI.splrep(x_ier3, y_ier3, s=1e-13)
    arrays["splrep_ier3_t"] = array_rec(tck_ier3[0])
    arrays["splrep_ier3_c"] = array_rec(tck_ier3[1])

    # splev NaN across all der and ext=0..3
    arrays["splev_nan"] = array_rec(
        [SI.splev(math.nan, tck_wdef, der=d, ext=e) for e in [0, 1, 2, 3] for d in [0, 1, 3]]
    )
    arrays["splev_endpoints"] = array_rec(
        [
            SI.splev(tck_wdef[0][3], tck_wdef, der=d)
            for d in range(4)
        ]
        + [
            SI.splev(tck_wdef[0][-4], tck_wdef, der=d)
            for d in range(4)
        ]
    )

    # 2. UnivariateSpline across k=1..5, set_smoothing_factor, integral, derivatives, derivative/antiderivative
    for k_deg in [1, 2, 3, 4, 5]:
        us = SI.UnivariateSpline(x, y, w=w, k=k_deg, s=2.0, ext=3)
        arrays[f"us_k{k_deg}_knots"] = array_rec(us.get_knots())
        arrays[f"us_k{k_deg}_coeffs"] = array_rec(us.get_coeffs())
        scalars[f"us_k{k_deg}_res"] = scalar_rec(us.get_residual())
        arrays[f"us_k{k_deg}_ders"] = array_rec(us.derivatives(3.3))
        arrays[f"us_k{k_deg}_eval"] = array_rec(
            [
                us(-1.0),
                us(3.3),
                us(10.0),
                us(-1.0, 1),
                us(-1.0, 0, 0),
                us(-1.0, 0, 1),
                us.integral(-1.0, 10.0),
                us.integral(7.0, 1.5),
                us.integral(2.0, 2.0),
                us.integral(-3.0, -1.0),
            ]
        )
        d1 = us.derivative(1)
        a1 = us.antiderivative(1)
        arrays[f"us_k{k_deg}_derived"] = array_rec(
            [
                d1(-1.0),
                d1(3.3),
                us.derivative(0)(-1.0),
                us.derivative(-1)(-1.0),
                a1(-1.0),
                a1(3.3),
                us.antiderivative(0)(-1.0),
                us.antiderivative(-1)(-1.0),
            ]
        )

    # set_smoothing_factor sequence (triggering ier=1 nest expansion, polynomial, s=0)
    us_seq = SI.UnivariateSpline(x, y, w=w)
    seq_vals = [us_seq(4.0), us_seq.get_residual(), float(len(us_seq.get_knots()))]
    us_seq.set_smoothing_factor(1e6)
    seq_vals.extend([us_seq(4.0), us_seq.get_residual(), float(len(us_seq.get_knots()))])
    us_seq.set_smoothing_factor(0.5)
    seq_vals.extend([us_seq(4.0), us_seq.get_residual(), float(len(us_seq.get_knots()))])
    us_seq.set_smoothing_factor(0.0)
    seq_vals.extend([us_seq(4.0), us_seq.get_residual(), float(len(us_seq.get_knots()))])
    arrays["us_set_s_seq"] = array_rec(seq_vals)

    # roots(): 3 roots in one interval, quadratic fallback, all-zero, single interval, derived quintic
    xr = np.arange(15) * 0.25
    us_3r = SI.UnivariateSpline(xr, (xr - 1.1) * (xr - 1.4) * (xr - 1.7), s=0.0)
    us_qr = SI.UnivariateSpline(xr, (xr - 0.6) * (xr - 2.8), s=1e-12)
    us_zr = SI.UnivariateSpline(xr, np.zeros_like(xr), s=0.0)
    x8 = np.arange(8) * 0.5
    us_sgl = SI.UnivariateSpline(x8, (x8 - 0.5) * (x8 - 1.5) * (x8 - 2.5), s=100.0)
    lsq_k5 = SI.LSQUnivariateSpline(x, y, [2.0, 5.0], k=5)
    arrays["roots_3in1"] = array_rec(us_3r.roots())
    arrays["roots_quad"] = array_rec(us_qr.roots())
    arrays["roots_zero"] = array_rec(us_zr.roots())
    arrays["roots_single"] = array_rec(us_sgl.roots())
    arrays["roots_lsq_d2"] = array_rec(lsq_k5.derivative(2).roots())

    # 3. InterpolatedUnivariateSpline & LSQUnivariateSpline (k=1..5, bbox, empty t)
    for k_deg in [1, 2, 3, 5]:
        ius = SI.InterpolatedUnivariateSpline(x, y, w=w, bbox=[-0.5, 9.5], k=k_deg, ext=1)
        arrays[f"ius_k{k_deg}_coeffs"] = array_rec(ius.get_coeffs())
        arrays[f"ius_k{k_deg}_eval"] = array_rec(
            [ius(x[0]), ius(x[10]), ius(3.3), ius(-1.0), ius.integral(0.0, 8.73)]
        )
        lsq = SI.LSQUnivariateSpline(x, y, [2.0, 5.0], w=w, bbox=[-0.5, 9.5], k=k_deg, ext=0)
        arrays[f"lsq_k{k_deg}_coeffs"] = array_rec(lsq.get_coeffs())
        scalars[f"lsq_k{k_deg}_res"] = scalar_rec(lsq.get_residual())
        arrays[f"lsq_k{k_deg}_eval"] = array_rec(
            [lsq(-1.0), lsq(3.3), lsq.integral(0.0, 8.73)] + list(lsq.derivatives(3.3))
        )

    lsq_empty = SI.LSQUnivariateSpline(x, y, [], k=3)
    arrays["lsq_empty_t_coeffs"] = array_rec(lsq_empty.get_coeffs())
    arrays["lsq_empty_t_knots"] = array_rec(lsq_empty.get_knots())

    # Exact integral check on high-degree antiderivative (k=5 -> k=7) via mpmath
    us_k5 = SI.UnivariateSpline(x, y, k=5, s=1e6)
    a2_k5 = us_k5.antiderivative(2)
    # Note: SciPy crashes on a2_k5.integral() because k=7 > 5, whereas Baryon works; check
    # mathematical identity: (a2_k5(7.0) - a2_k5(1.0)) == antiderivative(3)(7.0) - antiderivative(3)(1.0)
    a3_k5 = us_k5.antiderivative(3)
    scalars["k7_antideriv_diff"] = scalar_rec(a3_k5(7.0) - a3_k5(1.0))

    # Panic cases
    x6 = np.array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
    y6 = np.array([1.0, 2.0, 0.0, 1.0, 3.0, 2.0])
    tck6 = SI.splrep(x6, y6)
    panics = {
        "splrep_dec_x": capture_err(lambda: SI.splrep([0.0, 2.0, 1.0, 3.0, 4.0, 5.0], y6)),
        "splrep_neg_s": capture_err(lambda: SI.splrep(x6, y6, s=-1.0)),
        "splrep_bad_xb": capture_err(lambda: SI.splrep(x6, y6, xb=0.5)),
        "splrep_bad_xe": capture_err(lambda: SI.splrep(x6, y6, xe=4.5)),
        "splrep_bad_t": capture_err(
            lambda: SI.splrep(np.arange(10.0), np.sin(np.arange(10.0)), t=[0.5, 0.6])
        ),
        "splrep_task_m1_no_t": capture_err(lambda: SI.splrep(x6, y6, task=-1)),
        "splrep_bad_task": capture_err(lambda: SI.splrep(x6, y6, task=2)),
        "splrep_k6": capture_err(lambda: SI.splrep(x6, y6, k=6)),
        "splrep_m_le_k": capture_err(lambda: SI.splrep([0.0, 1.0, 2.0], [1.0, 2.0, 0.0])),
        "splrep_len_y": capture_err(lambda: SI.splrep(x6, y6[:5])),
        "splrep_len_w": capture_err(lambda: SI.splrep(x6, y6, w=[1.0] * 5)),
        "splev_der_gt_k": capture_err(lambda: SI.splev(1.0, tck6, der=4)),
        "splev_der_neg": capture_err(lambda: SI.splev(1.0, tck6, der=-1)),
        "splev_bad_ext": capture_err(lambda: SI.splev(1.0, tck6, ext=4)),
        "splev_ext2_oob": capture_err(lambda: SI.splev(7.0, tck6, ext=2)),
        "splev_small_c": capture_err(
            lambda: SI.splev(1.0, (tck6[0], tck6[1][:2], tck6[2]))
        ),
        "us_dec_x": capture_err(lambda: SI.UnivariateSpline([0.0, 2.0, 1.0, 3.0, 4.0], y6[:5])),
        "us_dup_x_s0": capture_err(
            lambda: SI.UnivariateSpline([0.0, 1.0, 1.0, 3.0, 4.0], y6[:5], s=0.0)
        ),
        "us_len_y": capture_err(lambda: SI.UnivariateSpline(x6, y6[:5])),
        "us_len_w": capture_err(lambda: SI.UnivariateSpline(x6, y6, w=[1.0] * 5)),
        "us_bad_k": capture_err(lambda: SI.UnivariateSpline(x6, y6, k=0)),
        "us_neg_s": capture_err(lambda: SI.UnivariateSpline(x6, y6, s=-0.5)),
        "us_bad_ext": capture_err(lambda: SI.UnivariateSpline(x6, y6, ext=4)),
        "us_nan_chk": capture_err(
            lambda: SI.UnivariateSpline([0.0, 1.0, 2.0, 3.0, 4.0], [1.0, math.nan, 0.0, 1.0, 2.0], check_finite=True)
        ),
        "us_m_le_k": capture_err(lambda: SI.UnivariateSpline([0.0, 1.0, 2.0], [1.0, 2.0, 0.0])),
        "ius_dup_x": capture_err(
            lambda: SI.InterpolatedUnivariateSpline([0.0, 1.0, 1.0, 3.0, 4.0], y6[:5])
        ),
        "lsq_dec_t": capture_err(lambda: SI.LSQUnivariateSpline(x6, y6, [4.0, 2.0])),
        "lsq_fpchec": capture_err(lambda: SI.LSQUnivariateSpline(x6, y6, [0.5, 0.6])),
        "us_roots_k2": capture_err(lambda: SI.UnivariateSpline(x6, y6, k=2).roots()),
        "us_ders_oob": capture_err(lambda: SI.UnivariateSpline(x6, y6).derivatives(6.0)),
        "us_der_gt_k": capture_err(lambda: SI.UnivariateSpline(x6, y6).derivative(4)),
    }

    return {
        "scipy_version": scipy.__version__,
        "scalars": scalars,
        "arrays": arrays,
        "panics": panics,
    }


def build_rect_bivariate_manifest() -> dict[str, Any]:
    """Builds `rect_bivariate.json` for `RectBivariateSpline` (roadmap 3.21.7)."""
    scalars: dict[str, Any] = {}
    arrays: dict[str, Any] = {}

    def make_grid(mx: int, my: int) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        ii = np.arange(mx, dtype=np.float64)
        jj = np.arange(my, dtype=np.float64)
        xg_1d = 0.4 * ii + 0.03 * ((ii * 7) % 5)
        yg_1d = -1.5 + 0.6 * jj + 0.02 * ((jj * 5) % 4)
        xg, yg = np.meshgrid(xg_1d, yg_1d, indexing="ij")
        zg = np.sin(xg) * np.cos(0.7 * yg) + 0.1 * xg * yg - 0.05 * yg**2
        return xg_1d, yg_1d, zg

    x8, y6, z86 = make_grid(8, 6)
    xb, xe = float(x8[0]), float(x8[-1])
    yb, ye = float(y6[0]), float(y6[-1])

    # 1. Fit & scalar eval across all 25 (kx, ky) degree pairs in 1..5 (8x6 and minimal (kx+1)x(ky+1))
    for kx in range(1, 6):
        for ky in range(1, 6):
            rbs = SI.RectBivariateSpline(x8, y6, z86, kx=kx, ky=ky, s=0.0)
            tx, ty = rbs.get_knots()
            arrays[f"grid8x6_k{kx}x{ky}_tx"] = array_rec(tx)
            arrays[f"grid8x6_k{kx}x{ky}_ty"] = array_rec(ty)
            arrays[f"grid8x6_k{kx}x{ky}_c"] = array_rec(rbs.get_coeffs())
            scalars[f"grid8x6_k{kx}x{ky}_fp"] = scalar_rec(float(rbs.get_residual()))
            scalars[f"grid8x6_k{kx}x{ky}_call"] = scalar_rec(float(rbs(1.23, 0.45)[0, 0]))
            scalars[f"grid8x6_k{kx}x{ky}_ev_s"] = scalar_rec(float(rbs.ev(1.23, 0.45)))

            xm, ym, zm = make_grid(kx + 1, ky + 1)
            rbs_min = SI.RectBivariateSpline(xm, ym, zm, kx=kx, ky=ky, s=0.0)
            txm, tym = rbs_min.get_knots()
            arrays[f"min_k{kx}x{ky}_tx"] = array_rec(txm)
            arrays[f"min_k{kx}x{ky}_ty"] = array_rec(tym)
            arrays[f"min_k{kx}x{ky}_c"] = array_rec(rbs_min.get_coeffs())
            scalars[f"min_k{kx}x{ky}_eval"] = scalar_rec(
                float(rbs_min.ev(float(xm[0]) + 0.15, float(ym[0]) + 0.25))
            )

    # 2. Explicit wider bbox
    rbs_bbox = SI.RectBivariateSpline(x8, y6, z86, bbox=[-1.0, 5.0, -3.0, 3.0], kx=3, ky=2, s=0.0)
    txb, tyb = rbs_bbox.get_knots()
    arrays["bbox_wide_tx"] = array_rec(txb)
    arrays["bbox_wide_ty"] = array_rec(tyb)
    arrays["bbox_wide_c"] = array_rec(rbs_bbox.get_coeffs())
    scalars["bbox_wide_in_oob"] = scalar_rec(float(rbs_bbox.ev(-0.5, -2.5)))
    scalars["bbox_wide_out_low"] = scalar_rec(float(rbs_bbox.ev(-2.0, -4.0)))
    scalars["bbox_wide_at_min"] = scalar_rec(float(rbs_bbox.ev(-1.0, -3.0)))
    scalars["bbox_wide_out_high"] = scalar_rec(float(rbs_bbox.ev(5.5, 4.0)))

    # 3. Evaluation modes: __call__ scalar, ev 1-D, 2-D, broadcasting, empty, node reproduction
    rbs3 = SI.RectBivariateSpline(x8, y6, z86, kx=3, ky=3, s=0.0)
    scalars["call_grid_true_s"] = scalar_rec(float(rbs3(1.1, 0.3, grid=True)[0, 0]))
    scalars["call_grid_false_s"] = scalar_rec(float(rbs3(1.1, 0.3, grid=False)))
    arrays["ev_1d_same"] = array_rec(
        rbs3.ev(np.array([0.2, 1.1, 2.5, 0.7]), np.array([-1.0, 0.0, 0.5, -0.3]))
    )
    arrays["ev_1d_bcast_x1"] = array_rec(rbs3.ev(np.array([1.1]), np.array([-1.0, 0.3, 1.2])))
    arrays["ev_1d_bcast_y1"] = array_rec(rbs3.ev(np.array([0.2, 1.1, 2.5]), np.array([0.3])))
    arrays["ev_2d_same"] = array_rec(
        rbs3.ev(np.array([[0.5, 1.0], [1.5, 2.0]]), np.array([[-0.5, 0.0], [0.5, 1.0]]))
    )
    qx = np.array([0.2, 1.1, 2.5])
    qy = np.array([-1.0, 0.3, 1.2, 1.5])
    arrays["ev_2d_outer"] = array_rec(rbs3.ev(qx[:, None], qy[None, :]))
    arrays["ev_nodes_3x3"] = array_rec(rbs3.ev(x8[:, None], y6[None, :]))

    # 4. Boundary clamping, Inf, NaN
    scalars["clamp_low_low"] = scalar_rec(float(rbs3.ev(xb - 2.0, yb - 2.0)))
    scalars["clamp_at_min"] = scalar_rec(float(rbs3.ev(xb, yb)))
    scalars["clamp_high_high"] = scalar_rec(float(rbs3.ev(xe + 2.0, ye + 2.0)))
    scalars["clamp_at_max"] = scalar_rec(float(rbs3.ev(xe, ye)))
    scalars["clamp_dx1_dy0_low"] = scalar_rec(float(rbs3.ev(xb - 2.0, 0.0, dx=1, dy=0)))
    scalars["clamp_dx1_dy0_min"] = scalar_rec(float(rbs3.ev(xb, 0.0, dx=1, dy=0)))
    scalars["clamp_dx1_dy1_high"] = scalar_rec(float(rbs3.ev(xe + 2.0, ye + 2.0, dx=1, dy=1)))
    scalars["clamp_dx1_dy1_max"] = scalar_rec(float(rbs3.ev(xe, ye, dx=1, dy=1)))
    scalars["inf_pos"] = scalar_rec(float(rbs3.ev(math.inf, 0.0)))
    scalars["inf_neg"] = scalar_rec(float(rbs3.ev(-math.inf, -math.inf)))
    scalars["nan_x"] = scalar_rec(float(rbs3.ev(math.nan, 0.0)))
    scalars["nan_y"] = scalar_rec(float(rbs3.ev(1.0, math.nan)))
    scalars["nan_dx1"] = scalar_rec(float(rbs3.ev(math.nan, 0.0, dx=1, dy=0)))
    rbs_nan = SI.RectBivariateSpline([0.0, 1.0, 2.0, 3.0], [0.0, 1.0, 2.0, 3.0], np.full((4, 4), math.nan))
    scalars["z_nan_residual"] = scalar_rec(float(rbs_nan.get_residual()))

    # 5. Derivatives across representative (kx, ky) pairs
    px1d = np.array([0.2, 1.23, 2.5])
    py1d = np.array([1.1, 0.12, -0.9])
    px2d = np.array([[0.5], [1.5]])
    py2d = np.array([[-0.5, 0.5]])
    for kx, ky in [(1, 1), (1, 3), (2, 3), (3, 3), (5, 4)]:
        rbs_d = SI.RectBivariateSpline(x8, y6, z86, kx=kx, ky=ky, s=0.0)
        for dx in range(kx):
            for dy in range(ky):
                tag = f"deriv_k{kx}x{ky}_dx{dx}_dy{dy}"
                scalars[f"{tag}_s"] = scalar_rec(float(rbs_d(1.23, 0.12, dx=dx, dy=dy)[0, 0]))
                arrays[f"{tag}_1d"] = array_rec(rbs_d.ev(px1d, py1d, dx=dx, dy=dy))
                arrays[f"{tag}_2d"] = array_rec(rbs_d.ev(px2d, py2d, dx=dx, dy=dy))

    # 6. Double integrals
    scalars["int_full"] = scalar_rec(float(rbs3.integral(xb, xe, yb, ye)))
    scalars["int_sub"] = scalar_rec(float(rbs3.integral(0.3, 2.1, -0.8, 0.7)))
    scalars["int_wider"] = scalar_rec(float(rbs3.integral(xb - 5.0, xe + 5.0, yb - 5.0, ye + 5.0)))
    scalars["int_rev_x"] = scalar_rec(float(rbs3.integral(2.1, 0.3, -0.8, 0.7)))
    scalars["int_rev_y"] = scalar_rec(float(rbs3.integral(0.3, 2.1, 0.7, -0.8)))
    scalars["int_rev_both"] = scalar_rec(float(rbs3.integral(2.1, 0.3, 0.7, -0.8)))
    scalars["int_zero_x"] = scalar_rec(float(rbs3.integral(1.0, 1.0, -0.8, 0.7)))
    scalars["int_outside"] = scalar_rec(float(rbs3.integral(xe + 1.0, xe + 3.0, yb, ye)))
    scalars["int_wide_bbox"] = scalar_rec(float(rbs_bbox.integral(-10.0, 10.0, -10.0, 10.0)))
    scalars["int_nan"] = scalar_rec(float(rbs3.integral(math.nan, 2.0, -0.8, 0.7)))
    scalars["int_zero_x_nan_y"] = scalar_rec(float(rbs3.integral(1.0, 1.0, math.nan, 0.7)))

    # 7. Exact error messages
    x4 = np.array([0.0, 1.0, 2.0, 3.0])
    z4 = np.zeros((4, 4))
    panics: dict[str, Any] = {
        "x_dup": capture_err(lambda: SI.RectBivariateSpline([0.0, 1.0, 1.0, 2.0], x4, z4)),
        "x_dec": capture_err(lambda: SI.RectBivariateSpline([0.0, 2.0, 1.0, 3.0], x4, z4)),
        "y_dup": capture_err(lambda: SI.RectBivariateSpline(x4, [0.0, 1.0, 1.0, 2.0], z4)),
        "y_dec": capture_err(lambda: SI.RectBivariateSpline(x4, [0.0, 2.0, 1.0, 3.0], z4)),
        "x_nan": capture_err(lambda: SI.RectBivariateSpline([0.0, math.nan, 2.0, 3.0], x4, z4)),
        "y_nan": capture_err(lambda: SI.RectBivariateSpline(x4, [0.0, 1.0, math.nan, 3.0], z4)),
        "z_shape_x": capture_err(lambda: SI.RectBivariateSpline(x4, x4, np.zeros((5, 4)))),
        "z_shape_y": capture_err(lambda: SI.RectBivariateSpline(x4, x4, np.zeros((4, 5)))),
        "bbox_len_2": capture_err(lambda: SI.RectBivariateSpline(x4, x4, z4, bbox=[0.0, 3.0])),
        "s_neg": capture_err(lambda: SI.RectBivariateSpline(x4, x4, z4, s=-1.0)),
        "s_nan": capture_err(lambda: SI.RectBivariateSpline(x4, x4, z4, s=math.nan)),
        "x_len_eq_kx": capture_err(
            lambda: SI.RectBivariateSpline([0.0, 1.0, 2.0], x4, np.zeros((3, 4)), kx=3, ky=3)
        ),
        "y_len_eq_ky": capture_err(
            lambda: SI.RectBivariateSpline(x4, [0.0, 1.0, 2.0], np.zeros((4, 3)), kx=3, ky=3)
        ),
        "kx_0": capture_err(lambda: SI.RectBivariateSpline(x4, x4, z4, kx=0)),
        "kx_6": capture_err(
            lambda: SI.RectBivariateSpline(np.arange(8.0), np.arange(8.0), np.zeros((8, 8)), kx=6)
        ),
        "ky_0": capture_err(lambda: SI.RectBivariateSpline(x4, x4, z4, ky=0)),
        "ky_6": capture_err(
            lambda: SI.RectBivariateSpline(np.arange(8.0), np.arange(8.0), np.zeros((8, 8)), ky=6)
        ),
        "bbox_xb_gt_x0": capture_err(
            lambda: SI.RectBivariateSpline(x4, x4, z4, bbox=[0.5, 3.0, 0.0, 3.0])
        ),
        "bbox_xe_lt_xm1": capture_err(
            lambda: SI.RectBivariateSpline(x4, x4, z4, bbox=[0.0, 2.5, 0.0, 3.0])
        ),
        "bbox_yb_gt_y0": capture_err(
            lambda: SI.RectBivariateSpline(x4, x4, z4, bbox=[0.0, 3.0, 0.5, 3.0])
        ),
        "bbox_ye_lt_ym1": capture_err(
            lambda: SI.RectBivariateSpline(x4, x4, z4, bbox=[0.0, 3.0, 0.0, 2.5])
        ),
        "call_dx_eq_kx": capture_err(lambda: rbs3(1.0, 0.0, dx=3, dy=0, grid=True)),
        "call_dy_eq_ky": capture_err(lambda: rbs3(1.0, 0.0, dx=0, dy=3, grid=True)),
        "call_dx_neg": capture_err(lambda: rbs3(1.0, 0.0, dx=-1, dy=0, grid=True)),
        "call_grid_false_dx_eq_kx": capture_err(lambda: rbs3(1.0, 0.0, dx=3, dy=0, grid=False)),
        "ev_s_dx_eq_kx": capture_err(lambda: rbs3.ev(1.0, 0.0, dx=3, dy=0)),
        "ev_1d_dy_neg": capture_err(lambda: rbs3.ev([1.0], [0.0], dx=0, dy=-1)),
        "ev_1d_mismatch": capture_err(lambda: rbs3.ev([1.0, 2.0, 3.0], [0.0, 1.0])),
        "ev_2d_mismatch": capture_err(
            lambda: rbs3.ev(np.zeros((2, 3)), np.zeros((2, 2)))
        ),
    }

    return {
        "scipy_version": scipy.__version__,
        "scalars": scalars,
        "arrays": arrays,
        "panics": panics,
    }


def build_interp1d_manifest() -> dict[str, Any]:
    """Generates IEEE-754 reference fixtures for `scipy.interpolate.interp1d` (roadmap 3.21.6)."""
    scalars: dict[str, Any] = {}
    arrays: dict[str, Any] = {}

    x = np.array([0.0, 0.5, 1.3, 2.0, 3.1, 4.0, 5.5])
    y = np.array([1.2, -0.4, 2.7, 0.9, -1.5, 3.1, 0.2])
    qx = np.array([-1.2, -0.0, 0.0, 0.25, 0.5, 0.9, 1.3, 1.65, 2.0, 2.55, 3.1, 3.55, 4.0, 4.75, 5.5, 6.8, math.nan])

    all_str_kinds = [
        "linear",
        "nearest",
        "nearest-up",
        "previous",
        "next",
        "zero",
        "slinear",
        "quadratic",
        "cubic",
    ]

    # 1. All string kinds with default bounds_error=False/fill_value=nan, scalar, tuple, extrapolate
    for kind in all_str_kinds:
        tag = kind.replace("-", "_")
        f_nan = SI.interp1d(x, y, kind=kind, bounds_error=False)
        arrays[f"kind_{tag}_nan"] = array_rec([float(f_nan(q)) for q in qx])

        f_s = SI.interp1d(x, y, kind=kind, bounds_error=False, fill_value=-9.5)
        arrays[f"kind_{tag}_fill_s"] = array_rec([float(f_s(q)) for q in qx])

        f_t = SI.interp1d(x, y, kind=kind, bounds_error=False, fill_value=(-1.25, 4.75))
        arrays[f"kind_{tag}_fill_t"] = array_rec([float(f_t(q)) for q in qx])

        f_e = SI.interp1d(x, y, kind=kind, fill_value="extrapolate")
        arrays[f"kind_{tag}_extrap"] = array_rec([float(f_e(q)) for q in qx])

    # 2. Integer spline orders 0..5 (fill_value=scalar, tuple, extrapolate)
    for k in range(6):
        f_s = SI.interp1d(x, y, kind=k, bounds_error=False, fill_value=-3.0)
        arrays[f"int_k{k}_fill_s"] = array_rec([float(f_s(q)) for q in qx])

        f_t = SI.interp1d(x, y, kind=k, bounds_error=False, fill_value=(-2.0, 5.0))
        arrays[f"int_k{k}_fill_t"] = array_rec([float(f_t(q)) for q in qx])

        f_e = SI.interp1d(x, y, kind=k, fill_value="extrapolate")
        arrays[f"int_k{k}_extrap"] = array_rec([float(f_e(q)) for q in qx])

    # Default bounds_error=True accepts in-bounds and NaN queries
    f_def = SI.interp1d(x, y)
    arrays["default_inbounds"] = array_rec([float(f_def(q)) for q in [0.0, 0.9, 2.0, 5.5, math.nan]])

    # 3. Halfway ties for nearest vs nearest-up, plus large-float midpoint overflow guard
    xh = np.array([0.0, 1.0, 2.0, 3.0, 4.0])
    yh = np.array([10.0, 20.0, 30.0, 40.0, 50.0])
    qh = np.array([0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0])
    arrays["nearest_halfway"] = array_rec([float(SI.interp1d(xh, yh, kind="nearest")(q)) for q in qh])
    arrays["nearest_up_halfway"] = array_rec(
        [float(SI.interp1d(xh, yh, kind="nearest-up")(q)) for q in qh]
    )
    arrays["nearest_large"] = array_rec(
        [
            float(SI.interp1d([1e308, 1.7e308], [1.0, 2.0], kind="nearest")(q))
            for q in [1.0e308, 1.3e308, 1.35e308, 1.4e308, 1.7e308]
        ]
    )
    arrays["nearest_up_large"] = array_rec(
        [
            float(SI.interp1d([1e308, 1.7e308], [1.0, 2.0], kind="nearest-up")(q))
            for q in [1.0e308, 1.3e308, 1.35e308, 1.4e308, 1.7e308]
        ]
    )

    # 4. Exact knots, 1-ULP nextafter neighbors, signed zero, duplicates, +/-inf
    q_edge = np.array(
        [
            float(np.nextafter(1.0, -math.inf)),
            1.0,
            float(np.nextafter(1.0, math.inf)),
            float(np.nextafter(2.0, -math.inf)),
            2.0,
            float(np.nextafter(2.0, math.inf)),
        ]
    )
    for kind in ["linear", "nearest", "nearest-up", "previous", "next"]:
        tag = kind.replace("-", "_")
        fe = SI.interp1d([0.0, 1.0, 2.0, 3.0], [10.0, 20.0, 30.0, 40.0], kind=kind)
        arrays[f"edge_ulp_{tag}"] = array_rec([float(fe(q)) for q in q_edge])

    x_dup = np.array([0.0, 1.0, 1.0, 2.0, 2.0, 3.0])
    y_dup = np.array([1.0, 2.0, 5.0, 3.0, 8.0, 4.0])
    q_dup = np.array([0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0])
    for kind in ["linear", "nearest", "nearest-up", "previous", "next"]:
        tag = kind.replace("-", "_")
        fd = SI.interp1d(x_dup, y_dup, kind=kind)
        arrays[f"dup_{tag}"] = array_rec([float(fd(q)) for q in q_dup])
        fde = SI.interp1d(x_dup, y_dup, kind=kind, fill_value="extrapolate")
        arrays[f"dup_extrap_{tag}"] = array_rec(
            [float(fde(q)) for q in [-0.5, 1.0, 2.0, 3.5]]
        )

    # Signed zero and duplicate +/-inf for previous/next
    arrays["prev_signed_zero"] = array_rec(
        [
            float(SI.interp1d([-0.0, 0.0, 1.0], [1.0, 2.0, 3.0], kind="previous")(q))
            for q in [-0.0, 0.0, float(np.nextafter(0.0, math.inf))]
        ]
    )
    arrays["next_signed_zero"] = array_rec(
        [
            float(SI.interp1d([-1.0, 0.0, 0.0], [1.0, 2.0, 3.0], kind="next")(q))
            for q in [float(np.nextafter(0.0, -math.inf)), -0.0, 0.0]
        ]
    )
    arrays["prev_dup_ninf"] = array_rec(
        [
            float(SI.interp1d([-math.inf, -math.inf, 1.0], [10.0, 20.0, 30.0], kind="previous")(q))
            for q in [-math.inf, 0.0, 1.0]
        ]
    )
    arrays["next_dup_pinf"] = array_rec(
        [
            float(SI.interp1d([0.0, math.inf, math.inf], [10.0, 20.0, 30.0], kind="next")(q))
            for q in [0.0, 1.0, math.inf]
        ]
    )

    # 5. Unsorted input, stability with duplicates and NaNs, assume_sorted=True
    xu = np.array([2.0, math.nan, 1.0, 2.0, math.nan, 0.0, 1.0, -1.0])
    yu = np.array([20.0, 91.0, 10.0, 21.0, 92.0, 0.0, 11.0, -10.0])
    f_uns = SI.interp1d(xu, yu, kind="linear", bounds_error=False)
    arrays["unsorted_nan_x"] = array_rec(f_uns.x)
    arrays["unsorted_nan_y"] = array_rec(f_uns.y)

    xu2 = np.array([3.0, 0.0, 2.0, 1.0, 4.0])
    yu2 = np.array([9.0, 0.0, 4.0, 1.0, 16.0])
    f_uns_c = SI.interp1d(xu2, yu2, kind="cubic", fill_value="extrapolate")
    arrays["unsorted_cubic"] = array_rec([float(f_uns_c(q)) for q in [-0.5, 0.5, 1.5, 2.5, 3.5, 4.5]])
    f_as = SI.interp1d(x, y, kind="quadratic", assume_sorted=True, fill_value="extrapolate")
    arrays["assume_sorted_quad"] = array_rec([float(f_as(q)) for q in qx])

    # 6. Single-point arrays (n == 1)
    q1 = np.array([0.0, 1.0, 2.0, math.nan])
    for kind in ["linear", "nearest", "nearest-up", "previous", "next", "zero"]:
        tag = kind.replace("-", "_")
        f1 = SI.interp1d([1.0], [5.0], kind=kind, bounds_error=False, fill_value=-7.0)
        arrays[f"n1_{tag}_fill"] = array_rec([float(f1(q)) for q in q1])
        f1e = SI.interp1d([1.0], [5.0], kind=kind, fill_value="extrapolate")
        arrays[f"n1_{tag}_extrap"] = array_rec([float(f1e(q)) for q in q1])
    arrays["n1_k0_nan_x"] = array_rec(
        [
            float(SI.interp1d([math.nan], [5.0], kind=0, bounds_error=False, fill_value=-7.0)(q))
            for q in [-1.0, 0.0, math.nan]
        ]
    )
    arrays["n1_k0_inf_x"] = array_rec(
        [
            float(SI.interp1d([math.inf], [5.0], kind=0, bounds_error=False, fill_value=-7.0)(q))
            for q in [-1.0, math.inf, math.nan]
        ]
    )

    # 7. NaN and Inf inside spline data
    q_ni = np.array([-1.0, 0.5, 1.5, 2.5, 4.0, math.inf, math.nan])
    arrays["zero_all_nan_x"] = array_rec(
        [
            float(SI.interp1d([math.nan, math.nan], [1.0, 2.0], kind="zero", bounds_error=False)(q))
            for q in [0.0, math.nan]
        ]
    )
    arrays["zero_one_nan_x"] = array_rec(
        [
            float(SI.interp1d([0.0, math.nan, 2.0], [1.0, 2.0, 3.0], kind="zero", bounds_error=False)(q))
            for q in [-1.0, 0.5, 1.5, 3.0, math.nan]
        ]
    )
    arrays["slinear_one_nan_x"] = array_rec(
        [
            float(
                SI.interp1d([0.0, math.nan, 2.0], [1.0, 2.0, 3.0], kind="slinear", bounds_error=False)(q)
            )
            for q in [-1.0, 0.5, 1.5, 3.0, math.nan]
        ]
    )
    arrays["zero_inf_x"] = array_rec(
        [
            float(SI.interp1d([0.0, 1.0, math.inf], [1.0, 2.0, 3.0], kind="zero", fill_value="extrapolate")(q))
            for q in [-1.0, 0.5, 1.5, math.inf]
        ]
    )
    arrays["slinear_inf_x"] = array_rec(
        [
            float(
                SI.interp1d([0.0, 1.0, math.inf], [1.0, 2.0, 3.0], kind="slinear", fill_value="extrapolate")(q)
            )
            for q in [-1.0, 0.5, 1.5, math.inf]
        ]
    )
    arrays["zero_nan_y"] = array_rec(
        [float(SI.interp1d([0.0, 1.0, 2.0, 3.0], [1.0, math.nan, 0.0, 3.0], kind="zero")(q)) for q in [0.5, 1.5, 2.5]]
    )
    arrays["slinear_nan_y"] = array_rec(
        [
            float(SI.interp1d([0.0, 1.0, 2.0, 3.0], [1.0, math.nan, 0.0, 3.0], kind="slinear")(q))
            for q in [0.5, 1.5, 2.5]
        ]
    )
    arrays["cubic_one_nan_x"] = array_rec(
        [
            float(
                SI.interp1d(
                    [0.0, math.nan, 2.0, 3.0],
                    [1.0, 2.0, 0.0, 3.0],
                    kind="cubic",
                    bounds_error=False,
                    fill_value=-9.0,
                )(q)
            )
            for q in q_ni
        ]
    )
    arrays["cubic_one_nan_y"] = array_rec(
        [
            float(
                SI.interp1d(
                    [0.0, 1.0, 2.0, 3.0],
                    [1.0, math.nan, 0.0, 3.0],
                    kind="cubic",
                    bounds_error=False,
                    fill_value=-9.0,
                )(q)
            )
            for q in q_ni
        ]
    )
    arrays["cubic_inf_x"] = array_rec(
        [
            float(
                SI.interp1d(
                    [0.0, 1.0, 2.0, math.inf],
                    [1.0, 2.0, 0.0, 3.0],
                    kind="cubic",
                    bounds_error=False,
                    fill_value=-9.0,
                )(q)
            )
            for q in q_ni
        ]
    )
    arrays["cubic_inf_y"] = array_rec(
        [
            float(
                SI.interp1d(
                    [0.0, 1.0, 2.0, 3.0],
                    [1.0, math.inf, 0.0, 3.0],
                    kind="cubic",
                    bounds_error=False,
                    fill_value=-9.0,
                )(q)
            )
            for q in q_ni
        ]
    )
    arrays["linear_inf_extrap"] = array_rec(
        [
            float(SI.interp1d([0.0, 1.0, 2.0], [1.0, 1.0, 3.0], kind="linear", fill_value="extrapolate")(q))
            for q in [-math.inf, 0.5, math.inf, math.nan]
        ]
    )
    arrays["linear_one_nan_x_np"] = array_rec(
        [
            float(SI.interp1d([0.0, 2.0, math.nan], [1.0, 3.0, 2.0], kind="linear", bounds_error=False)(q))
            for q in [-1.0, 0.5, 1.5, 3.0, math.nan]
        ]
    )

    # 8. Exact error messages
    x4 = np.array([0.0, 1.0, 2.0, 3.0])
    y4 = np.array([1.0, 2.0, 0.0, 3.0])
    panics: dict[str, Any] = {
        "len_mismatch": capture_err(lambda: SI.interp1d([0.0, 1.0], [1.0, 2.0, 3.0])),
        "len_mismatch_empty": capture_err(lambda: SI.interp1d([], [1.0])),
        "empty_linear": capture_err(lambda: SI.interp1d([], [])),
        "empty_assume_sorted": capture_err(lambda: SI.interp1d([], [], assume_sorted=True)),
        "bad_kind_str": capture_err(lambda: SI.interp1d(x4, y4, kind="bogus")),
        "bad_kind_len_mismatch": capture_err(lambda: SI.interp1d([0.0], [1.0, 2.0], kind="bogus")),
        "neg_k": capture_err(lambda: SI.interp1d(x4, y4, kind=-1)),
        "neg_k_len_mismatch": capture_err(lambda: SI.interp1d([0.0], [1.0, 2.0], kind=-1)),
        "extrap_bounds_linear": capture_err(
            lambda: SI.interp1d(x4, y4, bounds_error=True, fill_value="extrapolate")
        ),
        "extrap_bounds_prev": capture_err(
            lambda: SI.interp1d(x4, y4, kind="previous", bounds_error=True, fill_value="extrapolate")
        ),
        "extrap_bounds_next": capture_err(
            lambda: SI.interp1d(x4, y4, kind="next", bounds_error=True, fill_value="extrapolate")
        ),
        "extrap_bounds_cubic": capture_err(
            lambda: SI.interp1d(x4, y4, kind="cubic", bounds_error=True, fill_value="extrapolate")
        ),
        "bad_fill_str": capture_err(
            lambda: SI.interp1d(x4, y4, bounds_error=False, fill_value="nope")(-1.0)
        ),
        "below_msg": capture_err(lambda: SI.interp1d(x4, y4)(-0.5)),
        "above_msg": capture_err(lambda: SI.interp1d(x4, y4)(3.5)),
        "n1_slinear": capture_err(lambda: SI.interp1d([1.0], [5.0], kind="slinear")),
        "n1_k1": capture_err(lambda: SI.interp1d([1.0], [5.0], kind=1)),
        "n2_quadratic": capture_err(lambda: SI.interp1d([0.0, 1.0], [1.0, 2.0], kind="quadratic")),
        "n3_cubic": capture_err(lambda: SI.interp1d([0.0, 1.0, 2.0], [1.0, 2.0, 3.0], kind="cubic")),
        "n2_k2": capture_err(lambda: SI.interp1d([0.0, 1.0], [1.0, 2.0], kind=2)),
        "n4_k4": capture_err(lambda: SI.interp1d(x4, y4, kind=4)),
        "all_nan_x_quadratic": capture_err(
            lambda: SI.interp1d([math.nan, math.nan, math.nan], [1.0, 2.0, 3.0], kind="quadratic")
        ),
        "all_nan_x_cubic": capture_err(
            lambda: SI.interp1d([math.nan, math.nan, math.nan, math.nan], y4, kind="cubic")
        ),
        "one_nan_x_cubic_n3": capture_err(
            lambda: SI.interp1d([0.0, math.nan, 2.0], [1.0, 2.0, 3.0], kind="cubic")
        ),
        "dup_x_zero": capture_err(lambda: SI.interp1d([0.0, 1.0, 1.0, 2.0], y4, kind="zero")),
        "dup_x_slinear": capture_err(lambda: SI.interp1d([0.0, 1.0, 1.0, 2.0], y4, kind="slinear")),
        "dup_x_cubic": capture_err(lambda: SI.interp1d([0.0, 1.0, 1.0, 2.0], y4, kind="cubic")),
        "dup_x_cubic_nan_y": capture_err(
            lambda: SI.interp1d([0.0, 1.0, 1.0, 2.0], [1.0, math.nan, 0.0, 3.0], kind="cubic")
        ),
        "one_nan_x_cubic_oob": capture_err(
            lambda: SI.interp1d([0.0, math.nan, 2.0, 3.0], y4, kind="cubic")(-1.0)
        ),
    }

    return {
        "scipy_version": scipy.__version__,
        "scalars": scalars,
        "arrays": arrays,
        "panics": panics,
    }


def main() -> None:
    """Generates all JSON manifests in `crates/driver/tests/oracle/fixtures/interpolate/`."""
    write_json("array_interp.json", build_array_interp_manifest())
    write_json("cubic_ppoly.json", build_cubic_ppoly_manifest())
    write_json("bsplines.json", build_bsplines_manifest())
    write_json("fitpack.json", build_fitpack_manifest())
    write_json("rect_bivariate.json", build_rect_bivariate_manifest())
    write_json("interp1d.json", build_interp1d_manifest())


if __name__ == "__main__":
    main()
