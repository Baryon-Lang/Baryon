#!/usr/bin/env python3
"""Deterministic oracle fixture generator for Baryon `optimize` (roadmap 3.100.10).

Generates six JSON manifests under `crates/driver/tests/oracle/fixtures/optimize/`:
- `brackets.json`: `brentq`, `brenth`, `ridder`, `bisect`
- `newton_scalar.json`: `newton`, `root_scalar`
- `minimize_scalar.json`: `minimize_scalar` (`brent`, `golden`, `bounded`)
- `nelder_mead.json`: `minimize` (`Nelder-Mead`, `nelder-mead`, bounded and unbounded)
- `lbfgsb.json`: `minimize` (`L-BFGS-B`, `l-bfgs-b`, FD and analytic `jac`)
- `least_squares_cf.json`: `least_squares` (`method="lm"`) and `curve_fit` (`method="lm"`)
- `trf.json`: `least_squares` (`method="trf"`, bounds, analytic `jac`, robust losses, `x_scale`)

Pinned environment (verified by `crates/driver/tests/oracle/fixtures/optimize/README.md`):
- Python 3.12.x
- numpy==2.5.5
- scipy==1.18.1
- mpmath==1.4.1
"""

from __future__ import annotations

import json
import math
import warnings
from pathlib import Path
from typing import Any

import mpmath as mp
import numpy as np
from scipy.optimize import (
    Bounds,
    bisect,
    brenth,
    brentq,
    curve_fit,
    least_squares,
    leastsq,
    minimize,
    minimize_scalar,
    newton,
    ridder,
    root_scalar,
)

warnings.simplefilter("ignore")
mp.mp.dps = 50
OUT_DIR = Path(__file__).resolve().parent


def f64_hex(val: float) -> str:
    """Return 16-char little-endian IEEE-754 hex for one float."""
    arr = np.array([float(val)], dtype="<f8")
    return arr.tobytes().hex()


def arr_json(arr: Any) -> dict[str, Any]:
    """Encode a 1-D or 2-D float64 array as C-order little-endian hex."""
    buf = np.ascontiguousarray(arr, dtype="<f8")
    return {
        "shape": [int(d) for d in buf.shape],
        "len": int(buf.size),
        "hex": buf.tobytes().hex(),
    }


def scalar_json(val: float) -> dict[str, Any]:
    """Encode one float64 scalar with repr and IEEE-754 little-endian hex."""
    f = float(val)
    return {
        "val": repr(f),
        "hex": f64_hex(f),
    }


def root_result_json(root: float, res: Any) -> dict[str, Any]:
    """Encode `(root, RootResults)` cleanly."""
    iters = None
    if res.iterations is not None and not (
        isinstance(res.iterations, float) and math.isnan(res.iterations)
    ):
        iters = int(res.iterations)
    return {
        "root": scalar_json(float(root)),
        "iterations": iters,
        "function_calls": int(res.function_calls),
        "converged": bool(res.converged),
        "flag": str(res.flag),
        "method": str(res.method),
    }


def min_scalar_json(res: Any) -> dict[str, Any]:
    """Encode `minimize_scalar` result cleanly."""
    status = res.get("status")
    return {
        "x": scalar_json(float(res.x)),
        "fun": scalar_json(float(res.fun)),
        "nit": int(res.nit),
        "nfev": int(res.nfev),
        "status": None if status is None else int(status),
        "message": str(res.message),
        "success": bool(res.success),
    }


def nm_result_json(res: Any) -> dict[str, Any]:
    """Encode `minimize(method="Nelder-Mead")` result cleanly."""
    sim, fsim = res.final_simplex
    return {
        "x": arr_json(np.asarray(res.x, dtype="<f8")),
        "fun": scalar_json(float(res.fun)),
        "nit": int(res.nit),
        "nfev": int(res.nfev),
        "status": int(res.status),
        "message": str(res.message),
        "success": bool(res.success),
        "final_simplex": arr_json(np.asarray(sim, dtype="<f8")),
        "final_values": arr_json(np.asarray(fsim, dtype="<f8")),
    }


def lbfgsb_result_json(res: Any) -> dict[str, Any]:
    """Encode `minimize(method="L-BFGS-B")` result cleanly."""
    nit_val = res.get("nit")
    status_val = res.get("status")
    jac_raw = res.get("jac")
    jac_arr = (
        np.full(len(res.x), math.nan, dtype="<f8")
        if jac_raw is None
        else np.asarray(jac_raw, dtype="<f8")
    )
    fun_raw = res.fun
    fun_val = float(np.asarray(fun_raw, dtype="<f8").item())
    return {
        "x": arr_json(np.asarray(res.x, dtype="<f8")),
        "jac": arr_json(jac_arr),
        "fun": scalar_json(fun_val),
        "nit": 0 if nit_val is None else int(nit_val),
        "nfev": int(res.nfev),
        "njev": int(res.get("njev", 0)),
        "status": 0 if status_val is None else int(status_val),
        "message": str(res.message),
        "success": bool(res.success),
    }


def lsq_result_json(res: Any) -> dict[str, Any]:
    """Encode `least_squares` result cleanly."""
    return {
        "x": arr_json(np.asarray(res.x, dtype="<f8")),
        "fun": arr_json(np.asarray(res.fun, dtype="<f8")),
        "jac": arr_json(np.asarray(res.jac, dtype="<f8")),
        "grad": arr_json(np.asarray(res.grad, dtype="<f8")),
        "active_mask": [int(v) for v in np.asarray(res.active_mask).tolist()],
        "cost": scalar_json(float(res.cost)),
        "optimality": scalar_json(float(res.optimality)),
        "nfev": int(res.nfev),
        "njev": None if res.njev is None else int(res.njev),
        "status": int(res.status),
        "message": str(res.message),
        "success": bool(res.success),
    }


def generate_brackets() -> dict[str, Any]:
    """Generate `brackets.json` for `brentq`, `brenth`, `ridder`, and `bisect`."""
    methods = {"brentq": brentq, "brenth": brenth, "ridder": ridder, "bisect": bisect}

    def cubic(x: float) -> float:
        return x * x * x - 2.0 * x - 5.0

    def lin(x: float) -> float:
        return x - 1.25

    def lin_shifted(x: float, root: float) -> float:
        return x - root

    def quintuple(x: float) -> float:
        d = x - 0.7
        return d * d * d * d * d

    def wilk5(x: float) -> float:
        return (x - 1.0) * (x - 2.0) * (x - 3.0) * (x - 4.0) * (x - 5.0)

    def steep_rat(x: float) -> float:
        return 1.0 / (x - 1.0001) - 100.0

    def step_sign(x: float) -> float:
        return -1.0 if x < 1.25 else 1.0

    def poly3(x: float, a: float, b: float, c: float) -> float:
        return (a * x + b) * x - c

    def kepler(x: float, e: float, m: float) -> float:
        return x - e * math.sin(x) - m

    def cos_x(x: float) -> float:
        return math.cos(x) - x

    def exp_root(x: float) -> float:
        return math.exp(x) - 3.0

    def log_root(x: float) -> float:
        return math.log(x) - 0.5

    full_cases: dict[str, Any] = {}
    bare_scalars: dict[str, Any] = {}
    mp_roots: dict[str, Any] = {}
    errors: dict[str, Any] = {}

    def record_all(prefix: str, fn: Any, a: float, b: float, args: tuple[Any, ...] = (),
                   xtol: float = 2e-12, rtol: float = 8.881784197001252e-16,
                   maxiter: int = 100, disp: bool = False) -> None:
        for mname, mfn in methods.items():
            x, r = mfn(fn, a, b, args=args, xtol=xtol, rtol=rtol,
                       maxiter=maxiter, full_output=True, disp=disp)
            full_cases[f"{prefix}.{mname}"] = root_result_json(x, r)

    # Reversed brackets (a > b)
    record_all("rev_cubic", cubic, 3.0, 2.0)
    record_all("rev_wide", cubic, 7.5, -4.0)
    record_all("rev_lin", lin_shifted, 5.0, -2.0, args=(0.25,))

    # Exact endpoint roots (f(a) == 0, f(b) == 0, -0.0, a == b == root)
    record_all("end_fa_zero", lin_shifted, 1.0, 3.0, args=(1.0,))
    record_all("end_fb_zero", lin_shifted, -1.0, 2.0, args=(2.0,))
    record_all("end_neg_zero", lin_shifted, -0.0, 2.0, args=(0.0,))
    record_all("end_equal_zero", lin_shifted, 2.5, 2.5, args=(2.5,))

    # Extreme scales & negative root (Ridder asymmetric xtol + rtol * xn)
    record_all("scale_tiny_1e_12", lin_shifted, 0.0, 2e-12, args=(1e-12,))
    record_all("scale_tiny_1e_30", lin_shifted, -1e-29, 1e-29, args=(1e-30,),
               xtol=1e-32, rtol=8.881784197001252e-16)
    record_all("scale_huge_1e12", lin_shifted, 0.5e12, 2.0e12, args=(1e12,))
    record_all("scale_neg_mid", lin_shifted, -20.0, 0.0, args=(-10.5,))
    record_all("scale_neg_1e6", lin_shifted, -2.0e6, 0.0, args=(-1.0e6,))

    # Challenging pure-arithmetic functions + inf endpoints
    record_all("quintuple_root", quintuple, 0.0, 2.0)
    record_all("wilkinson5_r3", wilk5, 2.4, 3.7)
    record_all("steep_rational", steep_rat, 1.005, 1.05)
    record_all("step_jump", step_sign, 0.0, 3.0)
    record_all("inf_endpoints", step_sign, -math.inf, math.inf, maxiter=10)

    # Boundary maxiter=0 / maxiter=1 / 3-arg variadic
    record_all("maxiter_zero", cubic, 0.0, 3.0, maxiter=0, disp=False)
    record_all("maxiter_one_hit", lin_shifted, 0.0, 2.0, args=(1.0,), maxiter=1, disp=False)
    record_all("args3_poly", poly3, 0.0, 3.0, args=(1.0, -1.0, 2.0))

    # Bare f64 return (full_output=False)
    bare_scalars["bare.brentq_cubic"] = scalar_json(brentq(cubic, 2.0, 3.0))
    bare_scalars["bare.brenth_rev"] = scalar_json(brenth(cubic, 3.0, 2.0))
    bare_scalars["bare.ridder_args3"] = scalar_json(ridder(poly3, 0.0, 3.0, args=(1.0, -1.0, 2.0)))
    bare_scalars["bare.bisect_tiny"] = scalar_json(bisect(lin_shifted, 0.0, 2e-12, args=(1e-12,)))

    # Transcendental roots + 50-digit mpmath roots
    record_all("trans_kepler", kepler, 0.0, 3.0, args=(0.8, 1.2))
    record_all("trans_cos_x", cos_x, 0.0, 1.0)
    record_all("trans_exp", exp_root, 0.0, 2.0)
    record_all("trans_log", log_root, 0.5, 4.0)

    mp_roots["trans_kepler"] = scalar_json(
        float(mp.findroot(lambda x: x - mp.mpf("0.8") * mp.sin(x) - mp.mpf("1.2"), mp.mpf("1.5")))
    )
    mp_roots["trans_cos_x"] = scalar_json(
        float(mp.findroot(lambda x: mp.cos(x) - x, mp.mpf("0.7")))
    )
    mp_roots["trans_exp"] = scalar_json(float(mp.log(mp.mpf("3"))))
    mp_roots["trans_log"] = scalar_json(float(mp.exp(mp.mpf("0.5"))))

    # Exceptions
    def nan_at_b(x: float) -> float:
        return math.nan if x > 1.5 else x - 1.0

    def nan_interior(x: float) -> float:
        return math.nan if 0.9 < x < 1.1 else x - 1.0

    err_specs = [
        ("same_sign_pos", lambda: brentq(cubic, 3.0, 4.0)),
        ("same_sign_neg", lambda: brenth(cubic, -3.0, 0.0)),
        ("nan_at_b", lambda: bisect(nan_at_b, 0.0, 2.0)),
        ("nan_interior", lambda: ridder(nan_interior, 0.0, 2.0)),
        ("maxiter_zero_disp", lambda: brentq(cubic, 0.0, 3.0, maxiter=0, disp=True)),
    ]
    for name, fn in err_specs:
        try:
            fn()
        except Exception as exc:
            errors[name] = {"type": type(exc).__name__, "message": str(exc)}

    return {
        "full": full_cases,
        "bare": bare_scalars,
        "mpmath_roots": mp_roots,
        "errors": errors,
    }


def generate_newton_scalar() -> dict[str, Any]:
    """Generate `newton_scalar.json` for `newton` and `root_scalar`."""
    def cubic(x: float, c: float) -> float:
        return x * x * x - 2.0 * x - c

    def cubic1(x: float, c: float) -> float:
        return 3.0 * x * x - 2.0

    def cubic2(x: float, c: float) -> float:
        return 6.0 * x

    def poly3(x: float, a: float, b: float, c: float) -> float:
        return (a * x + b) * x - c

    def poly3_d1(x: float, a: float, b: float, c: float) -> float:
        return 2.0 * a * x + b

    def poly3_d2(x: float, a: float, b: float, c: float) -> float:
        return 2.0 * a

    def dbl_root(x: float) -> float:
        d = x - 1.5
        return d * d

    def dbl_root1(x: float) -> float:
        return 2.0 * (x - 1.5)

    def dbl_root2(x: float) -> float:
        return 2.0

    def trp_root(x: float) -> float:
        d = x + 2.0
        return d * d * d

    def trp_root1(x: float) -> float:
        d = x + 2.0
        return 3.0 * d * d

    def trp_root2(x: float) -> float:
        return 6.0 * (x + 2.0)

    def flat(x: float) -> float:
        return x * x + 1.0

    def flat1(x: float) -> float:
        return 2.0 * x

    def flat2(x: float) -> float:
        return 2.0

    def const_fn(x: float) -> float:
        return 1.0

    def exact_lin(x: float) -> float:
        return x - 2.0

    def exact_lin1(x: float) -> float:
        return 1.0

    def exact_lin2(x: float) -> float:
        return 0.0

    def zero_slope_later(x: float) -> float:
        return x * x * x - 3.0 * x + 2.0

    def zero_slope_later1(x: float) -> float:
        return 3.0 * x * x - 3.0

    def large_lin(x: float) -> float:
        return x - 1.0e8

    def kepler(x: float, e: float, m: float) -> float:
        return x - e * math.sin(x) - m

    def kepler1(x: float, e: float, m: float) -> float:
        return 1.0 - e * math.cos(x)

    def kepler2(x: float, e: float, m: float) -> float:
        return e * math.sin(x)

    def exp_fn(x: float) -> float:
        return math.exp(x) - 3.0

    def exp_fn1(x: float) -> float:
        return math.exp(x)

    newton_cases: dict[str, Any] = {}
    bare_cases: dict[str, Any] = {}
    rs_cases: dict[str, Any] = {}
    mp_roots: dict[str, Any] = {}
    errors: dict[str, Any] = {}

    # Check Halley damping trigger on cubic(x, 5.0) at x0=0.5:
    # f(0.5) = -5.875, f'(0.5) = -1.25 => step = 4.7, f''(0.5) = 3.0
    # adj = 4.7 * 3.0 / (-1.25) / 2.0 = -5.64 -> |adj| >= 1.0!
    assert abs((cubic(0.5, 5.0) / cubic1(0.5, 5.0)) * cubic2(0.5, 5.0) / cubic1(0.5, 5.0) / 2.0) >= 1.0
    # And at x0=2.0: f(2)=-1, f'=10, f''=12 -> adj = -0.06 -> |adj| < 1.0
    assert abs((cubic(2.0, 5.0) / cubic1(2.0, 5.0)) * cubic2(2.0, 5.0) / cubic1(2.0, 5.0) / 2.0) < 1.0

    for label, fn, fp, fp2, x0, args, kw in [
        ("exact_secant", exact_lin, None, None, 2.0, (), {}),
        ("exact_secant_x1", exact_lin, None, None, 2.0, (), {"x1": 3.0}),
        ("exact_newton", exact_lin, exact_lin1, None, 2.0, (), {}),
        ("exact_halley", exact_lin, exact_lin1, exact_lin2, 2.0, (), {}),
        ("x0_zero_secant", cubic, None, None, 0.0, (5.0,), {}),
        ("x0_neg_tiny_secant", cubic, None, None, -1e-6, (5.0,), {}),
        ("x0_neg_large_newton", cubic, cubic1, None, -100.0, (5.0,), {}),
        ("secant_swap_better", cubic, None, None, 3.0, (5.0,), {"x1": 2.1}),
        ("secant_noswap", cubic, None, None, 2.1, (5.0,), {"x1": 3.0}),
        ("halley_damped_fallback", cubic, cubic1, cubic2, 0.5, (5.0,), {}),
        ("halley_undamped", cubic, cubic1, cubic2, 2.0, (5.0,), {}),
        ("double_root_secant", dbl_root, None, None, 3.0, (), {"maxiter": 100}),
        ("double_root_newton", dbl_root, dbl_root1, None, 3.0, (), {"maxiter": 100}),
        ("double_root_halley", dbl_root, dbl_root1, dbl_root2, 3.0, (), {"maxiter": 100}),
        ("triple_root_newton", trp_root, trp_root1, None, 1.0, (), {"maxiter": 100}),
        ("triple_root_halley", trp_root, trp_root1, trp_root2, 1.0, (), {"maxiter": 100}),
        ("large_rtol", large_lin, None, None, 0.5e8, (), {"x1": 1.5e8, "tol": 1e-12, "rtol": 1e-8}),
        ("tight_tol_1e15", cubic, cubic1, None, 2.5, (5.0,), {"tol": 1e-15}),
        ("neg_rtol", cubic, None, None, 2.0, (5.0,), {"x1": 2.5, "tol": 1e-8, "rtol": -1.0}),
        ("args3_secant", poly3, None, None, 1.0, (1.0, -1.0, 2.0), {}),
        ("args3_newton", poly3, poly3_d1, None, 1.0, (1.0, -1.0, 2.0), {}),
        ("args3_halley", poly3, poly3_d1, poly3_d2, 1.0, (1.0, -1.0, 2.0), {}),
        ("zero_deriv_iter0_dispF", flat, flat1, None, 0.0, (), {"disp": False}),
        # x0 = 0.0 on zero_slope_later(x): step gives 0 - 2/(-3) = 2/3; let's check x0=-1: f'=0!
        # Wait at x0=2.0 on f(x) = x^3 - 3x + 2, root is 1 and -2; at x0 = 0.5 -> wait
        # For x^3 - 3x + 2: f'(x)=0 at x=1 and x=-1. Start at x0=3 -> avoids, start at sqrt...
        # Or f(x) = (x-1)^2 + 1 -> x0=0 gives f'= -2, p = 0 - 2/-2 = 1 -> iter 1 hits f'=0!
        ("secant_const_dispF", const_fn, None, None, 1.0, (), {"disp": False}),
        ("trans_kepler_secant", kepler, None, None, 1.5, (0.8, 1.2), {}),
        ("trans_kepler_newton", kepler, kepler1, None, 1.5, (0.8, 1.2), {}),
        ("trans_kepler_halley", kepler, kepler1, kepler2, 1.5, (0.8, 1.2), {}),
        ("trans_exp_newton", exp_fn, exp_fn1, None, 1.0, (), {}),
    ]:
        x, r = newton(fn, x0, args=args, fprime=fp, fprime2=fp2, full_output=True, **kw)
        newton_cases[label] = root_result_json(x, r)

    # Multi-step zero-derivative function: f(x) = (x - 1)^2 + 1, x0 = 0.0 -> iter 0 steps to 1.0,
    # iter 1 sees f'(1.0) == 0.0!
    def shift_parabola(x: float) -> float:
        return (x - 1.0) * (x - 1.0) + 1.0

    def shift_parabola1(x: float) -> float:
        return 2.0 * (x - 1.0)

    x, r = newton(shift_parabola, 0.0, fprime=shift_parabola1, full_output=True, disp=False)
    newton_cases["zero_deriv_iter1_dispF"] = root_result_json(x, r)

    # Bare newton returns
    bare_cases["newton_bare_secant"] = scalar_json(newton(cubic, 2.0, args=(5.0,), x1=2.5))
    bare_cases["newton_bare_newton"] = scalar_json(newton(cubic, 2.0, args=(5.0,), fprime=cubic1))
    bare_cases["newton_bare_halley"] = scalar_json(
        newton(cubic, 2.0, args=(5.0,), fprime=cubic1, fprime2=cubic2)
    )

    # Newton disp=True RuntimeErrors
    for ename, fn_call in [
        ("zero_deriv_iter0", lambda: newton(flat, 0.0, fprime=flat1, disp=True)),
        ("zero_deriv_iter1", lambda: newton(shift_parabola, 0.0, fprime=shift_parabola1, disp=True)),
        ("secant_q1_eq_q0", lambda: newton(const_fn, 1.0, disp=True)),
        ("maxiter_exceeded", lambda: newton(flat, 1.0, maxiter=3, disp=True)),
    ]:
        try:
            fn_call()
        except Exception as exc:
            errors[ename] = {"type": type(exc).__name__, "message": str(exc)}

    # root_scalar across all 7 methods + numeric finite-diff edge cases + documented NaN error
    for label, fn, kw in [
        ("rs.bisect", cubic, {"args": (5.0,), "method": "bisect", "bracket": (0.0, 3.0)}),
        ("rs.brentq", cubic, {"args": (5.0,), "method": "brentq", "bracket": (3.0, 0.0)}),
        ("rs.brenth", cubic, {"args": (5.0,), "method": "brenth", "bracket": (0.0, 3.0)}),
        ("rs.ridder", cubic, {"args": (5.0,), "method": "ridder", "bracket": (0.0, 3.0)}),
        ("rs.secant", cubic, {"args": (5.0,), "method": "secant", "x0": 2.0, "x1": 2.6}),
        ("rs.newton_fp", cubic, {"args": (5.0,), "method": "newton", "x0": 0.5, "fprime": cubic1}),
        ("rs.newton_fd_pos", cubic, {"args": (5.0,), "method": "newton", "x0": 2.0}),
        ("rs.newton_fd_zero", cubic, {"args": (5.0,), "method": "newton", "x0": 0.0}),
        ("rs.newton_fd_neg", cubic, {"args": (5.0,), "method": "newton", "x0": -10.0}),
        ("rs.newton_fd_exact", exact_lin, {"method": "newton", "x0": 2.0}),
        ("rs.newton_fd_const", const_fn, {"method": "newton", "x0": 1.0}),
        ("rs.newton_fd_zero_slope", flat, {"method": "newton", "x0": -1e-9}),
        ("rs.halley", cubic, {"args": (5.0,), "method": "halley", "x0": 0.5, "fprime": cubic1, "fprime2": cubic2}),
        ("rs.trans_kepler_brentq", kepler, {"args": (0.8, 1.2), "method": "brentq", "bracket": (0.0, 3.0)}),
        ("rs.trans_kepler_newton_fd", kepler, {"args": (0.8, 1.2), "method": "newton", "x0": 1.5}),
        ("rs.trans_exp_halley", exp_fn, {"method": "halley", "x0": 1.0, "fprime": exp_fn1, "fprime2": exp_fn1}),
    ]:
        res = root_scalar(fn, **kw)
        rs_cases[label] = root_result_json(res.root, res)

    # Check exact sign-mismatch error message from root_scalar bracket
    try:
        root_scalar(cubic, args=(5.0,), method="brentq", bracket=(3.0, 4.0))
    except Exception as exc:
        errors["rs_same_sign"] = {"type": type(exc).__name__, "message": str(exc)}

    mp_roots["kepler"] = scalar_json(
        float(mp.findroot(lambda x: x - mp.mpf("0.8") * mp.sin(x) - mp.mpf("1.2"), mp.mpf("1.5")))
    )
    mp_roots["exp"] = scalar_json(float(mp.log(mp.mpf("3"))))

    return {
        "newton": newton_cases,
        "bare": bare_cases,
        "root_scalar": rs_cases,
        "mpmath_roots": mp_roots,
        "errors": errors,
    }


def generate_minimize_scalar() -> dict[str, Any]:
    """Generate `minimize_scalar.json` for `brent`, `golden`, and `bounded`."""
    def well_left(x: float) -> float:
        return (x + 50.0) * (x + 50.0) + 3.0

    def well_right(x: float) -> float:
        return (x - 50.0) * (x - 50.0) - 2.0

    def quartic(x: float, a: float, b: float) -> float:
        return (x - a) * (x - a) * (x * x + b) + x

    def flat_fn(x: float) -> float:
        return 7.0

    def mono_line(x: float) -> float:
        return 2.0 * x - 1.0

    def nan_mid_brent(x: float) -> float:
        return math.nan if abs(x) < 0.05 else x * x + 1.0

    def nan_bounded_mid(x: float) -> float:
        return math.nan if -0.6 < x < 0.6 else x * x + 1.0

    def nan_bracket_walk(x: float) -> float:
        return math.nan if x > 1.2 else (x - 3.0) * (x - 3.0)

    def quad(x: float) -> float:
        return (x - 2.0) * (x - 2.0) + 1.0

    def edge_left(x: float) -> float:
        return (x + 2.0) * (x + 2.0)

    def edge_right(x: float) -> float:
        return (x - 10.0) * (x - 10.0)

    def cos_well(x: float) -> float:
        return x * x - 3.0 * math.cos(x)

    def exp_well(x: float) -> float:
        return math.exp(x) - 2.0 * x

    def xlogx(x: float) -> float:
        return x * math.log(x)

    cases: dict[str, Any] = {}
    mp_minima: dict[str, Any] = {}
    errors: dict[str, Any] = {}

    for label, fn, kw in [
        ("brent.walk_left", well_left, {}),
        ("brent.walk_right", well_right, {}),
        ("brent.walk_2pt_swap", quad, {"bracket": (0.0, 3.0)}),
        ("brent.walk_2pt_noswap", quad, {"bracket": (3.0, 0.0)}),
        ("brent.bracket3_rev", quad, {"bracket": (5.0, 2.0, -5.0)}),
        ("brent.bracket3_args", quartic, {"bracket": (-4.0, 1.5, 4.0), "args": (1.5, 2.0)}),
        ("brent.tol_precedence", quad, {"tol": 1e-2, "options": {"xtol": 1e-9}}),
        ("brent.tol_fallback", quad, {"tol": 1e-5}),
        ("brent.xtol_zero", quad, {"bracket": (0.0, 2.5, 4.0), "options": {"xtol": 0.0}}),
        ("brent.maxiter_zero", well_right, {"options": {"maxiter": 0}}),
        ("brent.maxiter_one", well_right, {"options": {"maxiter": 1}}),
        ("brent.flat_unbracketed", flat_fn, {}),
        ("brent.nan_walk_unbracketed", nan_bracket_walk, {}),
        ("brent.nan_mid_search", nan_mid_brent, {"bracket": (-2.0, 0.5, 2.0)}),
        ("golden.walk_right", well_right, {"method": "golden"}),
        ("golden.bracket3_args", quartic, {"method": "golden", "bracket": (-4.0, 1.5, 4.0), "args": (1.5, 2.0)}),
        ("golden.tol_precedence", quad, {"method": "golden", "tol": 1e-2, "options": {"xtol": 1e-9}}),
        ("golden.neg_xtol", quad, {"method": "golden", "options": {"xtol": -1.0}}),
        ("golden.maxiter_zero", well_right, {"method": "golden", "options": {"maxiter": 0}}),
        ("golden.maxiter_three", well_right, {"method": "golden", "options": {"maxiter": 3}}),
        ("golden.flat_unbracketed", flat_fn, {"method": "golden", "bracket": (2.0, 3.0)}),
        ("bounded.interior", quad, {"bounds": (-1.0, 5.0)}),
        ("bounded.edge_left", edge_left, {"bounds": (0.0, 5.0)}),
        ("bounded.edge_right", edge_right, {"bounds": (0.0, 5.0)}),
        ("bounded.degenerate_eq", quad, {"bounds": (2.0, 2.0)}),
        ("bounded.neg_bounds", well_left, {"bounds": (-60.0, -40.0)}),
        ("bounded.wide", quad, {"bounds": (-1e4, 1e4), "method": "bounded"}),
        ("bounded.narrow", quad, {"bounds": (1.0, 1.0 + 1e-7), "method": "bounded", "tol": 1e-12}),
        ("bounded.tol_precedence", quad, {"bounds": (-1.0, 5.0), "tol": 1e-1, "options": {"xatol": 1e-9}}),
        ("bounded.maxiter_zero", quad, {"bounds": (-1.0, 5.0), "options": {"maxiter": 0}}),
        ("bounded.maxiter_one", quad, {"bounds": (-1.0, 5.0), "options": {"maxiter": 1}}),
        ("bounded.nan_mid", nan_bounded_mid, {"bounds": (-2.0, 2.0), "method": "bounded"}),
        ("trans.cos_well_brent", cos_well, {"bracket": (-2.0, 0.0, 2.0)}),
        ("trans.exp_well_golden", exp_well, {"method": "golden", "bracket": (-2.0, 0.5, 3.0)}),
        ("trans.xlogx_bounded", xlogx, {"bounds": (0.01, 5.0), "method": "bounded", "options": {"xatol": 1e-12}}),
    ]:
        res = minimize_scalar(fn, **kw)
        cases[label] = min_scalar_json(res)

    for ename, fn_call in [
        ("walk_overflow_monotone", lambda: minimize_scalar(mono_line)),
        ("invalid_bracket3_gt", lambda: minimize_scalar(mono_line, bracket=(0.0, 1.0, 2.0))),
        ("invalid_bracket3_eq", lambda: minimize_scalar(flat_fn, bracket=(0.0, 1.0, 2.0))),
    ]:
        try:
            fn_call()
        except Exception as exc:
            errors[ename] = {"type": type(exc).__name__, "message": str(exc)}

    mp_minima["trans.cos_well_brent"] = {
        "x": scalar_json(0.0),
        "fun": scalar_json(-3.0),
    }
    mp_minima["trans.exp_well_golden"] = {
        "x": scalar_json(float(mp.log(mp.mpf("2")))),
        "fun": scalar_json(float(mp.mpf("2") - mp.mpf("2") * mp.log(mp.mpf("2")))),
    }
    inv_e = mp.exp(mp.mpf("-1"))
    mp_minima["trans.xlogx_bounded"] = {
        "x": scalar_json(float(inv_e)),
        "fun": scalar_json(float(-inv_e)),
    }

    return {
        "cases": cases,
        "mpmath_minima": mp_minima,
        "errors": errors,
    }


def generate_nelder_mead() -> dict[str, Any]:
    """Generate `nelder_mead.json` for `minimize(..., method='Nelder-Mead')`."""
    def q1d(p: np.ndarray) -> float:
        return (p[0] - 3.5) * (p[0] - 3.5) + 2.0

    def beale(p: np.ndarray) -> float:
        x, y = p[0], p[1]
        t1 = 1.5 - x + x * y
        t2 = 2.25 - x + x * y * y
        t3 = 2.625 - x + x * y * y * y
        return t1 * t1 + t2 * t2 + t3 * t3

    def booth(p: np.ndarray) -> float:
        x, y = p[0], p[1]
        t1 = x + 2.0 * y - 7.0
        t2 = 2.0 * x + y - 5.0
        return t1 * t1 + t2 * t2

    def matyas(p: np.ndarray) -> float:
        x, y = p[0], p[1]
        return 0.26 * (x * x + y * y) - 0.48 * x * y

    def himmelblau(p: np.ndarray) -> float:
        x, y = p[0], p[1]
        t1 = x * x + y - 11.0
        t2 = x + y * y - 7.0
        return t1 * t1 + t2 * t2

    def rosen(p: np.ndarray, a: float, b: float) -> float:
        t1 = a - p[0]
        t2 = p[1] - p[0] * p[0]
        return t1 * t1 + b * t2 * t2

    def powell(p: np.ndarray) -> float:
        t1 = p[0] + 10.0 * p[1]
        t2 = p[2] - p[3]
        t3 = p[1] - 2.0 * p[2]
        t4 = p[0] - p[3]
        return t1 * t1 + 5.0 * t2 * t2 + t3 * t3 * t3 * t3 + 10.0 * t4 * t4 * t4 * t4

    def wood(p: np.ndarray) -> float:
        x1, x2, x3, x4 = p[0], p[1], p[2], p[3]
        t1 = x2 - x1 * x1
        t2 = 1.0 - x1
        t3 = x4 - x3 * x3
        t4 = 1.0 - x3
        t5 = x2 + x4 - 2.0
        t6 = x2 - x4
        return (
            100.0 * t1 * t1
            + t2 * t2
            + 90.0 * t3 * t3
            + t4 * t4
            + 10.0 * t5 * t5
            + 0.1 * t6 * t6
        )

    def bowl5(p: np.ndarray) -> float:
        s = 0.0
        for i in range(5):
            d = p[i] - float(i + 1) * 0.5
            s += float(i + 1) * d * d
        for i in range(4):
            s += 0.25 * (p[i] - p[i + 1]) * (p[i] - p[i + 1])
        return s

    # Piecewise function carefully built to force a genuine Nelder-Mead shrink step:
    # Reflection xr=[1,-1] hits y<-0.5 (value >= 10), inside contraction xcc=[0.25,0.5] hits
    # x>0.1 & y>0.2 (value >= 5 > f_worst=3.5), forcing shrink of the non-best vertices.
    def shrink_obj(p: np.ndarray) -> float:
        if p[0] > 0.1 and p[1] > 0.2:
            return 5.0 + p[0] * p[0] + p[1] * p[1]
        if p[1] < -0.5:
            return 10.0 + p[0] * p[0] + p[1] * p[1]
        return p[0] * p[0] + 2.0 * p[1] * p[1] + 0.5 * p[0] + 1.5 * p[1]

    shrink_sim = np.array([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], dtype=float)
    r_shrink1 = minimize(shrink_obj, [0.0, 0.0], method="Nelder-Mead",
                         options={"initial_simplex": shrink_sim, "maxiter": 2})
    assert r_shrink1.nfev == 7, f"expected shrink step (7 evals), got {r_shrink1.nfev}"
    r_shrink_cut = minimize(shrink_obj, [0.0, 0.0], method="Nelder-Mead",
                            options={"initial_simplex": shrink_sim, "maxfev": 6})
    assert r_shrink_cut.nfev == 6 and r_shrink_cut.status == 1

    def nan_after_start(p: np.ndarray) -> float:
        return math.nan if p[0] < -0.5 else (p[0] - 1.0) * (p[0] - 1.0) + p[1] * p[1]

    def trans_bowl(p: np.ndarray) -> float:
        return (p[0] - 1.0) * (p[0] - 1.0) + (p[1] + 0.5) * (p[1] + 0.5) + math.cos(p[0] * p[1])

    def bowl3(p: np.ndarray) -> float:
        return (p[0] - 1.0) ** 2 + (p[1] + 2.0) ** 2 + (p[2] - 3.0) ** 2

    def make_centroid_sym():
        offs = []
        for dy in range(-3, 4):
            for dx in range(-3, 4):
                if dy > 0 or (dy == 0 and dx > 0):
                    offs.append((float(dx), float(dy)))
        offs_arr = np.array(offs, dtype=np.float64)

        def img(px: np.ndarray, py: np.ndarray) -> np.ndarray:
            g1 = np.exp(-0.5 * (((px - 12.34) ** 2 + (py - 15.67) ** 2) / (1.8**2)))
            g2 = 0.05 * np.exp(-0.5 * (((px - 13.2) ** 2 + (py - 16.1) ** 2) / (1.2**2)))
            return g1 + g2

        def obj(p: np.ndarray) -> float:
            diff = img(p[0] + offs_arr[:, 0], p[1] + offs_arr[:, 1]) - img(
                p[0] - offs_arr[:, 0], p[1] - offs_arr[:, 1]
            )
            return float(np.sum(diff * diff))

        return obj

    centroid_sym = make_centroid_sym()

    cases: dict[str, Any] = {}
    specs = [
        ("1d_plain", q1d, [0.0], (), "Nelder-Mead", None, None, {}),
        ("1d_adaptive", q1d, [-5.0], (), "Nelder-Mead", None, None, {"adaptive": True, "xatol": 1e-8}),
        ("beale", beale, [1.0, 1.0], (), "Nelder-Mead", None, None, {"xatol": 1e-8, "fatol": 1e-8}),
        ("booth", booth, [0.0, 0.0], (), "Nelder-Mead", None, None, {}),
        ("matyas", matyas, [-3.0, 4.0], (), "Nelder-Mead", None, None, {}),
        ("himmelblau", himmelblau, [2.0, 1.0], (), "Nelder-Mead", None, None, {}),
        ("rosen_zero_neg", rosen, [0.0, -0.5], (1.0, 100.0), "nelder-mead", 1e-6, None, {}),
        ("powell_4d", powell, [3.0, -1.0, 0.0, 1.0], (), "Nelder-Mead", None, None,
         {"xatol": 1e-6, "fatol": 1e-6, "maxiter": 600, "maxfev": 1000}),
        ("wood_4d_adaptive", wood, [-3.0, -1.0, -3.0, -1.0], (), "Nelder-Mead", None, None,
         {"adaptive": True, "xatol": 1e-6, "fatol": 1e-6}),
        ("bowl5_plain", bowl5, [0.0, 0.0, 0.0, 0.0, 0.0], (), "Nelder-Mead", None, None,
         {"xatol": 1e-6, "fatol": 1e-6}),
        ("bowl5_adaptive", bowl5, [0.0, 0.0, 0.0, 0.0, 0.0], (), "Nelder-Mead", None, None,
         {"adaptive": True, "xatol": 1e-6, "fatol": 1e-6}),
        ("shrink_step", shrink_obj, [0.0, 0.0], (), "Nelder-Mead", None, None,
         {"initial_simplex": shrink_sim, "maxiter": 6}),
        ("shrink_mid_maxfev", shrink_obj, [0.0, 0.0], (), "Nelder-Mead", None, None,
         {"initial_simplex": shrink_sim, "maxfev": 6}),
        ("tol_xatol_prec", booth, [0.0, 0.0], (), "Nelder-Mead", 1e-2, None, {"xatol": 1e-8}),
        ("tol_fatol_prec", booth, [0.0, 0.0], (), "Nelder-Mead", 1e-2, None, {"fatol": 1e-8}),
        ("maxfev_only", rosen, [-1.2, 1.0], (1.0, 100.0), "Nelder-Mead", None, None, {"maxfev": 250}),
        ("maxiter_only", rosen, [-1.2, 1.0], (1.0, 100.0), "Nelder-Mead", None, None, {"maxiter": 150}),
        ("maxfev_zero", q1d, [1.0], (), "Nelder-Mead", None, None, {"maxfev": 0}),
        ("maxfev_one", booth, [0.0, 0.0], (), "Nelder-Mead", None, None, {"maxfev": 1}),
        ("maxiter_zero", booth, [0.0, 0.0], (), "Nelder-Mead", None, None, {"maxiter": 0}),
        ("maxiter_one", booth, [0.0, 0.0], (), "Nelder-Mead", None, None, {"maxiter": 1}),
        ("init_simplex_adaptive_args", rosen, [0.0, 0.0], (1.5, 50.0), "Nelder-Mead", None, None,
         {"adaptive": True, "initial_simplex": np.array([[0.0, 0.0], [1.2, 0.0], [0.0, 1.8]])}),
        ("nan_vertex", nan_after_start, [0.0, 0.0], (), "Nelder-Mead", None, None,
         {"initial_simplex": np.array([[0.0, 0.0], [1.0, 0.0], [-1.0, 1.0]]), "maxiter": 3}),
        ("trans_bowl", trans_bowl, [0.2, -0.1], (), "Nelder-Mead", None, None,
         {"xatol": 1e-9, "fatol": 1e-9}),
        ("bounded_rosen_interior", rosen, [0.0, 0.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([-2.0, -2.0], [2.0, 2.0]), {}),
        ("bounded_rosen_active", rosen, [0.0, 0.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([-1.0, -1.0], [0.7, 0.6]), {}),
        ("bounded_oob_x0", rosen, [-5.0, 5.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([-1.5, -1.5], [2.0, 2.0]), {}),
        ("bounded_oob_simplex_reflect", bowl3, [0.0, 0.0, 0.0], (), "Nelder-Mead", None,
         Bounds([-0.5, -3.0, 0.0], [1.5, -1.0, 4.0]),
         {"initial_simplex": np.array([[2.0, -2.0, 3.0], [4.5, -2.0, 3.0], [0.0, -5.0, 5.0], [1.0, 1.0, -1.0]])}),
        ("bounded_half_inf", rosen, [5.0, 5.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([1.2, -math.inf], [math.inf, 1.2]), {}),
        ("bounded_eq_partial", rosen, [0.0, 0.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([0.5, -2.0], [0.5, 2.0]), {}),
        ("bounded_eq_all", rosen, [0.0, 0.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([0.5, 0.25], [0.5, 0.25]), {}),
        ("bounded_bcast_len1", rosen, [0.0, 0.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([0.0], [2.0]), {}),
        ("bounded_nan_lb", rosen, [0.0, 0.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([math.nan, 0.0], [2.0, 2.0]), {}),
        ("bounded_nan_ub", rosen, [0.0, 0.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([0.0, 0.0], [math.nan, 2.0]), {}),
        ("bounded_hit_maxfev", rosen, [-1.2, 1.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([-2.0, -2.0], [2.0, 2.0]), {"maxfev": 20}),
        ("bounded_hit_maxiter", rosen, [-1.2, 1.0], (1.0, 100.0), "Nelder-Mead", None,
         Bounds([-2.0, -2.0], [2.0, 2.0]), {"maxiter": 15}),
        ("bounded_centroid_sym", centroid_sym, [12.0, 15.0], (), "Nelder-Mead", None,
         Bounds([0.0, 0.0], [24.0, 24.0]), {}),
    ]
    for name, fn, x0, args, method, tol, bounds, opts in specs:
        kw: dict[str, Any] = {"args": args, "method": method, "options": opts}
        if tol is not None:
            kw["tol"] = tol
        if bounds is not None:
            kw["bounds"] = bounds
        res = minimize(fn, np.array(x0, dtype=float), **kw)
        cases[name] = nm_result_json(res)

    return {"cases": cases}


def generate_least_squares_cf() -> dict[str, Any]:
    """Generate `least_squares_cf.json` for `least_squares(method='lm')` and `curve_fit`."""
    # Moré-Garbow-Hillstrom problems
    def freud_roth(x: np.ndarray) -> np.ndarray:
        f0 = -13.0 + x[0] + ((5.0 - x[1]) * x[1] - 2.0) * x[1]
        f1 = -29.0 + x[0] + ((x[1] + 1.0) * x[1] - 14.0) * x[1]
        return np.array([f0, f1])

    def brown_bad(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] - 1e6, x[1] - 2e-6, x[0] * x[1] - 2.0])

    def beale_res(x: np.ndarray) -> np.ndarray:
        return np.array([
            1.5 - x[0] * (1.0 - x[1]),
            2.25 - x[0] * (1.0 - x[1] * x[1]),
            2.625 - x[0] * (1.0 - x[1] * x[1] * x[1]),
        ])

    def powell_res(x: np.ndarray) -> np.ndarray:
        return np.array([
            x[0] + 10.0 * x[1],
            math.sqrt(5.0) * (x[2] - x[3]),
            (x[1] - 2.0 * x[2]) ** 2,
            math.sqrt(10.0) * ((x[0] - x[3]) ** 2),
        ])

    def wood_res(x: np.ndarray) -> np.ndarray:
        return np.array([
            10.0 * (x[1] - x[0] * x[0]),
            1.0 - x[0],
            math.sqrt(90.0) * (x[3] - x[2] * x[2]),
            1.0 - x[2],
            math.sqrt(10.0) * (x[1] + x[3] - 2.0),
            (x[1] - x[3]) / math.sqrt(10.0),
        ])

    kow_y = np.array([0.1957, 0.1947, 0.1735, 0.1600, 0.0844, 0.0627,
                      0.0456, 0.0342, 0.0323, 0.0235, 0.0246])
    kow_u = np.array([4.0, 2.0, 1.0, 0.5, 0.25, 0.167, 0.125, 0.1, 0.0833, 0.0714, 0.0625])

    def kowalik(x: np.ndarray) -> np.ndarray:
        u = kow_u
        return kow_y - x[0] * (u * u + u * x[1]) / (u * u + u * x[2] + x[3])

    bard_y = np.array([0.14, 0.18, 0.22, 0.25, 0.29, 0.32, 0.35, 0.39,
                       0.37, 0.58, 0.73, 0.96, 1.34, 2.10, 4.39])

    def bard(x: np.ndarray) -> np.ndarray:
        i = np.arange(1, 16, dtype=float)
        u = i
        v = 16.0 - i
        w = np.minimum(u, v)
        return bard_y - (x[0] + u / (v * x[1] + w * x[2]))

    def scaled_tiny(x: np.ndarray) -> np.ndarray:
        return np.array([1e-120 * (x[0] - 2.0), 1e-120 * (x[1] + 3.0), 1e-120 * (x[0] + x[1])])

    def scaled_giant(x: np.ndarray) -> np.ndarray:
        return np.array([1e120 * (x[0] - 2.0), 1e120 * (x[1] + 3.0), 1e120 * (x[0] + x[1])])

    def lin2(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] * x[0] + x[1] - 1.0, x[0] + x[1] * x[1] - 2.0, x[0] - x[1]])

    def exact0(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] - 1.0, x[1] - 2.0])

    def rank_def(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] + x[1] - 2.0, 2.0 * (x[0] + x[1]) - 4.0, x[2] * 0.0 + 1.0])

    def exp_fit_lsq(p: np.ndarray, t: np.ndarray, y: np.ndarray) -> np.ndarray:
        return p[0] * np.exp(-p[1] * t) + p[2] - y

    def nan_start(x: np.ndarray) -> np.ndarray:
        return np.array([math.nan, x[1]])

    def inf_start(x: np.ndarray) -> np.ndarray:
        return np.array([math.inf, x[1]])

    lsq_cases: dict[str, Any] = {}
    lsq_errors: dict[str, Any] = {}

    t_exp = 0.2 * np.arange(10, dtype=float)
    y_exp = 2.5 * np.exp(-0.7 * t_exp) + 0.3 + 0.01 * np.sin(np.arange(10, dtype=float))

    eps = float(np.finfo(float).eps)
    lsq_specs = [
        ("mgh_freud_roth", freud_roth, [0.5, -2.0], {}),
        ("mgh_brown_bad", brown_bad, [1.0, 1.0], {}),
        ("mgh_beale", beale_res, [1.0, 1.0], {}),
        ("mgh_powell", powell_res, [3.0, -1.0, 0.0, 1.0], {}),
        ("mgh_wood", wood_res, [-3.0, -1.0, -3.0, -1.0], {}),
        ("mgh_kowalik", kowalik, [0.25, 0.39, 0.415, 0.39], {}),
        ("mgh_bard", bard, [1.0, 1.0, 1.0], {}),
        ("scale_dwarf", scaled_tiny, [0.0, 0.0], {}),
        ("scale_giant", scaled_giant, [0.0, 0.0], {}),
        ("status_0_max_nfev", kowalik, [0.25, 0.39, 0.415, 0.39], {"max_nfev": 3}),
        ("status_1_exact_zero", exact0, [1.0, 2.0], {}),
        ("status_1_gtol", lin2, [0.5, 0.5], {"ftol": 1e-15, "xtol": 1e-15, "gtol": 1e-4}),
        ("status_2_ftol", lin2, [0.5, 0.5], {"ftol": 1e-4, "xtol": 1e-15, "gtol": 1e-15}),
        ("status_3_xtol", lin2, [0.5, 0.5], {"ftol": 1e-15, "xtol": 1e-4, "gtol": 1e-15}),
        ("status_4_ftol_xtol", lin2, [0.5, 0.5], {"ftol": 1e-4, "xtol": 1e-2, "gtol": 1e-15}),
        ("tol_at_eps", lin2, [0.5, 0.5], {"ftol": eps, "xtol": eps, "gtol": eps}),
        ("diff_step_zero_x0", lin2, [0.0, 0.0], {"diff_step": 1e-4}),
        ("diff_step_small_x0", lin2, [0.1, -0.2], {"diff_step": 1e-4}),
        ("diff_step_neg_large", lin2, [-5.0, 0.0], {"diff_step": 1e-6}),
        ("diff_step_tiny_fallback", lin2, [1.0, 2.0], {"diff_step": 1e-18}),
        ("rank_def_collinear", rank_def, [0.0, 0.0, 1.0], {}),
        ("trans_exp", exp_fit_lsq, [1.0, 1.0, 0.0], {"args": (t_exp, y_exp)}),
    ]
    statuses_seen = set()
    for name, fn, x0, kw in lsq_specs:
        res = least_squares(fn, np.array(x0, dtype=float), method="lm", **kw)
        lsq_cases[name] = lsq_result_json(res)
        statuses_seen.add(int(res.status))
    assert statuses_seen == {0, 1, 2, 3, 4}, f"missing lsq status: {statuses_seen}"

    for ename, fn_call in [
        ("nan_initial", lambda: least_squares(nan_start, [1.0, 1.0], method="lm")),
        ("inf_initial", lambda: least_squares(inf_start, [1.0, 1.0], method="lm")),
    ]:
        try:
            fn_call()
        except Exception as exc:
            lsq_errors[ename] = {"type": type(exc).__name__, "message": str(exc)}

    # curve_fit cases
    def poly_scaled(x: np.ndarray, a: float, b: float, c: float, d: float) -> np.ndarray:
        return a + b * (x * 1e-4) + c * (x * 1e2) + d * (x * x)

    def exp_model(x: np.ndarray, a: float, b: float, c: float) -> np.ndarray:
        return a * np.exp(-b * x) + c

    def gauss_model(x: np.ndarray, amp: float, mu: float, sig: float) -> np.ndarray:
        z = (x - mu) / sig
        return amp * np.exp(-0.5 * z * z)

    def line_model(x: np.ndarray, a: float, b: float) -> np.ndarray:
        return a * x + b

    def singular_model(x: np.ndarray, a: float, b: float) -> np.ndarray:
        return (a + b) * x

    # Verify non-trivial QR column pivoting on poly_scaled
    idx_qr = np.arange(12, dtype=float)
    x_qr = 0.5 + 0.375 * idx_qr
    y_qr = poly_scaled(x_qr, 1.0, 2.0, 0.5, -0.3) + 0.02 * (((idx_qr * idx_qr * 7.0) % 11.0) / 5.0 - 1.0)
    _, _, info_qr, _, _ = leastsq(
        lambda p: poly_scaled(x_qr, *p) - y_qr,
        np.array([1.0, 1.0, 1.0, 1.0]),
        full_output=True,
    )
    assert list(info_qr["ipvt"]) != [1, 2, 3, 4], f"expected nontrivial ipvt, got {info_qr['ipvt']}"

    x5 = np.array([0.0, 1.0, 2.0, 3.0, 4.0])
    y5 = np.array([1.1, 2.9, 5.2, 7.1, 8.8])
    s5 = np.array([0.1, 0.2, 0.1, 0.3, 0.2])

    x2 = np.array([0.0, 1.0])
    y2 = np.array([1.0, 3.0])
    s2 = np.array([0.5, 0.5])

    x_g = -2.0 + 5.0 * np.arange(15, dtype=float) / 14.0
    y_g = gauss_model(x_g, 4.0, 0.5, 1.2) + 0.02 * (
        ((np.arange(15) ** 2 * 5) % 9) / 4.0 - 1.0
    )
    s_g = 0.05 + 0.01 * (np.arange(15) % 4)

    cf_cases: dict[str, Any] = {}
    cf_errors: dict[str, Any] = {}

    cf_specs = [
        ("pivot4_plain", poly_scaled, x_qr, y_qr, [1.0, 1.0, 1.0, 1.0], {}),
        ("line_sigma_rel", line_model, x5, y5, [1.0, 1.0], {"sigma": s5, "absolute_sigma": False}),
        ("line_sigma10x_rel", line_model, x5, y5, [1.0, 1.0], {"sigma": 10.0 * s5, "absolute_sigma": False}),
        ("line_sigma_abs", line_model, x5, y5, [1.0, 1.0], {"sigma": s5, "absolute_sigma": True}),
        ("m_eq_n_rel", line_model, x2, y2, [1.0, 1.0], {"absolute_sigma": False}),
        ("m_eq_n_abs", line_model, x2, y2, [1.0, 1.0], {"sigma": s2, "absolute_sigma": True}),
        ("exact_zero_rel", line_model, x5, 2.0 * x5 + 1.0, [1.0, 1.0], {"absolute_sigma": False}),
        ("exact_zero_abs", line_model, x5, 2.0 * x5 + 1.0, [1.0, 1.0], {"sigma": s5, "absolute_sigma": True}),
        ("singular_jac", singular_model, x5, 2.0 * x5, [1.0, 1.0], {}),
        ("custom_epsfcn_factor", line_model, x5, y5, [1.0, 1.0], {"epsfcn": 1e-8, "factor": 10.0}),
        ("trans_exp_sigma", exp_model, t_exp, y_exp, [1.0, 1.0, 0.0], {"sigma": 0.02 + 0.005 * t_exp}),
        ("trans_gauss", gauss_model, x_g, y_g, [3.0, 0.2, 1.0], {"sigma": s_g, "absolute_sigma": True}),
    ]
    for name, fn, xd, yd, p0, kw in cf_specs:
        popt, pcov = curve_fit(fn, xd, yd, p0=np.array(p0, dtype=float), method="lm", **kw)
        cf_cases[name] = {
            "popt": arr_json(popt),
            "pcov": arr_json(pcov),
        }

    # Check RuntimeError paths & messages
    def exact_match_model(x: np.ndarray, a: float, b: float) -> np.ndarray:
        return a * x + b

    for ename, fn_call in [
        ("maxfev_hit", lambda: curve_fit(exp_model, t_exp, y_exp, p0=[1.0, 1.0, 0.0], method="lm", maxfev=5)),
        ("improper_factor0", lambda: curve_fit(line_model, x5, y5, p0=[1.0, 1.0], method="lm", factor=0.0)),
        ("tol_zero_info6", lambda: curve_fit(line_model, x5, y5, p0=[1.0, 1.0], method="lm", ftol=0.0, xtol=0.0, gtol=0.0)),
    ]:
        try:
            res_cf = fn_call()
            # Store whether SciPy succeeded instead of raising (e.g. info 6/7/8)
            cf_errors[ename] = {"raised": False, "popt": arr_json(res_cf[0])}
        except Exception as exc:
            cf_errors[ename] = {"raised": True, "type": type(exc).__name__, "message": str(exc)}

    return {
        "least_squares": lsq_cases,
        "lsq_errors": lsq_errors,
        "curve_fit": cf_cases,
        "cf_errors": cf_errors,
    }


def generate_trf() -> dict[str, Any]:
    """Generate `trf.json` for `least_squares(..., method='trf')`."""
    def rosen(x: np.ndarray) -> np.ndarray:
        return np.array([10.0 * (x[1] - x[0] * x[0]), 1.0 - x[0]])

    def rosen_jac(x: np.ndarray) -> np.ndarray:
        return np.array([[-20.0 * x[0], 10.0], [-1.0, 0.0]])

    def freud_roth(x: np.ndarray) -> np.ndarray:
        f0 = -13.0 + x[0] + ((5.0 - x[1]) * x[1] - 2.0) * x[1]
        f1 = -29.0 + x[0] + ((x[1] + 1.0) * x[1] - 14.0) * x[1]
        return np.array([f0, f1])

    def brown_bad(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] - 1e6, x[1] - 2e-6, x[0] * x[1] - 2.0])

    def beale_res(x: np.ndarray) -> np.ndarray:
        return np.array([
            1.5 - x[0] * (1.0 - x[1]),
            2.25 - x[0] * (1.0 - x[1] * x[1]),
            2.625 - x[0] * (1.0 - x[1] * x[1] * x[1]),
        ])

    def powell_res(x: np.ndarray) -> np.ndarray:
        return np.array([
            x[0] + 10.0 * x[1],
            math.sqrt(5.0) * (x[2] - x[3]),
            (x[1] - 2.0 * x[2]) ** 2,
            math.sqrt(10.0) * ((x[0] - x[3]) ** 2),
        ])

    def wood_res(x: np.ndarray) -> np.ndarray:
        return np.array([
            10.0 * (x[1] - x[0] * x[0]),
            1.0 - x[0],
            math.sqrt(90.0) * (x[3] - x[2] * x[2]),
            1.0 - x[2],
            math.sqrt(10.0) * (x[1] + x[3] - 2.0),
            (x[1] - x[3]) / math.sqrt(10.0),
        ])

    kow_y = np.array([
        0.1957, 0.1947, 0.1735, 0.1600, 0.0844, 0.0627,
        0.0456, 0.0342, 0.0323, 0.0235, 0.0246,
    ])
    kow_u = np.array([4.0, 2.0, 1.0, 0.5, 0.25, 0.167, 0.125, 0.1, 0.0833, 0.0714, 0.0625])

    def kowalik(x: np.ndarray) -> np.ndarray:
        return kow_y - x[0] * (kow_u * kow_u + kow_u * x[1]) / (kow_u * kow_u + kow_u * x[2] + x[3])

    bard_y = np.array([
        0.14, 0.18, 0.22, 0.25, 0.29, 0.32, 0.35, 0.39,
        0.37, 0.58, 0.73, 0.96, 1.34, 2.10, 4.39,
    ])

    def bard(x: np.ndarray) -> np.ndarray:
        i = np.arange(1, 16, dtype=float)
        u = i
        v = 16.0 - i
        w = np.minimum(u, v)
        return bard_y - (x[0] + u / (v * x[1] + w * x[2]))

    def scaled_tiny(x: np.ndarray) -> np.ndarray:
        return np.array([1e-120 * (x[0] - 2.0), 1e-120 * (x[1] + 3.0), 1e-120 * (x[0] + x[1])])

    def scaled_giant(x: np.ndarray) -> np.ndarray:
        return np.array([1e120 * (x[0] - 2.0), 1e120 * (x[1] + 3.0), 1e120 * (x[0] + x[1])])

    def scaled_med(x: np.ndarray) -> np.ndarray:
        return np.array([1e40 * (x[0] - 2.0), 1e40 * (x[1] + 3.0), 1e40 * (x[0] + x[1])])

    def underdet_circle(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] * x[0] + x[1] * x[1] - 1.0])

    def rank_def(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] + x[1] - 2.0, 2.0 * (x[0] + x[1]) - 4.0, x[2] * 0.0 + 1.0])

    def empty_x_res(x: np.ndarray) -> np.ndarray:
        return np.array([1.0])

    def empty_res(x: np.ndarray) -> np.ndarray:
        return np.array([], dtype=float)

    def lin2(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] * x[0] + x[1] - 1.0, x[0] + x[1] * x[1] - 2.0, x[0] - x[1]])

    def exact0(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] - 1.0, x[1] - 2.0])

    def diff_box(x: np.ndarray) -> np.ndarray:
        return np.array([x[0] * x[0] - 0.01, (x[1] - 0.5) * (x[1] - 0.5) + x[0]])

    def scaled_pair(x: np.ndarray) -> np.ndarray:
        return np.array([1e3 * (x[0] - 0.5), 1e-3 * (x[1] + 2.0)])

    def scaled_pair_jac(x: np.ndarray) -> np.ndarray:
        return np.array([[1e3, 0.0], [0.0, 1e-3]])

    t_out = np.linspace(0.0, 10.0, 15)
    y_out = np.array([
        2.5, 2.2, 1.8, 1.5, 5.0, 1.1, 0.9, 0.8, 0.7, 3.5, 0.6, 0.55, 0.52, 0.51, 0.5,
    ])

    def exp_out_res(x: np.ndarray, tv: np.ndarray, yv: np.ndarray) -> np.ndarray:
        return x[0] + x[1] * np.exp(x[2] * tv) - yv

    def exp_out_jac(x: np.ndarray, tv: np.ndarray, yv: np.ndarray) -> np.ndarray:
        e = np.exp(x[2] * tv)
        return np.column_stack([np.ones_like(tv), e, x[1] * tv * e])

    xs_g, ys_g = np.meshgrid(np.arange(7, dtype=float), np.arange(7, dtype=float))
    xs_f = xs_g.ravel()
    ys_f = ys_g.ravel()
    k_idx = np.arange(len(xs_f), dtype=float)
    img_g = (
        10.0 * np.exp(-0.5 * (((xs_f - 3.2) / 1.2) ** 2 + ((ys_f - 2.8) / 1.0) ** 2))
        + 0.05 * (((k_idx * 7.0) % 11.0) / 5.0 - 1.0)
    )

    def gauss2d_res(p: np.ndarray, xg: np.ndarray, yg: np.ndarray, data: np.ndarray) -> np.ndarray:
        dx = (xg - p[1]) / p[3]
        dy = (yg - p[2]) / p[4]
        return p[0] * np.exp(-0.5 * (dx * dx + dy * dy)) - data

    def gauss2d_jac(
        p: np.ndarray, xg: np.ndarray, yg: np.ndarray, data: np.ndarray
    ) -> np.ndarray:
        ux = (xg - p[1]) / p[3]
        uy = (yg - p[2]) / p[4]
        e = np.exp(-0.5 * (ux * ux + uy * uy))
        m = p[0] * e
        return np.column_stack(
            [e, m * ux / p[3], m * uy / p[4], m * ux * ux / p[3], m * uy * uy / p[4]]
        )

    b_act = ([-math.inf, 1.5], [math.inf, math.inf])
    b_tight = ([0.49999999999, 0.49999999999], [0.50000000001, 0.50000000001])
    b_kow = ([0.0, 0.0, 0.0, 0.0], [0.5, 0.5, 0.5, 0.5])
    b_psf = ([0.0, 0.0, 0.0, 0.1, 0.1], [100.0, 6.0, 6.0, 5.0, 5.0])
    specs: list[tuple[str, Any, list[float], dict[str, Any]]] = [
        ("rosen_unbounded_fd", rosen, [-1.2, 1.0], {}),
        ("rosen_unbounded_jac", rosen, [-1.2, 1.0], {"jac": rosen_jac}),
        ("rosen_default_method", rosen, [-1.2, 1.0], {}),
        ("rosen_bounded_active_jac", rosen, [2.0, 2.0], {"jac": rosen_jac, "bounds": b_act}),
        ("rosen_bounded_active_fd", rosen, [2.0, 2.0], {"bounds": b_act}),
        ("rosen_x0_on_bound", rosen, [0.0, 0.0], {"bounds": ([0.0, 0.0], [0.5, 0.5])}),
        ("rosen_bcast_bounds_fd", rosen, [0.2, 0.6], {"bounds": (0.0, 0.75)}),
        ("rosen_tight_bounds_fd", rosen, [0.5, 0.5], {"bounds": b_tight}),
        ("mgh_freud_roth", freud_roth, [0.5, -2.0], {}),
        ("mgh_brown_bad_fd", brown_bad, [1.0, 1.0], {}),
        ("mgh_beale", beale_res, [1.0, 1.0], {}),
        ("mgh_powell", powell_res, [3.0, -1.0, 0.0, 1.0], {}),
        ("mgh_wood", wood_res, [-3.0, -1.0, -3.0, -1.0], {}),
        ("mgh_kowalik", kowalik, [0.25, 0.39, 0.415, 0.39], {}),
        ("mgh_kowalik_bounded", kowalik, [0.25, 0.39, 0.415, 0.39], {"bounds": b_kow}),
        ("mgh_bard", bard, [1.0, 1.0, 1.0], {}),
        ("scale_tiny", scaled_tiny, [0.0, 0.0], {}),
        ("scale_giant", scaled_giant, [0.0, 0.0], {}),
        ("scale_med_giant", scaled_med, [0.0, 0.0], {}),
        (
            "underdetermined_m1_n2",
            underdet_circle,
            [0.5, 0.5],
            {"bounds": ([0.0, 0.0], [1.0, 1.0])},
        ),
        ("rank_deficient", rank_def, [0.0, 0.0, 1.0], {"tr_solver": "exact"}),
        ("empty_x0", empty_x_res, [], {}),
        ("empty_res", empty_res, [1.0, 2.0], {}),
        (
            "loss_soft_l1_bounded",
            exp_out_res,
            [1.0, 1.0, 0.0],
            {
                "loss": "soft_l1",
                "f_scale": 0.1,
                "bounds": ([0.0, 0.0, -0.25], [2.0, 5.0, 0.0]),
                "args": (t_out, y_out),
            },
        ),
        ("xscale_vec", rosen, [-1.2, 1.0], {"x_scale": [10.0, 0.1]}),
        ("xscale_bcast", rosen, [-1.2, 1.0], {"x_scale": 5.0}),
        (
            "xscale_bounded_jac",
            scaled_pair,
            [0.0, 0.0],
            {
                "jac": scaled_pair_jac,
                "x_scale": [1e-3, 1e3],
                "bounds": ([-1.0, -1.0], [0.4, 1.0]),
            },
        ),
        ("status_0_max_nfev", kowalik, [0.25, 0.39, 0.415, 0.39], {"max_nfev": 3}),
        ("status_1_exact", exact0, [1.0, 2.0], {}),
        ("status_1_gtol", lin2, [0.5, 0.5], {"ftol": 1e-15, "xtol": 1e-15, "gtol": 1e-4}),
        ("status_2_ftol", lin2, [0.5, 0.5], {"ftol": 1e-4, "xtol": 1e-15, "gtol": 1e-15}),
        ("status_3_xtol", lin2, [0.5, 0.5], {"ftol": 1e-15, "xtol": 1e-4, "gtol": 1e-15}),
        ("status_4_ftol_xtol", lin2, [0.5, 0.5], {"ftol": 1e-4, "xtol": 1e-2, "gtol": 1e-15}),
        ("tol_none_ftol", lin2, [0.5, 0.5], {"ftol": None, "xtol": 1e-8, "gtol": 1e-8}),
        ("tol_none_xtol_gtol", lin2, [0.5, 0.5], {"ftol": 1e-8, "xtol": None, "gtol": None}),
        (
            "diff_step_bounded",
            diff_box,
            [0.0, 0.5],
            {"bounds": ([0.0, 0.0], [1.0, 1.0]), "diff_step": 1e-5},
        ),
        (
            "photutils_gauss2d_fd",
            gauss2d_res,
            [8.0, 3.0, 3.0, 1.5, 1.5],
            {"args": (xs_f, ys_f, img_g), "bounds": b_psf},
        ),
        (
            "photutils_gauss2d_jac",
            gauss2d_res,
            [8.0, 3.0, 3.0, 1.5, 1.5],
            {"jac": gauss2d_jac, "args": (xs_f, ys_f, img_g), "bounds": b_psf},
        ),
    ]
    for lname in ("linear", "soft_l1", "huber", "cauchy", "arctan"):
        kw_fd = {"loss": lname, "f_scale": 0.1, "args": (t_out, y_out)}
        kw_jac = {"jac": exp_out_jac, **kw_fd}
        specs.append((f"loss_{lname}_fd", exp_out_res, [1.0, 1.0, 0.0], kw_fd))
        specs.append((f"loss_{lname}_jac", exp_out_res, [1.0, 1.0, 0.0], kw_jac))

    cases: dict[str, Any] = {}
    statuses_seen = set()
    for name, fn, x0, kw in specs:
        res = least_squares(fn, np.array(x0, dtype=float), method="trf", **kw)
        entry = lsq_result_json(res)
        # Note: SciPy trf_no_bounds leaves active_mask float; normalize to int for typed Baryon API.
        cases[name] = entry
        statuses_seen.add(int(res.status))
    assert statuses_seen == {0, 1, 2, 3, 4}, f"missing trf status: {statuses_seen}"

    errors: dict[str, Any] = {}
    err_calls = [
        (
            "nan_initial",
            lambda: least_squares(lambda x: np.array([math.nan, x[1]]), [1.0, 1.0], method="trf"),
        ),
        (
            "inf_initial",
            lambda: least_squares(lambda x: np.array([math.inf, x[1]]), [1.0, 1.0], method="trf"),
        ),
        (
            "nonfinite_step",
            lambda: least_squares(
                lambda x: np.array([math.inf if x[0] > 0.5 else x[0] - 1.0, x[1]]),
                [0.0, 0.0],
                method="trf",
            ),
        ),
    ]
    for ename, fn_call in err_calls:
        try:
            fn_call()
        except Exception as exc:
            errors[ename] = {"type": type(exc).__name__, "message": str(exc)}

    return {"cases": cases, "errors": errors}


def generate_lbfgsb() -> dict[str, Any]:
    """Generate `lbfgsb.json` for `minimize(..., method='L-BFGS-B')`."""
    def rosen_2d(p: np.ndarray, a: float = 1.0, b: float = 100.0) -> float:
        t1 = a - p[0]
        t2 = p[1] - p[0] * p[0]
        return float(t1 * t1 + b * t2 * t2)

    def rosen_2d_jac(p: np.ndarray, a: float = 1.0, b: float = 100.0) -> np.ndarray:
        return np.array([
            -4.0 * b * p[0] * (p[1] - p[0] * p[0]) - 2.0 * (a - p[0]),
            2.0 * b * (p[1] - p[0] * p[0]),
        ], dtype=np.float64)

    def rosen_nd(p: np.ndarray) -> float:
        return float(sum(100.0 * (p[1:] - p[:-1] ** 2) ** 2 + (1.0 - p[:-1]) ** 2))

    def bowl_3d(p: np.ndarray) -> float:
        t = np.array([1.0, -2.0, 3.0], dtype=np.float64)
        d = p - t
        return float(np.dot(d, d))

    def bowl_3d_jac(p: np.ndarray) -> np.ndarray:
        t = np.array([1.0, -2.0, 3.0], dtype=np.float64)
        return 2.0 * (p - t)

    def quad_1d(p: np.ndarray) -> float:
        return float((p[0] - 3.0) ** 2 + 1.5)

    def quad_1d_jac(p: np.ndarray) -> np.ndarray:
        return np.array([2.0 * (p[0] - 3.0)], dtype=np.float64)

    def empty_0d(p: np.ndarray) -> float:
        return 3.5

    def empty_0d_jac(p: np.ndarray) -> np.ndarray:
        return np.array([], dtype=np.float64)

    def nonsmooth_fun(p: np.ndarray) -> float:
        val = float((p[0] - 1.0) ** 2 + (p[1] - 1.0) ** 2)
        if p[0] > 0.1 or p[1] > 0.1:
            val += 100.0
        return val

    def nonsmooth_jac(p: np.ndarray) -> np.ndarray:
        return np.array([2.0 * (p[0] - 1.0), 2.0 * (p[1] - 1.0)], dtype=np.float64)

    offs = []
    for dy in range(-3, 4):
        for dx in range(-3, 4):
            if dy > 0 or (dy == 0 and dx > 0):
                offs.append((float(dx), float(dy)))
    offs_arr = np.array(offs, dtype=np.float64)

    def img_and_deriv(px: np.ndarray, py: np.ndarray):
        e1 = np.exp(-0.5 * (((px - 12.34) ** 2 + (py - 15.67) ** 2) / (1.8**2)))
        d1x = e1 * (-(px - 12.34) / (1.8**2))
        d1y = e1 * (-(py - 15.67) / (1.8**2))
        e2 = 0.05 * np.exp(-0.5 * (((px - 13.2) ** 2 + (py - 16.1) ** 2) / (1.2**2)))
        d2x = e2 * (-(px - 13.2) / (1.2**2))
        d2y = e2 * (-(py - 16.1) / (1.2**2))
        return (e1 + e2), (d1x + d2x), (d1y + d2y)

    def centroid_sym_fun(p: np.ndarray) -> float:
        vp, _, _ = img_and_deriv(p[0] + offs_arr[:, 0], p[1] + offs_arr[:, 1])
        vm, _, _ = img_and_deriv(p[0] - offs_arr[:, 0], p[1] - offs_arr[:, 1])
        diff = vp - vm
        return float(np.sum(diff * diff))

    def centroid_sym_jac(p: np.ndarray) -> np.ndarray:
        vp, dxp, dyp = img_and_deriv(p[0] + offs_arr[:, 0], p[1] + offs_arr[:, 1])
        vm, dxm, dym = img_and_deriv(p[0] - offs_arr[:, 0], p[1] - offs_arr[:, 1])
        diff = vp - vm
        gx = float(2.0 * np.sum(diff * (dxp - dxm)))
        gy = float(2.0 * np.sum(diff * (dyp - dym)))
        return np.array([gx, gy], dtype=np.float64)

    cases: dict[str, Any] = {}
    errors: dict[str, Any] = {}
    specs = [
        ("rosen_unconstrained_fd", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {}),
        ("rosen_unconstrained_jac", rosen_2d, [-1.2, 1.0], "l-bfgs-b", {"jac": rosen_2d_jac}),
        ("rosen_args_jac", rosen_2d, [0.0, -0.5], "L-BFGS-B", {"args": (1.5, 50.0), "jac": rosen_2d_jac}),
        ("rosen_box_interior_fd", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"bounds": Bounds([-2.0, -2.0], [2.0, 2.0])}),
        ("rosen_active_bound_fd", rosen_2d, [0.0, 0.0], "L-BFGS-B", {"bounds": Bounds([-1.0, -1.0], [0.7, 0.6])}),
        ("rosen_active_bound_jac", rosen_2d, [0.0, 0.0], "L-BFGS-B", {"jac": rosen_2d_jac, "bounds": Bounds([-1.0, -1.0], [0.7, 0.6])}),
        ("rosen_oob_x0_jac", rosen_2d, [-5.0, 5.0], "L-BFGS-B", {"jac": rosen_2d_jac, "bounds": Bounds([-1.5, -1.5], [2.0, 2.0])}),
        ("rosen_bcast_bounds_fd", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"bounds": Bounds([0.0], [0.75])}),
        ("bowl_3d_unconstrained_fd", bowl_3d, [0.0, 0.0, 0.0], "L-BFGS-B", {}),
        ("bowl_3d_bounded_active_jac", bowl_3d, [0.0, 0.0, 0.0], "L-BFGS-B", {"jac": bowl_3d_jac, "bounds": Bounds([-math.inf, -1.5, -1.0], [0.5, math.inf, 2.5])}),
        ("quad_1d_unconstrained_fd", quad_1d, [0.0], "L-BFGS-B", {}),
        ("quad_1d_active_jac", quad_1d, [0.0], "L-BFGS-B", {"jac": quad_1d_jac, "bounds": Bounds([-2.0], [2.0])}),
        ("0d_empty_fd", empty_0d, [], "L-BFGS-B", {}),
        ("0d_empty_jac", empty_0d, [], "L-BFGS-B", {"jac": empty_0d_jac}),
        ("all_fixed_fd", rosen_2d, [0.0, 0.0], "L-BFGS-B", {"bounds": Bounds([0.5, 0.25], [0.5, 0.25])}),
        ("all_fixed_jac", rosen_2d, [0.0, 0.0], "L-BFGS-B", {"jac": rosen_2d_jac, "bounds": Bounds([0.5, 0.25], [0.5, 0.25])}),
        ("partial_fixed_fd", rosen_2d, [0.0, 0.0], "L-BFGS-B", {"bounds": Bounds([0.5, -2.0], [0.5, 2.0])}),
        ("partial_fixed_jac", rosen_2d, [0.0, 0.0], "L-BFGS-B", {"jac": rosen_2d_jac, "bounds": Bounds([0.5, -2.0], [0.5, 2.0])}),
        ("half_infinite_fd", rosen_2d, [5.0, 5.0], "L-BFGS-B", {"bounds": Bounds([1.2, -math.inf], [math.inf, 1.2])}),
        ("nan_lb_fd", rosen_2d, [0.0, 0.0], "L-BFGS-B", {"bounds": Bounds([math.nan, 0.0], [2.0, 2.0])}),
        ("nan_lb_jac", rosen_2d, [0.0, 0.0], "L-BFGS-B", {"jac": rosen_2d_jac, "bounds": Bounds([math.nan, 0.0], [2.0, 2.0])}),
        ("hit_maxiter", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"jac": rosen_2d_jac, "options": {"maxiter": 5}}),
        ("hit_maxfun_jac", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"jac": rosen_2d_jac, "options": {"maxfun": 8}}),
        ("hit_maxfun_fd", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"options": {"maxfun": 15}}),
        ("maxcor_3", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"jac": rosen_2d_jac, "options": {"maxcor": 3}}),
        ("maxcor_0", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"jac": rosen_2d_jac, "options": {"maxcor": 0}}),
        ("ftol_neg", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"jac": rosen_2d_jac, "options": {"ftol": -1.0}}),
        ("maxls_1", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"jac": rosen_2d_jac, "options": {"maxls": 1}}),
        ("tol_1e_12", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"jac": rosen_2d_jac, "tol": 1e-12}),
        ("tol_and_explicit_gtol", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"jac": rosen_2d_jac, "tol": 1e-12, "options": {"gtol": 1e-4}}),
        ("eps_1e_6", rosen_2d, [-1.2, 1.0], "L-BFGS-B", {"options": {"eps": 1e-6}}),
        ("abnormal_nonsmooth", nonsmooth_fun, [0.0, 0.0], "L-BFGS-B", {"jac": nonsmooth_jac}),
        ("rosen_6d_bounded_fd", rosen_nd, [-1.2, 1.0, -0.5, 0.8, 0.2, -0.1], "L-BFGS-B",
         {"bounds": Bounds([-2.0, -2.0, 0.1, -2.0, -2.0, -2.0], [0.9, 2.0, 2.0, 2.0, 0.5, 2.0]), "options": {"maxcor": 4}}),
        ("centroid_symmetry_fd", centroid_sym_fun, [12.0, 15.0], "L-BFGS-B", {"bounds": Bounds([0.0, 0.0], [24.0, 24.0])}),
        ("centroid_symmetry_jac", centroid_sym_fun, [12.0, 15.0], "L-BFGS-B", {"jac": centroid_sym_jac, "bounds": Bounds([0.0, 0.0], [24.0, 24.0])}),
    ]
    for name, fn, x0, method, kw in specs:
        res = minimize(fn, np.array(x0, dtype=float), method=method, **kw)
        cases[name] = lbfgsb_result_json(res)

    for ename, fn_call in [
        ("infeasible_lb_gt_ub", lambda: minimize(rosen_2d, np.array([0.0, 0.0]), method="L-BFGS-B", bounds=Bounds([2.0, 0.0], [1.0, 2.0]))),
        ("bounds_bad_len", lambda: minimize(rosen_2d, np.array([0.0, 0.0]), method="L-BFGS-B", bounds=Bounds([0.0, 0.0, 0.0], [2.0, 2.0, 2.0]))),
        ("bounds_empty", lambda: minimize(rosen_2d, np.array([0.0, 0.0]), method="L-BFGS-B", bounds=Bounds([], []))),
        ("maxls_zero", lambda: minimize(rosen_2d, np.array([-1.2, 1.0]), method="L-BFGS-B", jac=rosen_2d_jac, options={"maxls": 0})),
    ]:
        try:
            fn_call()
        except Exception as exc:
            errors[ename] = {"type": type(exc).__name__, "message": str(exc)}

    return {"cases": cases, "errors": errors}


def main() -> None:
    """Write all seven optimize oracle JSON manifests."""
    manifests = {
        "brackets.json": generate_brackets(),
        "newton_scalar.json": generate_newton_scalar(),
        "minimize_scalar.json": generate_minimize_scalar(),
        "nelder_mead.json": generate_nelder_mead(),
        "lbfgsb.json": generate_lbfgsb(),
        "least_squares_cf.json": generate_least_squares_cf(),
        "trf.json": generate_trf(),
    }
    for fname, payload in manifests.items():
        path = OUT_DIR / fname
        path.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        print(f"wrote {path.name} ({path.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
