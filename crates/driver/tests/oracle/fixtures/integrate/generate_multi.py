"""Deterministic fixture generator for `fixed_quad`, `dblquad` and `tplquad` oracle tests.

Run with:
    PYTHONDONTWRITEBYTECODE=1 uv run --offline --with numpy==2.5.5 --with scipy==1.18.1 \
        --with mpmath==1.4.1 python3 generate_multi.py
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


def capture_fixed(fn: Callable[[], tuple[float, None]], exact: float | None = None) -> dict[str, Any]:
    """Runs a SciPy `fixed_quad` call, capturing value, hex, optional mpmath value, or error."""
    try:
        value, _ = fn()
    except Exception as exc:
        return {
            "kind": "exception",
            "exc_type": type(exc).__name__,
            "message": str(exc),
        }
    rec: dict[str, Any] = {
        "kind": "ok",
        "value": float(value),
        "value_hex": f64_hex(value),
    }
    if exact is not None:
        rec["mpmath"] = float(exact)
        rec["mpmath_hex"] = f64_hex(exact)
    return rec


def capture_quad(fn: Callable[[], tuple[float, float]], exact: float | None = None) -> dict[str, Any]:
    """Runs a SciPy `dblquad`/`tplquad` call, capturing value, error, warning, or exception."""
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
        str(w.message) for w in caught if issubclass(w.category, I.IntegrationWarning)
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
    rec: dict[str, Any] = {
        "kind": "ok",
        "value": float(value),
        "value_hex": f64_hex(value),
        "error": float(error),
        "error_hex": f64_hex(error),
    }
    if exact is not None:
        rec["mpmath"] = float(exact)
        rec["mpmath_hex"] = f64_hex(exact)
    return rec


def build_manifest() -> dict[str, Any]:
    inf = math.inf
    pi = math.pi

    fixed: dict[str, Any] = {}
    fixed["x8_n4"] = capture_fixed(lambda: I.fixed_quad(lambda x: x ** 8, 0.0, 1.0, n=4), 1.0 / 9.0)
    fixed["x8_n5"] = capture_fixed(lambda: I.fixed_quad(lambda x: x ** 8, 0.0, 1.0, n=5), 1.0 / 9.0)
    fixed["cos_n4"] = capture_fixed(lambda: I.fixed_quad(np.cos, 0.0, pi / 2.0, n=4), 1.0)
    fixed["cos_n5"] = capture_fixed(lambda: I.fixed_quad(np.cos, 0.0, pi / 2.0, n=5), 1.0)
    fixed["exp_n1"] = capture_fixed(lambda: I.fixed_quad(np.exp, -1.0, 2.0, n=1))
    fixed["exp_n2"] = capture_fixed(lambda: I.fixed_quad(np.exp, -1.0, 2.0, n=2))
    fixed["exp_n8"] = capture_fixed(
        lambda: I.fixed_quad(np.exp, -1.0, 2.0, n=8), float(mp.exp(2) - mp.exp(-1))
    )
    fixed["exp_n16"] = capture_fixed(
        lambda: I.fixed_quad(np.exp, -1.0, 2.0, n=16), float(mp.exp(2) - mp.exp(-1))
    )
    fixed["exp_n32"] = capture_fixed(
        lambda: I.fixed_quad(np.exp, -2.5, 1.5, n=32), float(mp.exp(1.5) - mp.exp(-2.5))
    )
    fixed["rev_x2"] = capture_fixed(lambda: I.fixed_quad(lambda x: x * x, 2.0, 0.0, n=5), -8.0 / 3.0)
    fixed["eq_x2"] = capture_fixed(lambda: I.fixed_quad(lambda x: x * x, 2.5, 2.5, n=5), 0.0)
    fixed["args_lin"] = capture_fixed(
        lambda: I.fixed_quad(lambda x, s, o: s * x + o, 0.0, 3.0, args=(2.0, -1.5), n=3), 4.5
    )
    fixed["args_mixed"] = capture_fixed(
        lambda: I.fixed_quad(
            lambda x, s, k, fl: (-s if fl else s) * np.cos(k * x),
            0.0,
            1.5,
            args=(2.5, 3, True),
            n=10,
        ),
        float(-2.5 * mp.sin(4.5) / 3),
    )
    fixed["err_n0"] = capture_fixed(lambda: I.fixed_quad(lambda x: x, 0.0, 1.0, n=0))
    fixed["err_neg_n"] = capture_fixed(lambda: I.fixed_quad(lambda x: x, 0.0, 1.0, n=-3))
    fixed["err_inf_b"] = capture_fixed(lambda: I.fixed_quad(lambda x: x, 0.0, inf, n=5))
    fixed["err_ninf_a"] = capture_fixed(lambda: I.fixed_quad(lambda x: x, -inf, 1.0, n=5))

    dbl: dict[str, Any] = {}
    dbl["box_xy2"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x * y * y, 0.0, 2.0, 0.0, 1.0), 2.0 / 3.0
    )
    dbl["var_trig"] = capture_quad(
        lambda: I.dblquad(lambda y, x: 1.0, 0.0, pi / 4.0, math.sin, math.cos),
        float(mp.sqrt(2) - 1),
    )
    dbl["var_args1"] = capture_quad(
        lambda: I.dblquad(lambda y, x, a: a * x * y, 0.0, 1.0, lambda x: x, lambda x: 2.0 - x, args=(1.0,)),
        1.0 / 3.0,
    )
    dbl["var_args3"] = capture_quad(
        lambda: I.dblquad(lambda y, x, a: a * x * y, 0.0, 1.0, lambda x: x, lambda x: 2.0 - x, args=(3.0,)),
        1.0,
    )
    dbl["mixed_cf"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x + 2.0 * y, 0.0, 1.0, lambda x: x, 2.0), 13.0 / 3.0
    )
    dbl["mixed_fc"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x + 2.0 * y, 0.0, 1.0, 0.0, lambda x: 1.0 + x), 19.0 / 6.0
    )
    dbl["asym_order"] = capture_quad(
        lambda: I.dblquad(lambda y, x: 10.0 * y + x, 0.0, 2.0, 0.0, lambda x: 1.0 + x),
        48.0,
    )
    dbl["rev_outer"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x * y, 2.0, 0.0, 1.0, 3.0), -8.0
    )
    dbl["rev_inner"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x * y, 0.0, 2.0, 3.0, 1.0), -8.0
    )
    dbl["rev_both"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x * y, 2.0, 0.0, 3.0, 1.0), 8.0
    )
    dbl["zero_outer"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x * y, 1.5, 1.5, 0.0, 2.0), 0.0
    )
    dbl["zero_inner"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x * y, 0.0, 1.0, lambda x: x, lambda x: x), 0.0
    )
    dbl["inf_gauss_full"] = capture_quad(
        lambda: I.dblquad(lambda y, x: math.exp(-(x * x + y * y)), -inf, inf, -inf, inf),
        float(mp.pi),
    )
    dbl["inf_gauss_quad"] = capture_quad(
        lambda: I.dblquad(lambda y, x: math.exp(-(x * x + y * y)), 0.0, inf, 0.0, inf),
        float(mp.pi / 4),
    )
    dbl["inf_ninf_zero"] = capture_quad(
        lambda: I.dblquad(lambda y, x: math.exp(x + y), -inf, 0.0, -inf, 0.0), 1.0
    )
    dbl["inf_mixed"] = capture_quad(
        lambda: I.dblquad(lambda y, x: math.exp(-y) * x, 0.0, 2.0, lambda x: x, inf),
        float(1 - 3 * mp.exp(-2)),
    )
    dbl["tol_tight"] = capture_quad(
        lambda: I.dblquad(
            lambda y, x: math.sin(x) * math.cos(y),
            0.0,
            1.0,
            0.0,
            1.0,
            epsabs=1e-11,
            epsrel=1e-11,
        ),
        float((1 - mp.cos(1)) * mp.sin(1)),
    )
    dbl["err_bad_tol"] = capture_quad(
        lambda: I.dblquad(lambda y, x: x, 0.0, 1.0, 0.0, 1.0, epsabs=-1.0, epsrel=0.0)
    )
    dbl["err_div"] = capture_quad(
        lambda: I.dblquad(lambda y, x: 1.0 / (y * math.sqrt(y)), 0.0, 1.0, 0.0, 1.0)
    )

    tpl: dict[str, Any] = {}
    tpl["box_xyz"] = capture_quad(
        lambda: I.tplquad(lambda z, y, x: x * y * z, 1.0, 2.0, 2.0, 3.0, 0.0, 1.0), 1.875
    )
    tpl["tetra"] = capture_quad(
        lambda: I.tplquad(
            lambda z, y, x: x * y * z,
            0.0,
            1.0,
            0.0,
            lambda x: 1.0 - 2.0 * x,
            0.0,
            lambda x, y: 1.0 - x - 2.0 * y,
        ),
        13.0 / 240.0,
    )
    tpl["asym_order"] = capture_quad(
        lambda: I.tplquad(
            lambda z, y, x: 100.0 * z + 10.0 * y + x,
            0.0,
            1.0,
            lambda x: x,
            lambda x: 1.0 + x,
            lambda x, y: 0.25 * x + 0.5 * y,
            lambda x, y: 1.0 + x + 2.0 * y,
        )
    )
    tpl["all_cb_args"] = capture_quad(
        lambda: I.tplquad(
            lambda z, y, x, s: s * x * y * z,
            0.0,
            1.0,
            lambda x: 0.0,
            lambda x: 1.0,
            lambda x, y: 0.0,
            lambda x, y: 1.0,
            args=(2.5,),
        ),
        0.3125,
    )
    tpl["rev_all"] = capture_quad(
        lambda: I.tplquad(lambda z, y, x: x * y * z, 2.0, 1.0, 3.0, 2.0, 1.0, 0.0), -1.875
    )
    tpl["rev_mid"] = capture_quad(
        lambda: I.tplquad(lambda z, y, x: x * y * z, 1.0, 2.0, 3.0, 2.0, 0.0, 1.0), -1.875
    )
    tpl["zero_outer"] = capture_quad(
        lambda: I.tplquad(lambda z, y, x: x * y * z, 1.0, 1.0, 0.0, 2.0, 0.0, 3.0), 0.0
    )
    tpl["zero_inner"] = capture_quad(
        lambda: I.tplquad(lambda z, y, x: x * y * z, 0.0, 1.0, 0.0, 1.0, 2.0, 2.0), 0.0
    )
    tpl["inf_gauss_oct"] = capture_quad(
        lambda: I.tplquad(
            lambda z, y, x: math.exp(-(x * x + y * y + z * z)),
            0.0,
            inf,
            0.0,
            inf,
            0.0,
            inf,
        ),
        float(mp.pi ** mp.mpf("1.5") / 8),
    )
    tpl["tol_custom"] = capture_quad(
        lambda: I.tplquad(
            lambda z, y, x: math.exp(-(x + y + z)),
            0.0,
            1.0,
            0.0,
            1.0,
            0.0,
            1.0,
            epsabs=1e-6,
            epsrel=1e-6,
        ),
        float((1 - mp.exp(-1)) ** 3),
    )
    tpl["err_div"] = capture_quad(
        lambda: I.tplquad(
            lambda z, y, x: 1.0 / (z * math.sqrt(z)), 0.0, 1.0, 0.0, 1.0, 0.0, 1.0
        )
    )
    tpl["err_bad_tol"] = capture_quad(
        lambda: I.tplquad(
            lambda z, y, x: x, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, epsabs=0.0, epsrel=1e-30
        )
    )

    payload = {"fixed_quad": fixed, "dblquad": dbl, "tplquad": tpl}
    text = json.dumps(payload, indent=2, sort_keys=True, allow_nan=False) + "\n"
    (HERE / "multi.json").write_text(text, encoding="utf-8")
    return payload


if __name__ == "__main__":
    data = build_manifest()
    print(
        f"wrote multi.json: fixed_quad={len(data['fixed_quad'])} "
        f"dblquad={len(data['dblquad'])} tplquad={len(data['tplquad'])}"
    )
