"""Deterministic oracle fixture generator for the `special` differential test suite.

Run via:
    uv run --with numpy==2.5.5 --with scipy==1.18.1 --with mpmath==1.4.1 python3 generate.py

Writes `apis.txt`, `complex.txt`, `identities.txt`, and `edges.txt` in this directory.
"""

from __future__ import annotations

import math
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy.special as sp

OUT_DIR = Path(__file__).resolve().parent


def fmt_float(x: float) -> str:
    """Format a Python float cleanly as `repr`, preserving `-0.0`, `inf`, `-inf`, and `nan`."""
    if math.isnan(x):
        return "nan"
    if math.isinf(x):
        return "inf" if x > 0 else "-inf"
    if x == 0.0:
        return "-0.0" if math.copysign(1.0, x) < 0 else "0.0"
    return repr(float(x))


def mp_kelvin_all(x: float):
    """Compute (ber+i*bei, ker+i*kei, ber'+i*bei', ker'+i*kei', scale_be, scale_ke, scale_bep,
    scale_kep) at 60 dps using `mpmath`."""
    with mp.workdps(60):
        px = mp.mpf(x)
        turn = mp.exp(mp.mpc(0, mp.pi / 4))
        z = px * turn
        be = mp.besseli(0, z)
        ke = mp.besselk(0, z)
        bep = turn * mp.besseli(1, z)
        kep = -turn * mp.besselk(1, z)
        return (
            complex(float(be.real), float(be.imag)),
            complex(float(ke.real), float(ke.imag)),
            complex(float(bep.real), float(bep.imag)),
            complex(float(kep.real), float(kep.imag)),
            float(abs(be)),
            float(abs(ke)),
            float(abs(bep)),
            float(abs(kep)),
        )


def generate_apis() -> list[str]:
    """Generate `apis.txt`: untested public APIs and keyword arguments."""
    lines: list[str] = []

    # 1. kelvin(x)
    # Baryon intentionally gives ker=kei=kerp=keip=0 at x=inf (SciPy gives nan for all).
    # At x=9.7 SciPy loses 4.4M ULP on ker; mpmath is ground truth.
    kelvin_points = [
        -10.0, -2.0, -0.5, -0.0, 0.0, 0.1, 0.5, 1.9999, 2.0, 2.0001, 9.7, 25.0,
        500.0, 1003.0, 1005.0, 1015.0, math.inf, -math.inf, math.nan,
    ]
    for x in kelvin_points:
        if math.isnan(x) or x == -math.inf:
            nan_c = complex(math.nan, math.nan)
            vals = (nan_c, nan_c, nan_c, nan_c)
            scales = (1.0, 1.0, 1.0, 1.0)
        elif x == math.inf:
            # Documented Baryon behavior at +inf: ber/bei/berp/beip=nan, ker/kei/kerp/keip=0+0j.
            nan_c = complex(math.nan, math.nan)
            zero_c = complex(0.0, 0.0)
            vals = (nan_c, zero_c, nan_c, zero_c)
            scales = (1.0, 1.0, 1.0, 1.0)
        elif x == 0.0:
            vals = (
                complex(1.0, 0.0),
                complex(math.inf, -math.pi / 4.0),
                complex(0.0, 0.0),
                complex(-math.inf, 0.0),
            )
            scales = (1.0, 1.0, 1.0, 1.0)
        elif x < 0.0:
            be, _, bep, _, s_be, _, s_bep, _ = mp_kelvin_all(-x)
            bep = -bep
            nan_c = complex(math.nan, math.nan)
            vals = (be, nan_c, bep, nan_c)
            scales = (s_be, 1.0, s_bep, 1.0)
        elif x > 1012.0:
            # Genuine f64 overflow for ber/bei/berp/beip; ker/kei/kerp/keip underflow.
            sp_be, sp_ke, sp_bep, sp_kep = sp.kelvin(x)
            vals = (complex(sp_be), complex(sp_ke), complex(sp_bep), complex(sp_kep))
            scales = (1.0, max(abs(sp_ke), 1e-320), 1.0, max(abs(sp_kep), 1e-320))
        else:
            be, ke, bep, kep, s_be, s_ke, s_bep, s_kep = mp_kelvin_all(x)
            vals = (be, ke, bep, kep)
            scales = (s_be, s_ke, s_bep, s_kep)
        tag = f"kelvin({fmt_float(x)})"
        fields = [
            "kelvin", tag, fmt_float(x),
            fmt_float(vals[0].real), fmt_float(vals[0].imag),
            fmt_float(vals[1].real), fmt_float(vals[1].imag),
            fmt_float(vals[2].real), fmt_float(vals[2].imag),
            fmt_float(vals[3].real), fmt_float(vals[3].imag),
            fmt_float(scales[0]), fmt_float(scales[1]),
            fmt_float(scales[2]), fmt_float(scales[3]),
        ]
        lines.append(" ".join(fields))

    # 2. comb(n, k, exact=..., repetition=...)
    comb_cases = [
        (0.0, 0.0, False, True, "scipy"),
        (0.0, 0.0, True, True, "scipy"),
        (0.0, 3.0, False, True, "scipy"),
        (0.0, 3.0, True, True, "scipy"),
        (3.0, 0.0, False, True, "scipy"),
        (3.0, 0.0, True, True, "scipy"),
        (10.0, 3.0, False, True, "scipy"),
        (10.0, 3.0, True, True, "scipy"),
        (5.0, 5.0, False, True, "scipy"),
        (5.0, 5.0, True, True, "scipy"),
        # SciPy's exact=False repetition=True calls binom(-2, 0)->nan despite its own doc saying
        # N<0 returns 0; Baryon follows its own and SciPy's documented rule returning 0.0.
        (-1.0, 0.0, False, True, "zero_neg"),
        (3.0, -1.0, False, True, "scipy"),
        (52.0, 26.0, True, False, "scipy"),
        (54.0, 27.0, True, False, "scipy"),
        (60.0, 30.0, True, False, "scipy"),
        (5.0, 0.0, True, False, "scipy"),
        (0.0, 0.0, True, False, "scipy"),
        (5.0, 6.0, True, False, "scipy"),
        (-3.0, 2.0, True, False, "scipy"),
        (5.0, -1.0, True, False, "scipy"),
        # Documented Baryon behavior: exact=True rounds down n, k to integers.
        (5.8, 2.9, True, False, "baryon_floor"),
        (5.8, 2.9, True, True, "baryon_floor"),
        (5.8, 2.9, False, False, "scipy"),
        (5.8, 2.9, False, True, "scipy"),
    ]
    for n, k, exact, rep, mode in comb_cases:
        if mode == "zero_neg":
            val = 0.0
        elif mode == "scipy":
            val = float(sp.comb(int(n) if exact else n, int(k) if exact else k,
                                exact=exact, repetition=rep))
        else:
            fn, fk = math.floor(n), math.floor(k)
            val = float(sp.comb(fn, fk, exact=True, repetition=rep))
        tag = f"comb({fmt_float(n)},{fmt_float(k)},exact={exact},repetition={rep})"
        lines.append(f"comb {tag} {fmt_float(n)} {fmt_float(k)} {int(exact)} {int(rep)} {fmt_float(val)}")

    # 3. perm(n, k, exact=...)
    perm_cases = [
        (0.0, 0.0, True, "scipy"),
        (5.0, 0.0, True, "scipy"),
        (10.0, 3.0, True, "scipy"),
        (20.0, 20.0, True, "scipy"),
        (5.0, 6.0, True, "scipy"),
        (-2.0, 3.0, True, "scipy"),
        (5.0, -1.0, True, "scipy"),
        (5.8, 2.9, False, "scipy"),
        (5.8, 2.9, True, "baryon_floor"),
    ]
    for n, k, exact, mode in perm_cases:
        if mode == "scipy":
            val = float(sp.perm(int(n) if exact else n, int(k) if exact else k, exact=exact))
        else:
            val = float(sp.perm(math.floor(n), math.floor(k), exact=True))
        tag = f"perm({fmt_float(n)},{fmt_float(k)},exact={exact})"
        lines.append(f"perm {tag} {fmt_float(n)} {fmt_float(k)} {int(exact)} {fmt_float(val)}")

    # 4. factorial(n, exact=...)
    fact_cases = [
        (0.0, True, "scipy"),
        (1.0, True, "scipy"),
        (20.0, True, "scipy"),
        (-1.0, True, "scipy"),
        (-5.0, False, "scipy"),
        (5.8, False, "scipy"),
        (5.8, True, "baryon_floor"),
        (170.0, False, "scipy"),
        (171.0, False, "scipy"),
    ]
    for n, exact, mode in fact_cases:
        if mode == "scipy":
            val = float(sp.factorial(int(n) if exact else n, exact=exact))
        else:
            val = float(sp.factorial(math.floor(n), exact=True))
        tag = f"factorial({fmt_float(n)},exact={exact})"
        lines.append(f"factorial {tag} {fmt_float(n)} {int(exact)} {fmt_float(val)}")

    # 5. logsumexp and softmax edge arrays
    lse_arrays = [
        ("underflow", [-1000.0, -1001.0]),
        ("inf_first", [math.inf, 1.0]),
        ("inf_second", [1.0, math.inf]),
        ("inf_neginf", [math.inf, -math.inf]),
        ("neginf_inf", [-math.inf, math.inf]),
        ("neginf_both", [-math.inf, -math.inf]),
        ("inf_both", [math.inf, math.inf]),
        ("nan_first", [math.nan, 1.0]),
        ("nan_second", [1.0, math.nan]),
        ("nan_inf", [math.nan, math.inf]),
        ("inf_nan", [math.inf, math.nan]),
        ("singleton", [1.0]),
        ("negzero_zero", [-0.0, 0.0]),
        ("negzero_only", [-0.0]),
        ("empty", []),
    ]
    for label, arr in lse_arrays:
        np_arr = np.array(arr, dtype=np.float64)
        lse = float(sp.logsumexp(np_arr))
        args = " ".join(fmt_float(v) for v in arr)
        lines.append(f"logsumexp logsumexp({label}) {len(arr)} {args} {fmt_float(lse)}".replace("  ", " "))
        if arr:
            sm = [float(v) for v in sp.softmax(np_arr)]
            outs = " ".join(fmt_float(v) for v in sm)
            lines.append(f"softmax softmax({label}) {len(arr)} {args} {outs}")
        else:
            # Documented in special_helpers.byn: softmax of empty array returns empty array.
            lines.append("softmax softmax(empty) 0")

    # 6. lambertw(z, k=..., tol=...)
    # Compute mpmath 60-dps ground truth for finite points.
    lw_cases = [
        # Custom tolerances
        ("tol_1e-12", 1.5, 2.5, 0, 1e-12, "mp"),
        ("tol_1e-4", 1.5, 2.5, 0, 1e-4, "mp"),
        ("tol_1e-12_k-1", -0.5, 0.3, -1, 1e-12, "mp"),
        ("tol_1e-14_real", 2.5, 0.0, 0, 1e-14, "mp"),
        # Near branch point -1/e (Baryon intentionally beats SciPy here; check mpmath)
        ("bp_exact_p0_k0", -1.0 / math.e, 0.0, 0, 1e-8, "mp"),
        ("bp_exact_p0_k-1", -1.0 / math.e, 0.0, -1, 1e-8, "mp"),
        ("bp_exact_m0_k0", -1.0 / math.e, -0.0, 0, 1e-8, "mp"),
        ("bp_near_above_k-1", -1.0 / math.e + 7e-10, 0.0, -1, 1e-8, "mp"),
        ("bp_below_p0_k0", -0.368, 0.0, 0, 1e-8, "cut"),
        ("bp_below_m0_k0", -0.368, -0.0, 0, 1e-8, "cut"),
        ("bp_below_p0_k-1", -0.368, 0.0, -1, 1e-8, "cut"),
        ("bp_below_m0_k-1", -0.368, -0.0, -1, 1e-8, "cut"),
        ("bp_below_m1e-12_k0", -0.368, -1e-12, 0, 1e-8, "cut"),
        # Negative real axis branch cut (-x, ±0.0)
        ("neg_cut_0.5_p0_k0", -0.5, 0.0, 0, 1e-8, "cut"),
        ("neg_cut_0.5_m0_k0", -0.5, -0.0, 0, 1e-8, "cut"),
        ("neg_cut_0.5_p0_k-1", -0.5, 0.0, -1, 1e-8, "cut"),
        ("neg_cut_0.5_m0_k-1", -0.5, -0.0, -1, 1e-8, "cut"),
        ("neg_cut_1.0_p0_k0", -1.0, 0.0, 0, 1e-8, "cut"),
        ("neg_cut_1.0_m0_k0", -1.0, -0.0, 0, 1e-8, "cut"),
        ("neg_cut_1.0_p0_k1", -1.0, 0.0, 1, 1e-8, "cut"),
        ("neg_cut_1.0_m0_k1", -1.0, -0.0, 1, 1e-8, "cut"),
        ("neg_cut_10.0_m0_k0", -10.0, -0.0, 0, 1e-8, "cut"),
        # Tiny and large z
        ("tiny_complex", 1e-15, 1e-15, 0, 1e-8, "mp"),
        ("tiny_real", 1e-300, 0.0, 0, 1e-8, "mp"),
        ("large_real", 1e300, 0.0, 0, 1e-8, "mp"),
        ("large_complex", 1e150, 1e150, 2, 1e-8, "mp"),
        # Zeros, infinities, NaN
        ("zero_p0_p0_k0", 0.0, 0.0, 0, 1e-8, "scipy"),
        ("zero_m0_m0_k0", -0.0, -0.0, 0, 1e-8, "scipy"),
        ("zero_p0_p0_k-1", 0.0, 0.0, -1, 1e-8, "scipy"),
        ("zero_p0_p0_k1", 0.0, 0.0, 1, 1e-8, "scipy"),
        ("pinf_0_k0", math.inf, 0.0, 0, 1e-8, "scipy"),
        ("pinf_0_k-1", math.inf, 0.0, -1, 1e-8, "scipy"),
        ("ninf_0_k0", -math.inf, 0.0, 0, 1e-8, "scipy"),
        ("ninf_1_k0", -math.inf, 1.0, 0, 1e-8, "scipy"),
        ("one_pinf_k0", 1.0, math.inf, 0, 1e-8, "scipy"),
        ("nan_0_k0", math.nan, 0.0, 0, 1e-8, "scipy"),
        ("1_nan_k0", 1.0, math.nan, 0, 1e-8, "scipy"),
    ]
    for label, zr, zi, k, tol, kind in lw_cases:
        z = complex(zr, zi)
        if kind == "scipy":
            w = complex(sp.lambertw(z, k=k, tol=tol))
            scale = max(abs(w.imag), 1.0) if math.isinf(w.real) else max(abs(w), 1.0)
            allowed_rel = 1e-14
        elif kind == "cut":
            # SciPy follows IEEE signed-zero cut; for off-axis near-branch points (zi != 0), refine
            # SciPy's branch pick at 60 dps so SciPy'sHalley inaccuracy near -1/e is not blamed on Baryon.
            w = complex(sp.lambertw(z, k=k, tol=tol))
            if zi != 0.0:
                with mp.workdps(60):
                    mz = mp.mpc(zr, zi)
                    w0 = mp.mpc(w.real, w.imag)
                    for _ in range(8):
                        ew = mp.exp(w0)
                        w0 = w0 - (w0 * ew - mz) / (ew * (w0 + 1))
                    w = complex(float(w0.real), float(w0.imag))
            scale = max(abs(w), 1.0)
            allowed_rel = 1e-14
        else:
            with mp.workdps(60):
                wz = mp.lambertw(mp.mpc(zr, zi), k)
                w = complex(float(wz.real), float(wz.imag))
                scale = max(float(abs(wz)), 1e-300)
            allowed_rel = max(tol * 2.0, 1e-14) if tol > 1e-12 else 1e-13
        lines.append(
            f"lambertw lambertw({label}) {fmt_float(zr)} {fmt_float(zi)} {k} "
            f"{fmt_float(tol)} {fmt_float(w.real)} {fmt_float(w.imag)} "
            f"{fmt_float(scale)} {fmt_float(allowed_rel)}"
        )

    # 7. mathieu_even_coef & mathieu_odd_coef (full array lengths and all coefficients)
    for m, q in [(0.0, 0.0), (0.0, 1.5), (1.0, 1.5), (2.0, 1.5), (3.0, 1.5),
                 (4.0, 0.01), (5.0, 0.99), (5.0, 1.0), (10.0, 50.0), (0.0, 200.0)]:
        arr = sp.mathieu_even_coef(m, q)
        vals = " ".join(fmt_float(float(v)) for v in arr)
        lines.append(f"mathieu_even_coef mathieu_even_coef({m},{q}) {fmt_float(m)} {fmt_float(q)} {len(arr)} {vals}")
    for m, q in [(1.0, 0.0), (1.0, 1.5), (2.0, 1.5), (3.0, 1.5), (4.0, 0.01),
                 (5.0, 0.99), (5.0, 1.0), (10.0, 50.0), (1.0, 200.0)]:
        arr = sp.mathieu_odd_coef(m, q)
        vals = " ".join(fmt_float(float(v)) for v in arr)
        lines.append(f"mathieu_odd_coef mathieu_odd_coef({m},{q}) {fmt_float(m)} {fmt_float(q)} {len(arr)} {vals}")

    # 8. pro_cv_seq & obl_cv_seq (full array lengths and all values)
    for m, n, c in [(0.0, 3.0, 1.0), (1.0, 4.0, 2.5), (2.0, 2.0, 0.0), (0.0, 5.0, 10.0)]:
        p_arr = sp.pro_cv_seq(int(m), int(n), c)
        o_arr = sp.obl_cv_seq(int(m), int(n), c)
        p_vals = " ".join(fmt_float(float(v)) for v in p_arr)
        o_vals = " ".join(fmt_float(float(v)) for v in o_arr)
        lines.append(f"pro_cv_seq pro_cv_seq({m},{n},{c}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} {len(p_arr)} {p_vals}")
        lines.append(f"obl_cv_seq obl_cv_seq({m},{n},{c}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} {len(o_arr)} {o_vals}")
    # Empty array when n < m (documented Baryon behavior; SciPy raises ValueError).
    lines.append("pro_cv_seq pro_cv_seq(3.0,2.0,1.0) 3.0 2.0 1.0 0")
    lines.append("obl_cv_seq obl_cv_seq(3.0,2.0,1.0) 3.0 2.0 1.0 0")

    # 9. roots_* quadrature exactness moments sum(w * x^k) == integral(x^k * w(x)) for k=0..2n-1
    def moment_exact(family: str, alpha: float, beta_: float, k: int) -> float:
        with mp.workdps(60):
            if family == "legendre":
                return 0.0 if k % 2 == 1 else float(mp.mpf(2) / (k + 1))
            if family == "chebyt":
                if k % 2 == 1:
                    return 0.0
                m = k // 2
                return float(mp.pi * mp.gamma(m + mp.mpf("0.5")) / (mp.sqrt(mp.pi) * mp.factorial(m)))
            if family == "chebyu":
                if k % 2 == 1:
                    return 0.0
                m = k // 2
                return float(mp.pi * mp.gamma(m + mp.mpf("0.5")) / (2 * mp.sqrt(mp.pi) * mp.factorial(m + 1)))
            if family == "hermite":
                if k % 2 == 1:
                    return 0.0
                return float(mp.gamma(mp.mpf(k + 1) / 2))
            if family == "hermitenorm":
                if k % 2 == 1:
                    return 0.0
                return float(mp.sqrt(2) ** (k + 1) * mp.gamma(mp.mpf(k + 1) / 2))
            if family == "laguerre":
                return float(mp.factorial(k))
            if family == "genlaguerre":
                return float(mp.gamma(mp.mpf(alpha) + k + 1))
            if family == "jacobi":
                # int_{-1}^1 x^k (1-x)^a (1+x)^b dx via shifted moments (1+x) or binomial sum.
                a, b = mp.mpf(alpha), mp.mpf(beta_)
                total = mp.mpf(0)
                for j in range(k + 1):
                    # x^k = (2*t - 1)^k for t = (1+x)/2 in [0, 1]
                    term = mp.binomial(k, j) * ((-1) ** (k - j)) * (2 ** (a + b + 1 + j))
                    term *= mp.beta(b + j + 1, a + 1)
                    total += term
                return float(total)
            if family == "gegenbauer":
                if k % 2 == 1:
                    return 0.0
                a = mp.mpf(alpha)
                return float(mp.beta(mp.mpf(k + 1) / 2, a + mp.mpf("0.5")))
            raise ValueError(family)

    quad_specs = [
        ("legendre", 5, 0.0, 0.0),
        ("legendre", 12, 0.0, 0.0),
        ("chebyt", 6, 0.0, 0.0),
        ("chebyu", 6, 0.0, 0.0),
        ("hermite", 6, 0.0, 0.0),
        ("hermitenorm", 6, 0.0, 0.0),
        ("laguerre", 6, 0.0, 0.0),
        ("genlaguerre", 6, 0.5, 0.0),
        ("jacobi", 6, 0.5, 1.5),
        ("gegenbauer", 6, 1.25, 0.0),
    ]
    for fam, n, a, b in quad_specs:
        for k in range(2 * n):
            mom = moment_exact(fam, a, b, k)
            # Also compute absolute scale sum(|w_i * x_i^k|) using scipy nodes/weights as scale.
            if fam == "legendre":
                xs, ws = sp.roots_legendre(n)
            elif fam == "chebyt":
                xs, ws = sp.roots_chebyt(n)
            elif fam == "chebyu":
                xs, ws = sp.roots_chebyu(n)
            elif fam == "hermite":
                xs, ws = sp.roots_hermite(n)
            elif fam == "hermitenorm":
                xs, ws = sp.roots_hermitenorm(n)
            elif fam == "laguerre":
                xs, ws = sp.roots_laguerre(n)
            elif fam == "genlaguerre":
                xs, ws = sp.roots_genlaguerre(n, a)
            elif fam == "jacobi":
                xs, ws = sp.roots_jacobi(n, a, b)
            else:
                xs, ws = sp.roots_gegenbauer(n, a)
            abs_sum = float(np.sum(np.abs(ws * (xs ** k))))
            scale = max(abs(mom), abs_sum, 1.0)
            tag = f"roots_{fam}(n={n},a={a},b={b},k={k})"
            lines.append(
                f"roots_moment {tag} {fam} {n} {fmt_float(a)} {fmt_float(b)} {k} "
                f"{fmt_float(mom)} {fmt_float(scale)}"
            )

    return lines


def _mp_h1(v: float, z):
    """Evaluate H^(1)_v(z) without `J + i Y` cancellation deep in the upper half plane."""
    if z.imag > 1:
        return (2 / (mp.pi * 1j)) * mp.exp(-1j * mp.mpf(v) * mp.pi / 2) * mp.besselk(v, -1j * z)
    return mp.hankel1(v, z)


def _mp_h2(v: float, z):
    """Evaluate H^(2)_v(z) without `J - i Y` cancellation deep in the lower half plane."""
    if z.imag < -1:
        return -(2 / (mp.pi * 1j)) * mp.exp(1j * mp.mpf(v) * mp.pi / 2) * mp.besselk(v, 1j * z)
    return mp.hankel2(v, z)


def mp_bessel_complex(name: str, v: float, zr: float, zi: float) -> tuple[complex, float]:
    """Evaluate complex Bessel/Hankel `name` at (v, zr+i*zi) at 60 dps and return (val, scale)."""
    with mp.workdps(60):
        z = mp.mpc(zr, zi)
        fn_map = {
            "jv": mp.besselj,
            "jve": mp.besselj,
            "yv": mp.bessely,
            "yve": mp.bessely,
            "iv": mp.besseli,
            "ive": mp.besseli,
            "kv": mp.besselk,
            "kve": mp.besselk,
            "hankel1": _mp_h1,
            "hankel1e": _mp_h1,
            "hankel2": _mp_h2,
            "hankel2e": _mp_h2,
        }
        f = fn_map[name]
        val = f(v, z)
        if f in (mp.besseli, mp.besselk):
            sgn = 1 if f is mp.besseli else -1
            slope = sgn * z * (f(v - 1, z) + f(v + 1, z)) / 2
        else:
            slope = z * (f(v - 1, z) - f(v + 1, z)) / 2

        if name in ("jve", "yve"):
            sc = mp.exp(-abs(z.imag))
        elif name == "ive":
            sc = mp.exp(-abs(z.real))
        elif name == "kve":
            sc = mp.exp(z)
        elif name == "hankel1e":
            sc = mp.exp(-1j * z)
        elif name == "hankel2e":
            sc = mp.exp(1j * z)
        else:
            sc = mp.mpf(1)

        val_s = val * sc
        size = max(abs(val), abs(slope)) * abs(sc)
        out_c = complex(float(val_s.real), float(val_s.imag))
        return out_c, float(size)


def generate_complex() -> list[str]:
    """Generate `complex.txt`: all 12 complex Bessel/Hankel functions + complex `loggamma`."""
    lines: list[str] = []
    bessel_fns = [
        "jv", "yv", "iv", "kv",
        "jve", "yve", "ive", "kve",
        "hankel1", "hankel2", "hankel1e", "hankel2e",
    ]

    # 1. z = 0+0j and 0-0j across integer, half-integer, positive/negative v
    # Check against SciPy directly, noting documented differences:
    # - hankel2(0.0, 0j): SciPy gives nan+infj, Baryon documents nan+nanj
    # - yv(-0.5, 0j): SciPy gives nan+0j, Baryon gives nan+nanj (both parts NaN)
    for v in [0.0, 1.0, 2.0, -1.0, -2.0, 0.5, -0.5, 1.5, -1.5]:
        for zi in [0.0, -0.0]:
            z = complex(0.0, zi)
            for fn in bessel_fns:
                sp_val = complex(getattr(sp, fn)(v, z))
                if fn == "hankel2" and v == 0.0:
                    sp_val = complex(math.nan, math.nan)
                if fn == "yv" and v in (-0.5, -1.5):
                    sp_val = complex(math.nan, math.nan)
                tag = f"z0/{fn}/v={fmt_float(v)}/zi={fmt_float(zi)}"
                lines.append(
                    f"cbessel {tag} {fn} {fmt_float(v)} 0.0 {fmt_float(zi)} "
                    f"{fmt_float(sp_val.real)} {fmt_float(sp_val.imag)} 1.0 "
                    f"{fmt_float(sp_val.real)} {fmt_float(sp_val.imag)} 16.0 1"
                )

    # 2. Negative real axis branch cut (-x, +0.0), (-x, -0.0), (-x, ±1e-12)
    for x in [-0.5, -2.0, -15.0]:
        for zi in [0.0, -0.0, 1e-12, -1e-12]:
            for v in [0.0, 0.5, -0.5, 2.3, -1.5]:
                for fn in bessel_fns:
                    mp_val, mp_sc = mp_bessel_complex(fn, v, x, zi)
                    sp_val = complex(getattr(sp, fn)(v, complex(x, zi)))
                    # Near cut with zi=-1e-12, SciPy agrees with mpmath; at -0.0 both give upper.
                    # Check SciPy only when finite & accurate (non-integer v near cut can have 1e-16 noise in SciPy).
                    tag = f"cut/{fn}/v={fmt_float(v)}/x={fmt_float(x)}/zi={fmt_float(zi)}"
                    lines.append(
                        f"cbessel {tag} {fn} {fmt_float(v)} {fmt_float(x)} {fmt_float(zi)} "
                        f"{fmt_float(mp_val.real)} {fmt_float(mp_val.imag)} {fmt_float(max(mp_sc, 1e-300))} "
                        f"{fmt_float(sp_val.real)} {fmt_float(sp_val.imag)} 32.0 1"
                    )

    # 3. Invalid v and invalid z components (NaN, ±inf)
    invalid_cases = [
        (math.nan, 1.0, 1.0),
        (math.inf, 1.0, 1.0),
        (-math.inf, 1.0, 1.0),
        (0.5, math.nan, 0.0),
        (0.5, 1.0, math.nan),
        (0.5, math.inf, 0.0),
        (0.5, -math.inf, 0.0),
        (0.5, 0.0, math.inf),
        (0.5, 1.0, -math.inf),
        (0.5, math.inf, math.inf),
    ]
    for v, zr, zi in invalid_cases:
        for fn in bessel_fns:
            tag = f"invalid/{fn}/v={fmt_float(v)}/z=({fmt_float(zr)},{fmt_float(zi)})"
            lines.append(
                f"cbessel {tag} {fn} {fmt_float(v)} {fmt_float(zr)} {fmt_float(zi)} "
                f"nan nan 1.0 nan nan 16.0 0"
            )

    # 4. Overflow/underflow boundaries where scaled forms stay finite (|Im z|>710, |Re z|>710)
    # Unscaled forms overflow to inf/nan; check scaled forms accurately against mpmath + SciPy!
    overflow_z = [
        (1.0, 720.0), (1.0, -720.0), (0.0, 800.0), (0.0, -800.0),
        (720.0, 1.0), (-720.0, 1.0), (800.0, 0.5), (-800.0, 0.5),
        (715.0, 715.0), (-715.0, 715.0),
    ]
    for zr, zi in overflow_z:
        for v in [0.0, 0.5, 2.5]:
            for fn in bessel_fns:
                mp_val, mp_sc = mp_bessel_complex(fn, v, zr, zi)
                sp_val = complex(getattr(sp, fn)(v, complex(zr, zi)))
                is_scaled = fn.endswith("e")
                # Check scaled forms tightly against mpmath & SciPy; for unscaled overflow, skip if non-finite.
                if not is_scaled and (
                    math.isinf(mp_val.real) or math.isinf(mp_val.imag) or mp_sc > 1e300
                ):
                    # Verify it overflows to non-finite rather than silently returning 0/bogus finite.
                    tag = f"ovf/{fn}/v={fmt_float(v)}/z=({fmt_float(zr)},{fmt_float(zi)})"
                    lines.append(
                        f"cbessel_ovf {tag} {fn} {fmt_float(v)} {fmt_float(zr)} {fmt_float(zi)}"
                    )
                    continue
                tag = f"scaled_ovf/{fn}/v={fmt_float(v)}/z=({fmt_float(zr)},{fmt_float(zi)})"
                check_sp = 1 if (
                    math.isfinite(sp_val.real) and math.isfinite(sp_val.imag)
                    and abs(sp_val.real - mp_val.real) <= 1e-10 * max(mp_sc, 1.0)
                    and abs(sp_val.imag - mp_val.imag) <= 1e-10 * max(mp_sc, 1.0)
                ) else 0
                lines.append(
                    f"cbessel {tag} {fn} {fmt_float(v)} {fmt_float(zr)} {fmt_float(zi)} "
                    f"{fmt_float(mp_val.real)} {fmt_float(mp_val.imag)} {fmt_float(max(mp_sc, 1e-300))} "
                    f"{fmt_float(sp_val.real)} {fmt_float(sp_val.imag)} 32.0 {check_sp}"
                )

    # 5. Algorithmic seam boundaries: |w|=2, |w|^2=6(v+1), |w|=30 & v^2, Re z ~ 0, z ~ v
    seam_cases = [
        # |w|=2 (Temme vs Steed CF2)
        (0.25, 1.99, 0.0), (0.25, 2.0, 0.0), (0.25, 2.01, 0.0),
        (0.25, 1.40, 1.40), (0.25, 1.42, 1.42),
        (0.25, 0.0, 1.99), (0.25, 0.0, 2.01),
        (0.25, -1.40, 1.40), (0.25, -1.42, -1.42),
        # |w|^2 = 6(v+1): v=5 -> |w|=6; v=20 -> |w|=sqrt(126)
        (5.0, 5.99, 0.1), (5.0, 6.0, 0.1), (5.0, 6.01, 0.1),
        (5.0, 4.2, 4.3), (5.0, -4.2, 4.3),
        (20.0, 11.2, 0.5), (20.0, 11.25, 0.5),
        # |w|=30 and |w|>v^2 (Hankel seam)
        (2.0, 29.9, 0.5), (2.0, 30.0, 0.5), (2.0, 30.1, 0.5),
        (2.0, 0.5, 29.9), (2.0, 0.5, 30.1),
        (6.0, 35.9, 0.5), (6.0, 36.1, 0.5),
        # Re z near 0 (imaginary axis & tiny perturbations)
        (1.5, 0.0, 3.0), (1.5, 1e-8, 3.0), (1.5, -1e-8, 3.0), (1.5, -1e-14, 3.0),
        (1.5, 0.0, -3.0), (1.5, -1e-8, -3.0),
        # Turning point z ~ v
        (10.0, 10.0, 0.1), (10.0, 9.9, 0.01), (10.0, 10.1, 0.01), (10.0, 10.0, 1.0),
    ]
    for v, zr, zi in seam_cases:
        for fn in bessel_fns:
            mp_val, mp_sc = mp_bessel_complex(fn, v, zr, zi)
            sp_val = complex(getattr(sp, fn)(v, complex(zr, zi)))
            tag = f"seam/{fn}/v={fmt_float(v)}/z=({fmt_float(zr)},{fmt_float(zi)})"
            check_sp = 1 if (
                math.isfinite(sp_val.real) and math.isfinite(sp_val.imag)
                and abs(sp_val.real - mp_val.real) <= 1e-10 * max(mp_sc, 1.0)
                and abs(sp_val.imag - mp_val.imag) <= 1e-10 * max(mp_sc, 1.0)
            ) else 0
            lines.append(
                f"cbessel {tag} {fn} {fmt_float(v)} {fmt_float(zr)} {fmt_float(zi)} "
                f"{fmt_float(mp_val.real)} {fmt_float(mp_val.imag)} {fmt_float(max(mp_sc, 1e-300))} "
                f"{fmt_float(sp_val.real)} {fmt_float(sp_val.imag)} 32.0 {check_sp}"
            )

    # 6. complex loggamma seams, cuts, poles, and infinities
    lg_points = [
        # Seams Re z = 0.1, Re z = 7.0, |Im z| = 7.0, |z-1|=0.2, |z-2|=0.2, |z-1.5|=0.5
        (0.099, 0.3), (0.1, 0.3), (0.101, 0.3), (0.099, -0.3), (0.101, -0.3),
        (6.999, 1.5), (7.0, 1.5), (7.001, 1.5),
        (2.5, 6.999), (2.5, 7.0), (2.5, 7.001), (2.5, -7.001),
        (0.8, 0.05), (1.2, 0.05), (1.0, 0.2), (1.0, -0.2),
        (1.8, 0.05), (2.2, 0.05), (2.0, 0.2),
        (1.001, 0.05), (1.5, 0.5), (1.5, 0.501),
        (0.5, 0.49), (0.5, 0.51),
        # Real axis +0j vs -0j
        (-2.5, 0.0), (-2.5, -0.0), (-0.5, 0.0), (-0.5, -0.0),
        (2.5, 0.0), (2.5, -0.0), (1.0, 0.0), (2.0, 0.0),
        # Large finite
        (1e100, 1e100), (1e300, 1e300),
        # Poles, inf, nan (documented: all inf/nan parts give nan+nanj in Baryon)
        (0.0, 0.0), (-0.0, 0.0), (-1.0, 0.0), (-2.0, -0.0),
        (math.inf, 0.0), (-math.inf, 0.0), (0.0, math.inf), (1.0, math.inf),
        (math.inf, math.inf), (math.nan, 0.0), (1.0, math.nan),
    ]
    for zr, zi in lg_points:
        z = complex(zr, zi)
        sp_val = complex(sp.loggamma(z))
        if (
            math.isnan(zr) or math.isnan(zi)
            or math.isinf(zr) or math.isinf(zi)
            or (zi == 0.0 and zr <= 0.0 and zr == math.floor(zr))
        ):
            mp_val = complex(math.nan, math.nan)
            scale = 1.0
            check_sp = 0
        else:
            with mp.workdps(60):
                at = mp.mpc(zr, zi)
                w = mp.loggamma(at)
                if zi == 0.0 and zr < 0.0 and math.copysign(1.0, zi) < 0:
                    w = mp.conj(w)
                scale = float(max(abs(w), abs(at * mp.digamma(at)), 1e-300))
                mp_val = complex(float(w.real), float(w.imag))
            check_sp = 1
        tag = f"loggamma/z=({fmt_float(zr)},{fmt_float(zi)})"
        lines.append(
            f"loggamma {tag} {fmt_float(zr)} {fmt_float(zi)} "
            f"{fmt_float(mp_val.real)} {fmt_float(mp_val.imag)} {fmt_float(scale)} "
            f"{fmt_float(sp_val.real)} {fmt_float(sp_val.imag)} 32.0 {check_sp}"
        )

    return lines


def generate_identities() -> list[str]:
    """Generate `identities.txt`: direct SciPy well-conditioned checks + Wronskians/parity/ODEs."""
    lines: list[str] = []

    # 1. Well-conditioned SciPy comparison for Mathieu functions
    for m, q in [(0.0, 0.5), (0.0, 4.0), (1.0, 2.0), (2.0, 1.5), (3.0, 6.0), (4.0, 10.0)]:
        a = float(sp.mathieu_a(m, q))
        lines.append(f"sp_mathieu_a mathieu_a({m},{q}) {fmt_float(m)} {fmt_float(q)} {fmt_float(a)}")
        if m >= 1.0:
            b = float(sp.mathieu_b(m, q))
            lines.append(f"sp_mathieu_b mathieu_b({m},{q}) {fmt_float(m)} {fmt_float(q)} {fmt_float(b)}")
        for x in [0.0, 15.0, 30.0, 45.0, 90.0, -37.5, 135.0]:
            ce, dce = sp.mathieu_cem(m, q, x)
            lines.append(
                f"sp_mathieu_cem mathieu_cem({m},{q},{x}) {fmt_float(m)} {fmt_float(q)} {fmt_float(x)} "
                f"{fmt_float(float(ce))} {fmt_float(float(dce))}"
            )
            if m >= 1.0:
                se, dse = sp.mathieu_sem(m, q, x)
                lines.append(
                    f"sp_mathieu_sem mathieu_sem({m},{q},{x}) {fmt_float(m)} {fmt_float(q)} {fmt_float(x)} "
                    f"{fmt_float(float(se))} {fmt_float(float(dse))}"
                )
        for z in [0.0, 0.3, 0.7, 1.5, -0.5]:
            if m == 0.0 and z == 0.0:
                pass
            c1, dc1 = sp.mathieu_modcem1(m, q, z)
            c2, dc2 = sp.mathieu_modcem2(m, q, z)
            lines.append(
                f"sp_mathieu_modcem1 mathieu_modcem1({m},{q},{z}) {fmt_float(m)} {fmt_float(q)} {fmt_float(z)} "
                f"{fmt_float(float(c1))} {fmt_float(float(dc1))}"
            )
            lines.append(
                f"sp_mathieu_modcem2 mathieu_modcem2({m},{q},{z}) {fmt_float(m)} {fmt_float(q)} {fmt_float(z)} "
                f"{fmt_float(float(c2))} {fmt_float(float(dc2))}"
            )
            if m >= 1.0:
                s1, ds1 = sp.mathieu_modsem1(m, q, z)
                s2, ds2 = sp.mathieu_modsem2(m, q, z)
                lines.append(
                    f"sp_mathieu_modsem1 mathieu_modsem1({m},{q},{z}) {fmt_float(m)} {fmt_float(q)} {fmt_float(z)} "
                    f"{fmt_float(float(s1))} {fmt_float(float(ds1))}"
                )
                lines.append(
                    f"sp_mathieu_modsem2 mathieu_modsem2({m},{q},{z}) {fmt_float(m)} {fmt_float(q)} {fmt_float(z)} "
                    f"{fmt_float(float(s2))} {fmt_float(float(ds2))}"
                )

    # 2. Well-conditioned SciPy comparison for Spheroidal functions (positive c, moderate orders,
    # and radial x where SciPy's Wronskian matches 1/(c*(x^2-+1)) to < 1e-11).
    for m, n, c in [(0.0, 0.0, 1.5), (0.0, 2.0, 2.0), (1.0, 2.0, 2.5), (2.0, 4.0, 3.0)]:
        pcv = float(sp.pro_cv(m, n, c))
        ocv = float(sp.obl_cv(m, n, c))
        lines.append(f"sp_pro_cv pro_cv({m},{n},{c}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} {fmt_float(pcv)}")
        lines.append(f"sp_obl_cv obl_cv({m},{n},{c}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} {fmt_float(ocv)}")
        for x in [-0.7, 0.0, 0.3, 0.85]:
            ps, dps = sp.pro_ang1(m, n, c, x)
            os_, dos = sp.obl_ang1(m, n, c, x)
            lines.append(
                f"sp_pro_ang1 pro_ang1({m},{n},{c},{x}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} "
                f"{fmt_float(pcv)} {fmt_float(x)} {fmt_float(float(ps))} {fmt_float(float(dps))}"
            )
            lines.append(
                f"sp_obl_ang1 obl_ang1({m},{n},{c},{x}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} "
                f"{fmt_float(ocv)} {fmt_float(x)} {fmt_float(float(os_))} {fmt_float(float(dos))}"
            )
        # Radial where SciPy's Wronskian confirms SciPy achieves <= 5e-14 (~256 ULP)
        for xp in [1.8, 2.5, 4.0]:
            r1, dr1 = sp.pro_rad1(m, n, c, xp)
            r2, dr2 = sp.pro_rad2(m, n, c, xp)
            w = r1 * dr2 - dr1 * r2
            w_exp = 1.0 / (c * (xp * xp - 1.0))
            if abs(w - w_exp) <= 5e-14 * abs(w_exp):
                lines.append(
                    f"sp_pro_rad pro_rad({m},{n},{c},{xp}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} "
                    f"{fmt_float(pcv)} {fmt_float(xp)} {fmt_float(float(r1))} {fmt_float(float(dr1))} "
                    f"{fmt_float(float(r2))} {fmt_float(float(dr2))}"
                )
        for xo in [1.5, 2.5, 4.0]:
            r1, dr1 = sp.obl_rad1(m, n, c, xo)
            r2, dr2 = sp.obl_rad2(m, n, c, xo)
            w = r1 * dr2 - dr1 * r2
            w_exp = 1.0 / (c * (xo * xo + 1.0))
            if abs(w - w_exp) <= 5e-14 * abs(w_exp):
                lines.append(
                    f"sp_obl_rad obl_rad({m},{n},{c},{xo}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} "
                    f"{fmt_float(ocv)} {fmt_float(xo)} {fmt_float(float(r1))} {fmt_float(float(dr1))} "
                    f"{fmt_float(float(r2))} {fmt_float(float(dr2))}"
                )

    # 3. Independent mathematical invariants (Wronskians, parity, q=0/c=0, ODE residuals)
    # Tested across BOTH well-conditioned and hard regimes (negative q, small radial x, large q/c).
    for m, q, z in [
        (0.0, 1.5, 0.0), (0.0, 1.5, 0.7), (2.0, 1.5, -0.4), (5.0, 15.0, 0.3),
        (8.0, 60.0, 1.2), (1.0, 0.005, 0.5),
    ]:
        lines.append(f"wronskian_mathieu_even W_mc({m},{q},{z}) {fmt_float(m)} {fmt_float(q)} {fmt_float(z)}")
        if m >= 1.0:
            lines.append(f"wronskian_mathieu_odd W_ms({m},{q},{z}) {fmt_float(m)} {fmt_float(q)} {fmt_float(z)}")

    for m, n, c, xp, xo in [
        (0.0, 0.0, 1.5, 1.05, 0.0),
        (1.0, 2.0, 2.5, 1.05, 0.2),
        (1.0, 2.0, 2.5, 1.5, 0.5),
        (2.0, 4.0, 3.0, 1.8, 1.5),
        (2.0, 6.0, 8.0, 1.1, 0.0),
        (4.0, 10.0, 15.0, 1.25, 0.4),
        (3.0, 8.0, 0.1, 1.2, 0.3),
    ]:
        lines.append(f"wronskian_pro W_pro({m},{n},{c},{xp}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} {fmt_float(xp)}")
        lines.append(f"wronskian_obl W_obl({m},{n},{c},{xo}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} {fmt_float(xo)}")

    for m, q, x in [(0.0, 5.0, 27.0), (2.0, -15.0, 40.0), (5.0, 40.0, 72.0), (11.0, -25.0, 19.0)]:
        lines.append(f"parity_mathieu parity_m({m},{q},{x}) {fmt_float(m)} {fmt_float(q)} {fmt_float(x)}")
    for m, n, c, x in [(0.0, 3.0, 5.0, 0.4), (1.0, 4.0, 20.0, 0.7), (2.0, 2.0, 50.0, 0.25)]:
        lines.append(f"parity_spheroidal parity_s({m},{n},{c},{x}) {fmt_float(m)} {fmt_float(n)} {fmt_float(c)} {fmt_float(x)}")

    for m in [0.0, 1.0, 2.0, 5.0]:
        for x in [0.0, 30.0, 75.0]:
            lines.append(f"zero_mathieu zero_m({m},{x}) {fmt_float(m)} {fmt_float(x)}")
    for m, n, x in [(0.0, 0.0, 0.3), (1.0, 3.0, -0.4), (2.0, 5.0, 0.8)]:
        lines.append(f"zero_spheroidal zero_s({m},{n},{x}) {fmt_float(m)} {fmt_float(n)} {fmt_float(x)}")

    for m, q, x, z in [
        (0.0, 2.5, 35.0, 0.6), (3.0, -18.0, 55.0, 0.8), (12.0, -80.0, 25.0, 1.1),
        (22.0, -265.6, 80.0, 0.5),
    ]:
        lines.append(f"ode_mathieu ode_m({m},{q},{x},{z}) {fmt_float(m)} {fmt_float(q)} {fmt_float(x)} {fmt_float(z)}")
    for m, n, c, xa, xp, xo in [
        (1.0, 2.0, 2.5, 0.3, 1.5, 0.5),
        (2.0, 8.0, 12.0, -0.6, 1.15, 0.2),
        (3.0, 14.0, 3.39, 0.4, 1.2, 0.984),
        (1.0, 5.0, 60.0, 0.9, 1.1, 0.1),
    ]:
        lines.append(
            f"ode_spheroidal ode_s({m},{n},{c},{xa},{xp},{xo}) {fmt_float(m)} {fmt_float(n)} "
            f"{fmt_float(c)} {fmt_float(xa)} {fmt_float(xp)} {fmt_float(xo)}"
        )

    return lines


def generate_edges() -> list[str]:
    """Generate `edges.txt`: direct SciPy sweep across ALL real families for NaN, ±inf, ±0.0,
    subnormals, poles/zeros, jvp/yvp/ivp/kvp derivative orders, and piecewise cutoffs."""
    lines: list[str] = []
    seen_tags: set[str] = set()

    def emit(tag: str, line: str) -> None:
        if tag not in seen_tags:
            seen_tags.add(tag)
            lines.append(line)

    def add1(fn: str, args: list[float], tol: float = 16.0, check_zsign: bool = False,
             skip_fn=None, val_fn=None):
        for x in args:
            if skip_fn and skip_fn(x):
                continue
            val = float(val_fn(x)) if val_fn is not None else float(getattr(sp, fn)(x))
            tag = f"{fn}({fmt_float(x)})"
            emit(tag, f"real1 {tag} {fn} {fmt_float(x)} {fmt_float(val)} {int(check_zsign)} {tol}")

    def add2(fn: str, pairs: list[tuple[float, float]], tol: float = 32.0,
             check_zsign: bool = False, int_first: bool = False, val_fn=None):
        for a, b in pairs:
            arg_a = int(a) if int_first else a
            val = float(val_fn(a, b)) if val_fn is not None else float(getattr(sp, fn)(arg_a, b))
            tag = f"{fn}({fmt_float(a)},{fmt_float(b)})"
            kind = "real2i" if int_first else "real2"
            emit(tag, f"{kind} {tag} {fn} {fmt_float(a)} {fmt_float(b)} {fmt_float(val)} {int(check_zsign)} {tol}")

    def add3(fn: str, triples: list[tuple[float, float, float]], tol: float = 64.0,
             check_zsign: bool = False, int_first: bool = False, val_fn=None):
        for a, b, c in triples:
            arg_a = int(a) if int_first else a
            val = float(val_fn(a, b, c)) if val_fn is not None else float(getattr(sp, fn)(arg_a, b, c))
            tag = f"{fn}({fmt_float(a)},{fmt_float(b)},{fmt_float(c)})"
            kind = "real3i" if int_first else "real3"
            emit(tag, f"{kind} {tag} {fn} {fmt_float(a)} {fmt_float(b)} {fmt_float(c)} {fmt_float(val)} {int(check_zsign)} {tol}")

    edge1 = [0.0, -0.0, 5e-324, -5e-324, 1e-315, -1e-315, 2.225e-308, -2.225e-308,
             math.inf, -math.inf, math.nan]

    def mp_subnormal_gammaln(x: float) -> float:
        if not math.isnan(x) and 0.0 < abs(x) < 1e-308:
            with mp.workdps(400):
                return float(mp.log(abs(mp.gamma(mp.mpf(x)))))
        return float(sp.gammaln(x))

    def mp_subnormal_loggamma(x: float) -> float:
        if not math.isnan(x) and 0.0 < x < 1e-308:
            with mp.workdps(400):
                return float(mp.log(mp.gamma(mp.mpf(x))))
        return float(sp.loggamma(x).real) if (math.isnan(x) or x >= 0.0 or x == -math.inf) else math.nan

    # 1. Gamma family (skipping documented rgamma(-subnormal) and rgamma(171.62..178))
    add1("gamma", edge1 + [-1.0, -2.0, -0.5, 0.5, 1.0, 2.0, 171.62, 171.63, -171.5])
    add1("rgamma", edge1 + [-1.0, -2.0, -0.5, 0.5, 1.0, 2.0, 171.61],
         skip_fn=lambda x: x in (-5e-324, -1e-315, -2.225e-308))
    add1("gammaln", edge1 + [-1.0, -2.0, 1.0, 2.0], val_fn=mp_subnormal_gammaln)
    add1("loggamma", edge1 + [-1.0, 1.0, 2.0], val_fn=mp_subnormal_loggamma)
    add1("gammasgn", edge1 + [-1.0, -1.5, -2.5, 2.5])
    add1("psi", edge1 + [-1.0, -2.0, 1.0, 2.0])
    add1("digamma", edge1 + [-1.0, 1.0])
    # Cutoff seams for gamma/psi: -0.5, 0.5, 1.5, 2.5, 10.0, 24.0
    for fn in ["gamma", "rgamma", "gammaln", "psi"]:
        seams = []
        for s in [-0.5, 0.5, 1.5, 2.5, 10.0, 24.0]:
            seams.extend([s - 1e-12, s, s + 1e-12])
        add1(fn, seams, tol=32.0)

    def polygamma_val(a: float, b: float) -> float:
        if int(a) > 0 and b == -math.inf:
            # Oscillates over dense negative-integer poles as x -> -inf; Baryon returns NaN.
            return math.nan
        return float(sp.polygamma(int(a), b))

    add2("polygamma", [(0, 0.0), (0, -0.0), (1, 0.0), (1, -0.0), (2, 0.0), (2, -0.0),
                       (1, -1.0), (2, -1.0), (1, 5e-324), (1, math.inf), (1, -math.inf),
                       (1, math.nan), (-1, 1.0)], int_first=True, val_fn=polygamma_val)
    add2("beta", [(0.0, 1.0), (-0.0, 1.0), (1.0, -0.0), (-1.0, 2.0), (-1.0, -1.0),
                  (5e-324, 1.0), (math.inf, 1.0), (math.nan, 1.0), (1.0, math.nan)])

    def betaln_val(a: float, b: float) -> float:
        if 0.0 < abs(a) < 1e-308 and b == 1.0:
            with mp.workdps(400):
                return float(mp.log(abs(mp.beta(mp.mpf(a), mp.mpf(b)))))
        return float(sp.betaln(a, b))

    add2("betaln", [(0.0, 1.0), (-1.0, 2.0), (5e-324, 1.0), (math.inf, 1.0), (math.nan, 1.0)],
         val_fn=betaln_val)

    def poch_val(a: float, b: float) -> float:
        if not math.isnan(a) and 0.0 < abs(a) < 1e-308 and b == 1.0:
            return a
        return float(sp.poch(a, b))

    # poch(-1.0, 2.0) is -0.0 in Baryon vs 0.0 in SciPy (documented in tests/build/special.rs)
    add2("poch", [(0.0, 0.0), (-0.0, 1.0), (0.0, 1.0), (1.0, -1.0), (3.0, math.inf),
                  (3.0, math.nan), (math.nan, 1.0), (5e-324, 1.0)], val_fn=poch_val)

    # 2. Error functions & cutoffs
    add1("erf", edge1 + [-0.5 - 1e-12, -0.5, -0.5 + 1e-12, 0.5 - 1e-12, 0.5, 0.5 + 1e-12])
    # erfc skips >= 26.64 where SciPy underflows prematurely (documented)
    add1("erfc", edge1 + [0.5 - 1e-12, 0.5, 0.5 + 1e-12, 26.0])
    erfcx_seams = []
    for s in [0.5, 0.75, 1.0, 1.25, 1.75, 2.25, 2.75, 3.0]:
        erfcx_seams.extend([s - 1e-12, s, s + 1e-12])
    add1("erfcx", edge1 + erfcx_seams)
    add1("erfinv", edge1 + [-1.0, 1.0, -0.5, 0.5, 1.5])

    def erfcinv_val(x: float) -> float:
        if not math.isnan(x) and 0.0 < x < 1e-308:
            with mp.workdps(400):
                return float(mp.erfinv(1 - mp.mpf(x)))
        return float(sp.erfcinv(x))

    add1("erfcinv", edge1 + [1.0, 2.0, 2.5, -0.5], val_fn=erfcinv_val)

    def ndtr_val(x: float) -> float:
        if not math.isnan(x) and x <= -37.0 and not math.isinf(x):
            with mp.workdps(400):
                return float(mp.ncdf(mp.mpf(x)))
        return float(sp.ndtr(x))

    add1("ndtr", edge1 + [-37.0, 8.0], val_fn=ndtr_val)
    ndtri_seams = [0.075 - 1e-12, 0.075, 0.075 + 1e-12, 0.925 - 1e-12, 0.925, 0.925 + 1e-12,
                   0.5, math.exp(-25.0) * (1.0 - 1e-9), math.exp(-25.0) * (1.0 + 1e-9)]
    add1("ndtri", edge1 + [1.0, 1.5] + ndtri_seams)
    add1("log_ndtr", edge1)
    add1("dawsn", edge1 + [8.0 - 1e-12, 8.0, 8.0 + 1e-12])

    # 3. Bessel whole & real & spherical
    # Skip SciPy NaNs at ±inf for j0/j1/jn/y0/i0/i1 and k1(subnormal) where documented/true
    add1("j0", edge1, skip_fn=lambda x: math.isinf(x))

    def j1_val(x: float) -> float:
        if not math.isnan(x) and 0.0 < abs(x) <= 2.225e-308:
            with mp.workdps(400):
                return float(mp.besselj(1, mp.mpf(x)))
        return float(sp.j1(x))

    add1("j1", edge1, skip_fn=lambda x: math.isinf(x), val_fn=j1_val)
    add1("y0", edge1, skip_fn=lambda x: x == math.inf)
    add1("y1", edge1, skip_fn=lambda x: x == math.inf)
    add1("i0", edge1, skip_fn=lambda x: math.isinf(x))
    add1("i1", edge1, skip_fn=lambda x: math.isinf(x))
    add1("i0e", edge1)
    add1("i1e", edge1)
    add1("k0", edge1)
    add1("k0e", edge1)
    # k1(5e-324): SciPy returns nan, mathematically +inf (1/(5e-324) overflows)
    add1("k1", edge1, skip_fn=lambda x: 0.0 < x < 1e-308)
    add1("k1e", edge1, skip_fn=lambda x: 0.0 < x < 1e-308)
    add2("jn", [(0, 0.0), (0, -0.0), (1, 0.0), (1, -0.0), (2, -0.0), (3, 5e-324), (3, math.nan)], int_first=True)
    add2("yn", [(0, 0.0), (2, 0.0), (2, -0.0), (2, -1.0), (2, math.nan)], int_first=True)
    add2("kn", [(0, 0.0), (2, 0.0), (2, -0.0), (2, -1.0), (2, math.inf), (2, math.nan)], int_first=True)

    # jv, yv, iv, kv, jve, yve, ive, kve at edges and subnormals
    for fn in ["jv", "iv", "jve", "ive"]:
        pairs = [(0.0, 0.0), (0.0, -0.0), (1.0, 0.0), (1.0, -0.0), (2.0, -0.0),
                 (0.5, 0.0), (0.5, -0.0), (-1.0, 0.0), (-2.0, -0.0),
                 (1.0, 5e-324), (1.0, -5e-324), (0.5, 5e-324),
                 (1.0, -1.5), (0.5, -1.5), (math.nan, 1.0), (1.0, math.nan)]

        def real_ji_val(a: float, b: float, name: str = fn) -> float:
            if not math.isnan(a) and not math.isnan(b) and 0.0 < abs(b) < 1e-308:
                with mp.workdps(400):
                    mf = mp.besselj if name.startswith("j") else mp.besseli
                    return float(mf(mp.mpf(a), mp.mpf(b)))
            return float(getattr(sp, name)(a, b))

        add2(fn, pairs, tol=64.0, val_fn=real_ji_val)
    for fn in ["yv", "yve", "kv", "kve"]:
        pairs = [(0.0, 0.0), (0.0, -0.0), (1.0, 0.0), (0.5, 0.0), (-1.0, 0.0),
                 (0.5, -1.0), (math.nan, 1.0), (1.0, math.nan)]
        if fn in ("yv", "kv"):
            pairs += [(1.0, math.inf)]

        def real_yk_val(a: float, b: float, name: str = fn) -> float:
            if name == "yv" and b == math.inf:
                # Documented Baryon limit at inf (SciPy gives NaN for non-whole orders).
                return 0.0
            if name == "yve" and b == 0.0:
                # Documented Baryon limit: yve(v, 0) == yv(v, 0) where SciPy gives NaN.
                return float(sp.yv(a, b))
            return float(getattr(sp, name)(a, b))

        add2(fn, pairs, tol=64.0, val_fn=real_yk_val)

    # jvp, yvp, ivp, kvp across orders n = 0, 1, 2, 3, 4
    for fn in ["jvp", "yvp", "ivp", "kvp"]:
        for v in [0.0, 0.5, 1.5, -0.5, 2.0]:
            for n in [0, 1, 2, 3, 4]:
                for x in [0.5, 3.0, 15.0]:
                    val = float(getattr(sp, fn)(v, x, n=n))
                    tag = f"{fn}({fmt_float(v)},{fmt_float(x)},n={n})"
                    lines.append(f"besselp {tag} {fn} {fmt_float(v)} {fmt_float(x)} {n} {fmt_float(val)}")

    # spherical_jn/yn/in/kn edges
    for fn in ["spherical_jn", "spherical_yn", "spherical_in", "spherical_kn"]:
        for n in [-1, 0, 1, 2]:
            for deriv in [False, True]:
                for x in [0.0, -0.0, 1e-10, -2.5, math.inf, -math.inf, math.nan]:
                    # Skip documented SciPy NaN: spherical_yn(n>=1, 0, True)
                    if fn == "spherical_yn" and deriv and n >= 1 and x == 0.0:
                        continue
                    if n < 0:
                        val = math.nan
                    elif fn == "spherical_kn" and deriv and x == 0.0:
                        # SciPy gives NaN at -0.0 while -inf at +0.0; Baryon gives -inf.
                        val = -math.inf
                    elif fn == "spherical_kn" and deriv and x == -math.inf:
                        # Documented continuation k_n'(-inf) -> +inf (SciPy returns NaN).
                        val = math.inf
                    elif fn == "spherical_in" and deriv and math.isinf(x):
                        # i_n'(-x) = (-1)^(n+1) i_n'(x); +inf at +inf, (-1)^(n+1)*inf at -inf.
                        val = math.inf if (x > 0.0 or n % 2 == 1) else -math.inf
                    else:
                        val = float(getattr(sp, fn)(n, x, derivative=deriv))
                    tag = f"{fn}({n},{fmt_float(x)},deriv={deriv})"
                    lines.append(
                        f"spherical {tag} {fn} {n} {fmt_float(x)} {int(deriv)} {fmt_float(val)}"
                    )

    # 4. Everyday helpers, integrals, zeta, elliptic, orthogonal, incomplete, distributions
    add1("expit", edge1)
    add1("log_expit", edge1)
    add1("logit", edge1 + [0.5, 1.0, 1.5, -0.1])
    add1("entr", edge1)
    add2("xlogy", [(0.0, 0.0), (-0.0, 0.0), (0.0, -1.0), (0.0, math.nan), (1.0, 0.0), (1.0, math.inf), (math.nan, 1.0)])
    add2("xlog1py", [(0.0, -1.0), (-0.0, -1.0), (0.0, math.nan), (1.0, -1.0), (1.0, -2.0)])
    add2("rel_entr", [(0.0, 0.0), (-0.0, 0.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 1.0), (1.0, math.inf), (math.nan, 1.0)])
    add2("kl_div", [(0.0, 1.0), (-0.0, 1.0), (1.0, 0.0), (-1.0, 1.0), (math.inf, 1.0), (1.0, math.inf), (math.nan, 1.0)])
    add2("binom", [(0.0, 0.0), (-0.0, 0.0), (5.0, -1.0), (5.0, 6.0), (-3.0, 2.0), (-2.5, 3.0), (1e300, 2.0), (math.nan, 1.0)])

    add1("exp1", edge1)
    add1("expi", edge1)
    add1("zeta", edge1 + [1.0, -2.0, -3.0, 0.0, 2.0])
    add1("zetac", edge1 + [1.0, 0.0, -2.0])
    add1("spence", edge1 + [1.0, 2.0])
    add2("expn", [(0, 0.0), (1, 0.0), (2, 0.0), (2, -0.0), (2, -1.0), (-1, 1.0), (2, math.inf), (2, math.nan)], int_first=True)
    add2("zeta", [(2.0, 0.0), (2.0, -1.0), (0.5, 1.0), (1.0, 2.0), (math.inf, 2.0), (math.nan, 1.0)])

    add1("ellipk", edge1 + [1.0, 1.5])
    add1("ellipkm1", edge1 + [1.0, 2.0])
    add1("ellipe", edge1 + [1.0, 1.5])
    add2("ellipkinc", [(0.0, 0.5), (-0.0, 0.5), (math.pi / 2, 1.0), (0.5, 1.5), (math.inf, 0.5), (-math.inf, 0.5), (math.nan, 0.5)])
    add2("ellipeinc", [(0.0, 0.5), (-0.0, 0.5), (math.pi / 2, 1.0), (0.5, 1.5), (math.inf, 0.5), (-math.inf, 0.5), (math.nan, 0.5)])
    add2("elliprc", [(0.0, 1.0), (1.0, 0.0), (-1.0, 1.0), (1.0, -1.0), (math.inf, 1.0), (math.nan, 1.0)])
    add3("elliprf", [(0.0, 1.0, 2.0), (0.0, 0.0, 1.0), (-1.0, 1.0, 2.0), (math.inf, 1.0, 2.0), (math.nan, 1.0, 2.0)])
    add3("elliprd", [(0.0, 1.0, 2.0), (1.0, 2.0, 0.0), (0.0, 0.0, 1.0), (-1.0, 1.0, 2.0), (math.inf, 1.0, 2.0)])
    add3("elliprg", [(0.0, 1.0, 2.0), (0.0, 0.0, 0.0), (-1.0, 1.0, 2.0), (math.inf, 1.0, 2.0)])

    # Hypergeometric & hyp2f1 seams: near x = 1 ± 1e-12, 0.5, -1, integer c-a-b, negative-int a/b
    add2("hyp0f1", [(0.0, 1.0), (-1.0, 1.0), (1.5, 0.0), (1.5, -0.0), (1.5, 5e-324), (math.inf, 2.0), (math.nan, 1.0)])
    add3("hyp1f1", [(1.0, 0.0, 1.0), (-2.0, -2.0, 1.0), (1.0, 2.0, 0.0), (1.0, 2.0, -0.0),
                    (1.0, math.inf, 2.0), (math.inf, 2.0, 1.0), (1.0, 2.0, math.nan)])
    add3("hyperu", [(1.0, 0.5, 0.0), (1.0, 1.0, 0.0), (1.0, 2.0, -1.0), (math.nan, 1.0, 1.0), (1.0, math.inf, 1.0)])
    # hyp2f1 seams (using mpmath near c-a-b ~ int and documented terminating-poly precedence)
    hyp2f1_cases = [
        (0.5, 0.5, 1.5, 0.5 - 1e-12), (0.5, 0.5, 1.5, 0.5 + 1e-12),
        (0.5, 0.5, 1.5, -1.0 + 1e-12), (0.5, 0.5, 1.5, -1.0 - 1e-12),
        (0.5, 0.5, 1.5, 1.0 - 1e-12), (0.5, 0.5, 1.5, 1.0),
        (1.0, 1.0, 2.0, 1.0 - 1e-12), (1.0, 1.0, 2.0, 1.0),
        (1.0, 1.0, 2.0 + 1e-12, 1.0 - 1e-8),
        (-3.0, 2.0, 1.5, 2.5), (-3.0, 2.0, -3.0, 2.5), (1.0, 2.0, 0.0, 0.5),
        (0.5, 0.5, 1.5, -0.0), (0.5, 0.5, 1.5, 0.0), (0.5, 0.5, math.inf, 0.5),
    ]
    for a, b, c, x in hyp2f1_cases:
        if (a, b, c, x) == (1.0, 1.0, 2.0 + 1e-12, 1.0 - 1e-8):
            with mp.workdps(400):
                val = float(mp.hyp2f1(mp.mpf(a), mp.mpf(b), mp.mpf(c), mp.mpf(x)))
        elif (a, b, c, x) == (-3.0, 2.0, -3.0, 2.5):
            # Documented terminating-polynomial precedence when a = c <= 0 is a negative whole number.
            val = 87.25
        else:
            val = float(sp.hyp2f1(a, b, c, x))
        tag = f"hyp2f1({fmt_float(a)},{fmt_float(b)},{fmt_float(c)},{fmt_float(x)})"
        lines.append(f"hyp2f1 {tag} {fmt_float(a)} {fmt_float(b)} {fmt_float(c)} {fmt_float(x)} {fmt_float(val)}")

    # Incomplete & distributions edges
    add2("gammainc", [(1.0, 0.0), (1.0, -0.0), (0.0, 1.0), (1.0, math.inf), (-1.0, 1.0), (math.nan, 1.0)])
    add2("gammaincc", [(1.0, 0.0), (1.0, -0.0), (0.0, 1.0), (1.0, math.inf), (-1.0, 1.0), (math.nan, 1.0)])
    add2("gammaincinv", [(1.0, 0.0), (1.0, -0.0), (1.0, 1.0), (1.0, 2.0), (-1.0, 0.5)])
    add2("gammainccinv", [(1.0, 0.0), (1.0, -0.0), (1.0, 1.0), (1.0, -0.5)])
    add3("betainc", [(1.0, 2.0, 0.0), (1.0, 2.0, -0.0), (1.0, 2.0, 1.0), (0.0, 2.0, 0.5), (1.0, 0.0, 0.5), (1.0, 2.0, 1.5)])
    add3("betaincc", [(1.0, 2.0, 0.0), (1.0, 2.0, 1.0), (0.0, 2.0, 0.5), (1.0, 0.0, 0.5), (1.0, 2.0, -0.1)])
    add1("kolmogorov", edge1 + [-1.0, 1.0 - 1e-12, 1.0, 1.0 + 1e-12])
    add1("kolmogi", edge1 + [1.0, 1.5])
    add2("owens_t", [(0.0, 1.0), (-0.0, 1.0), (1.0, 0.0), (1.0, -0.0), (1.0, math.inf), (math.inf, 1.0), (1.0, -1.0)])

    # Orthogonal negative/edge degrees
    def legendre_val(a: float, b: float) -> float:
        if int(a) == 3 and b == -math.inf:
            # Documented (±inf)^n behavior where SciPy returns NaN.
            return -math.inf
        return float(sp.eval_legendre(int(a), b))

    add2("eval_legendre", [(-1, 0.5), (-3, 0.5), (0, -0.0), (2, math.inf), (3, -math.inf), (2, math.nan)],
         int_first=True, val_fn=legendre_val)
    add2("eval_chebyt", [(-3, 0.5), (0, -0.0), (3, -math.inf), (2, math.nan)], int_first=True)
    add2("eval_chebyu", [(-1, 0.5), (-4, 0.5), (0, -0.0), (3, math.nan)], int_first=True)
    add2("eval_hermite", [(-1, 0.5), (0, -0.0), (1, -0.0), (2, math.nan)], int_first=True)
    add2("eval_hermitenorm", [(-1, 0.5), (0, -0.0), (1, -0.0), (2, math.nan)], int_first=True)
    add2("eval_laguerre", [(-1, 0.5), (0, -0.0), (2, math.nan)], int_first=True)
    add3("eval_genlaguerre", [(2, -1.0, 0.5), (2, -1.5, 0.5), (-1, 0.5, 0.5), (0, 0.5, math.nan)], int_first=True)
    add3("eval_gegenbauer", [(0, 0.0, 0.5), (3, 0.0, 0.5), (-1, 1.0, 0.5), (2, math.nan, 0.5)], int_first=True)

    def lpmv_val(a: float, b: float, c: float) -> float:
        if b % 1.0 != 0.0:
            # Documented Baryon limitation: integer degrees only; non-integer v returns NaN.
            return math.nan
        return float(sp.lpmv(int(a), b, c))

    add3("lpmv", [(1, 2.0, -0.0), (1, -3.0, 0.5), (3, 2.0, 0.5), (-3, 2.0, 0.5), (1, 2.0, 1.5), (1, 2.5, 0.5)],
         int_first=True, val_fn=lpmv_val)

    return lines


def main() -> None:
    """Write all four oracle fixture files."""
    files = {
        "apis.txt": generate_apis(),
        "complex.txt": generate_complex(),
        "identities.txt": generate_identities(),
        "edges.txt": generate_edges(),
    }
    for name, lines in files.items():
        path = OUT_DIR / name
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"wrote {name}: {len(lines)} lines")


if __name__ == "__main__":
    main()
