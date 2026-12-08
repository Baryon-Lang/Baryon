"""Deterministic fixture generator for the `integrate` oracle differential suite.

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
import scipy.integrate as I

HERE = Path(__file__).resolve().parent
mp.mp.dps = 50


def f64_hex(value: float) -> str:
    """Returns the 16-char lowercase little-endian IEEE-754 hex of `value`."""
    return struct.pack("<d", float(value)).hex()


def arr_hex(arr: np.ndarray) -> str:
    """Returns little-endian IEEE-754 lowercase hex bytes for a float64 array."""
    return np.ascontiguousarray(arr, dtype="<f8").tobytes().hex()


def write_json(name: str, payload: dict[str, Any]) -> None:
    """Writes `payload` deterministically as sorted, indented UTF-8 JSON."""
    path = HERE / name
    text = json.dumps(payload, indent=2, sort_keys=True, allow_nan=False) + "\n"
    path.write_text(text, encoding="utf-8")


def capture_quad(fn: Callable[[], tuple[float, float]]) -> dict[str, Any]:
    """Runs a SciPy `quad` call, capturing value, error, warning, or exception."""
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        try:
            value, error = fn()
        except Exception as exc:
            return {
                "kind": "exception",
                "exc_type": type(exc).__name__,
                "message": str(exc),
            }
    integ_warnings = [
        str(w.message)
        for w in caught
        if issubclass(w.category, I.IntegrationWarning)
    ]
    if integ_warnings:
        return {
            "kind": "warning",
            "message": integ_warnings[0],
            "value": float(value),
            "value_hex": f64_hex(value),
            "error": float(error),
            "error_hex": f64_hex(error),
        }
    return {
        "kind": "ok",
        "value": float(value),
        "value_hex": f64_hex(value),
        "error": float(error),
        "error_hex": f64_hex(error),
    }


def build_quad_manifest() -> dict[str, Any]:
    """Builds `quad.json`: finite QAGS, QAGP `points=`, QAGI infinite, errors, panics."""
    inf = math.inf

    def gauss_cos(x: float) -> float:
        return math.exp(-x * x) * math.cos(5.0 * x)

    def sharp_lorentz(x: float) -> float:
        return 1.0 / (1e-4 + (x - 0.37) ** 2)

    def alg_ends(x: float) -> float:
        return (x - 1.0) ** (-0.7) * (3.0 - x) ** (-0.4)

    def log_interior(x: float) -> float:
        return math.log(abs(x - 0.4))

    def jump_discont(x: float) -> float:
        return 1.0 if x < 0.3 else -2.0

    def multi_kinks(x: float) -> float:
        return abs(x - 0.2) + (2.0 if x > 0.7 else 0.0)

    def sq(x: float) -> float:
        return x * x

    def exp_sin(x: float) -> float:
        return math.exp(-x) * math.sin(3.0 * x)

    def runge(x: float) -> float:
        return 1.0 / (1.0 + 25.0 * x * x)

    def multi_args(x: float, scale: float, n: int, flip: bool) -> float:
        val = scale * math.exp(-0.5 * x) * math.cos(float(n) * x)
        return -val if flip else val

    def shifted_gauss(x: float) -> float:
        d = x - 4.0
        return math.exp(-d * d)

    def heavy_tail(x: float) -> float:
        return 1.0 / (1.0 + x * x * x * x)

    def exp2(x: float) -> float:
        return math.exp(-2.0 * x)

    def lorentz(x: float) -> float:
        return 1.0 / (1.0 + x * x)

    def inv_root_tail(x: float) -> float:
        return 1.0 / ((1.0 + x) * math.sqrt(x))

    def shifted_lorentz(x: float) -> float:
        d = x - 1.0
        return 1.0 / (1.0 + d * d)

    def pole(x: float) -> float:
        return 1.0 / (1.000000000000001 - x)

    def eighth(x: float) -> float:
        return 1.0 / (math.sqrt(math.sqrt(math.sqrt(x))) ** 7)

    def steep(x: float) -> float:
        return 1.0 / (x * math.sqrt(x))

    def inv_1px(x: float) -> float:
        return 1.0 / (1.0 + x)

    # Exact mpmath values at 50 digits.
    mp_smooth = mp.quad(lambda x: mp.exp(-x * x) * mp.cos(5 * x), [0, 3])
    mp_sharp = mp.quad(lambda x: 1 / (mp.mpf("1e-4") + (x - mp.mpf("0.37")) ** 2), [-1, mp.mpf("0.37"), 2])
    mp_alg_ends = mp.power(2, mp.mpf("-0.1")) * mp.beta(mp.mpf("0.3"), mp.mpf("0.6"))
    mp_log_int = mp.mpf("0.4") * mp.log(mp.mpf("0.4")) - mp.mpf("0.4") + mp.mpf("0.6") * mp.log(mp.mpf("0.6")) - mp.mpf("0.6")
    mp_jump = mp.mpf("-1.1")
    mp_kinks = mp.mpf("0.94")
    mp_exp_sin = mp.quad(lambda x: mp.exp(-x) * mp.sin(3 * x), [0, 4])
    mp_runge = 2 * mp.atan(5) / 5
    mp_multi_args = -mp.mpf("2.5") * mp.quad(lambda x: mp.exp(-mp.mpf("0.5") * x) * mp.cos(4 * x), [0, 2])
    mp_sqrt_pi = mp.sqrt(mp.pi)
    mp_heavy = mp.pi / mp.sqrt(2)
    mp_right_exp = mp.mpf("0.5") * mp.exp(-3)
    mp_right_lor = mp.pi / 2 + mp.atan(2)
    mp_left_exp = mp.exp(-2)

    cases: list[tuple[str, Callable[[], tuple[float, float]], Any]] = [
        ("smooth_gauss_cos", lambda: I.quad(gauss_cos, 0.0, 3.0), mp_smooth),
        ("reversed_smooth", lambda: I.quad(gauss_cos, 3.0, 0.0), -mp_smooth),
        ("sharp_lorentz", lambda: I.quad(sharp_lorentz, -1.0, 2.0), mp_sharp),
        ("zero_width_finite", lambda: I.quad(gauss_cos, 2.5, 2.5), mp.mpf(0)),
        ("zero_width_pos_inf", lambda: I.quad(lorentz, inf, inf), mp.mpf(0)),
        ("zero_width_neg_inf", lambda: I.quad(lorentz, -inf, -inf), mp.mpf(0)),
        ("zero_width_bad_lim0", lambda: I.quad(sq, 1.0, 1.0, limit=0), mp.mpf(0)),
        ("zero_width_bad_pts", lambda: I.quad(sq, 1.0, 1.0, points=[5.0]), mp.mpf(0)),
        ("alg_sing_ends", lambda: I.quad(alg_ends, 1.0, 3.0), mp_alg_ends),
        ("log_interior_no_pts", lambda: I.quad(log_interior, 0.0, 1.0), mp_log_int),
        ("log_interior_pts", lambda: I.quad(log_interior, 0.0, 1.0, points=[0.4]), mp_log_int),
        ("jump_discont_pts", lambda: I.quad(jump_discont, 0.0, 1.0, points=[0.3]), mp_jump),
        (
            "multi_kinks_pts",
            lambda: I.quad(multi_kinks, 0.0, 1.0, points=[0.7, 0.2, 0.7, -1.0, 0.0, 1.0, 5.0]),
            mp_kinks,
        ),
        ("multi_kinks_rev", lambda: I.quad(multi_kinks, 1.0, 0.0, points=[0.2, 0.7]), -mp_kinks),
        ("points_empty_lim1", lambda: I.quad(sq, 0.0, 3.0, points=[], limit=1), mp.mpf(9)),
        ("points_oob_lim50", lambda: I.quad(sq, 0.0, 3.0, points=[1.0, 5.0], limit=50), mp.mpf(9)),
        ("tol_tight", lambda: I.quad(exp_sin, 0.0, 4.0, epsabs=0.0, epsrel=1e-13), mp_exp_sin),
        ("tol_abs_only", lambda: I.quad(exp_sin, 0.0, 4.0, epsabs=1e-12, epsrel=0.0), mp_exp_sin),
        ("tol_neg_epsabs", lambda: I.quad(sq, 0.0, 3.0, epsabs=-1.0, epsrel=1e-8), mp.mpf(9)),
        ("tol_loose", lambda: I.quad(runge, -1.0, 1.0, epsabs=1e-2, epsrel=1e-2), mp_runge),
        ("args_multi", lambda: I.quad(multi_args, 0.0, 2.0, args=(2.5, 4, True)), mp_multi_args),
        ("inf_shifted_gauss", lambda: I.quad(shifted_gauss, -inf, inf), mp_sqrt_pi),
        ("inf_heavy_tail", lambda: I.quad(heavy_tail, -inf, inf), mp_heavy),
        ("inf_shifted_rev", lambda: I.quad(shifted_gauss, inf, -inf), -mp_sqrt_pi),
        ("right_pos_exp", lambda: I.quad(exp2, 1.5, inf), mp_right_exp),
        ("right_neg_lorentz", lambda: I.quad(lorentz, -2.0, inf), mp_right_lor),
        ("right_sing_root", lambda: I.quad(inv_root_tail, 0.0, inf), mp.pi),
        ("right_rev", lambda: I.quad(lorentz, inf, -2.0), -mp_right_lor),
        ("left_neg_exp", lambda: I.quad(math.exp, -inf, -2.0), mp_left_exp),
        ("left_pos_lorentz", lambda: I.quad(shifted_lorentz, -inf, 3.0), mp_right_lor),
        ("left_rev", lambda: I.quad(shifted_lorentz, 3.0, -inf), -mp_right_lor),
        # IntegrationError (SciPy warning) cases
        ("err_dup_pts_lim2", lambda: I.quad(sq, 0.0, 3.0, points=[1.0, 1.0], limit=2), None),
        ("err_limit1_osc", lambda: I.quad(lambda x: math.cos(20.0 * x), 0.0, 3.0, limit=1), None),
        ("err_limit5_jump", lambda: I.quad(lambda x: 1.0 if x < 0.37 else 0.0, 0.0, 1.0, limit=5), None),
        ("err_roundoff", lambda: I.quad(sq, 0.0, 1.0, epsabs=1e-300, epsrel=1e-14), None),
        ("err_bad_behavior", lambda: I.quad(pole, 0.0, 1.0), None),
        ("err_no_conv", lambda: I.quad(eighth, 0.0, 1.0, epsabs=1e-300, epsrel=3e-15), None),
        ("err_divergent", lambda: I.quad(steep, 0.0, 1.0), None),
        ("err_inf_div", lambda: I.quad(inv_1px, 0.0, inf), None),
        ("err_inf_osc", lambda: I.quad(math.cos, 0.0, inf), None),
        ("err_inf_lim2", lambda: I.quad(lambda x: math.exp(-x * x), -inf, inf, limit=2), None),
        # Invalid argument panics (SciPy ValueError)
        ("panic_limit0", lambda: I.quad(sq, 0.0, 3.0, limit=0), None),
        ("panic_limit_neg", lambda: I.quad(sq, 0.0, 3.0, limit=-1), None),
        ("panic_tight_eps", lambda: I.quad(sq, 0.0, 3.0, epsabs=0.0, epsrel=1e-15), None),
        ("panic_pts_eq_lim", lambda: I.quad(sq, 0.0, 3.0, points=[1.0, 2.0], limit=2), None),
        ("panic_pts_oob_lim1", lambda: I.quad(sq, 0.0, 3.0, points=[1.0, 5.0], limit=1), None),
        ("panic_pts_inf", lambda: I.quad(sq, 0.0, inf, points=[1.0]), None),
    ]

    out: dict[str, Any] = {}
    for cid, fn, exact in cases:
        entry = capture_quad(fn)
        if exact is not None:
            ex_f = float(exact)
            entry["mpmath"] = ex_f
            entry["mpmath_hex"] = f64_hex(ex_f)
        out[cid] = entry
    return {"cases": out}


def build_quad_weights_manifest() -> dict[str, Any]:
    """Builds `quad_weights.json`: QAWO, QAWF, QAWC, QAWS across all weights and edge inputs."""
    inf = math.inf

    def f_exp_poly(x: float) -> float:
        return math.exp(-0.3 * x) * (1.0 + 0.5 * x)

    def lorentz(x: float) -> float:
        return 1.0 / (1.0 + x * x)

    def exp_shift(x: float) -> float:
        return math.exp(0.5 * x)

    def one(x: float) -> float:
        return 1.0

    def sq(x: float) -> float:
        return x * x

    def peak(x: float) -> float:
        d = x - 0.3
        return 1.0 / (1.0 + 100.0 * d * d)

    def inv_1px(x: float) -> float:
        return 1.0 / (1.0 + x)

    def tail4(x: float, k: float) -> float:
        return 1.0 / (k + x * x * x * x)

    def mp_f_exp_poly(x: Any) -> Any:
        return mp.exp(mp.mpf("-0.3") * x) * (1 + mp.mpf("0.5") * x)

    def mp_alg(a: float, b: float, alpha: float, beta: float, kind: str) -> Any:
        ma, mb = mp.mpf(repr(a)), mp.mpf(repr(b))
        mal, mbe = mp.mpf(repr(alpha)), mp.mpf(repr(beta))
        half = mp.mpf("0.5")
        scale = (mb - ma) ** (mal + mbe + 1)

        def left(u: Any) -> Any:
            t = half * (u ** 20)
            x = ma + (mb - ma) * t
            dt_du = 10 * (u ** 19)
            val = mp_f_exp_poly(x) * scale * (t ** mal) * ((1 - t) ** mbe) * dt_du
            if kind in ("alg-loga", "alg-log"):
                val *= mp.log((mb - ma) * t)
            if kind in ("alg-logb", "alg-log"):
                val *= mp.log((mb - ma) * (1 - t))
            return val

        def right(u: Any) -> Any:
            s = half * (u ** 20)
            t = 1 - s
            x = ma + (mb - ma) * t
            ds_du = 10 * (u ** 19)
            val = mp_f_exp_poly(x) * scale * (t ** mal) * (s ** mbe) * ds_du
            if kind in ("alg-loga", "alg-log"):
                val *= mp.log((mb - ma) * t)
            if kind in ("alg-logb", "alg-log"):
                val *= mp.log((mb - ma) * s)
            return val

        return mp.quad(left, [0, 1]) + mp.quad(right, [0, 1])

    cases: list[tuple[str, Callable[[], tuple[float, float]], Any]] = [
        # Finite cos / sin (dqk15w regime, medium, negative wvar, reversed, wvar=0, high freq)
        (
            "cos_tiny_wvar",
            lambda: I.quad(f_exp_poly, 0.0, 2.0, weight="cos", wvar=1e-4),
            mp.quad(lambda x: mp_f_exp_poly(x) * mp.cos(mp.mpf("1e-4") * x), [0, 2]),
        ),
        (
            "sin_tiny_wvar",
            lambda: I.quad(f_exp_poly, 0.0, 2.0, weight="sin", wvar=1e-4),
            mp.quad(lambda x: mp_f_exp_poly(x) * mp.sin(mp.mpf("1e-4") * x), [0, 2]),
        ),
        (
            "cos_neg_wvar",
            lambda: I.quad(f_exp_poly, -1.0, 3.0, weight="cos", wvar=-5.5),
            mp.quad(lambda x: mp_f_exp_poly(x) * mp.cos(mp.mpf("-5.5") * x), [-1, 3]),
        ),
        (
            "sin_neg_wvar",
            lambda: I.quad(f_exp_poly, -1.0, 3.0, weight="sin", wvar=-5.5),
            mp.quad(lambda x: mp_f_exp_poly(x) * mp.sin(mp.mpf("-5.5") * x), [-1, 3]),
        ),
        (
            "cos_rev_neg_wvar",
            lambda: I.quad(f_exp_poly, 3.0, -1.0, weight="cos", wvar=-5.5),
            -mp.quad(lambda x: mp_f_exp_poly(x) * mp.cos(mp.mpf("-5.5") * x), [-1, 3]),
        ),
        (
            "sin_rev_neg_wvar",
            lambda: I.quad(f_exp_poly, 3.0, -1.0, weight="sin", wvar=-5.5),
            -mp.quad(lambda x: mp_f_exp_poly(x) * mp.sin(mp.mpf("-5.5") * x), [-1, 3]),
        ),
        (
            "cos_high_freq",
            lambda: I.quad(lorentz, 0.0, 4.0, weight="cos", wvar=250.0),
            mp.quad(lambda x: mp.cos(250 * x) / (1 + x * x), mp.linspace(0, 4, 65)),
        ),
        (
            "sin_high_freq",
            lambda: I.quad(lorentz, 0.0, 4.0, weight="sin", wvar=250.0),
            mp.quad(lambda x: mp.sin(250 * x) / (1 + x * x), mp.linspace(0, 4, 65)),
        ),
        (
            "cos_fin_zero_wvar",
            lambda: I.quad(sq, 0.0, 2.0, weight="cos", wvar=0.0),
            mp.mpf(8) / 3,
        ),
        ("sin_fin_zero_wvar", lambda: I.quad(sq, 0.0, 2.0, weight="sin", wvar=0.0), mp.mpf(0)),
        ("eq_cos", lambda: I.quad(sq, 2.0, 2.0, weight="cos", wvar=3.0), mp.mpf(0)),
        ("eq_sin", lambda: I.quad(sq, 2.0, 2.0, weight="sin", wvar=3.0), mp.mpf(0)),
        ("eq_cauchy", lambda: I.quad(sq, 2.0, 2.0, weight="cauchy", wvar=1.0), mp.mpf(0)),
        ("eq_alg", lambda: I.quad(sq, 2.0, 2.0, weight="alg", wvar=(-0.5, 0.5)), mp.mpf(0)),
        (
            "cos_maxp1_1_vs_50",
            lambda: I.quad(peak, 0.0, 5.0, weight="cos", wvar=50.0, maxp1=50),
            mp.quad(
                lambda x: mp.cos(50 * x) / (1 + 100 * (x - mp.mpf("0.3")) ** 2),
                mp.linspace(0, 5, 33),
            ),
        ),
        # Infinite cos / sin (QAWF)
        (
            "qawf_cos_pos_inf",
            lambda: I.quad(lorentz, 1.5, inf, weight="cos", wvar=2.5),
            mp.quadosc(lambda x: mp.cos(mp.mpf("2.5") * x) / (1 + x * x), [mp.mpf("1.5"), mp.inf], omega=mp.mpf("2.5")),
        ),
        (
            "qawf_sin_pos_inf_neg_wvar",
            lambda: I.quad(lorentz, 1.5, inf, weight="sin", wvar=-2.5),
            mp.quadosc(lambda x: mp.sin(mp.mpf("-2.5") * x) / (1 + x * x), [mp.mpf("1.5"), mp.inf], omega=mp.mpf("2.5")),
        ),
        (
            "qawf_cos_neg_inf_neg_wvar",
            lambda: I.quad(lorentz, -inf, -1.0, weight="cos", wvar=-2.5),
            mp.quadosc(lambda x: mp.cos(mp.mpf("-2.5") * x) / (1 + x * x), [-mp.inf, -1], omega=mp.mpf("2.5")),
        ),
        (
            "qawf_sin_neg_inf_neg_wvar",
            lambda: I.quad(lorentz, -inf, -1.0, weight="sin", wvar=-2.5),
            mp.quadosc(lambda x: mp.sin(mp.mpf("-2.5") * x) / (1 + x * x), [-mp.inf, -1], omega=mp.mpf("2.5")),
        ),
        (
            "qawf_cos_neg_inf_pos_b",
            lambda: I.quad(lorentz, -inf, 1.5, weight="cos", wvar=3.0),
            mp.quadosc(lambda x: mp.cos(3 * x) / (1 + x * x), [-mp.inf, mp.mpf("1.5")], omega=3),
        ),
        (
            "qawf_sin_neg_a_pos_inf",
            lambda: I.quad(lorentz, -1.0, inf, weight="sin", wvar=3.0),
            mp.quadosc(lambda x: mp.sin(3 * x) / (1 + x * x), [-1, mp.inf], omega=3),
        ),
        (
            "qawf_cos_rev_pos_inf",
            lambda: I.quad(lorentz, inf, 1.5, weight="cos", wvar=2.5),
            -mp.quadosc(lambda x: mp.cos(mp.mpf("2.5") * x) / (1 + x * x), [mp.mpf("1.5"), mp.inf], omega=mp.mpf("2.5")),
        ),
        (
            "qawf_sin_rev_neg_inf",
            lambda: I.quad(lorentz, -1.0, -inf, weight="sin", wvar=1.5),
            -mp.quadosc(lambda x: mp.sin(mp.mpf("1.5") * x) / (1 + x * x), [-mp.inf, -1], omega=mp.mpf("1.5")),
        ),
        (
            "qawf_sin_zero_wvar_pos",
            lambda: I.quad(lorentz, 1.5, inf, weight="sin", wvar=0.0),
            mp.mpf(0),
        ),
        (
            "qawf_sin_zero_wvar_neg",
            lambda: I.quad(lorentz, -inf, -1.0, weight="sin", wvar=0.0),
            mp.mpf(0),
        ),
        # Card 76: Baryon runs QAGI from the finite bound (matching unweighted SciPy with epsrel=0).
        (
            "qawf_cos_zero_wvar_card76_pos",
            lambda: I.quad(lorentz, 2.0, inf, epsrel=0.0, epsabs=1.49e-8),
            mp.pi / 2 - mp.atan(2),
        ),
        (
            "qawf_cos_zero_wvar_card76_neg",
            lambda: I.quad(lorentz, -inf, -1.5, epsrel=0.0, epsabs=1.49e-8),
            mp.pi / 2 - mp.atan(mp.mpf("1.5")),
        ),
        (
            "qawf_slow_inv_1px",
            lambda: I.quad(inv_1px, 0.0, inf, weight="cos", wvar=2.0),
            mp.quadosc(lambda x: mp.cos(2 * x) / (1 + x), [0, mp.inf], omega=2),
        ),
        # Cauchy (QAWC)
        (
            "cauchy_asym",
            lambda: I.quad(exp_shift, 0.0, 3.0, weight="cauchy", wvar=1.2),
            mp.quad(
                lambda x: (mp.exp(mp.mpf("0.5") * x) - mp.exp(mp.mpf("0.6"))) / (x - mp.mpf("1.2")),
                [0, 3],
            )
            + mp.exp(mp.mpf("0.6")) * mp.log(mp.mpf("1.8") / mp.mpf("1.2")),
        ),
        ("cauchy_sym_default", lambda: I.quad(one, 0.0, 2.0, weight="cauchy", wvar=1.0), mp.mpf(0)),
        (
            "cauchy_lorentz",
            lambda: I.quad(lorentz, -2.0, 4.0, weight="cauchy", wvar=0.5),
            mp.quad(
                lambda x: (1 / (1 + x * x) - 1 / mp.mpf("1.25")) / (x - mp.mpf("0.5")),
                [-2, 4],
            )
            + mp.log(mp.mpf("3.5") / mp.mpf("2.5")) / mp.mpf("1.25"),
        ),
        (
            "cauchy_near_end",
            lambda: I.quad(one, 0.0, 1.0, weight="cauchy", wvar=1e-6),
            mp.log((1 - mp.mpf("1e-6")) / mp.mpf("1e-6")),
        ),
        (
            "cauchy_outside_left",
            lambda: I.quad(sq, 0.0, 2.0, weight="cauchy", wvar=-1.0),
            mp.quad(lambda x: x * x / (x + 1), [0, 2]),
        ),
        (
            "cauchy_outside_right",
            lambda: I.quad(sq, 0.0, 2.0, weight="cauchy", wvar=5.0),
            mp.quad(lambda x: x * x / (x - 5), [0, 2]),
        ),
        (
            "cauchy_rev_inside",
            lambda: I.quad(exp_shift, 3.0, 0.0, weight="cauchy", wvar=1.2),
            -(
                mp.quad(
                    lambda x: (mp.exp(mp.mpf("0.5") * x) - mp.exp(mp.mpf("0.6")))
                    / (x - mp.mpf("1.2")),
                    [0, 3],
                )
                + mp.exp(mp.mpf("0.6")) * mp.log(mp.mpf("1.8") / mp.mpf("1.2"))
            ),
        ),
        ("cauchy_maxp1_0", lambda: I.quad(sq, 0.0, 2.0, weight="cauchy", wvar=1.0, maxp1=0), mp.mpf(4)),
        # Algebraic weights (QAWS) across all 4 variants and edge exponents
        (
            "alg_neg9_neg9",
            lambda: I.quad(f_exp_poly, 0.5, 2.5, weight="alg", wvar=(-0.9, -0.9)),
            mp_alg(0.5, 2.5, -0.9, -0.9, "alg"),
        ),
        (
            "alg_neg75_pos25",
            lambda: I.quad(f_exp_poly, -1.5, 2.5, weight="alg", wvar=(-0.75, 0.25)),
            mp_alg(-1.5, 2.5, -0.75, 0.25, "alg"),
        ),
        (
            "alg_loga_0_neg5",
            lambda: I.quad(f_exp_poly, 0.5, 2.5, weight="alg-loga", wvar=(0.0, -0.5)),
            mp_alg(0.5, 2.5, 0.0, -0.5, "alg-loga"),
        ),
        (
            "alg_logb_neg5_0",
            lambda: I.quad(f_exp_poly, 0.5, 2.5, weight="alg-logb", wvar=(-0.5, 0.0)),
            mp_alg(0.5, 2.5, -0.5, 0.0, "alg-logb"),
        ),
        (
            "alg_log_0_0",
            lambda: I.quad(f_exp_poly, 0.5, 2.5, weight="alg-log", wvar=(0.0, 0.0)),
            mp_alg(0.5, 2.5, 0.0, 0.0, "alg-log"),
        ),
        (
            "alg_log_neg8_pos3",
            lambda: I.quad(f_exp_poly, 0.5, 2.5, weight="alg-log", wvar=(-0.8, 0.3)),
            mp_alg(0.5, 2.5, -0.8, 0.3, "alg-log"),
        ),
        (
            "alg_rev_asym",
            lambda: I.quad(f_exp_poly, 2.5, 0.5, weight="alg", wvar=(-0.7, 0.2)),
            -mp_alg(0.5, 2.5, -0.7, 0.2, "alg"),
        ),
        (
            "alg_loga_rev",
            lambda: I.quad(f_exp_poly, 2.5, 0.5, weight="alg-loga", wvar=(-0.7, 0.2)),
            -mp_alg(0.5, 2.5, -0.7, 0.2, "alg-loga"),
        ),
        (
            "alg_logb_rev",
            lambda: I.quad(f_exp_poly, 2.5, 0.5, weight="alg-logb", wvar=(-0.7, 0.2)),
            -mp_alg(0.5, 2.5, -0.7, 0.2, "alg-logb"),
        ),
        (
            "alg_log_rev",
            lambda: I.quad(f_exp_poly, 2.5, 0.5, weight="alg-log", wvar=(-0.7, 0.2)),
            -mp_alg(0.5, 2.5, -0.7, 0.2, "alg-log"),
        ),
        (
            "alg_args",
            lambda: I.quad(tail4, 0.0, 2.0, args=(1.5,), weight="alg", wvar=(-0.5, -0.5)),
            mp.quad(lambda t: 1 / ((mp.mpf("1.5") + (2 * t) ** 4) * mp.sqrt(t * (1 - t))), [0, 1]),
        ),
        (
            "alg_maxp1_0",
            lambda: I.quad(sq, 0.0, 2.0, weight="alg", wvar=(0.5, 0.5), maxp1=0),
            mp.quad(lambda x: x * x * mp.sqrt(x * (2 - x)), [0, 2]),
        ),
        # IntegrationError (SciPy warning) cases
        ("err_qawo_lim1", lambda: I.quad(lorentz, 0.0, 5.0, weight="cos", wvar=5.0, limit=1), None),
        ("err_qawf_limlst", lambda: I.quad(lorentz, 0.5, inf, weight="cos", wvar=15.0, limlst=3), None),
        ("err_qawf_cycle", lambda: I.quad(lambda x: tail4(x, 1.9), -inf, 0.9, weight="sin", wvar=30.0, limit=3), None),
        ("err_qawf_slow_eps14", lambda: I.quad(inv_1px, 0.0, inf, weight="cos", wvar=2.0, epsabs=1e-14), None),
        ("err_qawc_lim1", lambda: I.quad(lorentz, 0.0, 3.0, weight="cauchy", wvar=1.2, limit=1), None),
        ("err_qawc_sym_zero", lambda: I.quad(one, 0.0, 2.0, weight="cauchy", wvar=1.0, epsabs=0.0, epsrel=1e-8), None),
        ("err_qaws_lim2", lambda: I.quad(lambda x: math.cos(30.0 * x), 0.0, 2.0, weight="alg", wvar=(-0.5, -0.5), limit=2), None),
        ("err_alg_epsneg", lambda: I.quad(sq, 0.0, 1.0, weight="alg", wvar=(0.5, 0.5), epsabs=-1.0, epsrel=1e-30), None),
        # Invalid panics (SciPy ValueError)
        ("panic_cos_full_inf", lambda: I.quad(lorentz, -inf, inf, weight="cos", wvar=2.0), None),
        ("panic_cauchy_inf", lambda: I.quad(lorentz, 0.0, inf, weight="cauchy", wvar=2.0), None),
        ("panic_cauchy_at_a", lambda: I.quad(sq, 0.0, 2.0, weight="cauchy", wvar=0.0), None),
        ("panic_cauchy_at_b", lambda: I.quad(sq, 0.0, 2.0, weight="cauchy", wvar=2.0), None),
        ("panic_alg_lt_neg1", lambda: I.quad(sq, 0.0, 2.0, weight="alg", wvar=(-1.5, 0.0)), None),
        ("panic_alg_eq_neg1", lambda: I.quad(sq, 0.0, 2.0, weight="alg", wvar=(0.0, -1.0)), None),
        ("panic_qawf_epsabs0", lambda: I.quad(lorentz, 0.0, inf, weight="sin", wvar=2.0, epsabs=0.0), None),
        ("panic_cos_tight", lambda: I.quad(sq, 0.0, 2.0, weight="cos", wvar=2.0, epsabs=0.0, epsrel=1e-30), None),
        ("panic_cos_maxp1_0", lambda: I.quad(sq, 0.0, 2.0, weight="cos", wvar=2.0, maxp1=0), None),
        ("panic_sin_limlst_2", lambda: I.quad(lorentz, 0.0, inf, weight="sin", wvar=2.0, limlst=2), None),
        ("panic_alg_limit_1", lambda: I.quad(sq, 0.0, 2.0, weight="alg-log", wvar=(0.5, 0.5), limit=1), None),
        # Known bug probes (1.9.800, 1.9.801)
        ("panic_cos_limit_0", lambda: I.quad(sq, 0.0, 2.0, weight="cos", wvar=2.0, limit=0), None),
        ("panic_sin_inf_limit_0", lambda: I.quad(lorentz, 0.0, inf, weight="sin", wvar=2.0, limit=0), None),
        ("panic_cauchy_limit_0_fast", lambda: I.quad(sq, 0.0, 2.0, weight="cauchy", wvar=1.0, limit=0), None),
        ("panic_cauchy_limit_0_sub", lambda: I.quad(peak, 0.0, 2.0, weight="cauchy", wvar=1.0, limit=0), None),
    ]

    out: dict[str, Any] = {}
    for cid, fn, exact in cases:
        entry = capture_quad(fn)
        if exact is not None:
            ex_f = float(exact)
            entry["mpmath"] = ex_f
            entry["mpmath_hex"] = f64_hex(ex_f)
        out[cid] = entry
    return {"cases": out}


def build_fixed_manifest() -> dict[str, Any]:
    """Builds `fixed.json`: `trapezoid`, `simpson`, `cumulative_trapezoid`, `romb`."""
    scalar_cases: dict[str, Any] = {}
    array_cases: dict[str, Any] = {}

    # Short arrays n = 0, 1, 2, 3, 4, 5, 6, 7 across uniform, negative dx, zero dx, non-uniform, reversed, duplicate x
    for n in [0, 1, 2, 3, 4, 5, 6, 7]:
        y = np.array([(i + 1) ** 2 - 0.5 * i for i in range(n)], dtype=np.float64)
        x_nonunif = np.array([0.05 * i * i + 0.3 * i for i in range(n)], dtype=np.float64)
        x_rev = np.array([float(n) - 0.1 * i * i - 0.4 * i for i in range(n)], dtype=np.float64)

        for tag, val in [
            (f"trapz_unif_{n}", float(I.trapezoid(y, dx=0.25))),
            (f"trapz_neg_dx_{n}", float(I.trapezoid(y, dx=-0.5))),
            (f"trapz_zero_dx_{n}", float(I.trapezoid(y, dx=0.0))),
            (f"trapz_nonunif_{n}", float(I.trapezoid(y, x=x_nonunif))),
            (f"trapz_rev_{n}", float(I.trapezoid(y, x=x_rev))),
        ]:
            scalar_cases[tag] = {"value": val, "hex": f64_hex(val)}

        if n > 0:
            for tag, val in [
                (f"simpson_unif_{n}", float(I.simpson(y, dx=0.25))),
                (f"simpson_neg_dx_{n}", float(I.simpson(y, dx=-0.5))),
                (f"simpson_zero_dx_{n}", float(I.simpson(y, dx=0.0))),
                (f"simpson_nonunif_{n}", float(I.simpson(y, x=x_nonunif))),
                (f"simpson_rev_{n}", float(I.simpson(y, x=x_rev))),
            ]:
                scalar_cases[tag] = {"value": val, "hex": f64_hex(val)}

            for tag, res in [
                (f"cumtrapz_none_dx_{n}", I.cumulative_trapezoid(y, dx=0.25)),
                (f"cumtrapz_init0_dx_{n}", I.cumulative_trapezoid(y, dx=-0.5, initial=0.0)),
                (f"cumtrapz_none_x_{n}", I.cumulative_trapezoid(y, x=x_nonunif)),
                (f"cumtrapz_init0_rev_{n}", I.cumulative_trapezoid(y, x=x_rev, initial=0.0)),
            ]:
                array_cases[tag] = {
                    "len": int(len(res)),
                    "hex": arr_hex(res),
                    "values": [float(v) for v in res],
                }

    # Duplicate adjacent x in trapezoid, simpson (even & odd), cumulative_trapezoid
    x_dup_even = np.array([0.0, 1.0, 1.0, 2.0], dtype=np.float64)
    y_dup_even = np.array([1.0, 2.0, 3.0, 4.0], dtype=np.float64)
    x_dup_odd = np.array([0.0, 1.0, 1.0, 2.5, 4.0], dtype=np.float64)
    y_dup_odd = np.array([1.0, 2.0, 3.0, 5.0, 7.0], dtype=np.float64)
    for tag, val in [
        ("trapz_dup_even", float(I.trapezoid(y_dup_even, x=x_dup_even))),
        ("simpson_dup_even", float(I.simpson(y_dup_even, x=x_dup_even))),
        ("simpson_dup_odd", float(I.simpson(y_dup_odd, x=x_dup_odd))),
    ]:
        scalar_cases[tag] = {"value": val, "hex": f64_hex(val)}
    ct_dup = I.cumulative_trapezoid(y_dup_even, x=x_dup_even, initial=0.0)
    array_cases["cumtrapz_dup_even"] = {
        "len": int(len(ct_dup)),
        "hex": arr_hex(ct_dup),
        "values": [float(v) for v in ct_dup],
    }

    # Romberg across k = 0, 1, 2, 3, 4, 6, 8 and positive/negative dx
    for k in [0, 1, 2, 3, 4, 6, 8]:
        n = (1 << k) + 1
        t = np.linspace(0.0, 2.0, n)
        y_exp = np.exp(-t) * np.cos(t)
        dx = 2.0 / float(n - 1)
        val_pos = float(I.romb(y_exp, dx=dx))
        val_neg = float(I.romb(y_exp, dx=-dx))
        scalar_cases[f"romb_pos_k{k}"] = {"value": val_pos, "hex": f64_hex(val_pos)}
        scalar_cases[f"romb_neg_k{k}"] = {"value": val_neg, "hex": f64_hex(val_neg)}

    # Analytic integrals via mpmath (cubic exactness for simpson + smooth convergence for trapezoid/cumtrapz/romb)
    mp_cubic = mp.quad(lambda x: 1 + 2 * x - 3 * x ** 2 + mp.mpf("0.5") * x ** 3, [0, 2])
    mp_exp_cos = mp.quad(lambda x: mp.exp(-x) * mp.cos(x), [0, 2])
    mp_sin_antideriv = [float(1 - mp.cos(mp.mpf(repr(float(t))))) for t in np.linspace(0.0, 2.0, 65)]
    analytic = {
        "cubic_0_2": {"mpmath": float(mp_cubic), "hex": f64_hex(float(mp_cubic))},
        "exp_cos_0_2": {"mpmath": float(mp_exp_cos), "hex": f64_hex(float(mp_exp_cos))},
        "sin_antideriv_65": mp_sin_antideriv,
    }
    # Cubic polynomial on even (n=10) and odd (n=11) uniform grid for Simpson exactness
    for n in [10, 11]:
        x_cub = np.array([2.0 * float(i) / float(n - 1) for i in range(n)], dtype=np.float64)
        y_cub = np.array(
            [1.0 + 2.0 * float(t) - 3.0 * float(t) * float(t) + 0.5 * float(t) * float(t) * float(t) for t in x_cub],
            dtype=np.float64,
        )
        val = float(I.simpson(y_cub, dx=2.0 / float(n - 1)))
        scalar_cases[f"simpson_cubic_n{n}"] = {"value": val, "hex": f64_hex(val)}

    return {
        "scalars": scalar_cases,
        "arrays": array_cases,
        "analytic": analytic,
    }


def solve_ivp_record(
    res: Any, sol_times: list[float] | None = None, state_dim: int | None = None
) -> dict[str, Any]:
    """Serializes an `OdeResult` into deterministic JSON fields."""
    t_arr = np.asarray(res.t, dtype=np.float64)
    if isinstance(res.y, list):
        dim = state_dim if state_dim is not None else 0
        y_arr = np.empty((dim, 0), dtype=np.float64)
    else:
        y_arr = np.ascontiguousarray(res.y, dtype=np.float64)
    entry: dict[str, Any] = {
        "status": int(res.status),
        "success": bool(res.success),
        "message": str(res.message),
        "nfev": int(res.nfev),
        "njev": int(res.njev),
        "nlu": int(res.nlu),
        "len_t": int(len(t_arr)),
        "y_shape": [int(y_arr.shape[0]), int(y_arr.shape[1])],
        "t": [float(v) for v in t_arr],
        "t_hex": arr_hex(t_arr),
        "y_hex": arr_hex(y_arr),
    }
    if res.sol is not None:
        sol_eval: dict[str, Any] = {}
        if sol_times is not None:
            for tq in sol_times:
                yv = np.asarray(res.sol(tq), dtype=np.float64)
                sol_eval[repr(tq)] = {
                    "values": [float(v) for v in yv],
                    "hex": arr_hex(yv),
                }
        entry["sol"] = {
            "len_ts": int(len(res.sol.ts)),
            "ts": [float(v) for v in res.sol.ts],
            "ts_hex": arr_hex(res.sol.ts),
            "evals": sol_eval,
        }
    if res.t_events is not None:
        entry["t_events"] = [
            {"len": int(len(te)), "values": [float(v) for v in te], "hex": arr_hex(te)}
            for te in res.t_events
        ]
        entry["y_events"] = [
            {
                "count": int(len(res.t_events[i])),
                "shape": (
                    [int(ye.shape[0]), int(ye.shape[1])]
                    if len(res.t_events[i]) > 0
                    else [0, int(y_arr.shape[0])]
                ),
                "hex": arr_hex(np.ascontiguousarray(ye)) if len(res.t_events[i]) > 0 else "",
            }
            for i, ye in enumerate(res.y_events)
        ]
    return entry


def build_ivp_manifest() -> dict[str, Any]:
    """Builds `ivp.json`: RK45 & DOP853 across states, spans, t_eval, dense_output, failures."""
    def harmonic(t: float, y: np.ndarray, w: float, d: float) -> np.ndarray:
        return np.array([y[1], -w * w * y[0] - d * y[1]], dtype=np.float64)

    def decay(t: float, y: np.ndarray, k: float) -> np.ndarray:
        return np.array([-k * y[0]], dtype=np.float64)

    def kepler(t: float, y: np.ndarray) -> np.ndarray:
        r2 = y[0] * y[0] + y[1] * y[1]
        r3 = r2 * math.sqrt(r2)
        return np.array([y[2], y[3], -y[0] / r3, -y[1] / r3], dtype=np.float64)

    def empty_rhs(t: float, y: np.ndarray) -> np.ndarray:
        return np.array([], dtype=np.float64)

    def stiff_exp(t: float, y: np.ndarray) -> np.ndarray:
        with np.errstate(over="ignore"):
            return np.array([float(np.exp(np.float64(y[0])))], dtype=np.float64)

    def blowup(t: float, y: np.ndarray) -> np.ndarray:
        return np.array([y[0] * y[0]], dtype=np.float64)

    cases: dict[str, Any] = {}
    for method in ["RK45", "DOP853"]:
        cases[f"harmonic_{method}"] = solve_ivp_record(
            I.solve_ivp(
                harmonic,
                (0.0, 6.0),
                [1.0, 0.0],
                method=method,
                args=(2.0, 0.2),
                rtol=1e-9,
                atol=1e-11,
                dense_output=True,
            ),
            sol_times=[0.0, 1.25, 3.7, 6.0, -0.002, 6.05],
        )
        cases[f"kepler_arr_{method}"] = solve_ivp_record(
            I.solve_ivp(
                kepler,
                (0.0, 4.0),
                np.array([1.0, 0.0, 0.0, 0.8]),
                method=method,
                rtol=1e-9,
                atol=1e-11,
                dense_output=True,
            ),
            sol_times=[0.0, 1.5, 4.0],
        )
        cases[f"backward_neg_{method}"] = solve_ivp_record(
            I.solve_ivp(
                decay,
                (-2.0, -7.0),
                [2.0],
                method=method,
                args=(0.3,),
                rtol=1e-8,
                atol=1e-10,
                dense_output=True,
            ),
            sol_times=[-2.0, -4.5, -7.0, -7.05, -1.95],
        )
        cases[f"t_eval_bounds_{method}"] = solve_ivp_record(
            I.solve_ivp(
                decay,
                (0.0, 5.0),
                [3.0],
                method=method,
                args=(0.4,),
                t_eval=[0.0, 5.0],
            )
        )
        cases[f"t_eval_single_bwd_{method}"] = solve_ivp_record(
            I.solve_ivp(
                decay,
                (5.0, 0.0),
                [3.0],
                method=method,
                args=(0.4,),
                t_eval=[2.5],
                dense_output=True,
            ),
            sol_times=[5.0, 2.5, 0.0],
        )
        cases[f"t_eval_empty_{method}"] = solve_ivp_record(
            I.solve_ivp(decay, (0.0, 1.0), [1.0], method=method, args=(1.0,), t_eval=[]),
            state_dim=1,
        )
        cases[f"empty_span_t_eval_{method}"] = solve_ivp_record(
            I.solve_ivp(decay, (2.0, 2.0), [1.0], method=method, args=(1.0,), t_eval=[2.0]),
            state_dim=1,
        )
        cases[f"empty_state_dense_{method}"] = solve_ivp_record(
            I.solve_ivp(empty_rhs, (0.0, 1.0), np.array([]), method=method, dense_output=True)
        )
        cases[f"rtol_clamp_{method}"] = solve_ivp_record(
            I.solve_ivp(decay, (0.0, 1.0), [1.0], method=method, args=(0.5,), rtol=1e-16, atol=1e-15)
        )
        cases[f"stiff_exp_fail_{method}"] = solve_ivp_record(
            I.solve_ivp(stiff_exp, (0.0, 1.0), [1.0], method=method)
        )
        cases[f"blowup_dense_fail_{method}"] = solve_ivp_record(
            I.solve_ivp(blowup, (0.0, 2.0), [1.0], method=method, dense_output=True),
            sol_times=[0.5],
        )

    # 40-digit mpmath.odefun check for damped harmonic oscillator and Kepler
    with mp.workdps(40):
        sol_harm = mp.odefun(lambda t, y: [y[1], -4 * y[0] - mp.mpf("0.2") * y[1]], 0, [1, 0])
        mp_harm = {
            repr(tq): [float(v) for v in sol_harm(mp.mpf(repr(tq)))]
            for tq in [1.25, 3.7, 6.0]
        }
        sol_kep = mp.odefun(
            lambda t, y: [
                y[2],
                y[3],
                -y[0] / (y[0] ** 2 + y[1] ** 2) ** mp.mpf("1.5"),
                -y[1] / (y[0] ** 2 + y[1] ** 2) ** mp.mpf("1.5"),
            ],
            0,
            [1, 0, 0, mp.mpf("0.8")],
        )
        mp_kep = {
            repr(tq): [float(v) for v in sol_kep(mp.mpf(repr(tq)))]
            for tq in [1.5, 4.0]
        }

    # Invalid t_eval and solver options messages
    invalid: dict[str, Any] = {}
    bad_calls = [
        ("t_eval_unsorted_fwd", lambda: I.solve_ivp(decay, (0.0, 1.0), [1.0], args=(1.0,), t_eval=[0.0, 0.7, 0.3, 1.0])),
        ("t_eval_unsorted_bwd", lambda: I.solve_ivp(decay, (1.0, 0.0), [1.0], args=(1.0,), t_eval=[1.0, 0.3, 0.7, 0.0])),
        ("t_eval_duplicate", lambda: I.solve_ivp(decay, (0.0, 1.0), [1.0], args=(1.0,), t_eval=[0.5, 0.5])),
        ("t_eval_outside", lambda: I.solve_ivp(decay, (0.0, 1.0), [1.0], args=(1.0,), t_eval=[0.0, 1.5])),
        ("first_step_neg", lambda: I.solve_ivp(decay, (0.0, 1.0), [1.0], args=(1.0,), first_step=-0.1)),
        ("first_step_big", lambda: I.solve_ivp(decay, (0.0, 1.0), [1.0], args=(1.0,), first_step=2.0)),
        ("atol_neg", lambda: I.solve_ivp(decay, (0.0, 1.0), [1.0], args=(1.0,), atol=-1e-6)),
    ]
    for name, fn in bad_calls:
        try:
            fn()
        except Exception as exc:
            invalid[name] = {"exc_type": type(exc).__name__, "message": str(exc)}

    return {"cases": cases, "mpmath": {"harmonic": mp_harm, "kepler": mp_kep}, "invalid": invalid}


def build_ivp_events_manifest() -> dict[str, Any]:
    """Builds `ivp_events.json`: events across RK45, DOP853, and edge crossings."""
    def two_lin(t: float, y: np.ndarray) -> np.ndarray:
        return np.array([1.0, 2.0], dtype=np.float64)

    def ev_lin0(t: float, y: np.ndarray) -> float:
        return y[0] - 0.8

    def ev_lin1(t: float, y: np.ndarray) -> float:
        return y[1] - 0.6

    ev_lin0.terminal = True
    ev_lin1.terminal = True

    def harm(t: float, y: np.ndarray, w: float) -> np.ndarray:
        return np.array([y[1], -w * w * y[0]], dtype=np.float64)

    def harm_ev0(t: float, y: np.ndarray, w: float) -> float:
        return y[0]

    def harm_ev1(t: float, y: np.ndarray, w: float) -> float:
        return y[1] - 0.25

    def harm_ev2(t: float, y: np.ndarray, w: float) -> float:
        return y[0] - 5.0  # never occurs

    harm_ev0.terminal = 2
    harm_ev0.direction = 1.0
    harm_ev1.terminal = False
    harm_ev1.direction = -1.0
    harm_ev2.terminal = False
    harm_ev2.direction = 0.0

    def one_rhs(t: float, y: np.ndarray) -> np.ndarray:
        return np.array([1.0], dtype=np.float64)

    def ev_t0_term(t: float, y: np.ndarray) -> float:
        return y[0]

    ev_t0_term.terminal = True

    def ev_t0_nonterm(t: float, y: np.ndarray) -> float:
        return y[0]

    ev_t0_nonterm.terminal = False

    def ev_step_bound(t: float, y: np.ndarray) -> float:
        return t - 1.0

    ev_step_bound.terminal = False

    def ev_step_bound_term(t: float, y: np.ndarray) -> float:
        return t - 1.0

    ev_step_bound_term.terminal = True

    def ev_tangent(t: float, y: np.ndarray, k: float) -> float:
        return (t - 0.5) ** 2

    def decay(t: float, y: np.ndarray, k: float) -> np.ndarray:
        return np.array([-k * y[0]], dtype=np.float64)

    def ev_decay(t: float, y: np.ndarray, k: float) -> float:
        return y[0] - 0.5

    ev_decay.terminal = True
    ev_decay.direction = -1.0

    def blowup(t: float, y: np.ndarray) -> np.ndarray:
        return np.array([y[0] * y[0]], dtype=np.float64)

    def ev_blow(t: float, y: np.ndarray) -> float:
        return y[0] - 10.0

    cases: dict[str, Any] = {}
    for method in ["RK45", "DOP853"]:
        cases[f"sim_fwd_{method}"] = solve_ivp_record(
            I.solve_ivp(
                two_lin,
                (0.0, 2.0),
                [0.0, 0.0],
                method=method,
                first_step=1.0,
                max_step=1.0,
                events=[ev_lin0, ev_lin1],
                dense_output=True,
            ),
            sol_times=[0.0, 0.3],
        )
        cases[f"sim_bwd_{method}"] = solve_ivp_record(
            I.solve_ivp(
                two_lin,
                (2.0, 0.0),
                [2.0, 4.0],
                method=method,
                first_step=1.0,
                max_step=1.0,
                events=[ev_lin0, ev_lin1],
                dense_output=True,
            ),
            sol_times=[2.0, 0.8],
        )
        cases[f"harm_three_{method}"] = solve_ivp_record(
            I.solve_ivp(
                harm,
                (0.0, 12.0),
                np.array([1.0, 0.0]),
                method=method,
                args=(1.5,),
                events=[harm_ev0, harm_ev1, harm_ev2],
                t_eval=np.linspace(0.0, 12.0, 13),
                dense_output=True,
            ),
            sol_times=[0.0, 2.0, 4.0],
        )
        cases[f"single_cutoff_{method}"] = solve_ivp_record(
            I.solve_ivp(
                decay,
                (0.0, 5.0),
                [2.0],
                method=method,
                args=(0.5,),
                events=ev_decay,
                t_eval=[0.0, 1.0, 2.0, 3.0],
                dense_output=True,
            ),
            sol_times=[0.0, 2.0],
        )
        cases[f"blowup_ev_{method}"] = solve_ivp_record(
            I.solve_ivp(blowup, (0.0, 2.0), [1.0], method=method, events=ev_blow)
        )

    cases["ev_t0_term"] = solve_ivp_record(
        I.solve_ivp(one_rhs, (0.0, 1.0), [0.0], events=ev_t0_term, dense_output=True)
    )
    cases["ev_t0_nonterm"] = solve_ivp_record(
        I.solve_ivp(one_rhs, (0.0, 1.0), [0.0], events=ev_t0_nonterm, dense_output=True)
    )
    cases["ev_empty_span_t0"] = solve_ivp_record(
        I.solve_ivp(one_rhs, (1.0, 1.0), [0.0], events=ev_t0_term)
    )
    cases["ev_step_bound_nt"] = solve_ivp_record(
        I.solve_ivp(
            one_rhs, (0.0, 2.0), [-1.0], first_step=1.0, max_step=1.0, events=ev_step_bound
        )
    )
    cases["ev_step_bound_t_nodense"] = solve_ivp_record(
        I.solve_ivp(
            one_rhs,
            (0.0, 2.0),
            [-1.0],
            first_step=1.0,
            max_step=1.0,
            events=ev_step_bound_term,
            dense_output=False,
        )
    )
    cases["ev_step_bound_t_dense"] = solve_ivp_record(
        I.solve_ivp(
            one_rhs,
            (0.0, 2.0),
            [-1.0],
            first_step=1.0,
            max_step=1.0,
            events=ev_step_bound_term,
            dense_output=True,
        ),
        sol_times=[1.0],
    )
    cases["ev_tangent"] = solve_ivp_record(
        I.solve_ivp(decay, (0.0, 1.0), [1.0], args=(1.0,), events=ev_tangent)
    )

    return {"cases": cases}


def main() -> None:
    """Generates all JSON manifests in `crates/driver/tests/oracle/fixtures/integrate/`."""
    write_json("quad.json", build_quad_manifest())
    write_json("quad_weights.json", build_quad_weights_manifest())
    write_json("fixed.json", build_fixed_manifest())
    write_json("ivp.json", build_ivp_manifest())
    write_json("ivp_events.json", build_ivp_events_manifest())


if __name__ == "__main__":
    main()
