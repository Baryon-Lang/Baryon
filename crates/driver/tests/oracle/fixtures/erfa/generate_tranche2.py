"""Generate pre-computed differential oracle fixtures for ERFA tranche 2 (roadmap 3.31.2).

Outputs in the script's directory (`crates/driver/tests/oracle/fixtures/erfa/`):
- `tranche2_inputs.bin`: contiguous little-endian IEEE-754 `f64` input values (`<f8`).
- `tranche2_ints.bin`: contiguous little-endian 64-bit signed integer inputs (`<i8`).
- `tranche2.json`: JSON manifest of test case descriptors and expected outputs.

Regenerate with pinned versions:
    PYTHONDONTWRITEBYTECODE=1 uv run --with pyerfa==2.0.1.5 --with numpy==2.5.5 \
        python3 generate_tranche2.py
"""

from __future__ import annotations

import json
import math
import pathlib
import struct
import warnings
from typing import Any

import erfa
import numpy as np

SEED = 20261214
N_RAND = 10

ASTROM_SPACE_SIZE = 21  # pmt(1), eb(3), eh(3), em(1), v(3), bm1(1), bpn(9)
ASTROM_TOTAL_SIZE = 31  # + along..refb(10)


def pack_f64s(*vals: float) -> str:
    """Packs Python/NumPy floats as lowercase IEEE-754 little-endian hex."""
    return struct.pack(f"<{len(vals)}d", *(float(v) for v in vals)).hex()


def flatten_vec3(v: Any) -> list[float]:
    """Flattens a 3-vector to 3 Python floats."""
    return [float(v[0]), float(v[1]), float(v[2])]


def flatten_mat3(m: Any) -> list[float]:
    """Flattens a 3x3 row-major matrix to 9 Python floats."""
    return [float(m[i, j]) for i in range(3) for j in range(3)]


def flatten_pv(pv: Any) -> list[float]:
    """Flattens a `pyerfa` dt_pv record or 2x3 array to 6 Python floats."""
    if hasattr(pv, "dtype") and pv.dtype == erfa.dt_pv:
        return flatten_vec3(pv["p"]) + flatten_vec3(pv["v"])
    return [float(pv[i][j]) for i in range(2) for j in range(3)]


def make_pv(flat: list[float]) -> np.void:
    """Constructs a `pyerfa` scalar `dt_pv` record from 6 floats."""
    return np.array((flat[:3], flat[3:6]), dtype=erfa.dt_pv)[()]


def make_ldbody_array(bodies: list[tuple[float, float, list[float]]]) -> np.ndarray:
    """Constructs a `pyerfa` `dt_eraLDBODY` structured array from `(bm, dl, pv_flat)` items."""
    arr = np.zeros(len(bodies), dtype=erfa.dt_eraLDBODY)
    for idx, (bm, dl, pv_flat) in enumerate(bodies):
        arr[idx]["bm"] = bm
        arr[idx]["dl"] = dl
        arr[idx]["pv"]["p"] = pv_flat[:3]
        arr[idx]["pv"]["v"] = pv_flat[3:6]
    return arr


def flatten_bodies(bodies: list[tuple[float, float, list[float]]]) -> list[float]:
    """Flattens a list of `(bm, dl, pv_flat)` records into contiguous `f64`s (8 per body)."""
    out: list[float] = []
    for bm, dl, pv_flat in bodies:
        assert len(pv_flat) == 6
        out.extend([float(bm), float(dl), *(float(x) for x in pv_flat)])
    return out


def astrom_to_floats(astrom: Any, mode: str) -> list[float]:
    """Extracts the 31 `f64`s of `eraASTROM`, zeroing uninitialized fields outside `mode`."""
    space = [
        float(astrom["pmt"]),
        *flatten_vec3(astrom["eb"]),
        *flatten_vec3(astrom["eh"]),
        float(astrom["em"]),
        *flatten_vec3(astrom["v"]),
        float(astrom["bm1"]),
        *flatten_mat3(astrom["bpn"]),
    ]
    terr = [
        float(astrom["along"]),
        0.0,  # `eraASTROM.phi` is never written by ERFA (`apco`/`apio`); Baryon zeroes it.
        float(astrom["xpl"]),
        float(astrom["ypl"]),
        float(astrom["sphi"]),
        float(astrom["cphi"]),
        float(astrom["diurab"]),
        float(astrom["eral"]),
        float(astrom["refa"]),
        float(astrom["refb"]),
    ]
    if mode == "space":
        return space + [0.0] * 10
    if mode == "terrestrial":
        return [0.0] * ASTROM_SPACE_SIZE + terr
    if mode == "full":
        return space + terr
    raise ValueError(f"unknown astrom mode {mode!r}")


def floats_to_astrom(vals: list[float]) -> np.void:
    """Constructs a `pyerfa` scalar `dt_eraASTROM` record from 31 floats."""
    assert len(vals) == ASTROM_TOTAL_SIZE
    bpn = [
        [vals[12], vals[13], vals[14]],
        [vals[15], vals[16], vals[17]],
        [vals[18], vals[19], vals[20]],
    ]
    tup = (
        vals[0],
        vals[1:4],
        vals[4:7],
        vals[7],
        vals[8:11],
        vals[11],
        bpn,
        vals[21],
        vals[22],
        vals[23],
        vals[24],
        vals[25],
        vals[26],
        vals[27],
        vals[28],
        vals[29],
        vals[30],
    )
    return np.array(tup, dtype=erfa.dt_eraASTROM)[()]


def encode_ops_str(val: str) -> str:
    """Encodes whitespace-only or empty tokens safely for `ops.txt`."""
    if val == "":
        return "(empty)"
    if val == " ":
        return "(space)"
    return val


class Builder:
    """Accumulates binary inputs and test cases across all ERFA tranche 2 groups."""

    def __init__(self) -> None:
        self.rng = np.random.default_rng(SEED)
        self.f64s: list[float] = []
        self.i64s: list[int] = []
        self.groups: dict[str, list[dict[str, Any]]] = {}
        self.seen_ids: set[str] = set()

    def add_f64s(self, *vals: float) -> int:
        idx = len(self.f64s)
        self.f64s.extend(float(v) for v in vals)
        return idx

    def add_i64s(self, *vals: int) -> int:
        idx = len(self.i64s)
        self.i64s.extend(int(v) for v in vals)
        return idx

    def add_case(
        self,
        group: str,
        case_id: str,
        op: str,
        kind: str,
        expected: dict[str, Any],
        fi: int = 0,
        ii: int = 0,
        strs: list[str] | None = None,
    ) -> None:
        if case_id in self.seen_ids:
            raise ValueError(f"duplicate case id: {case_id}")
        self.seen_ids.add(case_id)
        entry = {
            "id": case_id,
            "op": op,
            "fi": fi,
            "ii": ii,
            "strs": strs or [],
            "kind": kind,
            **expected,
        }
        self.groups.setdefault(group, []).append(entry)

    def add_f64_case(
        self,
        group: str,
        case_id: str,
        op: str,
        out_vals: list[float],
        fi: int = 0,
        ii: int = 0,
        strs: list[str] | None = None,
    ) -> None:
        self.add_case(
            group,
            case_id,
            op,
            "f64s",
            {"hex": pack_f64s(*out_vals)},
            fi=fi,
            ii=ii,
            strs=strs,
        )

    def add_astrom_case(
        self,
        group: str,
        case_id: str,
        op: str,
        astrom: Any,
        mode: str,
        extra_eo: float | None = None,
        fi: int = 0,
    ) -> None:
        vals = astrom_to_floats(astrom, mode)
        kind = "astrom" if extra_eo is None else "astrom_f64"
        if extra_eo is not None:
            vals.append(float(extra_eo))
        self.add_case(
            group,
            case_id,
            op,
            kind,
            {"mode": mode, "hex": pack_f64s(*vals)},
            fi=fi,
        )

    def rand_vec3(self, low: float = -10.0, high: float = 10.0) -> list[float]:
        return [float(x) for x in self.rng.uniform(low, high, 3)]

    def rand_unit_vec3(self) -> list[float]:
        while True:
            v = self.rng.normal(size=3)
            n = float(np.linalg.norm(v))
            if n > 0.1:
                return [float(x / n) for x in v]

    def rand_mat3(self) -> list[float]:
        a, b, c = self.rng.uniform(-math.pi, math.pi, 3)
        m = erfa.rz(c, erfa.ry(b, erfa.rx(a, erfa.ir())))
        return flatten_mat3(m)

    def rand_pv(self, p_scale: float = 10.0, v_scale: float = 1.0) -> list[float]:
        p = [float(x) for x in self.rng.uniform(-p_scale, p_scale, 3)]
        v = [float(x) for x in self.rng.uniform(-v_scale, v_scale, 3)]
        return p + v

    def split_jd(self, jd_base: float, offset: float, reverse: bool = False) -> tuple[float, float]:
        if reverse:
            return (float(offset), float(jd_base))
        return (float(jd_base), float(offset))


def build_geom(b: Builder) -> None:
    """Generates cases for gnomonic projections (6), horizon (2), ecliptic (2), jdcalf (1),
    sexagesimal (5), and vector/PV helpers (17): 33 routines."""
    g = "geom"

    # ---- Gnomonic projections: tpxes, tpxev, tpsts, tpstv, tpors, tporv ----
    proj_pts = [
        (f"rand/{i}", float(a), float(d), float(a0), float(d0))
        for i, (a, d, a0, d0) in enumerate(
            zip(
                b.rng.uniform(0.0, 2 * math.pi, N_RAND),
                b.rng.uniform(-1.4, 1.4, N_RAND),
                b.rng.uniform(0.0, 2 * math.pi, N_RAND),
                b.rng.uniform(-1.4, 1.4, N_RAND),
            )
        )
    ]
    proj_pts.extend([
        ("edge/exact_same", 1.3, 0.5, 1.3, 0.5),
        ("edge/north_pole_star", 0.7, math.pi / 2, 1.2, 1.4),
        ("edge/north_pole_tp", 0.7, 1.4, 1.2, math.pi / 2),
        ("edge/south_pole_tp", -0.7, -1.4, 2.5, -math.pi / 2),
        ("edge/both_poles", 0.0, math.pi / 2, 1.0, math.pi / 2),
        ("edge/wrap_2pi", 2 * math.pi, 0.0, -2 * math.pi, -0.0),
        ("edge/pi_apart", math.pi, 0.2, 0.0, 0.2),
        ("edge/large_angles", 1e4, 0.3, -1e4, 0.3),
        ("edge/near_90_pos", 0.0, 0.0, 1.5707963, 0.0),      # +1 warning
        ("edge/near_90_neg", 0.0, 0.0, 1.5707964, 0.0),      # +2 warning
        ("edge/exact_90", 0.0, math.pi / 2, 0.0, 0.0),       # d == 0.0 exact
        ("edge/antipodal_far", 0.0, 0.0, 3.0, 0.0),          # +3 warning
        ("edge/exact_antipode", 0.0, 0.0, math.pi, 0.0),     # +3 warning
    ])
    for label, a, d, a0, d0 in proj_pts:
        fi = b.add_f64s(a, d, a0, d0)
        xi, eta = erfa.tpxes(a, d, a0, d0)
        b.add_f64_case(g, f"tpxes/{label}", "tpxes", [float(xi), float(eta)], fi=fi)

        v = flatten_vec3(erfa.s2c(a, d))
        v0 = flatten_vec3(erfa.s2c(a0, d0))
        fi_v = b.add_f64s(*v, *v0)
        xiv, etav = erfa.tpxev(v, v0)
        b.add_f64_case(g, f"tpxev/{label}", "tpxev", [float(xiv), float(etav)], fi=fi_v)

    # Explicit pole vectors [0,0,±1] for tpxev & tpstv (triggers r==0 -> 1e-20 branch)
    for idx, (v, v0) in enumerate([
        ([0.0, 0.0499792, 0.99875], [0.0, 0.0, 1.0]),
        ([0.0, -0.05, -0.99875], [0.0, 0.0, -1.0]),
        ([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, -1.0], [0.0, 0.0, 1.0]),
    ]):
        fi_v = b.add_f64s(*v, *v0)
        xiv, etav = erfa.tpxev(v, v0)
        b.add_f64_case(g, f"tpxev/pole_vec/{idx}", "tpxev", [float(xiv), float(etav)], fi=fi_v)

    tpsts_pts = [
        (f"rand/{i}", float(xi), float(eta), float(a0), float(b0))
        for i, (xi, eta, a0, b0) in enumerate(
            zip(
                b.rng.uniform(-0.5, 0.5, N_RAND),
                b.rng.uniform(-0.5, 0.5, N_RAND),
                b.rng.uniform(0.0, 2 * math.pi, N_RAND),
                b.rng.uniform(-math.pi / 2, math.pi / 2, N_RAND),
            )
        )
    ]
    tpsts_pts.extend([
        ("edge/zero", 0.0, 0.0, 0.0, 0.0),
        ("edge/neg_zero", -0.0, -0.0, -math.pi, 0.0),
        ("edge/north_pole", 0.05, -0.03, 1.2, math.pi / 2),
        ("edge/south_pole", -0.05, 0.03, 2.3, -math.pi / 2),
        ("edge/large_std", 10.0, -10.0, 2 * math.pi, 0.2),
    ])
    for label, xi, eta, a0, b0 in tpsts_pts:
        fi = b.add_f64s(xi, eta, a0, b0)
        ra, dec = erfa.tpsts(xi, eta, a0, b0)
        b.add_f64_case(g, f"tpsts/{label}", "tpsts", [float(ra), float(dec)], fi=fi)

        v0 = flatten_vec3(erfa.s2c(a0, b0))
        fi_v = b.add_f64s(xi, eta, *v0)
        b.add_f64_case(g, f"tpstv/{label}", "tpstv", flatten_vec3(erfa.tpstv(xi, eta, v0)), fi=fi_v)

    for idx, (xi, eta, v0) in enumerate([
        (0.0, 0.05, [0.0, 0.0, 1.0]),
        (-0.04, 0.02, [0.0, 0.0, -1.0]),
        (0.0, 0.0, [0.0, 0.0, 1.0]),
    ]):
        fi_v = b.add_f64s(xi, eta, *v0)
        b.add_f64_case(g, f"tpstv/pole_vec/{idx}", "tpstv", flatten_vec3(erfa.tpstv(xi, eta, v0)), fi=fi_v)

    # tpors & tporv via ufunc (Baryon returns NaN for unuseful solutions where pyerfa raises KeyError)
    tpor_pts = [
        (f"rand/{i}", float(xi), float(eta), float(a), float(d))
        for i, (xi, eta, a, d) in enumerate(
            zip(
                b.rng.uniform(-0.2, 0.2, N_RAND),
                b.rng.uniform(-0.2, 0.2, N_RAND),
                b.rng.uniform(0.0, 2 * math.pi, N_RAND),
                b.rng.uniform(-1.3, 1.3, N_RAND),
            )
        )
    ]
    tpor_pts.extend([
        ("edge/one_sol", 0.01, 0.02, 1.0, 0.5),
        ("edge/two_sol_north", -0.03, 0.07, 1.3, 1.5),
        ("edge/two_sol_south", 0.02, -0.06, 2.0, -1.52),
        ("edge/zero_sol", 0.5, 0.0, 1.0, 1.5),
        ("edge/pole_zero_xi", 0.0, 0.05, 1.2, math.pi / 2),
        ("edge/pole_nonzero_xi", 0.1, 0.0, 1.2, math.pi / 2),
        ("edge/pole_zero_both", 0.0, 0.0, 1.2, math.pi / 2),
        ("edge/exact_w2_zero", 0.75, 0.0, 0.0, math.asin(0.8)),
        ("edge/zero_offsets", 0.0, 0.0, 0.0, 0.0),
    ])
    for label, xi, eta, a, d in tpor_pts:
        fi = b.add_f64s(xi, eta, a, d)
        a01, b01, a02, b02, n_sol = erfa.ufunc.tpors(xi, eta, a, d)
        if n_sol == 0:
            want_s = [math.nan, math.nan, math.nan, math.nan]
        elif n_sol == 1:
            want_s = [float(a01), float(b01), math.nan, math.nan]
        else:
            want_s = [float(a01), float(b01), float(a02), float(b02)]
        b.add_f64_case(g, f"tpors/{label}", "tpors", want_s, fi=fi)

        v = flatten_vec3(erfa.s2c(a, d))
        fi_v = b.add_f64s(xi, eta, *v)
        v01, v02, n_solv = erfa.ufunc.tporv(xi, eta, v)
        if n_solv == 0:
            want_v = [math.nan] * 6
        elif n_solv == 1:
            want_v = [*flatten_vec3(v01), math.nan, math.nan, math.nan]
        else:
            want_v = [*flatten_vec3(v01), *flatten_vec3(v02)]
        b.add_f64_case(g, f"tporv/{label}", "tporv", want_v, fi=fi_v)

    for idx, (xi, eta, v) in enumerate([
        (0.0, 0.0, [0.0, 0.0, 1.0]),
        (0.1, 0.0, [0.0, 0.0, 1.0]),
        (0.0, 0.05, [0.0, 0.0, -1.0]),
    ]):
        fi_v = b.add_f64s(xi, eta, *v)
        v01, v02, n_solv = erfa.ufunc.tporv(xi, eta, v)
        want_v = (
            [math.nan] * 6
            if n_solv == 0
            else ([*flatten_vec3(v01), math.nan, math.nan, math.nan] if n_solv == 1 else [*flatten_vec3(v01), *flatten_vec3(v02)])
        )
        b.add_f64_case(g, f"tporv/pole_vec/{idx}", "tporv", want_v, fi=fi_v)

    # ---- Horizon: hd2ae, hd2pa ----
    hor_pts = [
        (f"rand/{i}", float(ha), float(dec), float(phi))
        for i, (ha, dec, phi) in enumerate(
            zip(
                b.rng.uniform(-math.pi, math.pi, N_RAND),
                b.rng.uniform(-math.pi / 2, math.pi / 2, N_RAND),
                b.rng.uniform(-math.pi / 2, math.pi / 2, N_RAND),
            )
        )
    ]
    hor_pts.extend([
        ("edge/zero", 0.0, 0.0, 0.0),
        ("edge/zenith", 0.0, 0.5, 0.5),
        ("edge/nadir", math.pi, -0.5, 0.5),
        ("edge/north_pole_star", 1.1, math.pi / 2, 0.3),
        ("edge/south_pole_star", -1.1, -math.pi / 2, -0.3),
        ("edge/north_pole_obs", 1.1, 0.4, math.pi / 2),
        ("edge/south_pole_obs", -1.1, -0.4, -math.pi / 2),
        ("edge/wrap_2pi", 2 * math.pi, 0.2, -0.4),
        ("edge/large_ha", -1e5, 0.1, 0.8),
    ])
    for label, ha, dec, phi in hor_pts:
        fi = b.add_f64s(ha, dec, phi)
        az, el = erfa.hd2ae(ha, dec, phi)
        b.add_f64_case(g, f"hd2ae/{label}", "hd2ae", [float(az), float(el)], fi=fi)
        b.add_f64_case(g, f"hd2pa/{label}", "hd2pa", [float(erfa.hd2pa(ha, dec, phi))], fi=fi)

    # ---- Ecliptic: eqec06, eceq06 ----
    ecl_dates = [
        (f"rand/{i}", *b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1)))
        for i, off in enumerate(b.rng.uniform(-36525.0, 36525.0, N_RAND))
    ]
    ecl_dates.extend([
        ("edge/j2000", 2451545.0, 0.0),
        ("edge/rev_split", 0.401182685, 2456165.5),
        ("edge/hist_1500", 2268923.5, 0.0),
        ("edge/fut_2500", 2634167.5, 0.0),
    ])
    ecl_angles = [
        (float(b.rng.uniform(0.0, 2 * math.pi)), float(b.rng.uniform(-math.pi / 2, math.pi / 2)))
        for _ in range(N_RAND)
    ] + [
        (0.0, 0.0),
        (0.0, math.pi / 2),
        (math.pi, -math.pi / 2),
        (2 * math.pi, 0.0),
    ]
    for idx, (label, d1, d2) in enumerate(ecl_dates):
        lon, lat = ecl_angles[idx % len(ecl_angles)]
        fi = b.add_f64s(d1, d2, lon, lat)
        dl, db = erfa.eqec06(d1, d2, lon, lat)
        b.add_f64_case(g, f"eqec06/{label}", "eqec06", [float(dl), float(db)], fi=fi)
        dr, dd = erfa.eceq06(d1, d2, lon, lat)
        b.add_f64_case(g, f"eceq06/{label}", "eceq06", [float(dr), float(dd)], fi=fi)

    # ---- Calendar for display: jdcalf ----
    jdcalf_pts = [
        (
            f"rand/{i}",
            int(ndp),
            *b.split_jd(2400000.5, float(mjd), reverse=(i % 2 == 1)),
        )
        for i, (ndp, mjd) in enumerate(
            zip(b.rng.integers(0, 10, N_RAND), b.rng.uniform(0.0, 70000.0, N_RAND))
        )
    ]
    jdcalf_pts.extend([
        ("edge/no_carry", 4, 2400000.5, 50123.9999),
        ("edge/carry_day", 3, 2400000.5, 50123.9999),
        ("edge/carry_year", 0, 2451543.5, 0.9),
        ("edge/ndp_0", 0, 2451545.0, 0.5),
        ("edge/ndp_9", 9, 2451545.0, 0.123456789),
        ("edge/min_jd", 2, -68569.5, 0.0),
        ("edge/max_jd", 2, 999999999.0, 0.5),
        ("edge/rev_split", 4, 0.9999, 2450123.5),
    ])
    for label, ndp, d1, d2 in jdcalf_pts:
        ii = b.add_i64s(ndp)
        fi = b.add_f64s(d1, d2)
        iy, im, id_, frac = erfa.jdcalf(ndp, d1, d2)
        b.add_case(
            g,
            f"jdcalf/{label}",
            "jdcalf",
            "ints",
            {"ints": [int(iy), int(im), int(id_), int(frac)]},
            fi=fi,
            ii=ii,
        )

    # ---- Sexagesimal: a2af, a2tf, af2a, tf2a, tf2d ----
    sexa_fmt_pts = [
        (f"rand/{i}", int(ndp), float(ang))
        for i, (ndp, ang) in enumerate(
            zip(b.rng.integers(0, 10, N_RAND), b.rng.uniform(-20.0, 20.0, N_RAND))
        )
    ]
    sexa_fmt_pts.extend([
        ("edge/zero", 4, 0.0),
        ("edge/neg_zero", 4, -0.0),
        ("edge/tiny_neg", 0, -1e-8),
        ("edge/two_pi", 0, erfa.D2PI),
        ("edge/carry_two_pi", 3, erfa.D2PI - 1e-12),
        ("edge/ndp_m1", -1, 0.1),
        ("edge/ndp_m2", -2, 0.1),
        ("edge/ndp_m5", -5, -12.345),
        ("edge/ndp_m6", -6, 1.23),
        ("edge/ndp_9", 9, 2.345),
        ("edge/ndp_9_prec", 9, 1.23),
        ("edge/large", 2, 100.25),
    ])
    for label, ndp, ang in sexa_fmt_pts:
        ii = b.add_i64s(ndp)
        fi = b.add_f64s(ang)
        sa, dmsf = erfa.a2af(ndp, ang)
        b.add_case(
            g,
            f"a2af/{label}",
            "a2af",
            "d2tf",
            {
                "sign": sa.decode("ascii"),
                "ints": [int(dmsf["h"]), int(dmsf["m"]), int(dmsf["s"]), int(dmsf["f"])],
            },
            fi=fi,
            ii=ii,
        )
        st, hmsf = erfa.a2tf(ndp, ang)
        b.add_case(
            g,
            f"a2tf/{label}",
            "a2tf",
            "d2tf",
            {
                "sign": st.decode("ascii"),
                "ints": [int(hmsf["h"]), int(hmsf["m"]), int(hmsf["s"]), int(hmsf["f"])],
            },
            fi=fi,
            ii=ii,
        )

    af_pts = [
        (
            f"rand/{i}",
            "-" if i % 2 == 0 else "+",
            int(b.rng.integers(0, 360)),
            int(b.rng.integers(0, 60)),
            float(b.rng.uniform(0.0, 59.999)),
        )
        for i in range(N_RAND)
    ] + [
        ("edge/minus_pos", "-", 45, 13, 27.2),
        ("edge/minus_neg_parts", "-", -45, -13, -27.2),
        ("edge/plus", "+", 0, 30, 0.0),
        ("edge/space", " ", 180, 0, 0.0),
        ("edge/empty", "", 359, 59, 59.999),
        ("edge/other_sign", "x", 12, 34, 56.78),
        ("edge/zero", "+", 0, 0, 0.0),
    ]
    for label, sign_s, deg, mn, sec in af_pts:
        ii = b.add_i64s(deg, mn)
        fi = b.add_f64s(sec)
        b.add_f64_case(
            g,
            f"af2a/{label}",
            "af2a",
            [float(erfa.af2a(sign_s, deg, mn, sec))],
            fi=fi,
            ii=ii,
            strs=[encode_ops_str(sign_s)],
        )

    tf_pts = [
        (
            f"rand/{i}",
            "-" if i % 2 == 0 else "+",
            int(b.rng.integers(0, 24)),
            int(b.rng.integers(0, 60)),
            float(b.rng.uniform(0.0, 59.999)),
        )
        for i in range(N_RAND)
    ] + [
        ("edge/plus", "+", 4, 58, 20.2),
        ("edge/minus_neg_parts", "-", -4, -58, -20.2),
        ("edge/space", " ", 23, 55, 10.9),
        ("edge/empty", "", 12, 0, 0.0),
        ("edge/other_sign", "x", 0, 30, 0.0),
        ("edge/zero", "+", 0, 0, 0.0),
    ]
    for label, sign_s, hr, mn, sec in tf_pts:
        ii = b.add_i64s(hr, mn)
        fi = b.add_f64s(sec)
        b.add_f64_case(
            g,
            f"tf2a/{label}",
            "tf2a",
            [float(erfa.tf2a(sign_s, hr, mn, sec))],
            fi=fi,
            ii=ii,
            strs=[encode_ops_str(sign_s)],
        )
        b.add_f64_case(
            g,
            f"tf2d/{label}",
            "tf2d",
            [float(erfa.tf2d(sign_s, hr, mn, sec))],
            fi=fi,
            ii=ii,
            strs=[encode_ops_str(sign_s)],
        )

    # ---- Vector and PV helpers (17 routines) ----
    b.add_f64_case(g, "zpv/const/0", "zpv", flatten_pv(erfa.zpv()))
    b.add_f64_case(g, "zr/const/0", "zr", flatten_mat3(erfa.zr()))

    vecs = [(f"rand/{i}", b.rand_vec3(-100.0, 100.0)) for i in range(N_RAND)] + [
        ("edge/zero", [0.0, 0.0, 0.0]),
        ("edge/neg_zero", [-0.0, -0.0, 0.0]),
        ("edge/north_pole", [0.0, 0.0, 1.0]),
        ("edge/south_pole", [0.0, 0.0, -1.0]),
        ("edge/tiny", [1e-150, -1e-150, 1e-150]),
        ("edge/huge", [1e100, -1e100, 1e100]),
    ]
    for label, v in vecs:
        fi = b.add_f64s(*v)
        th, ph, r = erfa.p2s(v)
        b.add_f64_case(g, f"p2s/{label}", "p2s", [float(th), float(ph), float(r)], fi=fi)
        b.add_f64_case(g, f"p2pv/{label}", "p2pv", flatten_pv(erfa.p2pv(v)), fi=fi)
        b.add_f64_case(g, f"rv2m/{label}", "rv2m", flatten_mat3(erfa.rv2m(v)), fi=fi)

    # Extra rv2m at exact pi and 2pi
    for idx, w in enumerate([[math.pi, 0.0, 0.0], [0.0, 2 * math.pi, 0.0], [0.1, -0.2, 0.3]]):
        fi = b.add_f64s(*w)
        b.add_f64_case(g, f"rv2m/extra/{idx}", "rv2m", flatten_mat3(erfa.rv2m(w)), fi=fi)

    s2p_pts = [
        (
            f"rand/{i}",
            float(b.rng.uniform(-2 * math.pi, 2 * math.pi)),
            float(b.rng.uniform(-math.pi / 2, math.pi / 2)),
            float(b.rng.uniform(0.0, 50.0)),
        )
        for i in range(N_RAND)
    ] + [
        ("edge/zero", 0.0, 0.0, 0.0),
        ("edge/pole", 1.2, math.pi / 2, 5.0),
        ("edge/neg_r", -math.pi, -math.pi / 2, -2.5),
        ("edge/two_pi", 2 * math.pi, 0.0, 1.0),
    ]
    for label, th, ph, r in s2p_pts:
        fi = b.add_f64s(th, ph, r)
        b.add_f64_case(g, f"s2p/{label}", "s2p", flatten_vec3(erfa.s2p(th, ph, r)), fi=fi)

    pvs = [(f"rand/{i}", b.rand_pv()) for i in range(N_RAND)] + [
        ("edge/zero", [0.0] * 6),
        ("edge/neg_zero", [-0.0, 0.0, -0.0, 0.0, -0.0, 0.0]),
        ("edge/zero_vel", [1.0, -2.0, 3.0, 0.0, 0.0, 0.0]),
        ("edge/zero_pos", [0.0, 0.0, 0.0, -1.0, 2.0, -3.0]),
    ]
    for i, (label, pv1_flat) in enumerate(pvs):
        pv1 = make_pv(pv1_flat)
        pv2_flat = pvs[(i + 1) % len(pvs)][1]
        pv2 = make_pv(pv2_flat)
        fi1 = b.add_f64s(*pv1_flat)
        b.add_f64_case(g, f"cpv/{label}", "cpv", flatten_pv(erfa.cpv(pv1)), fi=fi1)
        b.add_f64_case(g, f"pv2p/{label}", "pv2p", flatten_vec3(erfa.pv2p(pv1)), fi=fi1)
        rm, sm = erfa.pvm(pv1)
        b.add_f64_case(g, f"pvm/{label}", "pvm", [float(rm), float(sm)], fi=fi1)

        dt = float(b.rng.uniform(-100.0, 100.0)) if label.startswith("rand") else (0.0 if i == len(pvs) - 1 else 2920.0)
        fi_up = b.add_f64s(dt, *pv1_flat)
        b.add_f64_case(g, f"pvup/{label}", "pvup", flatten_vec3(erfa.pvup(dt, pv1)), fi=fi_up)

        s1 = float(b.rng.uniform(-5.0, 5.0)) if label.startswith("rand") else -2.5
        s2 = float(b.rng.uniform(-5.0, 5.0)) if label.startswith("rand") else 0.0
        fi_s1 = b.add_f64s(s1, *pv1_flat)
        b.add_f64_case(g, f"sxpv/{label}", "sxpv", flatten_pv(erfa.sxpv(s1, pv1)), fi=fi_s1)
        fi_s2 = b.add_f64s(s1, s2, *pv1_flat)
        b.add_f64_case(g, f"s2xpv/{label}", "s2xpv", flatten_pv(erfa.s2xpv(s1, s2, pv1)), fi=fi_s2)

        fi_pair = b.add_f64s(*pv1_flat, *pv2_flat)
        dpv = erfa.pvdpv(pv1, pv2)
        b.add_f64_case(g, f"pvdpv/{label}", "pvdpv", [float(dpv[0]), float(dpv[1])], fi=fi_pair)
        b.add_f64_case(g, f"pvxpv/{label}", "pvxpv", flatten_pv(erfa.pvxpv(pv1, pv2)), fi=fi_pair)

    # pap and pas
    pap_pairs = [(f"rand/{i}", b.rand_vec3(-10.0, 10.0), b.rand_vec3(-10.0, 10.0)) for i in range(N_RAND)] + [
        ("edge/zero_both", [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        ("edge/zero_first", [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        ("edge/zero_second", [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        ("edge/same", [1.0, 2.0, 3.0], [1.0, 2.0, 3.0]),
        ("edge/opposite", [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]),
        ("edge/pole_a", [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        ("edge/pole_collinear", [0.0, 0.0, 1.0], [0.0, 0.0, 2.0]),
        ("edge/pole_antipodal", [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]),
        ("edge/due_north", [1.0, 0.0, 0.0], [1.0, 0.0, 0.1]),
    ]
    for label, va, vb in pap_pairs:
        fi = b.add_f64s(*va, *vb)
        b.add_f64_case(g, f"pap/{label}", "pap", [float(erfa.pap(va, vb))], fi=fi)

    pas_pts = [
        (
            f"rand/{i}",
            float(b.rng.uniform(0.0, 2 * math.pi)),
            float(b.rng.uniform(-math.pi / 2, math.pi / 2)),
            float(b.rng.uniform(0.0, 2 * math.pi)),
            float(b.rng.uniform(-math.pi / 2, math.pi / 2)),
        )
        for i in range(N_RAND)
    ] + [
        ("edge/same", 0.5, 0.3, 0.5, 0.3),
        ("edge/pole_a", 0.0, math.pi / 2, 1.0, 0.2),
        ("edge/pole_b", 1.0, 0.2, 2.0, -math.pi / 2),
        ("edge/antipodal", 0.0, 0.0, math.pi, 0.0),
        ("edge/due_east", 0.0, 0.0, 0.1, 0.0),
    ]
    for label, al, ap, bl, bp in pas_pts:
        fi = b.add_f64s(al, ap, bl, bp)
        b.add_f64_case(g, f"pas/{label}", "pas", [float(erfa.pas(al, ap, bl, bp))], fi=fi)

    # rm2v
    mats = [(f"rand/{i}", b.rand_mat3()) for i in range(N_RAND)] + [
        ("edge/identity", flatten_mat3(erfa.ir())),
        ("edge/zero", [0.0] * 9),
        ("edge/pi_rot_x", [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0]),
        ("edge/pi_rot_y", [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]),
        ("edge/pi_rot_z", [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 1.0]),
        ("edge/near_pi", flatten_mat3(erfa.rv2m([math.pi - 1e-12, 0.0, 0.0]))),
        ("edge/small_rot", flatten_mat3(erfa.rv2m([0.1, -0.2, 0.3]))),
    ]
    for label, m in mats:
        m_arr = np.array(m, dtype=np.float64).reshape((3, 3))
        fi = b.add_f64s(*m)
        b.add_f64_case(g, f"rm2v/{label}", "rm2v", flatten_vec3(erfa.rm2v(m_arr)), fi=fi)


def build_frames(b: Builder) -> None:
    """Generates cases for catalogue frames (11) and long-term precession (7): 18 routines."""
    g = "frames"

    b.add_f64_case(
        g,
        "fk5hip/const/0",
        "fk5hip",
        flatten_mat3(erfa.fk5hip()[0]) + flatten_vec3(erfa.fk5hip()[1]),
    )

    sky_pts = [
        (
            f"rand/{i}",
            float(b.rng.uniform(0.0, 2 * math.pi)),
            float(b.rng.uniform(-1.4, 1.4)),
        )
        for i in range(N_RAND)
    ] + [
        ("edge/zero", 0.0, 0.0),
        ("edge/north_pole", 1.2, math.pi / 2),
        ("edge/south_pole", 2.3, -math.pi / 2),
        ("edge/pi", math.pi, 0.0),
        ("edge/two_pi", 2 * math.pi, -0.0),
    ]
    for label, a, d in sky_pts:
        fi = b.add_f64s(a, d)
        gl, gb = erfa.icrs2g(a, d)
        b.add_f64_case(g, f"icrs2g/{label}", "icrs2g", [float(gl), float(gb)], fi=fi)
        ra, dec = erfa.g2icrs(a, d)
        b.add_f64_case(g, f"g2icrs/{label}", "g2icrs", [float(ra), float(dec)], fi=fi)

    # fk425, fk524, fk52h, h2fk5
    star6 = [
        (
            f"rand/{i}",
            float(b.rng.uniform(0.0, 2 * math.pi)),
            float(b.rng.uniform(-1.4, 1.4)),
            float(b.rng.uniform(-1e-5, 1e-5)),
            float(b.rng.uniform(-1e-5, 1e-5)),
            float(b.rng.uniform(1e-3, 0.5)),
            float(b.rng.uniform(-100.0, 100.0)),
        )
        for i in range(N_RAND)
    ] + [
        ("edge/zero_px", 0.5, 0.3, 1e-6, -1e-6, 0.0, 42.0),
        ("edge/tiny_px", 0.5, 0.3, 1e-6, -1e-6, 1e-31, -42.0),
        ("edge/exact_tiny_px", 0.5, 0.3, 1e-6, -1e-6, 1e-30, -42.0),
        ("edge/neg_px", 0.5, 0.3, 1e-6, -1e-6, -0.1, 42.0),
        ("edge/exact_1e7_px", 1.0, -0.5, 1e-6, 1e-6, 1e-7, 10.0),
        ("edge/sub_1e7_px", 1.0, -0.5, 1e-6, 1e-6, 1e-8, 10.0),
        ("edge/huge_rv", 1.0, 0.5, 0.0, 0.0, 0.1, 200000.0),
        ("edge/north_pole", 0.0, math.pi / 2, 0.0, 0.0, 0.1, 0.0),
        ("edge/south_pole", math.pi, -math.pi / 2, 0.0, 0.0, 0.2, 15.0),
        ("edge/erfa_star", 0.07626899753879588, -1.1374053783996058, 1.9737492178490875e-5, 5.659714427126061e-6, 0.134, 8.7),
    ]
    for label, ra, dec, pmr, pmd, px, rv in star6:
        fi = b.add_f64s(ra, dec, pmr, pmd, px, rv)
        for op in ("fk425", "fk524", "fk52h", "h2fk5"):
            fn = getattr(erfa, op)
            b.add_f64_case(g, f"{op}/{label}", op, [float(x) for x in fn(ra, dec, pmr, pmd, px, rv)], fi=fi)

    # fk45z, fk54z
    bep_pts = [
        (f"rand/{i}", float(b.rng.uniform(0.0, 2 * math.pi)), float(b.rng.uniform(-1.4, 1.4)), float(b.rng.uniform(1850.0, 2050.0)))
        for i in range(N_RAND)
    ] + [
        ("edge/b1950", 0.01602284975382961, -0.1164347929099906, 1950.0),
        ("edge/b1954", 0.01602284975382961, -0.1164347929099906, 1954.6776176252568),
        ("edge/pole", 0.0, math.pi / 2, 2000.0),
        ("edge/ancient", 1.0, -0.3, -1000.0),
        ("edge/future", 1.0, -0.3, 3000.0),
    ]
    for label, ra, dec, bep in bep_pts:
        fi = b.add_f64s(ra, dec, bep)
        b.add_f64_case(g, f"fk45z/{label}", "fk45z", [float(x) for x in erfa.fk45z(ra, dec, bep)], fi=fi)
        b.add_f64_case(g, f"fk54z/{label}", "fk54z", [float(x) for x in erfa.fk54z(ra, dec, bep)], fi=fi)

    # fk5hz, hfk5z
    hz_pts = [
        (f"rand/{i}", float(b.rng.uniform(0.0, 2 * math.pi)), float(b.rng.uniform(-1.4, 1.4)), *b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1)))
        for i, off in enumerate(b.rng.uniform(-36525.0, 36525.0, N_RAND))
    ] + [
        ("edge/j2000", 1.76779433, -0.2917517103, 2451545.0, 0.0),
        ("edge/mjd", 1.76779433, -0.2917517103, 2400000.5, 54479.0),
        ("edge/rev_split", 1.767794352, -0.2917512594, 54479.0, 2400000.5),
        ("edge/pole", 0.0, math.pi / 2, 2451545.0, 10000.0),
    ]
    for label, ra, dec, d1, d2 in hz_pts:
        fi = b.add_f64s(ra, dec, d1, d2)
        b.add_f64_case(g, f"fk5hz/{label}", "fk5hz", [float(x) for x in erfa.fk5hz(ra, dec, d1, d2)], fi=fi)
        b.add_f64_case(g, f"hfk5z/{label}", "hfk5z", [float(x) for x in erfa.hfk5z(ra, dec, d1, d2)], fi=fi)

    # Long-term precession: ltpecl, ltpequ, ltp, ltpb, ltecm, lteqec, lteceq
    epjs = [
        (f"rand/{i}", float(b.rng.uniform(-200000.0, 200000.0))) for i in range(N_RAND)
    ] + [
        ("edge/j2000", 2000.0),
        ("edge/zero", 0.0),
        ("edge/1500bc", -1500.0),
        ("edge/11000bc", -11000.0),
        ("edge/m200k", -200000.0),
        ("edge/p200k", 200000.0),
        ("edge/m500k", -500000.0),
        ("edge/p500k", 500000.0),
        ("edge/1e7", 1e7),
    ]
    for idx, (label, epj) in enumerate(epjs):
        fi = b.add_f64s(epj)
        b.add_f64_case(g, f"ltpecl/{label}", "ltpecl", flatten_vec3(erfa.ltpecl(epj)), fi=fi)
        b.add_f64_case(g, f"ltpequ/{label}", "ltpequ", flatten_vec3(erfa.ltpequ(epj)), fi=fi)
        b.add_f64_case(g, f"ltp/{label}", "ltp", flatten_mat3(erfa.ltp(epj)), fi=fi)
        b.add_f64_case(g, f"ltpb/{label}", "ltpb", flatten_mat3(erfa.ltpb(epj)), fi=fi)
        b.add_f64_case(g, f"ltecm/{label}", "ltecm", flatten_mat3(erfa.ltecm(epj)), fi=fi)

        a, d = sky_pts[idx % len(sky_pts)][1:]
        fi_ang = b.add_f64s(epj, a, d)
        b.add_f64_case(g, f"lteqec/{label}", "lteqec", [float(x) for x in erfa.lteqec(epj, a, d)], fi=fi_ang)
        b.add_f64_case(g, f"lteceq/{label}", "lteceq", [float(x) for x in erfa.lteceq(epj, a, d)], fi=fi_ang)


def build_models(b: Builder) -> None:
    """Generates cases for IAU 1976/1980 (9), IAU 2000 (12), and IAU 2006 (6): 27 routines."""
    g = "models"

    b.add_f64_case(g, "bi00/const/0", "bi00", [float(x) for x in erfa.bi00()])

    dates = [
        (f"rand/{i}", *b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1)))
        for i, off in enumerate(b.rng.uniform(-36525.0, 36525.0, N_RAND))
    ] + [
        ("edge/j2000", 2451545.0, 0.0),
        ("edge/2006", 2400000.5, 53736.0),
        ("edge/rev_split", 50123.9999, 2400000.5),
        ("edge/hist_500", 1903682.5, 0.0),
        ("edge/hist_1500", 2268923.5, 0.0),
        ("edge/fut_2500", 2634167.5, 0.25),
        ("edge/fut_3500", 2999409.5, -0.5),
    ]

    for idx, (label, d1, d2) in enumerate(dates):
        fi = b.add_f64s(d1, d2)
        # IAU 1976/1980
        d0a, d0b = (2451545.0, 0.0) if idx % 2 == 0 else (2400000.5, 33282.0)
        fi_p76 = b.add_f64s(d0a, d0b, d1, d2)
        b.add_f64_case(g, f"prec76/{label}", "prec76", [float(x) for x in erfa.prec76(d0a, d0b, d1, d2)], fi=fi_p76)
        b.add_f64_case(g, f"pmat76/{label}", "pmat76", flatten_mat3(erfa.pmat76(d1, d2)), fi=fi)
        dp80, de80 = erfa.nut80(d1, d2)
        b.add_f64_case(g, f"nut80/{label}", "nut80", [float(dp80), float(de80)], fi=fi)
        b.add_f64_case(g, f"nutm80/{label}", "nutm80", flatten_mat3(erfa.nutm80(d1, d2)), fi=fi)
        b.add_f64_case(g, f"pnm80/{label}", "pnm80", flatten_mat3(erfa.pnm80(d1, d2)), fi=fi)
        b.add_f64_case(g, f"eqeq94/{label}", "eqeq94", [float(erfa.eqeq94(d1, d2))], fi=fi)
        b.add_f64_case(g, f"gmst82/{label}", "gmst82", [float(erfa.gmst82(d1, d2))], fi=fi)
        b.add_f64_case(g, f"gst94/{label}", "gst94", [float(erfa.gst94(d1, d2))], fi=fi)

        eps80 = float(erfa.obl80(d1, d2))
        fi_nm = b.add_f64s(eps80, float(dp80), float(de80))
        b.add_f64_case(g, f"numat/{label}", "numat", flatten_mat3(erfa.numat(eps80, dp80, de80)), fi=fi_nm)

        # IAU 2000
        b.add_f64_case(g, f"pr00/{label}", "pr00", [float(x) for x in erfa.pr00(d1, d2)], fi=fi)
        rb, rp, rbp = erfa.bp00(d1, d2)
        b.add_f64_case(g, f"bp00/{label}", "bp00", flatten_mat3(rb) + flatten_mat3(rp) + flatten_mat3(rbp), fi=fi)
        b.add_f64_case(g, f"pmat00/{label}", "pmat00", flatten_mat3(erfa.pmat00(d1, d2)), fi=fi)
        dp00b, de00b = erfa.nut00b(d1, d2)
        b.add_f64_case(g, f"nut00b/{label}", "nut00b", [float(dp00b), float(de00b)], fi=fi)
        fi_pn00 = b.add_f64s(d1, d2, float(dp00b), float(de00b))
        epsa, rb0, rp0, rbp0, rn0, rbpn0 = erfa.pn00(d1, d2, dp00b, de00b)
        b.add_f64_case(
            g,
            f"pn00/{label}",
            "pn00",
            [float(epsa), *flatten_mat3(rb0), *flatten_mat3(rp0), *flatten_mat3(rbp0), *flatten_mat3(rn0), *flatten_mat3(rbpn0)],
            fi=fi_pn00,
        )
        for op in ("pn00a", "pn00b"):
            res = getattr(erfa, op)(d1, d2)
            out = [float(res[0]), float(res[1]), float(res[2])]
            for mat in res[3:]:
                out.extend(flatten_mat3(mat))
            b.add_f64_case(g, f"{op}/{label}", op, out, fi=fi)
        b.add_f64_case(g, f"pnm00a/{label}", "pnm00a", flatten_mat3(erfa.pnm00a(d1, d2)), fi=fi)
        b.add_f64_case(g, f"pnm00b/{label}", "pnm00b", flatten_mat3(erfa.pnm00b(d1, d2)), fi=fi)
        b.add_f64_case(g, f"num00a/{label}", "num00a", flatten_mat3(erfa.num00a(d1, d2)), fi=fi)
        b.add_f64_case(g, f"num00b/{label}", "num00b", flatten_mat3(erfa.num00b(d1, d2)), fi=fi)

        # IAU 2006
        eps6, rb6, rp6, rbp6, rn6, rbpn6 = erfa.pn06(d1, d2, dp00b, de00b)
        b.add_f64_case(
            g,
            f"pn06/{label}",
            "pn06",
            [float(eps6), *flatten_mat3(rb6), *flatten_mat3(rp6), *flatten_mat3(rbp6), *flatten_mat3(rn6), *flatten_mat3(rbpn6)],
            fi=fi_pn00,
        )
        res06a = erfa.pn06a(d1, d2)
        out06a = [float(res06a[0]), float(res06a[1]), float(res06a[2])]
        for mat in res06a[3:]:
            out06a.extend(flatten_mat3(mat))
        b.add_f64_case(g, f"pn06a/{label}", "pn06a", out06a, fi=fi)
        b.add_f64_case(g, f"num06a/{label}", "num06a", flatten_mat3(erfa.num06a(d1, d2)), fi=fi)
        b.add_f64_case(g, f"p06e/{label}", "p06e", [float(x) for x in erfa.p06e(d1, d2)], fi=fi)
        b.add_f64_case(g, f"pb06/{label}", "pb06", [float(x) for x in erfa.pb06(d1, d2)], fi=fi)

        gamb, phib, psib, eps = erfa.pfw06(d1, d2)
        fi_fw = b.add_f64s(float(gamb), float(phib), float(psib), float(eps))
        b.add_f64_case(g, f"fw2xy/{label}", "fw2xy", [float(x) for x in erfa.fw2xy(gamb, phib, psib, eps)], fi=fi_fw)

    # Extra branch edges for numat, fw2xy, gmst82, pb06
    fi_num0 = b.add_f64s(0.0, 0.0, 0.0)
    b.add_f64_case(g, "numat/edge/zero", "numat", flatten_mat3(erfa.numat(0.0, 0.0, 0.0)), fi=fi_num0)
    fi_fw0 = b.add_f64s(0.0, 0.0, 0.0, 0.0)
    b.add_f64_case(g, "fw2xy/edge/zero", "fw2xy", [float(x) for x in erfa.fw2xy(0.0, 0.0, 0.0, 0.0)], fi=fi_fw0)
    fi_gmst_neg = b.add_f64s(-50000.25, 2400000.5)
    b.add_f64_case(g, "gmst82/edge/neg_d1", "gmst82", [float(erfa.gmst82(-50000.25, 2400000.5))], fi=fi_gmst_neg)
    fi_pb_far = b.add_f64s(2451545.0, 36525.0 * 100.0)
    b.add_f64_case(g, "pb06/edge/x_flip", "pb06", [float(x) for x in erfa.pb06(2451545.0, 36525.0 * 100.0)], fi=fi_pb_far)


def build_cio_earth(b: Builder) -> None:
    """Generates cases for CIO/CIP/`fane03` (14), sidereal/eqx (8), and terrestrial (6): 28 routines."""
    g = "cio_earth"

    # fane03
    ts = [(f"rand/{i}", float(t)) for i, t in enumerate(b.rng.uniform(-20.0, 20.0, N_RAND))] + [
        ("edge/zero", 0.0),
        ("edge/neg_zero", -0.0),
        ("edge/0.80", 0.80),
        ("edge/m100", -100.0),
        ("edge/p100", 100.0),
    ]
    for label, t in ts:
        fi = b.add_f64s(t)
        b.add_f64_case(g, f"fane03/{label}", "fane03", [float(erfa.fane03(t))], fi=fi)

    dates = [
        (f"rand/{i}", *b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1)))
        for i, off in enumerate(b.rng.uniform(-36525.0, 36525.0, N_RAND))
    ] + [
        ("edge/j2000", 2451545.0, 0.0),
        ("edge/2006", 2400000.5, 53736.0),
        ("edge/rev_split", 52541.0, 2400000.5),
        ("edge/hist_1500", 2268923.5, 0.0),
        ("edge/fut_2500", 2634167.5, 0.25),
    ]
    for idx, (label, d1, d2) in enumerate(dates):
        fi = b.add_f64s(d1, d2)
        b.add_f64_case(g, f"s00a/{label}", "s00a", [float(erfa.s00a(d1, d2))], fi=fi)
        b.add_f64_case(g, f"s00b/{label}", "s00b", [float(erfa.s00b(d1, d2))], fi=fi)
        b.add_f64_case(g, f"s06a/{label}", "s06a", [float(erfa.s06a(d1, d2))], fi=fi)
        x00a, y00a, s00a = erfa.xys00a(d1, d2)
        b.add_f64_case(g, f"xys00a/{label}", "xys00a", [float(x00a), float(y00a), float(s00a)], fi=fi)
        b.add_f64_case(g, f"xys00b/{label}", "xys00b", [float(v) for v in erfa.xys00b(d1, d2)], fi=fi)
        b.add_f64_case(g, f"xys06a/{label}", "xys06a", [float(v) for v in erfa.xys06a(d1, d2)], fi=fi)
        b.add_f64_case(g, f"xy06/{label}", "xy06", [float(v) for v in erfa.xy06(d1, d2)], fi=fi)
        b.add_f64_case(g, f"c2i00a/{label}", "c2i00a", flatten_mat3(erfa.c2i00a(d1, d2)), fi=fi)
        b.add_f64_case(g, f"c2i00b/{label}", "c2i00b", flatten_mat3(erfa.c2i00b(d1, d2)), fi=fi)
        b.add_f64_case(g, f"eo06a/{label}", "eo06a", [float(erfa.eo06a(d1, d2))], fi=fi)

        fi_xy = b.add_f64s(d1, d2, float(x00a), float(y00a))
        b.add_f64_case(g, f"s00/{label}", "s00", [float(erfa.s00(d1, d2, x00a, y00a))], fi=fi_xy)
        b.add_f64_case(g, f"c2ixy/{label}", "c2ixy", flatten_mat3(erfa.c2ixy(d1, d2, x00a, y00a)), fi=fi_xy)

        rbpn = erfa.pnm00a(d1, d2)
        fi_bpn = b.add_f64s(d1, d2, *flatten_mat3(rbpn))
        b.add_f64_case(g, f"c2ibpn/{label}", "c2ibpn", flatten_mat3(erfa.c2ibpn(d1, d2, rbpn)), fi=fi_bpn)

        # Sidereal / equation of equinoxes
        b.add_f64_case(g, f"eect00/{label}", "eect00", [float(erfa.eect00(d1, d2))], fi=fi)
        b.add_f64_case(g, f"ee00a/{label}", "ee00a", [float(erfa.ee00a(d1, d2))], fi=fi)
        b.add_f64_case(g, f"ee00b/{label}", "ee00b", [float(erfa.ee00b(d1, d2))], fi=fi)
        b.add_f64_case(g, f"ee06a/{label}", "ee06a", [float(erfa.ee06a(d1, d2))], fi=fi)
        b.add_f64_case(g, f"gst00b/{label}", "gst00b", [float(erfa.gst00b(d1, d2))], fi=fi)

        dpsi, _ = erfa.nut00a(d1, d2)
        epsa = float(erfa.obl80(d1, d2)) + float(erfa.pr00(d1, d2)[1])
        fi_ee = b.add_f64s(d1, d2, epsa, float(dpsi))
        b.add_f64_case(g, f"ee00/{label}", "ee00", [float(erfa.ee00(d1, d2, epsa, dpsi))], fi=fi_ee)

        uta, utb = (d1, d2 + 0.123456) if label.startswith("rand") else (d1, d2 + 0.37)
        fi_ut_tt = b.add_f64s(uta, utb, d1, d2)
        b.add_f64_case(g, f"gmst00/{label}", "gmst00", [float(erfa.gmst00(uta, utb, d1, d2))], fi=fi_ut_tt)
        gst = float(erfa.gst00a(uta, utb, d1, d2))
        b.add_f64_case(g, f"gst00a/{label}", "gst00a", [gst], fi=fi_ut_tt)

        # Terrestrial matrices
        xp = float(b.rng.uniform(-5e-6, 5e-6)) if label.startswith("rand") else (0.0 if idx % 2 == 0 else 2.55060238e-7)
        yp = float(b.rng.uniform(-5e-6, 5e-6)) if label.startswith("rand") else (0.0 if idx % 2 == 0 else 1.860359247e-6)
        fi_t = b.add_f64s(d1, d2, uta, utb, xp, yp)
        b.add_f64_case(g, f"c2t00a/{label}", "c2t00a", flatten_mat3(erfa.c2t00a(d1, d2, uta, utb, xp, yp)), fi=fi_t)
        b.add_f64_case(g, f"c2t00b/{label}", "c2t00b", flatten_mat3(erfa.c2t00b(d1, d2, uta, utb, xp, yp)), fi=fi_t)
        b.add_f64_case(g, f"c2t06a/{label}", "c2t06a", flatten_mat3(erfa.c2t06a(d1, d2, uta, utb, xp, yp)), fi=fi_t)

        fi_txy = b.add_f64s(d1, d2, uta, utb, float(x00a), float(y00a), xp, yp)
        b.add_f64_case(g, f"c2txy/{label}", "c2txy", flatten_mat3(erfa.c2txy(d1, d2, uta, utb, x00a, y00a, xp, yp)), fi=fi_txy)

        _, deps = erfa.nut00a(d1, d2)
        fi_tpe = b.add_f64s(d1, d2, uta, utb, float(dpsi), float(deps), xp, yp)
        b.add_f64_case(g, f"c2tpe/{label}", "c2tpe", flatten_mat3(erfa.c2tpe(d1, d2, uta, utb, dpsi, deps, xp, yp)), fi=fi_tpe)

        rpom = erfa.pom00(xp, yp, erfa.sp00(d1, d2))
        fi_eqx = b.add_f64s(*flatten_mat3(rbpn), gst, *flatten_mat3(rpom))
        b.add_f64_case(g, f"c2teqx/{label}", "c2teqx", flatten_mat3(erfa.c2teqx(rbpn, gst, rpom)), fi=fi_eqx)

    # Zero-matrix / zero-CIP edge checks
    fi_s00_z = b.add_f64s(2451545.0, 0.0, 0.0, 0.0)
    b.add_f64_case(g, "s00/edge/zero_xy", "s00", [float(erfa.s00(2451545.0, 0.0, 0.0, 0.0))], fi=fi_s00_z)
    fi_ibpn_z = b.add_f64s(2451545.0, 0.0, *([0.0] * 9))
    b.add_f64_case(
        g,
        "c2ibpn/edge/zero_mat",
        "c2ibpn",
        flatten_mat3(erfa.c2ibpn(2451545.0, 0.0, np.zeros((3, 3), dtype=np.float64))),
        fi=fi_ibpn_z,
    )
    fi_eqx_z = b.add_f64s(*flatten_mat3(erfa.ir()), 1.0, *flatten_mat3(erfa.ir()))
    b.add_f64_case(
        g,
        "c2teqx/edge/identity",
        "c2teqx",
        flatten_mat3(erfa.c2teqx(erfa.ir(), 1.0, erfa.ir())),
        fi=fi_eqx_z,
    )


def build_places(b: Builder) -> None:
    """Generates cases for star places (14), multi-body deflection (3), and `plan94` (1): 18 routines."""
    g = "places"

    ap_dates = [
        (f"rand/{i}", *b.split_jd(2400000.5, float(mjd), reverse=(i % 2 == 1)))
        for i, mjd in enumerate(b.rng.uniform(37500.0, 61000.0, N_RAND))
    ] + [
        ("edge/j2000", 2451545.0, 0.0),
        ("edge/2012", 2456165.5, 0.401182685),
        ("edge/rev_split", 0.5, 2457754.0),
        ("edge/1961", 2400000.5, 37500.0),
        ("edge/2027", 2400000.5, 61500.0),
    ]

    for idx, (label, d1, d2) in enumerate(ap_dates):
        fi_d = b.add_f64s(d1, d2)
        b.add_astrom_case(g, f"apcg13/{label}", "apcg13", erfa.apcg13(d1, d2), "space", fi=fi_d)

        pv_obs = [0.0] * 6 if label == "edge/j2000" else b.rand_pv(p_scale=6e6, v_scale=500.0)
        fi_cs = b.add_f64s(d1, d2, *pv_obs)
        b.add_astrom_case(g, f"apcs13/{label}", "apcs13", erfa.apcs13(d1, d2, make_pv(pv_obs)), "space", fi=fi_cs)

        if label == "edge/j2000":
            elong, phi, hm, xp, yp, phpa, tc, rh, wl, dut1 = (0.0, math.pi / 2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.55, 0.0)
        elif label == "edge/rev_split":
            elong, phi, hm, xp, yp, phpa, tc, rh, wl, dut1 = (-math.pi, -math.pi / 2, -500.0, 1e-6, -1e-6, 1013.25, 20.0, 0.5, 500.0, 0.5)
        else:
            elong = float(b.rng.uniform(-math.pi, math.pi))
            phi = float(b.rng.uniform(-1.4, 1.4))
            hm = float(b.rng.uniform(0.0, 4500.0))
            xp = float(b.rng.uniform(-5e-6, 5e-6))
            yp = float(b.rng.uniform(-5e-6, 5e-6))
            phpa = float(b.rng.uniform(500.0, 1020.0))
            tc = float(b.rng.uniform(-30.0, 35.0))
            rh = float(b.rng.uniform(0.0, 1.0))
            wl = 0.55 if idx % 3 != 0 else 200.0
            dut1 = float(b.rng.uniform(-0.8, 0.8))

        fi_io = b.add_f64s(d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
        ast_io = erfa.apio13(d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
        b.add_astrom_case(g, f"apio13/{label}", "apio13", ast_io, "terrestrial", fi=fi_io)

        ast_co13, _ = erfa.apco13(d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
        ast_full = floats_to_astrom(astrom_to_floats(ast_co13, "full"))
        theta = float(b.rng.uniform(0.0, 2 * math.pi)) if label.startswith("rand") else 5.678
        fi_aper = b.add_f64s(theta, *astrom_to_floats(ast_full, "full"))
        b.add_astrom_case(g, f"aper/{label}", "aper", erfa.aper(theta, ast_full.copy()), "full", fi=fi_aper)

        fi_aper13 = b.add_f64s(d1, d2, *astrom_to_floats(ast_full, "full"))
        b.add_astrom_case(g, f"aper13/{label}", "aper13", erfa.aper13(d1, d2, ast_full.copy()), "full", fi=fi_aper13)

        if label == "edge/j2000":
            rc, dc, pr, pd, px, rv = (0.0, math.pi / 2, 0.0, 0.0, 0.0, 0.0)
        elif label == "edge/rev_split":
            rc, dc, pr, pd, px, rv = (2 * math.pi - 1e-9, -math.pi / 2, 1e-6, -1e-6, 0.5, -50.0)
        else:
            rc = float(b.rng.uniform(0.0, 2 * math.pi))
            dc = float(b.rng.uniform(-1.3, 1.3))
            pr = float(b.rng.uniform(-1e-5, 1e-5))
            pd = float(b.rng.uniform(-1e-5, 1e-5))
            px = float(b.rng.uniform(0.001, 0.5))
            rv = float(b.rng.uniform(-100.0, 100.0))

        fi_q = b.add_f64s(rc, dc, pr, pd, px, rv, *astrom_to_floats(ast_full, "full"))
        b.add_f64_case(g, f"atciq/{label}", "atciq", [float(x) for x in erfa.atciq(rc, dc, pr, pd, px, rv, ast_full)], fi=fi_q)
        b.add_f64_case(g, f"atccq/{label}", "atccq", [float(x) for x in erfa.atccq(rc, dc, pr, pd, px, rv, ast_full)], fi=fi_q)

        fi_c13 = b.add_f64s(rc, dc, pr, pd, px, rv, d1, d2)
        ri13, di13, eo13 = erfa.atci13(rc, dc, pr, pd, px, rv, d1, d2)
        b.add_f64_case(g, f"atci13/{label}", "atci13", [float(ri13), float(di13), float(eo13)], fi=fi_c13)
        b.add_f64_case(g, f"atcc13/{label}", "atcc13", [float(x) for x in erfa.atcc13(rc, dc, pr, pd, px, rv, d1, d2)], fi=fi_c13)

        fi_ic13 = b.add_f64s(float(ri13), float(di13), d1, d2)
        b.add_f64_case(g, f"atic13/{label}", "atic13", [float(x) for x in erfa.atic13(ri13, di13, d1, d2)], fi=fi_ic13)

        fi_co13 = b.add_f64s(rc, dc, pr, pd, px, rv, d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
        aob, zob, hob, dob, rob, eoco = erfa.atco13(rc, dc, pr, pd, px, rv, d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
        b.add_f64_case(g, f"atco13/{label}", "atco13", [float(aob), float(zob), float(hob), float(dob), float(rob), float(eoco)], fi=fi_co13)

        fi_io13 = b.add_f64s(float(ri13), float(di13), d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
        b.add_f64_case(g, f"atio13/{label}", "atio13", [float(x) for x in erfa.atio13(ri13, di13, d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)], fi=fi_io13)

        typ_list = [("R", float(rob), float(dob)), ("H", float(hob), float(dob)), ("A", float(aob), float(zob))]
        if label == "edge/j2000":
            typ_list.extend([("r", float(rob), float(dob)), ("h", float(hob), float(dob)), ("a", float(aob), float(zob)), ("X", 1.2, 1.65)])
        for typ, ob1, ob2 in typ_list:
            fi_obs13 = b.add_f64s(ob1, ob2, d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
            b.add_f64_case(
                g,
                f"atoc13/{label}/{typ}",
                "atoc13",
                [float(x) for x in erfa.atoc13(typ, ob1, ob2, d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)],
                fi=fi_obs13,
                strs=[typ],
            )
            b.add_f64_case(
                g,
                f"atoi13/{label}/{typ}",
                "atoi13",
                [float(x) for x in erfa.atoi13(typ, ob1, ob2, d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)],
                fi=fi_obs13,
                strs=[typ],
            )

    # Also test aper on apcg13 (zeroed terrestrial fields) and apio13 (zeroed space fields)
    ast_cg = floats_to_astrom(astrom_to_floats(erfa.apcg13(2456165.5, 0.401182685), "space"))
    fi_ap_cg = b.add_f64s(5.678, *astrom_to_floats(ast_cg, "space"))
    b.add_astrom_case(g, "aper/edge/from_apcg13", "aper", erfa.aper(5.678, ast_cg.copy()), "full", fi=fi_ap_cg)

    ast_io_z = floats_to_astrom(astrom_to_floats(erfa.apio13(2456384.5, 0.969254051, 0.1550675, -0.527800806, -1.2345856, 2738.0, 2.47230737e-7, 1.82640464e-6, 731.0, 12.8, 0.59, 0.55), "terrestrial"))
    fi_ap_io = b.add_f64s(2.5, *astrom_to_floats(ast_io_z, "terrestrial"))
    b.add_astrom_case(g, "aper/edge/from_apio13", "aper", erfa.aper(2.5, ast_io_z.copy()), "terrestrial", fi=fi_ap_io)

    # Multi-body light deflection: ldn, atciqn, aticqn
    std_bodies = [
        (0.00028574, 3e-10, [-7.81014427, -5.60956681, -1.98079819, 0.0030723249, -0.00406995477, -0.00181335842]),
        (0.00095435, 3e-9, [0.738098796, 4.63658692, 1.9693136, -0.00755816922, 0.00126913722, 0.000727999001]),
        (1.0, 6e-6, [-0.000712174377, -0.00230478303, -0.00105865966, 6.29235213e-6, -3.30888387e-7, -2.96486623e-7]),
    ]
    ast_def, _ = erfa.apci13(2456165.5, 0.401182685)
    ast_def_vals = astrom_to_floats(ast_def, "space")
    ast_def_rec = floats_to_astrom(ast_def_vals)

    ldn_configs = [
        ("edge/empty", [], [-0.974170437, -0.2115201, -0.0917583114], [-0.763276255, -0.608633767, -0.216735543]),
        ("edge/one_sun", [std_bodies[2]], [-0.974170437, -0.2115201, -0.0917583114], [-0.763276255, -0.608633767, -0.216735543]),
        ("edge/three_bodies", std_bodies, [-0.974170437, -0.2115201, -0.0917583114], [-0.763276255, -0.608633767, -0.216735543]),
        ("edge/inside_dl", [(1.0, 1e-4, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0])], [1.0, 0.0, 0.0], [-1.0, 1e-8, 0.0]),
        ("edge/behind_obs", [(1.0, 6e-6, [5.0, 0.0, 0.0, 0.01, 0.0, 0.0])], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]),
        ("edge/zero_mass", [(0.0, 6e-6, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0])], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ]
    for i in range(N_RAND):
        n_b = int(b.rng.integers(1, 4))
        rand_b = [
            (
                float(b.rng.uniform(1e-4, 1.0)),
                float(b.rng.uniform(1e-9, 1e-5)),
                [*b.rand_vec3(-5.0, 5.0), *b.rand_vec3(-0.01, 0.01)],
            )
            for _ in range(n_b)
        ]
        ldn_configs.append((f"rand/{i}", rand_b, b.rand_vec3(-1.5, 1.5), b.rand_unit_vec3()))

    for label, bodies, ob, sc in ldn_configs:
        b_arr = make_ldbody_array(bodies)
        ii = b.add_i64s(len(bodies))
        fi_ldn = b.add_f64s(*ob, *sc, *flatten_bodies(bodies))
        b.add_f64_case(g, f"ldn/{label}", "ldn", flatten_vec3(erfa.ldn(b_arr, ob, sc)), fi=fi_ldn, ii=ii)

        rc = 2.71 if label.startswith("edge") else float(b.rng.uniform(0.0, 2 * math.pi))
        dc = 0.174 if label.startswith("edge") else float(b.rng.uniform(-1.3, 1.3))
        fi_ciqn = b.add_f64s(rc, dc, 1e-5, 5e-6, 0.1, 55.0, *ast_def_vals, *flatten_bodies(bodies))
        ri_qn, di_qn = erfa.atciqn(rc, dc, 1e-5, 5e-6, 0.1, 55.0, ast_def_rec, b_arr)
        b.add_f64_case(g, f"atciqn/{label}", "atciqn", [float(ri_qn), float(di_qn)], fi=fi_ciqn, ii=ii)

        fi_icqn = b.add_f64s(float(ri_qn), float(di_qn), *ast_def_vals, *flatten_bodies(bodies))
        rc_qn, dc_qn = erfa.aticqn(ri_qn, di_qn, ast_def_rec, b_arr)
        b.add_f64_case(g, f"aticqn/{label}", "aticqn", [float(rc_qn), float(dc_qn)], fi=fi_icqn, ii=ii)

    # plan94 across all 8 planets (1000..3000 valid; out-of-range warnings & errors in statuses)
    for np_id in range(1, 9):
        for tag, (d1, d2) in [
            ("j2000", (2451545.0, 0.0)),
            ("1980", (2400000.5, 43999.9)),
            ("rev_split", (55000.25, 2400000.5)),
            ("rand", b.split_jd(2451545.0, float(b.rng.uniform(-100000.0, 100000.0)))),
        ]:
            ii = b.add_i64s(np_id)
            fi = b.add_f64s(d1, d2)
            b.add_f64_case(
                g,
                f"plan94/p{np_id}/{tag}",
                "plan94",
                flatten_pv(erfa.plan94(d1, d2, np_id)),
                fi=fi,
                ii=ii,
            )


def build_statuses(b: Builder) -> None:
    """Generates negative error cases (`ErfaError`) and silent positive warning cases."""
    g = "statuses"

    def err_msg(fn: Any, *args: Any) -> str:
        try:
            fn(*args)
        except erfa.ErfaError as exc:
            return str(exc)
        raise AssertionError(f"{fn.__name__}{args} did not raise ErfaError")

    # ---- Negative statuses -> ErfaError ----
    # 1. jdcalf (-1: date out of range)
    for label, (ndp, d1, d2) in [
        ("too_early", (4, -1e10, 0.0)),
        ("below_bound", (2, -68570.0, 0.0)),
        ("above_bound", (2, 1e9 + 1.0, 0.0)),
        ("too_late", (4, 1e10, 0.0)),
    ]:
        ii = b.add_i64s(ndp)
        fi = b.add_f64s(d1, d2)
        b.add_case(
            g,
            f"jdcalf/err/{label}",
            "jdcalf",
            "erfa_error",
            {"message": err_msg(erfa.jdcalf, ndp, d1, d2)},
            fi=fi,
            ii=ii,
        )

    # 2. plan94 (-1: illegal NP)
    for np_id in (-10, -1, 0, 9, 100):
        ii = b.add_i64s(np_id)
        fi = b.add_f64s(2400000.5, 1e6)
        b.add_case(
            g,
            f"plan94/err/np_{np_id}",
            "plan94",
            "erfa_error",
            {"message": err_msg(erfa.plan94, 2400000.5, 1e6, np_id)},
            fi=fi,
            ii=ii,
        )

    # 3. apio13, atco13, atio13, atoc13, atoi13 (-1: unacceptable date)
    site_tail = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1000.0, 15.0, 0.5, 0.55)
    for label, u1 in [("early", -1e10), ("late", 2e9)]:
        io_args = (u1, 0.0, *site_tail)
        fi_io = b.add_f64s(*io_args)
        b.add_case(
            g, f"apio13/err/{label}", "apio13", "erfa_error", {"message": err_msg(erfa.apio13, *io_args)}, fi=fi_io
        )

        co_args = (2.71, 0.174, 0.0, 0.0, 0.0, 0.0, u1, 0.0, *site_tail)
        fi_co = b.add_f64s(*co_args)
        b.add_case(
            g, f"atco13/err/{label}", "atco13", "erfa_error", {"message": err_msg(erfa.atco13, *co_args)}, fi=fi_co
        )

        atio_args = (2.71, 0.174, u1, 0.0, *site_tail)
        fi_atio = b.add_f64s(*atio_args)
        b.add_case(
            g, f"atio13/err/{label}", "atio13", "erfa_error", {"message": err_msg(erfa.atio13, *atio_args)}, fi=fi_atio
        )

        for typ in ("R", "H", "A"):
            obs_args = (typ, 1.0, 0.5, u1, 0.0, *site_tail)
            fi_obs = b.add_f64s(1.0, 0.5, u1, 0.0, *site_tail)
            b.add_case(
                g,
                f"atoc13/err/{label}_{typ}",
                "atoc13",
                "erfa_error",
                {"message": err_msg(erfa.atoc13, *obs_args)},
                fi=fi_obs,
                strs=[typ],
            )
            b.add_case(
                g,
                f"atoi13/err/{label}_{typ}",
                "atoi13",
                "erfa_error",
                {"message": err_msg(erfa.atoi13, *obs_args)},
                fi=fi_obs,
                strs=[typ],
            )

    # ---- Positive statuses -> silent return with exact ERFA results ----
    # 4. tpxes & tpxev (+1, +2, +3)
    for label, a, d, a0, d0 in [
        ("p1_far", 0.0, 0.0, 1.5707963, 0.0),
        ("p2_antistar_plane", 0.0, 0.0, 1.5707964, 0.0),
        ("p3_antistar_far", 0.0, 0.0, 3.0, 0.0),
    ]:
        fi = b.add_f64s(a, d, a0, d0)
        xi, eta = erfa.tpxes(a, d, a0, d0)
        b.add_f64_case(g, f"tpxes/warn/{label}", "tpxes", [float(xi), float(eta)], fi=fi)
        v = flatten_vec3(erfa.s2c(a, d))
        v0 = flatten_vec3(erfa.s2c(a0, d0))
        fi_v = b.add_f64s(*v, *v0)
        xiv, etav = erfa.tpxev(v, v0)
        b.add_f64_case(g, f"tpxev/warn/{label}", "tpxev", [float(xiv), float(etav)], fi=fi_v)

    # 5. jdcalf (+1: ndp not 0-9)
    for label, ndp, d1, d2 in [
        ("neg1", -1, 2400000.5, 50123.9999),
        ("neg5", -5, 2451545.0, 0.4),
        ("ten", 10, 2400000.5, 50123.9999),
        ("twelve", 12, 2451545.0, 0.6),
    ]:
        ii = b.add_i64s(ndp)
        fi = b.add_f64s(d1, d2)
        iy, im, id_, frac = erfa.jdcalf(ndp, d1, d2)
        b.add_case(
            g,
            f"jdcalf/warn/{label}",
            "jdcalf",
            "ints",
            {"ints": [int(iy), int(im), int(id_), int(frac)]},
            fi=fi,
            ii=ii,
        )

    # 6. af2a, tf2a, tf2d (+1, +2, +3)
    for label, s, p1, p2, p3 in [
        ("p1_neg", "+", -1, 10, 20.0),
        ("p1_over", "+", 400, 70, 61.0),
        ("p2_neg", "-", 10, -1, 20.0),
        ("p2_over", "+", 10, 60, 20.0),
        ("p3_neg", "+", 10, 20, -0.5),
        ("p3_60", " ", 10, 20, 60.0),
        ("p3_over", "-", 10, 20, 61.5),
    ]:
        ii = b.add_i64s(p1, p2)
        fi = b.add_f64s(p3)
        for op in ("af2a", "tf2a", "tf2d"):
            fn = getattr(erfa, op)
            b.add_f64_case(
                g,
                f"{op}/warn/{label}",
                op,
                [float(fn(s, p1, p2, p3))],
                fi=fi,
                ii=ii,
                strs=[encode_ops_str(s)],
            )

    # 7. plan94 (+1 year outside 1000-3000)
    for label, np_id, d1, d2 in [
        ("past_neg320k", 3, 2400000.5, -320000.0),
        ("past_year_500", 1, 1903682.5, 0.0),
        ("fut_year_3500", 5, 2999409.5, 0.0),
        ("fut_year_5000", 8, 3547274.5, 0.0),
    ]:
        ii = b.add_i64s(np_id)
        fi = b.add_f64s(d1, d2)
        b.add_f64_case(g, f"plan94/warn/{label}", "plan94", flatten_pv(erfa.plan94(d1, d2, np_id)), fi=fi, ii=ii)

    # 8. apio13, atco13, atio13, atoc13, atoi13 (+1 dubious year: 1950 & 2040)
    dubious_tail = (0.1, -2.7, 0.34, 3000.0, 0.0, 0.0, 700.0, 0.0, 0.5, 0.55)
    for label, (d1, d2) in [("1950", (2400000.5, 33282.0)), ("2040", (2400000.5, 66154.0))]:
        fi_io = b.add_f64s(d1, d2, *dubious_tail)
        b.add_astrom_case(
            g,
            f"apio13/warn/{label}",
            "apio13",
            erfa.apio13(d1, d2, *dubious_tail),
            "terrestrial",
            fi=fi_io,
        )
        fi_co = b.add_f64s(2.71, 0.174, 1e-5, 5e-6, 0.1, 55.0, d1, d2, *dubious_tail)
        b.add_f64_case(
            g,
            f"atco13/warn/{label}",
            "atco13",
            [float(x) for x in erfa.atco13(2.71, 0.174, 1e-5, 5e-6, 0.1, 55.0, d1, d2, *dubious_tail)],
            fi=fi_co,
        )
        fi_atio = b.add_f64s(2.71, 0.174, d1, d2, *dubious_tail)
        b.add_f64_case(
            g,
            f"atio13/warn/{label}",
            "atio13",
            [float(x) for x in erfa.atio13(2.71, 0.174, d1, d2, *dubious_tail)],
            fi=fi_atio,
        )
        fi_obs = b.add_f64s(1.2, 0.5, d1, d2, *dubious_tail)
        for typ in ("R", "H", "A"):
            b.add_f64_case(
                g,
                f"atoc13/warn/{label}_{typ}",
                "atoc13",
                [float(x) for x in erfa.atoc13(typ, 1.2, 0.5, d1, d2, *dubious_tail)],
                fi=fi_obs,
                strs=[typ],
            )
            b.add_f64_case(
                g,
                f"atoi13/warn/{label}_{typ}",
                "atoi13",
                [float(x) for x in erfa.atoi13(typ, 1.2, 0.5, d1, d2, *dubious_tail)],
                fi=fi_obs,
                strs=[typ],
            )


def main() -> None:
    """Generates `tranche2_inputs.bin`, `tranche2_ints.bin`, and `tranche2.json`."""
    warnings.simplefilter("ignore")
    out_dir = pathlib.Path(__file__).resolve().parent
    b = Builder()
    build_geom(b)
    build_frames(b)
    build_models(b)
    build_cio_earth(b)
    build_places(b)
    build_statuses(b)

    inputs_path = out_dir / "tranche2_inputs.bin"
    ints_path = out_dir / "tranche2_ints.bin"
    manifest_path = out_dir / "tranche2.json"

    inputs_path.write_bytes(struct.pack(f"<{len(b.f64s)}d", *b.f64s))
    ints_path.write_bytes(struct.pack(f"<{len(b.i64s)}q", *b.i64s))

    manifest = {
        "metadata": {
            "pyerfa": erfa.__version__,
            "numpy": np.__version__,
            "seed": SEED,
            "total_f64": len(b.f64s),
            "total_i64": len(b.i64s),
            "total_cases": sum(len(v) for v in b.groups.values()),
        },
        "groups": b.groups,
    }
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(
        f"Generated {manifest['metadata']['total_cases']} cases "
        f"({len(b.f64s)} f64s, {len(b.i64s)} i64s) with pyerfa {erfa.__version__}."
    )


if __name__ == "__main__":
    main()
