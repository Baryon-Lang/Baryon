"""Generate pre-computed differential oracle fixtures for ERFA tranche 1 (roadmap 3.31.1).

Outputs in the script's directory (`crates/driver/tests/oracle/fixtures/erfa/`):
- `tranche1_inputs.bin`: contiguous little-endian IEEE-754 `f64` input values (`<f8`).
- `tranche1_ints.bin`: contiguous little-endian 64-bit signed integer inputs (`<i8`).
- `tranche1.json`: JSON manifest of ERFA constants, test case descriptors, and expected outputs.

Regenerate with pinned versions:
    PYTHONDONTWRITEBYTECODE=1 uv run --with pyerfa==2.0.1.5 --with numpy==2.5.5 \
        python3 generate_tranche1.py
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

SEED = 20261213
N_RAND = 10

FLOAT_CONSTANTS = [
    "AULT",
    "CMPS",
    "D2PI",
    "DAS2R",
    "DAU",
    "DAYSEC",
    "DC",
    "DD2R",
    "DJ00",
    "DJC",
    "DJM",
    "DJM0",
    "DJM00",
    "DJM77",
    "DJY",
    "DMAS2R",
    "DPI",
    "DR2AS",
    "DR2D",
    "DS2R",
    "DTY",
    "ELB",
    "ELG",
    "SRS",
    "TDB0",
    "TTMTAI",
    "TURNAS",
]

INT_CONSTANTS = ["WGS84", "GRS80", "WGS72"]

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


class Builder:
    """Accumulates binary inputs and test cases across all ERFA tranche 1 groups."""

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
        # Random orthogonal rotation matrix built from Euler angles via ERFA itself.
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


def build_vectors(b: Builder) -> None:
    """Generates test cases for all 33 routines in `erfa_vector.byn`."""
    g = "vectors"

    # Zero-arg constructors
    b.add_f64_case(g, "zp/const/0", "zp", flatten_vec3(erfa.zp()))
    b.add_f64_case(g, "ir/const/0", "ir", flatten_mat3(erfa.ir()))

    # 1-angle scalar functions: anp, anpm
    angles_rand = [float(x) for x in b.rng.uniform(-100.0, 100.0, N_RAND)]
    angles_edge = [
        0.0,
        -0.0,
        erfa.DPI,
        -erfa.DPI,
        erfa.D2PI,
        -erfa.D2PI,
        erfa.D2PI - 1e-15,
        -1e-15,
        erfa.DPI - 1e-15,
        -erfa.DPI + 1e-15,
        1e6,
        -1e6,
        1e-16,
        -1e-16,
    ]
    for op, fn in [("anp", erfa.anp), ("anpm", erfa.anpm)]:
        for i, a in enumerate(angles_rand):
            fi = b.add_f64s(a)
            b.add_f64_case(g, f"{op}/rand/{i}", op, [float(fn(a))], fi=fi)
        for i, a in enumerate(angles_edge):
            fi = b.add_f64s(a)
            b.add_f64_case(g, f"{op}/edge/{i}", op, [float(fn(a))], fi=fi)

    # s2c(theta, phi)
    s2c_pts = [
        (float(t), float(p))
        for t, p in zip(
            b.rng.uniform(-2 * math.pi, 2 * math.pi, N_RAND),
            b.rng.uniform(-math.pi / 2, math.pi / 2, N_RAND),
        )
    ]
    s2c_edges = [
        (0.0, 0.0),
        (-0.0, -0.0),
        (math.pi, 0.0),
        (-math.pi, math.pi / 2),
        (0.0, -math.pi / 2),
        (2 * math.pi, 0.0),
        (1e6, -1e6),
    ]
    for tag, pts in [("rand", s2c_pts), ("edge", s2c_edges)]:
        for i, (t, p) in enumerate(pts):
            fi = b.add_f64s(t, p)
            b.add_f64_case(g, f"s2c/{tag}/{i}", "s2c", flatten_vec3(erfa.s2c(t, p)), fi=fi)

    # c2s, pm, pn, cp
    vecs_rand = [b.rand_vec3(-100.0, 100.0) for _ in range(N_RAND)]
    vecs_edge = [
        [0.0, 0.0, 0.0],
        [-0.0, -0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [-0.0, -0.0, -1.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [1e-150, 1e-150, 1e-150],
        [1e100, -1e100, 1e100],
    ]
    for tag, vecs in [("rand", vecs_rand), ("edge", vecs_edge)]:
        for i, v in enumerate(vecs):
            fi = b.add_f64s(*v)
            b.add_f64_case(g, f"cp/{tag}/{i}", "cp", flatten_vec3(erfa.cp(v)), fi=fi)
            theta, phi = erfa.c2s(v)
            b.add_f64_case(g, f"c2s/{tag}/{i}", "c2s", [float(theta), float(phi)], fi=fi)
            b.add_f64_case(g, f"pm/{tag}/{i}", "pm", [float(erfa.pm(v))], fi=fi)
            r_mod, u = erfa.pn(v)
            b.add_f64_case(g, f"pn/{tag}/{i}", "pn", [float(r_mod), *flatten_vec3(u)], fi=fi)

    # Binary Vec3 ops: pdp, pxp, ppp, pmp, sepp
    pairs_rand = [(b.rand_vec3(-50.0, 50.0), b.rand_vec3(-50.0, 50.0)) for _ in range(N_RAND)]
    pairs_edge = [
        ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        ([0.0, 0.0, 0.0], [1.0, -2.0, 3.0]),
        ([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]),
        ([1.0, 0.0, 0.0], [100.0, 0.0, 0.0]),
        ([1.0, 2.0, 3.0], [-1.0, -2.0, -3.0]),
        ([1.0, 0.0, 0.0], [1.0, 1e-12, 0.0]),
        ([1.0, 0.0, 0.0], [-1.0, 1e-12, 0.0]),
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ]
    for tag, pairs in [("rand", pairs_rand), ("edge", pairs_edge)]:
        for i, (va, vb) in enumerate(pairs):
            fi = b.add_f64s(*va, *vb)
            b.add_f64_case(g, f"pdp/{tag}/{i}", "pdp", [float(erfa.pdp(va, vb))], fi=fi)
            b.add_f64_case(g, f"pxp/{tag}/{i}", "pxp", flatten_vec3(erfa.pxp(va, vb)), fi=fi)
            b.add_f64_case(g, f"ppp/{tag}/{i}", "ppp", flatten_vec3(erfa.ppp(va, vb)), fi=fi)
            b.add_f64_case(g, f"pmp/{tag}/{i}", "pmp", flatten_vec3(erfa.pmp(va, vb)), fi=fi)
            b.add_f64_case(g, f"sepp/{tag}/{i}", "sepp", [float(erfa.sepp(va, vb))], fi=fi)

    # sxp(s, p) and ppsp(a, s, b)
    for tag in ("rand", "edge"):
        items = (
            [(float(b.rng.uniform(-10.0, 10.0)), b.rand_vec3(), b.rand_vec3()) for _ in range(N_RAND)]
            if tag == "rand"
            else [
                (0.0, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]),
                (-0.0, [1.0, 2.0, 3.0], [4.0, 5.0, 6.0]),
                (-1.0, [1.0, -2.0, 3.0], [1.0, -2.0, 3.0]),
                (1e8, [0.0, 0.0, 0.0], [1e-8, -2e-8, 3e-8]),
            ]
        )
        for i, (s, va, vb) in enumerate(items):
            fi_sxp = b.add_f64s(s, *va)
            b.add_f64_case(g, f"sxp/{tag}/{i}", "sxp", flatten_vec3(erfa.sxp(s, va)), fi=fi_sxp)
            fi_ppsp = b.add_f64s(s, *va, *vb)
            b.add_f64_case(
                g, f"ppsp/{tag}/{i}", "ppsp", flatten_vec3(erfa.ppsp(va, s, vb)), fi=fi_ppsp
            )

    # seps(al, ap, bl, bp)
    seps_rand = [
        (float(a1), float(d1), float(a2), float(d2))
        for a1, d1, a2, d2 in zip(
            b.rng.uniform(0.0, 2 * math.pi, N_RAND),
            b.rng.uniform(-math.pi / 2, math.pi / 2, N_RAND),
            b.rng.uniform(0.0, 2 * math.pi, N_RAND),
            b.rng.uniform(-math.pi / 2, math.pi / 2, N_RAND),
        )
    ]
    seps_edge = [
        (0.0, 0.0, 0.0, 0.0),
        (0.0, math.pi / 2, 1.5, -math.pi / 2),
        (0.1, math.pi / 2, 2.3, math.pi / 2),
        (0.0, 0.0, math.pi, 0.0),
        (1.2, 0.5, 1.2 + math.pi, -0.5),
        (0.0, 0.0, 2 * math.pi, 0.0),
        (1.0, 0.25, 1.0 + 1e-12, 0.25 + 1e-12),
    ]
    for tag, pts in [("rand", seps_rand), ("edge", seps_edge)]:
        for i, (al, ap, bl, bp) in enumerate(pts):
            fi = b.add_f64s(al, ap, bl, bp)
            b.add_f64_case(g, f"seps/{tag}/{i}", "seps", [float(erfa.seps(al, ap, bl, bp))], fi=fi)

    # d2tf(ndp, days)
    d2tf_rand = [
        (int(ndp), float(days))
        for ndp, days in zip(
            b.rng.integers(0, 10, N_RAND),
            b.rng.uniform(-10.0, 10.0, N_RAND),
        )
    ]
    d2tf_edge = [
        (-5, 0.6),
        (-4, 0.51234),
        (-3, 0.51234),
        (-2, 0.51234),
        (-1, 0.51234),
        (0, 0.0),
        (4, -0.0),
        (4, -0.5),
        (6, 1.5),
        (4, 0.99999999),
        (9, 0.123456789),
        (3, 100.25),
        (0, -1e-8),
    ]
    for tag, pts in [("rand", d2tf_rand), ("edge", d2tf_edge)]:
        for i, (ndp, days) in enumerate(pts):
            fi = b.add_f64s(days)
            ii = b.add_i64s(ndp)
            sign_b, hmsf = erfa.d2tf(ndp, days)
            b.add_case(
                g,
                f"d2tf/{tag}/{i}",
                "d2tf",
                "d2tf",
                {
                    "sign": sign_b.decode("ascii"),
                    "ints": [int(hmsf["h"]), int(hmsf["m"]), int(hmsf["s"]), int(hmsf["f"])],
                },
                fi=fi,
                ii=ii,
            )

    # Matrix ops: cr, tr, rx, ry, rz, rxr, rxp, trxp
    mats_rand = [b.rand_mat3() for _ in range(N_RAND)]
    mats_edge = [
        flatten_mat3(erfa.ir()),
        [0.0] * 9,
        [-1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0, 8.0, -9.0],
    ]
    rot_angles = [float(x) for x in b.rng.uniform(-2 * math.pi, 2 * math.pi, N_RAND)]
    rot_edge = [0.0, -0.0, math.pi / 2, -math.pi, 2 * math.pi, 1e6]
    for tag, mats in [("rand", mats_rand), ("edge", mats_edge)]:
        for i, m in enumerate(mats):
            m_arr = np.array(m, dtype=np.float64).reshape((3, 3))
            fi_m = b.add_f64s(*m)
            b.add_f64_case(g, f"cr/{tag}/{i}", "cr", flatten_mat3(erfa.cr(m_arr)), fi=fi_m)
            b.add_f64_case(g, f"tr/{tag}/{i}", "tr", flatten_mat3(erfa.tr(m_arr)), fi=fi_m)
            v = vecs_rand[i % len(vecs_rand)] if tag == "rand" else vecs_edge[i % len(vecs_edge)]
            fi_mv = b.add_f64s(*m, *v)
            b.add_f64_case(g, f"rxp/{tag}/{i}", "rxp", flatten_vec3(erfa.rxp(m_arr, v)), fi=fi_mv)
            b.add_f64_case(
                g, f"trxp/{tag}/{i}", "trxp", flatten_vec3(erfa.trxp(m_arr, v)), fi=fi_mv
            )
            mb = mats_rand[(i + 1) % len(mats_rand)] if tag == "rand" else mats_edge[(i + 1) % len(mats_edge)]
            mb_arr = np.array(mb, dtype=np.float64).reshape((3, 3))
            fi_mm = b.add_f64s(*m, *mb)
            b.add_f64_case(
                g, f"rxr/{tag}/{i}", "rxr", flatten_mat3(erfa.rxr(m_arr, mb_arr)), fi=fi_mm
            )
    for op, fn in [("rx", erfa.rx), ("ry", erfa.ry), ("rz", erfa.rz)]:
        for i, phi in enumerate(rot_angles):
            m = mats_rand[i]
            m_arr = np.array(m, dtype=np.float64).reshape((3, 3))
            fi = b.add_f64s(phi, *m)
            b.add_f64_case(g, f"{op}/rand/{i}", op, flatten_mat3(fn(phi, m_arr)), fi=fi)
        for i, phi in enumerate(rot_edge):
            m = mats_edge[i % len(mats_edge)]
            m_arr = np.array(m, dtype=np.float64).reshape((3, 3))
            fi = b.add_f64s(phi, *m)
            b.add_f64_case(g, f"{op}/edge/{i}", op, flatten_mat3(fn(phi, m_arr)), fi=fi)

    # PV ops: rxpv, trxpv, pvppv, pvmpv, pvu, s2pv, pv2s
    pvs_rand = [b.rand_pv() for _ in range(N_RAND)]
    pvs_edge = [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1.0, -2.0, 3.0],
        [1.0, -2.0, 3.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 10.0, 0.1, -0.2, 0.3],
        [0.0, 0.0, -10.0, -0.1, 0.2, -0.3],
        [-0.0, 0.0, 0.0, -0.0, 0.0, -0.0],
    ]
    dts = [float(x) for x in b.rng.uniform(-100.0, 100.0, N_RAND)]
    dts_edge = [0.0, -0.0, 1.0, -1e4, 1e4, 0.5]
    for tag, pvs in [("rand", pvs_rand), ("edge", pvs_edge)]:
        for i, pv_flat in enumerate(pvs):
            pv_rec = make_pv(pv_flat)
            m = mats_rand[i % len(mats_rand)] if tag == "rand" else mats_edge[i % len(mats_edge)]
            m_arr = np.array(m, dtype=np.float64).reshape((3, 3))
            fi_mpv = b.add_f64s(*m, *pv_flat)
            b.add_f64_case(
                g, f"rxpv/{tag}/{i}", "rxpv", flatten_pv(erfa.rxpv(m_arr, pv_rec)), fi=fi_mpv
            )
            b.add_f64_case(
                g, f"trxpv/{tag}/{i}", "trxpv", flatten_pv(erfa.trxpv(m_arr, pv_rec)), fi=fi_mpv
            )
            pv2_flat = pvs[(i + 1) % len(pvs)]
            pv2_rec = make_pv(pv2_flat)
            fi_2pv = b.add_f64s(*pv_flat, *pv2_flat)
            b.add_f64_case(
                g, f"pvppv/{tag}/{i}", "pvppv", flatten_pv(erfa.pvppv(pv_rec, pv2_rec)), fi=fi_2pv
            )
            b.add_f64_case(
                g, f"pvmpv/{tag}/{i}", "pvmpv", flatten_pv(erfa.pvmpv(pv_rec, pv2_rec)), fi=fi_2pv
            )
            dt = dts[i] if tag == "rand" else dts_edge[i]
            fi_pvu = b.add_f64s(dt, *pv_flat)
            b.add_f64_case(
                g, f"pvu/{tag}/{i}", "pvu", flatten_pv(erfa.pvu(dt, pv_rec)), fi=fi_pvu
            )
            fi_pv = b.add_f64s(*pv_flat)
            b.add_f64_case(
                g, f"pv2s/{tag}/{i}", "pv2s", [float(x) for x in erfa.pv2s(pv_rec)], fi=fi_pv
            )

    s2pv_rand = [
        (
            float(b.rng.uniform(-math.pi, math.pi)),
            float(b.rng.uniform(-math.pi / 2, math.pi / 2)),
            float(b.rng.uniform(0.1, 100.0)),
            float(b.rng.uniform(-1.0, 1.0)),
            float(b.rng.uniform(-1.0, 1.0)),
            float(b.rng.uniform(-10.0, 10.0)),
        )
        for _ in range(N_RAND)
    ]
    s2pv_edge = [
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        (0.0, math.pi / 2, 10.0, 0.5, -0.2, 1.0),
        (math.pi, -math.pi / 2, 10.0, -0.5, 0.2, -1.0),
        (-math.pi, 0.0, 1.0, 0.0, 0.0, 0.0),
    ]
    for tag, pts in [("rand", s2pv_rand), ("edge", s2pv_edge)]:
        for i, args in enumerate(pts):
            fi = b.add_f64s(*args)
            b.add_f64_case(g, f"s2pv/{tag}/{i}", "s2pv", flatten_pv(erfa.s2pv(*args)), fi=fi)


def build_time(b: Builder) -> None:
    """Generates test cases for all 9 calendar + 19 time routines (+ `fairhead`)."""
    g = "time"

    # cal2jd (valid + boundary dates; bad-day warning and errors live in statuses)
    cal_rand = [
        (int(y), int(m), int(d))
        for y, m, d in zip(
            b.rng.integers(1900, 2100, N_RAND),
            b.rng.integers(1, 13, N_RAND),
            b.rng.integers(1, 29, N_RAND),
        )
    ]
    cal_edge = [
        (-4799, 1, 1),
        (-4799, 2, 28),
        (-400, 2, 29),
        (-4, 2, 29),
        (0, 2, 29),
        (1900, 2, 28),
        (1900, 3, 1),
        (2000, 1, 1),
        (2000, 2, 29),
        (2100, 2, 28),
        (2400, 2, 29),
        (9999, 12, 31),
        (100000, 6, 15),
    ]
    for tag, pts in [("rand", cal_rand), ("edge", cal_edge)]:
        for i, (iy, im, id_) in enumerate(pts):
            ii = b.add_i64s(iy, im, id_)
            d0, d1 = erfa.cal2jd(
                np.array([iy], dtype=np.int32),
                np.array([im], dtype=np.int32),
                np.array([id_], dtype=np.int32),
            )
            b.add_f64_case(g, f"cal2jd/{tag}/{i}", "cal2jd", [float(d0[0]), float(d1[0])], ii=ii)

    # jd2cal
    jd_rand = [
        b.split_jd(2400000.5, float(mjd), reverse=(i % 2 == 1))
        for i, mjd in enumerate(b.rng.uniform(0.0, 70000.0, N_RAND))
    ]
    jd_edge = [
        (-68569.5, 0.0),
        (-68569.0, 0.0),
        (0.0, 0.0),
        (-0.0, 0.0),
        (2451545.0, 0.0),
        (2451545.0, 0.9999999999999),
        (2451545.0, -0.5),
        (999999999.0, 1.0),
    ]
    for tag, pts in [("rand", jd_rand), ("edge", jd_edge)]:
        for i, (d1, d2) in enumerate(pts):
            fi = b.add_f64s(d1, d2)
            iy, im, id_, fd = erfa.jd2cal(d1, d2)
            b.add_case(
                g,
                f"jd2cal/{tag}/{i}",
                "jd2cal",
                "jd2cal",
                {"ints": [int(iy), int(im), int(id_)], "hex": pack_f64s(float(fd))},
                fi=fi,
            )

    # epb, epj, epb2jd, epj2jd
    ep_rand = [float(x) for x in b.rng.uniform(1800.0, 2200.0, N_RAND)]
    ep_edge = [1900.0, 2000.0, 0.0, -1000.0, 5000.0]
    for tag, pts in [("rand", jd_rand), ("edge", [(2451545.0, 0.0), (2415020.31352, 0.0), (0.0, 2451545.0), (1800000.0, 0.25), (3000000.0, 0.75)])]:
        for i, (d1, d2) in enumerate(pts):
            fi = b.add_f64s(d1, d2)
            b.add_f64_case(g, f"epb/{tag}/{i}", "epb", [float(erfa.epb(d1, d2))], fi=fi)
            b.add_f64_case(g, f"epj/{tag}/{i}", "epj", [float(erfa.epj(d1, d2))], fi=fi)
    for tag, eps in [("rand", ep_rand), ("edge", ep_edge)]:
        for i, ep in enumerate(eps):
            fi = b.add_f64s(ep)
            b.add_f64_case(
                g, f"epb2jd/{tag}/{i}", "epb2jd", [float(x) for x in erfa.epb2jd(ep)], fi=fi
            )
            b.add_f64_case(
                g, f"epj2jd/{tag}/{i}", "epj2jd", [float(x) for x in erfa.epj2jd(ep)], fi=fi
            )

    # dat (1960..2028 valid dates; dubious years live in statuses)
    dat_rand = [
        (int(y), int(m), int(d), float(fd))
        for y, m, d, fd in zip(
            b.rng.integers(1960, 2029, N_RAND),
            b.rng.integers(1, 13, N_RAND),
            b.rng.integers(1, 29, N_RAND),
            b.rng.uniform(0.0, 1.0, N_RAND),
        )
    ]
    dat_edge = [
        (1960, 1, 1, 0.0),
        (1961, 1, 1, 0.5),
        (1961, 8, 1, 0.25),
        (1963, 11, 1, 0.75),
        (1968, 2, 1, 0.0),
        (1971, 12, 31, 0.999),
        (1972, 1, 1, 0.0),
        (1972, 7, 1, 0.0),
        (2000, 2, 29, 0.5),
        (2016, 12, 31, 0.5),
        (2017, 1, 1, 0.0),
        (2028, 12, 31, 1.0),
    ]
    for tag, pts in [("rand", dat_rand), ("edge", dat_edge)]:
        for i, (iy, im, id_, fd) in enumerate(pts):
            ii = b.add_i64s(iy, im, id_)
            fi = b.add_f64s(fd)
            b.add_f64_case(
                g, f"dat/{tag}/{i}", "dat", [float(erfa.dat(iy, im, id_, fd))], fi=fi, ii=ii
            )

    # d2dtf
    d2dtf_rand = [
        (
            "UTC" if i % 2 == 0 else "TT",
            int(ndp),
            *b.split_jd(2400000.5, float(mjd), reverse=(i % 3 == 0)),
        )
        for i, (ndp, mjd) in enumerate(
            zip(b.rng.integers(0, 10, N_RAND), b.rng.uniform(37000.0, 61000.0, N_RAND))
        )
    ]
    d2dtf_edge = [
        ("UTC", -1, 2400000.5, 49533.99999),
        ("UTC", 0, 2400000.5, 49533.99999),
        ("UTC", 5, 2400000.5, 49533.99999),
        ("UTC", 3, 2457753.5, 0.999995),
        ("TAI", 3, 2457753.5, 0.999995),
        ("UTC", 6, 2400000.5, 38912.5),
        ("TT", 4, 0.99999999, 2451545.0),
        ("UT1", 9, 2451545.0, 0.123456789),
        ("UTC", -2, 2400000.5, 52791.99999),
    ]
    for tag, pts in [("rand", d2dtf_rand), ("edge", d2dtf_edge)]:
        for i, (scale, ndp, d1, d2) in enumerate(pts):
            ii = b.add_i64s(ndp)
            fi = b.add_f64s(d1, d2)
            iy, im, id_, hmsf = erfa.d2dtf(scale, ndp, d1, d2)
            b.add_case(
                g,
                f"d2dtf/{tag}/{i}",
                "d2dtf",
                "d2dtf",
                {
                    "ints": [
                        int(iy),
                        int(im),
                        int(id_),
                        int(hmsf["h"]),
                        int(hmsf["m"]),
                        int(hmsf["s"]),
                        int(hmsf["f"]),
                    ]
                },
                fi=fi,
                ii=ii,
                strs=[scale],
            )

    # dtf2d
    dtf2d_rand = [
        ("UTC" if i % 2 == 0 else "TAI", int(y), int(m), int(d), int(h), int(mn), float(s))
        for i, (y, m, d, h, mn, s) in enumerate(
            zip(
                b.rng.integers(1960, 2029, N_RAND),
                b.rng.integers(1, 13, N_RAND),
                b.rng.integers(1, 29, N_RAND),
                b.rng.integers(0, 24, N_RAND),
                b.rng.integers(0, 60, N_RAND),
                b.rng.uniform(0.0, 59.999, N_RAND),
            )
        )
    ]
    dtf2d_edge = [
        ("UTC", 1972, 1, 1, 0, 0, 0.0),
        ("UTC", 1972, 6, 30, 23, 59, 60.5),
        ("UTC", 1994, 6, 30, 23, 59, 60.13599),
        ("UTC", 2016, 12, 31, 23, 59, 60.9),
        ("UTC", 2017, 1, 1, 0, 0, 0.0),
        ("UTC", 1960, 1, 1, 12, 0, 0.0),
        ("UTC", 1968, 2, 1, 0, 0, 0.0),
        ("TT", 2028, 12, 31, 23, 59, 59.999),
    ]
    for tag, pts in [("rand", dtf2d_rand), ("edge", dtf2d_edge)]:
        for i, (scale, iy, im, id_, ihr, imn, sec) in enumerate(pts):
            ii = b.add_i64s(iy, im, id_, ihr, imn)
            fi = b.add_f64s(sec)
            d1, d2 = erfa.dtf2d(scale, iy, im, id_, ihr, imn, sec)
            b.add_f64_case(
                g, f"dtf2d/{tag}/{i}", "dtf2d", [float(d1), float(d2)], fi=fi, ii=ii, strs=[scale]
            )

    # 2-arg pure offset scales: taitt, tttai, tttcg, tcgtt, tdbtcb, tcbtdb
    t2_rand = [
        b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1))
        for i, off in enumerate(b.rng.uniform(-40000.0, 40000.0, N_RAND))
    ]
    t2_edge = [
        (2451545.0, 0.0),
        (2443144.5, 0.0),
        (0.5, 2451544.5),
        (1800000.0, 0.25),
        (3000000.0, 0.75),
        (1000.0, 1000.0),
        (2451545.0, -2451545.0),
    ]
    for op in ("taitt", "tttai", "tttcg", "tcgtt", "tdbtcb", "tcbtdb"):
        fn = getattr(erfa, op)
        for tag, pts in [("rand", t2_rand), ("edge", t2_edge)]:
            for i, (d1, d2) in enumerate(pts):
                fi = b.add_f64s(d1, d2)
                r1, r2 = fn(d1, d2)
                b.add_f64_case(g, f"{op}/{tag}/{i}", op, [float(r1), float(r2)], fi=fi)

    # 3-arg pure offset scales: taiut1, ut1tai, ttut1, ut1tt, tttdb, tdbtt
    t3_rand = [
        (*b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1)), float(dx))
        for i, (off, dx) in enumerate(
            zip(b.rng.uniform(-40000.0, 40000.0, N_RAND), b.rng.uniform(-100.0, 100.0, N_RAND))
        )
    ]
    t3_edge = [
        (2451545.0, 0.0, 0.0),
        (2451545.0, 0.0, -0.0),
        (0.25, 2451545.0, 32.184),
        (1800000.0, 0.5, -67.8),
        (3000000.0, 0.5, 1e-4),
    ]
    for op in ("taiut1", "ut1tai", "ttut1", "ut1tt", "tttdb", "tdbtt"):
        fn = getattr(erfa, op)
        for tag, pts in [("rand", t3_rand), ("edge", t3_edge)]:
            for i, (d1, d2, dx) in enumerate(pts):
                fi = b.add_f64s(d1, d2, dx)
                r1, r2 = fn(d1, d2, dx)
                b.add_f64_case(g, f"{op}/{tag}/{i}", op, [float(r1), float(r2)], fi=fi)

    # UTC-involved scales: utctai, taiutc, utcut1, ut1utc (1960..2028 valid; dubious in statuses)
    utc_rand = [
        b.split_jd(2400000.5, float(mjd), reverse=(i % 2 == 1))
        for i, mjd in enumerate(b.rng.uniform(37000.0, 61000.0, N_RAND))
    ]
    utc_edge = [
        (2400000.5, 37300.0),      # 1961-01-01 pre-1972 drift
        (2400000.5, 37511.999),    # 1961-07-31 before -0.05s jump
        (2400000.5, 37512.0),      # 1961-08-01 after -0.05s jump
        (2400000.5, 38912.5),      # 1965-06-01 drift
        (2400000.5, 39886.999),    # 1968-01-31 before -0.10s jump
        (2400000.5, 39887.0),      # 1968-02-01 after -0.10s jump
        (2400000.5, 41316.999),    # 1971-12-31 drift end
        (2400000.5, 41317.0),      # 1972-01-01 exact transition
        (2400000.5, 41498.99999),  # 1972-06-30 leap second
        (2400000.5, 49533.99999),  # 1994-06-30 leap second
        (2400000.5, 57753.99999),  # 2016-12-31 leap second
        (2400000.5, 57754.0),      # 2017-01-01
        (0.5, 2457754.0),          # reversed split
    ]
    for op in ("utctai", "taiutc"):
        fn = getattr(erfa, op)
        for tag, pts in [("rand", utc_rand), ("edge", utc_edge)]:
            for i, (d1, d2) in enumerate(pts):
                fi = b.add_f64s(d1, d2)
                r1, r2 = fn(d1, d2)
                b.add_f64_case(g, f"{op}/{tag}/{i}", op, [float(r1), float(r2)], fi=fi)

    dut1s_rand = [float(x) for x in b.rng.uniform(-0.9, 0.9, N_RAND)]
    dut1s_edge = [0.0, -0.0, 0.9, -0.9, 0.123456, -0.5, 0.2, -0.3, 0.4, -0.4, -0.5, 0.5, 0.1]
    for op in ("utcut1", "ut1utc"):
        fn = getattr(erfa, op)
        for tag, pts, ds in [("rand", utc_rand, dut1s_rand), ("edge", utc_edge, dut1s_edge)]:
            for i, ((d1, d2), dut1) in enumerate(zip(pts, ds)):
                fi = b.add_f64s(d1, d2, dut1)
                r1, r2 = fn(d1, d2, dut1)
                b.add_f64_case(g, f"{op}/{tag}/{i}", op, [float(r1), float(r2)], fi=fi)

    # dtdb, fairhead, dtdb_with
    dtdb_rand = [
        (
            *b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1)),
            float(ut),
            float(elong),
            float(u),
            float(v),
        )
        for i, (off, ut, elong, u, v) in enumerate(
            zip(
                b.rng.uniform(-36525.0, 36525.0, N_RAND),
                b.rng.uniform(0.0, 1.0, N_RAND),
                b.rng.uniform(-math.pi, math.pi, N_RAND),
                b.rng.uniform(0.0, 6400.0, N_RAND),
                b.rng.uniform(-6400.0, 6400.0, N_RAND),
            )
        )
    ]
    dtdb_edge = [
        (2451545.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        (2305447.5, 0.0, 0.5, 0.0, 0.0, 0.0),     # ~1600
        (2378496.5, 0.0, 0.25, -math.pi, 6378.137, 0.0),  # ~1800
        (2524593.5, 0.0, 0.75, math.pi, 0.0, 6356.752),   # ~2200
        (2634167.5, 0.5, 1.0, 1.0, 3000.0, -3000.0),      # ~2500
        (2816787.5, 0.0, 1.75, 2.0, 6378.0, -6356.0),     # ~3000
    ]
    b.add_case(g, "fairhead/table/0", "fairhead", "fairhead_len", {"len": 2361})
    for tag, pts in [("rand", dtdb_rand), ("edge", dtdb_edge)]:
        for i, args in enumerate(pts):
            fi = b.add_f64s(*args)
            val = float(erfa.dtdb(*args))
            b.add_f64_case(g, f"dtdb/{tag}/{i}", "dtdb", [val], fi=fi)
            b.add_f64_case(g, f"dtdb_with/{tag}/{i}", "dtdb_with", [val], fi=fi)


def build_models(b: Builder) -> None:
    """Generates test cases for all 13 `fa*03`, 10 precession/nutation, and 12 rotation routines."""
    g = "models"

    # 13 fundamental arguments fa*03(t)
    fa_names = [
        "fad03",
        "fae03",
        "faf03",
        "faju03",
        "fal03",
        "falp03",
        "fama03",
        "fame03",
        "faom03",
        "fapa03",
        "fasa03",
        "faur03",
        "fave03",
    ]
    ts_rand = [float(x) for x in b.rng.uniform(-20.0, 20.0, N_RAND)]
    ts_edge = [0.0, -0.0, -10.0, 10.0, -100.0, 100.0, -0.001, 0.001]
    for op in fa_names:
        fn = getattr(erfa, op)
        for tag, ts in [("rand", ts_rand), ("edge", ts_edge)]:
            for i, t in enumerate(ts):
                fi = b.add_f64s(t)
                b.add_f64_case(g, f"{op}/{tag}/{i}", op, [float(fn(t))], fi=fi)

    # 2-part date routines in precession/nutation & rotation
    dates_rand = [
        b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1))
        for i, off in enumerate(b.rng.uniform(-36525.0, 36525.0, N_RAND))
    ]
    dates_edge = [
        (2451545.0, 0.0),          # J2000.0
        (2400000.5, 53736.0),      # 2006-01-01
        (2268923.5, 0.0),          # ~1500
        (2378496.5, 0.5),          # ~1800
        (2634167.5, 0.25),         # ~2500
        (2816787.5, -0.5),         # ~3000
    ]
    for tag, pts in [("rand", dates_rand), ("edge", dates_edge)]:
        for i, (d1, d2) in enumerate(pts):
            fi = b.add_f64s(d1, d2)
            dp00, de00 = erfa.nut00a(d1, d2)
            b.add_f64_case(
                g, f"nut00a/{tag}/{i}", "nut00a", [float(dp00), float(de00)], fi=fi
            )
            dp06, de06 = erfa.nut06a(d1, d2)
            b.add_f64_case(
                g, f"nut06a/{tag}/{i}", "nut06a", [float(dp06), float(de06)], fi=fi
            )
            b.add_f64_case(g, f"obl06/{tag}/{i}", "obl06", [float(erfa.obl06(d1, d2))], fi=fi)
            b.add_f64_case(g, f"obl80/{tag}/{i}", "obl80", [float(erfa.obl80(d1, d2))], fi=fi)
            fw = erfa.pfw06(d1, d2)
            b.add_f64_case(
                g, f"pfw06/{tag}/{i}", "pfw06", [float(x) for x in fw], fi=fi
            )
            b.add_f64_case(
                g, f"pmat06/{tag}/{i}", "pmat06", flatten_mat3(erfa.pmat06(d1, d2)), fi=fi
            )
            rb, rp, rbp = erfa.bp06(d1, d2)
            b.add_f64_case(
                g,
                f"bp06/{tag}/{i}",
                "bp06",
                flatten_mat3(rb) + flatten_mat3(rp) + flatten_mat3(rbp),
                fi=fi,
            )
            rnpb = erfa.pnm06a(d1, d2)
            b.add_f64_case(g, f"pnm06a/{tag}/{i}", "pnm06a", flatten_mat3(rnpb), fi=fi)
            b.add_f64_case(
                g, f"ecm06/{tag}/{i}", "ecm06", flatten_mat3(erfa.ecm06(d1, d2)), fi=fi
            )
            b.add_f64_case(g, f"era00/{tag}/{i}", "era00", [float(erfa.era00(d1, d2))], fi=fi)
            b.add_f64_case(
                g, f"c2i06a/{tag}/{i}", "c2i06a", flatten_mat3(erfa.c2i06a(d1, d2)), fi=fi
            )
            b.add_f64_case(g, f"sp00/{tag}/{i}", "sp00", [float(erfa.sp00(d1, d2))], fi=fi)

            # bpn2xy, s06, eors, c2ixys derived from rnpb
            x, y = erfa.bpn2xy(rnpb)
            fi_m = b.add_f64s(*flatten_mat3(rnpb))
            b.add_f64_case(
                g, f"bpn2xy/{tag}/{i}", "bpn2xy", [float(x), float(y)], fi=fi_m
            )
            fi_s06 = b.add_f64s(d1, d2, float(x), float(y))
            s_val = float(erfa.s06(d1, d2, x, y))
            b.add_f64_case(g, f"s06/{tag}/{i}", "s06", [s_val], fi=fi_s06)
            fi_eors = b.add_f64s(*flatten_mat3(rnpb), s_val)
            b.add_f64_case(
                g, f"eors/{tag}/{i}", "eors", [float(erfa.eors(rnpb, s_val))], fi=fi_eors
            )
            fi_c2i = b.add_f64s(float(x), float(y), s_val)
            rc2i = erfa.c2ixys(x, y, s_val)
            b.add_f64_case(g, f"c2ixys/{tag}/{i}", "c2ixys", flatten_mat3(rc2i), fi=fi_c2i)

            # gmst06, gst06, gst06a with distinct UT1 and TT dates
            uta, utb = (d1, d2 + 0.123456) if tag == "rand" else (d1, d2 + 0.37)
            fi_ut_tt = b.add_f64s(uta, utb, d1, d2)
            b.add_f64_case(
                g,
                f"gmst06/{tag}/{i}",
                "gmst06",
                [float(erfa.gmst06(uta, utb, d1, d2))],
                fi=fi_ut_tt,
            )
            b.add_f64_case(
                g,
                f"gst06a/{tag}/{i}",
                "gst06a",
                [float(erfa.gst06a(uta, utb, d1, d2))],
                fi=fi_ut_tt,
            )
            fi_gst = b.add_f64s(uta, utb, d1, d2, *flatten_mat3(rnpb))
            b.add_f64_case(
                g,
                f"gst06/{tag}/{i}",
                "gst06",
                [float(erfa.gst06(uta, utb, d1, d2, rnpb))],
                fi=fi_gst,
            )

    # Extra edge cases for fw2m, bpn2xy, eors, s06, c2ixys, pom00, c2tcio
    fw_pts = [
        (0.0, 0.0, 0.0, 0.0),
        (-0.0, 0.4, -0.2, 0.409),
        *[tuple(float(x) for x in b.rng.uniform(-0.5, 0.5, 4)) for _ in range(N_RAND)],
    ]
    for i, args in enumerate(fw_pts):
        tag = "edge" if i < 2 else "rand"
        idx = i if i < 2 else i - 2
        fi = b.add_f64s(*args)
        b.add_f64_case(g, f"fw2m/{tag}/{idx}", "fw2m", flatten_mat3(erfa.fw2m(*args)), fi=fi)

    # s06 and c2ixys at x=0, y=0
    fi_z = b.add_f64s(2451545.0, 0.0, 0.0, 0.0)
    b.add_f64_case(g, "s06/zero_xy/0", "s06", [float(erfa.s06(2451545.0, 0.0, 0.0, 0.0))], fi=fi_z)
    fi_c2iz = b.add_f64s(0.0, 0.0, 0.0)
    b.add_f64_case(
        g, "c2ixys/zero_xys/0", "c2ixys", flatten_mat3(erfa.c2ixys(0.0, 0.0, 0.0)), fi=fi_c2iz
    )
    # eors with p=0, q=0 branch (e.g. zero matrix)
    fi_eors_z = b.add_f64s(*([0.0] * 9), 1.25e-6)
    b.add_f64_case(
        g,
        "eors/zero_mat/0",
        "eors",
        [float(erfa.eors(np.zeros((3, 3), dtype=np.float64), 1.25e-6))],
        fi=fi_eors_z,
    )

    # pom00 and c2tcio
    pom_pts = [
        (0.0, 0.0, 0.0),
        (-0.0, 1e-6, -1e-9),
        *[
            (
                float(b.rng.uniform(-5e-6, 5e-6)),
                float(b.rng.uniform(-5e-6, 5e-6)),
                float(b.rng.uniform(-1e-8, 1e-8)),
            )
            for _ in range(N_RAND)
        ],
    ]
    for i, (xp, yp, sp) in enumerate(pom_pts):
        tag = "edge" if i < 2 else "rand"
        idx = i if i < 2 else i - 2
        fi = b.add_f64s(xp, yp, sp)
        rpom = erfa.pom00(xp, yp, sp)
        b.add_f64_case(g, f"pom00/{tag}/{idx}", "pom00", flatten_mat3(rpom), fi=fi)
        rc2i = erfa.c2i06a(2451545.0, float(idx) * 100.0)
        era = float(erfa.era00(2451545.0, float(idx) * 100.0))
        fi_tcio = b.add_f64s(*flatten_mat3(rc2i), era, *flatten_mat3(rpom))
        b.add_f64_case(
            g,
            f"c2tcio/{tag}/{idx}",
            "c2tcio",
            flatten_mat3(erfa.c2tcio(rc2i, era, rpom)),
            fi=fi_tcio,
        )


def build_astrometry(b: Builder) -> None:
    """Generates test cases for all 17 astrometry and observed-place routines."""
    g = "astrometry"

    # ab(pnat, v, s, bm1)
    ab_cases: list[tuple[str, list[float], list[float], float, float]] = [
        ("edge/0", [1.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1.0, 1.0),
        ("edge/1", [0.0, 0.0, 1.0], [0.0, 0.0, 1e-4], 0.1, math.sqrt(1.0 - 1e-8)),
        ("edge/2", [0.0, 0.0, -1.0], [0.0, 0.0, 1e-4], 100.0, math.sqrt(1.0 - 1e-8)),
    ]
    for i in range(N_RAND):
        pnat = b.rand_unit_vec3()
        v = [float(x) for x in b.rng.uniform(-2e-4, 2e-4, 3)]
        s = float(b.rng.uniform(0.5, 5.0))
        bm1 = math.sqrt(1.0 - sum(x * x for x in v))
        ab_cases.append((f"rand/{i}", pnat, v, s, bm1))
    for label, pnat, v, s, bm1 in ab_cases:
        fi = b.add_f64s(*pnat, *v, s, bm1)
        b.add_f64_case(
            g, f"ab/{label}", "ab", flatten_vec3(erfa.ab(pnat, v, s, bm1)), fi=fi
        )

    # ld(bm, p, q, e, em, dlim) and ldsun(p, e, em)
    ld_cases: list[tuple[str, float, list[float], list[float], list[float], float, float]] = [
        ("edge/0", 1.0, [1.0, 0.0, 0.0], [-1.0, 1e-9, 0.0], [1.0, 0.0, 0.0], 1.0, 1e-6),
        ("edge/1", 1.0, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 1e-6),
        ("edge/2", 0.0, [0.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], 2.5, 1e-5),
    ]
    for i in range(N_RAND):
        bm = float(b.rng.uniform(0.5, 2.0))
        p = b.rand_unit_vec3()
        q = b.rand_unit_vec3()
        e = b.rand_unit_vec3()
        em = float(b.rng.uniform(0.5, 3.0))
        dlim = 1e-6
        ld_cases.append((f"rand/{i}", bm, p, q, e, em, dlim))
    for label, bm, p, q, e, em, dlim in ld_cases:
        fi = b.add_f64s(bm, *p, *q, *e, em, dlim)
        b.add_f64_case(
            g, f"ld/{label}", "ld", flatten_vec3(erfa.ld(bm, p, q, e, em, dlim)), fi=fi
        )

    ldsun_cases: list[tuple[str, list[float], list[float], float]] = [
        ("edge/0", [-1.0, 1e-9, 0.0], [1.0, 0.0, 0.0], 1.0),
        ("edge/1", [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.5),
        ("edge/2", [0.0, 1.0, 0.0], [0.0, 1.0, 0.0], 1.5),
    ]
    for i in range(N_RAND):
        ldsun_cases.append(
            (f"rand/{i}", b.rand_unit_vec3(), b.rand_unit_vec3(), float(b.rng.uniform(0.8, 1.2)))
        )
    for label, p, e, em in ldsun_cases:
        fi = b.add_f64s(*p, *e, em)
        b.add_f64_case(
            g, f"ldsun/{label}", "ldsun", flatten_vec3(erfa.ldsun(p, e, em)), fi=fi
        )

    # refco(phpa, tc, rh, wl)
    refco_cases: list[tuple[str, float, float, float, float]] = [
        ("edge/0", 0.0, 15.0, 0.5, 0.55),
        ("edge/1", 1013.25, 15.0, 0.5, 100.0),
        ("edge/2", 1013.25, 15.0, 0.5, 100.001),
        ("edge/3", 1013.25, 15.0, 0.5, 1000.0),
        ("edge/4", -10.0, -200.0, -0.5, 0.01),
        ("edge/5", 20000.0, 300.0, 1.5, 1e8),
    ]
    for i in range(N_RAND):
        wl = float(b.rng.uniform(0.3, 2.0)) if i % 2 == 0 else float(b.rng.uniform(200.0, 5000.0))
        refco_cases.append(
            (
                f"rand/{i}",
                float(b.rng.uniform(400.0, 1050.0)),
                float(b.rng.uniform(-40.0, 45.0)),
                float(b.rng.uniform(0.0, 1.0)),
                wl,
            )
        )
    for label, phpa, tc, rh, wl in refco_cases:
        fi = b.add_f64s(phpa, tc, rh, wl)
        ra, rb = erfa.refco(phpa, tc, rh, wl)
        b.add_f64_case(g, f"refco/{label}", "refco", [float(ra), float(rb)], fi=fi)

    # pvtob(elong, phi, hm, xp, yp, sp, theta)
    pvtob_cases: list[tuple[str, float, float, float, float, float, float, float]] = [
        ("edge/0", 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        ("edge/1", 1.0, math.pi / 2, 0.0, 1e-6, -1e-6, -1e-9, 2.0),
        ("edge/2", -1.0, -math.pi / 2, -500.0, -1e-6, 1e-6, 1e-9, -2.0),
        ("edge/3", 0.5, 0.3, 1e6, 0.0, 0.0, 0.0, 4.5),
    ]
    for i in range(N_RAND):
        pvtob_cases.append(
            (
                f"rand/{i}",
                float(b.rng.uniform(-math.pi, math.pi)),
                float(b.rng.uniform(-math.pi / 2, math.pi / 2)),
                float(b.rng.uniform(-100.0, 5000.0)),
                float(b.rng.uniform(-5e-6, 5e-6)),
                float(b.rng.uniform(-5e-6, 5e-6)),
                float(b.rng.uniform(-1e-8, 1e-8)),
                float(b.rng.uniform(0.0, 2 * math.pi)),
            )
        )
    for label, *args in pvtob_cases:
        fi = b.add_f64s(*args)
        b.add_f64_case(g, f"pvtob/{label}", "pvtob", flatten_pv(erfa.pvtob(*args)), fi=fi)

    # ae2hd(az, el, phi)
    ae_cases: list[tuple[str, float, float, float]] = [
        ("edge/0", 0.0, math.pi / 2, 0.5),
        ("edge/1", 1.2, -math.pi / 2, -0.5),
        ("edge/2", math.pi, math.pi / 2, math.pi / 2),
        ("edge/3", 2 * math.pi, 0.0, 0.0),
        ("edge/4", -0.0, -0.0, 0.0),
    ]
    for i in range(N_RAND):
        ae_cases.append(
            (
                f"rand/{i}",
                float(b.rng.uniform(0.0, 2 * math.pi)),
                float(b.rng.uniform(-math.pi / 2, math.pi / 2)),
                float(b.rng.uniform(-math.pi / 2, math.pi / 2)),
            )
        )
    for label, az, el, phi in ae_cases:
        fi = b.add_f64s(az, el, phi)
        ha, dec = erfa.ae2hd(az, el, phi)
        b.add_f64_case(g, f"ae2hd/{label}", "ae2hd", [float(ha), float(dec)], fi=fi)

    # apcs, apcg, apci, apci13, apco, apco13, apio + atciqz, aticq, atioq, atoiq
    ap_dates = [
        ("edge/0", 2451545.0, 0.0),
        ("edge/1", 0.5, 2457754.0),
        ("edge/2", 2400000.5, 37500.0),   # 1961 (valid for apco13 too!)
        ("edge/3", 2400000.5, 61500.0),   # 2027
        *[
            (f"rand/{i}", *b.split_jd(2400000.5, float(mjd), reverse=(i % 2 == 1)))
            for i, mjd in enumerate(b.rng.uniform(37500.0, 61000.0, N_RAND))
        ],
    ]
    # Also test apci13 far from J2000 (1800, 2500)
    for j, d1 in enumerate([2378496.5, 2634167.5]):
        fi_13 = b.add_f64s(d1, 0.0)
        ast, eo = erfa.apci13(d1, 0.0)
        b.add_astrom_case(g, f"apci13/far/{j}", "apci13", ast, "space", extra_eo=float(eo), fi=fi_13)

    for label, d1, d2 in ap_dates:
        ehpv, ebpv = erfa.epv00(d1, d2)
        ehp_flat = flatten_vec3(ehpv["p"])
        ebpv_flat = flatten_pv(ebpv)
        pv_obs_flat = b.rand_pv(p_scale=6e6, v_scale=500.0)
        pv_obs_rec = make_pv(pv_obs_flat)

        fi_cs = b.add_f64s(d1, d2, *pv_obs_flat, *ebpv_flat, *ehp_flat)
        b.add_astrom_case(
            g,
            f"apcs/{label}",
            "apcs",
            erfa.apcs(d1, d2, pv_obs_rec, ebpv, ehpv["p"]),
            "space",
            fi=fi_cs,
        )

        fi_cg = b.add_f64s(d1, d2, *ebpv_flat, *ehp_flat)
        b.add_astrom_case(
            g, f"apcg/{label}", "apcg", erfa.apcg(d1, d2, ebpv, ehpv["p"]), "space", fi=fi_cg
        )

        rnpb = erfa.pnm06a(d1, d2)
        x, y = erfa.bpn2xy(rnpb)
        s = float(erfa.s06(d1, d2, x, y))
        fi_ci = b.add_f64s(d1, d2, *ebpv_flat, *ehp_flat, float(x), float(y), s)
        b.add_astrom_case(
            g,
            f"apci/{label}",
            "apci",
            erfa.apci(d1, d2, ebpv, ehpv["p"], x, y, s),
            "space",
            fi=fi_ci,
        )

        fi_ci13 = b.add_f64s(d1, d2)
        ast_ci13, eo_ci13 = erfa.apci13(d1, d2)
        b.add_astrom_case(
            g, f"apci13/{label}", "apci13", ast_ci13, "space", extra_eo=float(eo_ci13), fi=fi_ci13
        )

        # Site & weather parameters (including pole, zero pressure, radio)
        if label == "edge/0":
            elong, phi, hm, xp, yp, phpa, tc, rh, wl, dut1 = (
                0.0, math.pi / 2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.55, 0.0
            )
        elif label == "edge/1":
            elong, phi, hm, xp, yp, phpa, tc, rh, wl, dut1 = (
                -math.pi, -math.pi / 2, -500.0, 1e-6, -1e-6, 1013.25, 20.0, 0.5, 500.0, 0.5
            )
        elif label == "edge/2":
            elong, phi, hm, xp, yp, phpa, tc, rh, wl, dut1 = (
                -2.7, 0.34, 1e6, -1e-7, 2e-7, 700.0, -10.0, 0.8, 0.55, -0.4
            )
        else:
            elong = float(b.rng.uniform(-math.pi, math.pi))
            phi = float(b.rng.uniform(-1.4, 1.4))
            hm = float(b.rng.uniform(0.0, 4500.0))
            xp = float(b.rng.uniform(-5e-6, 5e-6))
            yp = float(b.rng.uniform(-5e-6, 5e-6))
            phpa = float(b.rng.uniform(500.0, 1020.0))
            tc = float(b.rng.uniform(-30.0, 35.0))
            rh = float(b.rng.uniform(0.0, 1.0))
            wl = 0.55 if label != "edge/3" else 200.0
            dut1 = float(b.rng.uniform(-0.8, 0.8))

        theta = float(erfa.era00(d1, d2))
        sp = float(erfa.sp00(d1, d2))
        refa, refb = erfa.refco(phpa, tc, rh, wl)
        fi_co = b.add_f64s(
            d1, d2, *ebpv_flat, *ehp_flat, float(x), float(y), s,
            theta, elong, phi, hm, xp, yp, sp, float(refa), float(refb),
        )
        b.add_astrom_case(
            g,
            f"apco/{label}",
            "apco",
            erfa.apco(
                d1, d2, ebpv, ehpv["p"], x, y, s,
                theta, elong, phi, hm, xp, yp, sp, refa, refb,
            ),
            "full",
            fi=fi_co,
        )

        fi_io = b.add_f64s(sp, theta, elong, phi, hm, xp, yp, float(refa), float(refb))
        b.add_astrom_case(
            g,
            f"apio/{label}",
            "apio",
            erfa.apio(sp, theta, elong, phi, hm, xp, yp, refa, refb),
            "terrestrial",
            fi=fi_io,
        )

        fi_co13 = b.add_f64s(d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
        ast_co13, eo_co13 = erfa.apco13(d1, d2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)
        b.add_astrom_case(
            g,
            f"apco13/{label}",
            "apco13",
            ast_co13,
            "full",
            extra_eo=float(eo_co13),
            fi=fi_co13,
        )

        # atciqz, aticq, atioq, atoiq using deterministic astrom
        ast_full = floats_to_astrom(astrom_to_floats(ast_co13, "full"))
        if label.startswith("edge"):
            rc, dc = (0.0, math.pi / 2) if label == "edge/0" else (
                (2 * math.pi - 1e-9, -math.pi / 2) if label == "edge/1" else (1.5, 0.2)
            )
        else:
            rc = float(b.rng.uniform(0.0, 2 * math.pi))
            dc = float(b.rng.uniform(-1.3, 1.3))
        fi_qz = b.add_f64s(rc, dc, *astrom_to_floats(ast_full, "full"))
        ri, di = erfa.atciqz(rc, dc, ast_full)
        b.add_f64_case(g, f"atciqz/{label}", "atciqz", [float(ri), float(di)], fi=fi_qz)

        fi_icq = b.add_f64s(float(ri), float(di), *astrom_to_floats(ast_full, "full"))
        rc_b, dc_b = erfa.aticq(ri, di, ast_full)
        b.add_f64_case(g, f"aticq/{label}", "aticq", [float(rc_b), float(dc_b)], fi=fi_icq)

        aob, zob, hob, dob, rob = erfa.atioq(ri, di, ast_full)
        b.add_f64_case(
            g,
            f"atioq/{label}",
            "atioq",
            [float(aob), float(zob), float(hob), float(dob), float(rob)],
            fi=fi_icq,
        )
        if label == "edge/0":
            # Exact zenith (r <= _CELMIN) and below-horizon (zaet <= _SELMIN) clamp checks.
            z_ri = float(ast_full["eral"])
            z_di = math.atan2(float(ast_full["sphi"]), float(ast_full["cphi"]))
            for zname, (tri, tdi) in [
                ("zenith", (z_ri, z_di)),
                ("below_horizon", (z_ri + 1.0, -1.2)),
            ]:
                fi_z = b.add_f64s(tri, tdi, *astrom_to_floats(ast_full, "full"))
                b.add_f64_case(
                    g,
                    f"atioq/{zname}",
                    "atioq",
                    [float(x) for x in erfa.atioq(tri, tdi, ast_full)],
                    fi=fi_z,
                )

        # atoiq across A, H, R, and lowercase / fallback
        obs_variants = [
            ("A", float(aob), float(zob)),
            ("H", float(hob), float(dob)),
            ("R", float(rob), float(dob)),
        ]
        if label == "edge/0":
            obs_variants.extend([
                ("a", 0.0, 0.0),          # zenith
                ("h", 0.0, 0.0),
                ("r", float(ast_full["eral"]), -0.1),
                ("X", 1.2, 1.65),         # below horizon -> _SELMIN clamp & fallback to A
            ])
        for typ, ob1, ob2 in obs_variants:
            fi_oiq = b.add_f64s(ob1, ob2, *astrom_to_floats(ast_full, "full"))
            ri2, di2 = erfa.atoiq(typ, ob1, ob2, ast_full)
            b.add_f64_case(
                g, f"atoiq/{label}/{typ}", "atoiq", [float(ri2), float(di2)], fi=fi_oiq, strs=[typ]
            )


def build_stars_geo(b: Builder) -> None:
    """Generates test cases for stars (5), ephemeris (2), and geodetic (5) routines."""
    g = "stars_geo"

    # starpv, pvstar, starpm, pmsafe, pmpx
    star_cases: list[tuple[str, float, float, float, float, float, float]] = [
        ("edge/0", 0.0, math.pi / 2, 0.0, 0.0, 0.1, 0.0),
        ("edge/1", 2 * math.pi - 1e-9, -math.pi / 2, 1e-6, -1e-6, 0.5, -50.0),
        ("edge/2", 0.01686756, -1.093989828, -1.78323516e-5, 2.336024047e-6, 0.74723, -21.6),
        ("edge/3", 1.2, 0.3, 0.0, 0.0, 1e-7, 100.0),
    ]
    for i in range(N_RAND):
        star_cases.append(
            (
                f"rand/{i}",
                float(b.rng.uniform(0.0, 2 * math.pi)),
                float(b.rng.uniform(-1.4, 1.4)),
                float(b.rng.uniform(-1e-5, 1e-5)),
                float(b.rng.uniform(-1e-5, 1e-5)),
                float(b.rng.uniform(1e-3, 0.8)),
                float(b.rng.uniform(-150.0, 150.0)),
            )
        )
    for label, ra, dec, pmr, pmd, px, rv in star_cases:
        fi_spv = b.add_f64s(ra, dec, pmr, pmd, px, rv)
        pv = erfa.starpv(ra, dec, pmr, pmd, px, rv)
        pv_flat = flatten_pv(pv)
        b.add_f64_case(g, f"starpv/{label}", "starpv", pv_flat, fi=fi_spv)

        fi_pvs = b.add_f64s(*pv_flat)
        b.add_f64_case(
            g, f"pvstar/{label}", "pvstar", [float(x) for x in erfa.pvstar(pv)], fi=fi_pvs
        )

        # starpm and pmsafe
        if label.startswith("edge"):
            ep1a, ep1b, ep2a, ep2b = (
                (2451545.0, 0.0, 2451545.0, 0.0)
                if label == "edge/0"
                else (2451545.0, 0.0, 2451545.0, 365250.0 if label == "edge/1" else -365250.0)
            )
        else:
            ep1a, ep1b = 2451545.0, float(b.rng.uniform(-5000.0, 5000.0))
            ep2a, ep2b = 2451545.0, float(b.rng.uniform(-36525.0, 36525.0))
        fi_pm = b.add_f64s(ra, dec, pmr, pmd, px, rv, ep1a, ep1b, ep2a, ep2b)
        b.add_f64_case(
            g,
            f"starpm/{label}",
            "starpm",
            [float(x) for x in erfa.starpm(ra, dec, pmr, pmd, px, rv, ep1a, ep1b, ep2a, ep2b)],
            fi=fi_pm,
        )
        b.add_f64_case(
            g,
            f"pmsafe/{label}",
            "pmsafe",
            [float(x) for x in erfa.pmsafe(ra, dec, pmr, pmd, px, rv, ep1a, ep1b, ep2a, ep2b)],
            fi=fi_pm,
        )

        # pmpx
        pob = [0.0, 0.0, 0.0] if label == "edge/0" else b.rand_vec3(-1.0, 1.0)
        pmt = 0.0 if label == "edge/0" else ((ep2a - ep1a) + (ep2b - ep1b)) / 365.25
        fi_px = b.add_f64s(ra, dec, pmr, pmd, px, rv, pmt, *pob)
        b.add_f64_case(
            g,
            f"pmpx/{label}",
            "pmpx",
            flatten_vec3(erfa.pmpx(ra, dec, pmr, pmd, px, rv, pmt, pob)),
            fi=fi_px,
        )

    # Extra pvstar edge: pole and high subluminal speed (0.8c)
    for idx, pv_flat in enumerate([
        [0.0, 0.0, 1e5, 0.0, 0.0, 0.0],
        [1e5, 0.0, 0.0, 0.8 * erfa.DC, 0.0, 0.0],
    ]):
        fi_pvs = b.add_f64s(*pv_flat)
        b.add_f64_case(
            g,
            f"pvstar/extra/{idx}",
            "pvstar",
            [float(x) for x in erfa.pvstar(make_pv(pv_flat))],
            fi=fi_pvs,
        )

    # pmsafe huge proper motion with tiny parallax
    fi_safe = b.add_f64s(1.0, 0.5, 1e-2, 1e-2, 0.0, 0.0, 2451545.0, 0.0, 2451545.0, 365.25)
    b.add_f64_case(
        g,
        "pmsafe/clamp_px/0",
        "pmsafe",
        [
            float(x)
            for x in erfa.pmsafe(1.0, 0.5, 1e-2, 1e-2, 0.0, 0.0, 2451545.0, 0.0, 2451545.0, 365.25)
        ],
        fi=fi_safe,
    )

    # epv00 and moon98 (valid 1900..2100 + far historical/future; epv00 warning also in statuses)
    eph_dates = [
        ("edge/0", 2451545.0, 0.0),
        ("edge/1", 2415020.5, 0.0),   # 1900-01-01
        ("edge/2", 2488069.5, 0.0),   # 2100-01-01
        ("edge/3", 0.5, 2453411.02501161),  # reversed split
        ("edge/4", 2816787.5, 0.0),   # ~3000
        *[
            (f"rand/{i}", *b.split_jd(2451545.0, float(off), reverse=(i % 2 == 1)))
            for i, off in enumerate(b.rng.uniform(-36525.0, 36525.0, N_RAND))
        ],
    ]
    for label, d1, d2 in eph_dates:
        fi = b.add_f64s(d1, d2)
        pvh, pvb = erfa.epv00(d1, d2)
        b.add_f64_case(
            g, f"epv00/{label}", "epv00", flatten_pv(pvh) + flatten_pv(pvb), fi=fi
        )
        b.add_f64_case(g, f"moon98/{label}", "moon98", flatten_pv(erfa.moon98(d1, d2)), fi=fi)

    # Geodetic: eform, gc2gd, gc2gde, gd2gc, gd2gce
    for n in (1, 2, 3):
        ii = b.add_i64s(n)
        a, f = erfa.eform(n)
        b.add_f64_case(g, f"eform/valid/{n}", "eform", [float(a), float(f)], ii=ii)

    xyz_edges = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 6356752.314],
        [0.0, 0.0, -6356752.314],
        [6378137.0, 0.0, 0.0],
        [1.0, 1.0, 1.0],
        [1e7, 1e7, 1e7],
        [1e-12, 0.0, 6e6],
        [1e-12, 0.0, -6e6],
    ]
    xyz_rand = [[float(x) for x in b.rng.uniform(-7e6, 7e6, 3)] for _ in range(N_RAND)]
    for tag, xyzs in [("edge", xyz_edges), ("rand", xyz_rand)]:
        for i, xyz in enumerate(xyzs):
            n = (i % 3) + 1
            ii = b.add_i64s(n)
            fi = b.add_f64s(*xyz)
            el, ph, ht = erfa.gc2gd(n, xyz)
            b.add_f64_case(
                g, f"gc2gd/{tag}/{i}", "gc2gd", [float(el), float(ph), float(ht)], fi=fi, ii=ii
            )
            a, f = (6378137.0, 0.0) if (tag == "edge" and i == 0) else (
                (6378137.0, 0.5) if (tag == "edge" and i == 1) else (6378137.0, 1.0 / 298.257223563)
            )
            fi_e = b.add_f64s(a, f, *xyz)
            el2, ph2, ht2 = erfa.gc2gde(a, f, xyz)
            b.add_f64_case(
                g,
                f"gc2gde/{tag}/{i}",
                "gc2gde",
                [float(el2), float(ph2), float(ht2)],
                fi=fi_e,
            )

    gd_edges = [
        (0.0, 0.0, 0.0),
        (0.0, math.pi / 2, 0.0),
        (math.pi, -math.pi / 2, 0.0),
        (-math.pi, 0.5, -500.0),
        (1.2, -0.4, -6350000.0),
        (2.3, 0.8, 1e6),
    ]
    gd_rand = [
        (
            float(b.rng.uniform(-math.pi, math.pi)),
            float(b.rng.uniform(-math.pi / 2, math.pi / 2)),
            float(b.rng.uniform(-1000.0, 50000.0)),
        )
        for _ in range(N_RAND)
    ]
    for tag, pts in [("edge", gd_edges), ("rand", gd_rand)]:
        for i, (el, ph, ht) in enumerate(pts):
            n = (i % 3) + 1
            ii = b.add_i64s(n)
            fi = b.add_f64s(el, ph, ht)
            b.add_f64_case(
                g, f"gd2gc/{tag}/{i}", "gd2gc", flatten_vec3(erfa.gd2gc(n, el, ph, ht)), fi=fi, ii=ii
            )
            a, f = (6378137.0, 0.0) if (tag == "edge" and i == 0) else (6378137.0, 1.0 / 298.257223563)
            fi_e = b.add_f64s(a, f, el, ph, ht)
            b.add_f64_case(
                g,
                f"gd2gce/{tag}/{i}",
                "gd2gce",
                flatten_vec3(erfa.gd2gce(a, f, el, ph, ht)),
                fi=fi_e,
            )


def build_statuses(b: Builder) -> None:
    """Generates negative error cases (`ErfaError`) and silent positive warning cases."""
    g = "statuses"

    def err_msg(fn: Any, *args: Any, use_cal2jd_arr: bool = False) -> str:
        try:
            if use_cal2jd_arr:
                fn(*(np.array([a], dtype=np.int32) for a in args))
            else:
                fn(*args)
        except erfa.ErfaError as exc:
            return str(exc)
        raise AssertionError(f"{fn.__name__}{args} did not raise ErfaError")

    # 1. cal2jd errors (-1, -2)
    for label, args in [
        ("bad_year", (-4800, 1, 1)),
        ("both_yr_mo", (-4800, 13, 0)),
        ("bad_month_0", (2003, 0, 1)),
        ("bad_month_13", (2003, 13, 1)),
        ("mo_over_day", (2003, 13, 0)),
    ]:
        ii = b.add_i64s(*args)
        b.add_case(
            g,
            f"cal2jd/err/{label}",
            "cal2jd",
            "erfa_error",
            {"message": err_msg(erfa.cal2jd, *args, use_cal2jd_arr=True)},
            ii=ii,
        )

    # 2. jd2cal errors (-1)
    for label, (d1, d2) in [
        ("too_early", (-1e10, 0.0)),
        ("below_bound", (-68570.0, 0.0)),
        ("above_bound", (1e9 + 1.0, 0.0)),
        ("too_late", (1e10, 0.0)),
    ]:
        fi = b.add_f64s(d1, d2)
        b.add_case(
            g,
            f"jd2cal/err/{label}",
            "jd2cal",
            "erfa_error",
            {"message": err_msg(erfa.jd2cal, d1, d2)},
            fi=fi,
        )

    # 3. dat errors (-1, -2, -3, -4)
    for label, (iy, im, id_, fd) in [
        ("bad_year", (-4800, 1, 1, 0.0)),
        ("bad_month_0", (2003, 0, 1, 0.0)),
        ("bad_month_13", (2003, 13, 1, 0.0)),
        ("bad_day_feb29", (2003, 2, 29, 0.0)),
        ("bad_day_apr31", (2003, 4, 31, 0.0)),
        ("bad_day_0", (2003, 1, 0, 0.0)),
        ("bad_frac_neg", (2003, 6, 1, -0.001)),
        ("bad_frac_gt1", (2003, 6, 1, 1.5)),
        ("frac_over_bad_date", (2003, 13, 0, 1.5)),
    ]:
        ii = b.add_i64s(iy, im, id_)
        fi = b.add_f64s(fd)
        b.add_case(
            g,
            f"dat/err/{label}",
            "dat",
            "erfa_error",
            {"message": err_msg(erfa.dat, iy, im, id_, fd)},
            fi=fi,
            ii=ii,
        )

    # 4. d2dtf errors (-1)
    for label, (scale, ndp, d1, d2) in [
        ("too_early", ("UTC", 3, -1e10, 0.0)),
        ("too_late", ("TT", 3, 2e9, 0.0)),
        ("utc_1e9_roll", ("UTC", 3, 1e9, 0.0)),
    ]:
        ii = b.add_i64s(ndp)
        fi = b.add_f64s(d1, d2)
        b.add_case(
            g,
            f"d2dtf/err/{label}",
            "d2dtf",
            "erfa_error",
            {"message": err_msg(erfa.d2dtf, scale, ndp, d1, d2)},
            fi=fi,
            ii=ii,
            strs=[scale],
        )

    # 5. dtf2d errors (-1, -2, -3, -4, -5, -6)
    for label, (scale, iy, im, id_, ihr, imn, sec) in [
        ("bad_year", ("UTC", -4800, 1, 1, 0, 0, 0.0)),
        ("bad_month", ("UTC", 2003, 13, 1, 0, 0, 0.0)),
        ("bad_day", ("UTC", 2003, 2, 29, 0, 0, 0.0)),
        ("day_over_hms", ("UTC", 2003, 2, 29, 25, 65, -1.0)),
        ("bad_hour_neg", ("UTC", 1994, 6, 30, -1, 0, 0.0)),
        ("bad_hour_24", ("UTC", 1994, 6, 30, 24, 0, 0.0)),
        ("bad_min_neg", ("UTC", 1994, 6, 30, 23, -1, 0.0)),
        ("bad_min_60", ("UTC", 1994, 6, 30, 23, 60, 0.0)),
        ("bad_sec_neg", ("UTC", 1994, 6, 30, 23, 59, -0.001)),
    ]:
        ii = b.add_i64s(iy, im, id_, ihr, imn)
        fi = b.add_f64s(sec)
        b.add_case(
            g,
            f"dtf2d/err/{label}",
            "dtf2d",
            "erfa_error",
            {"message": err_msg(erfa.dtf2d, scale, iy, im, id_, ihr, imn, sec)},
            fi=fi,
            ii=ii,
            strs=[scale],
        )

    # 6. utctai, taiutc, utcut1, ut1utc, apco13 errors (-1)
    for op in ("utctai", "taiutc"):
        fn = getattr(erfa, op)
        for label, (d1, d2) in [("early", (-1e10, 0.0)), ("late", (2e9, 0.0))]:
            fi = b.add_f64s(d1, d2)
            b.add_case(
                g,
                f"{op}/err/{label}",
                op,
                "erfa_error",
                {"message": err_msg(fn, d1, d2)},
                fi=fi,
            )
    for op in ("utcut1", "ut1utc"):
        fn = getattr(erfa, op)
        for label, (d1, d2, dut1) in [("early", (-1e10, 0.0, 0.0)), ("late", (2e9, 0.0, 0.1))]:
            fi = b.add_f64s(d1, d2, dut1)
            b.add_case(
                g,
                f"{op}/err/{label}",
                op,
                "erfa_error",
                {"message": err_msg(fn, d1, d2, dut1)},
                fi=fi,
            )
    for label, u1 in [("early", -1e10), ("late", 2e9)]:
        args = (u1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1000.0, 15.0, 0.5, 0.55)
        fi = b.add_f64s(*args)
        b.add_case(
            g,
            f"apco13/err/{label}",
            "apco13",
            "erfa_error",
            {"message": err_msg(erfa.apco13, *args)},
            fi=fi,
        )

    # 7. pvstar errors (-1, -2)
    for label, pv_flat in [
        ("superlum", [1.0, 0.0, 0.0, 200.0, 0.0, 0.0]),
        ("neg_exact_c", [1.0, 0.0, 0.0, -erfa.DC, 0.0, 0.0]),
        ("just_over_c", [1.0, 0.0, 0.0, 1.0001 * erfa.DC, 0.0, 0.0]),
        ("null_both", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ("null_pos", [0.0, 0.0, 0.0, 1.0, 0.0, 0.0]),
    ]:
        fi = b.add_f64s(*pv_flat)
        b.add_case(
            g,
            f"pvstar/err/{label}",
            "pvstar",
            "erfa_error",
            {"message": err_msg(erfa.pvstar, make_pv(pv_flat))},
            fi=fi,
        )

    # 8. starpm and pmsafe system error (-1) via exact origin transit
    pv_orig = erfa.starpv(0.0, 0.0, 0.0, 0.0, 1.0, -100000.0)
    x0 = float(pv_orig["p"][0])
    vx0 = float(pv_orig["v"][0])
    dt_orig = -x0 / vx0 - x0 / erfa.DC
    orig_args = (0.0, 0.0, 0.0, 0.0, 1.0, -100000.0, 2451545.0, 0.0, 2451545.0, dt_orig)
    for op in ("starpm", "pmsafe"):
        fn = getattr(erfa, op)
        fi = b.add_f64s(*orig_args)
        b.add_case(
            g,
            f"{op}/err/origin",
            op,
            "erfa_error",
            {"message": err_msg(fn, *orig_args)},
            fi=fi,
        )

    # 9. Geodetic errors: eform (-1), gc2gd (-1), gc2gde (-1, -2), gd2gc (-1)
    for n in (0, 4, -1):
        ii = b.add_i64s(n)
        b.add_case(
            g,
            f"eform/err/{n}",
            "eform",
            "erfa_error",
            {"message": err_msg(erfa.eform, n)},
            ii=ii,
        )
        fi_gc = b.add_f64s(1e6, 2e6, 3e6)
        b.add_case(
            g,
            f"gc2gd/err/{n}",
            "gc2gd",
            "erfa_error",
            {"message": err_msg(erfa.gc2gd, n, [1e6, 2e6, 3e6])},
            fi=fi_gc,
            ii=ii,
        )
        fi_gd = b.add_f64s(0.0, 0.0, 0.0)
        b.add_case(
            g,
            f"gd2gc/err/{n}",
            "gd2gc",
            "erfa_error",
            {"message": err_msg(erfa.gd2gc, n, 0.0, 0.0, 0.0)},
            fi=fi_gd,
            ii=ii,
        )
    for label, a, f in [
        ("neg_f", 6378137.0, -0.01),
        ("one_f", 6378137.0, 1.0),
        ("ec2_zero", 6378137.0, 1.0 - 2.0**-52),
        ("gt1_f", 6378137.0, 1.5),
        ("zero_a", 0.0, 0.003),
        ("neg_a", -6378137.0, 0.003),
    ]:
        xyz = [1e6, 2e6, 3e6]
        fi = b.add_f64s(a, f, *xyz)
        b.add_case(
            g,
            f"gc2gde/err/{label}",
            "gc2gde",
            "erfa_error",
            {"message": err_msg(erfa.gc2gde, a, f, xyz)},
            fi=fi,
        )

    # ---- Positive status (warning in pyerfa -> silent return in Baryon) ----
    # cal2jd bad day (-3 remapped to +3)
    for label, (iy, im, id_) in [
        ("feb29_nonleap", (2003, 2, 29)),
        ("feb30_leap", (2000, 2, 30)),
        ("apr31", (2003, 4, 31)),
        ("day0", (2003, 1, 0)),
        ("neg_100_feb29", (-100, 2, 29)),
        ("neg_4799_feb29", (-4799, 2, 29)),
    ]:
        ii = b.add_i64s(iy, im, id_)
        d0, d1 = erfa.cal2jd(
            np.array([iy], dtype=np.int32),
            np.array([im], dtype=np.int32),
            np.array([id_], dtype=np.int32),
        )
        b.add_f64_case(
            g, f"cal2jd/warn/{label}", "cal2jd", [float(d0[0]), float(d1[0])], ii=ii
        )

    # dat dubious year (+1)
    for label, (iy, im, id_, fd) in [
        ("1950", (1950, 1, 1, 0.0)),
        ("1959", (1959, 12, 31, 0.5)),
        ("2029", (2029, 1, 1, 0.0)),
        ("2040", (2040, 6, 15, 0.5)),
    ]:
        ii = b.add_i64s(iy, im, id_)
        fi = b.add_f64s(fd)
        b.add_f64_case(
            g, f"dat/warn/{label}", "dat", [float(erfa.dat(iy, im, id_, fd))], fi=fi, ii=ii
        )

    # d2dtf dubious year (+1)
    for label, (scale, ndp, d1, d2) in [
        ("utc_1950", ("UTC", 3, 2400000.5, 33282.0)),
        ("utc_2040", ("UTC", 3, 2400000.5, 66154.0)),
        ("tt_1950", ("TT", 3, 2400000.5, 33282.0)),
    ]:
        ii = b.add_i64s(ndp)
        fi = b.add_f64s(d1, d2)
        iy, im, id_, hmsf = erfa.d2dtf(scale, ndp, d1, d2)
        b.add_case(
            g,
            f"d2dtf/warn/{label}",
            "d2dtf",
            "d2dtf",
            {
                "ints": [
                    int(iy),
                    int(im),
                    int(id_),
                    int(hmsf["h"]),
                    int(hmsf["m"]),
                    int(hmsf["s"]),
                    int(hmsf["f"]),
                ]
            },
            fi=fi,
            ii=ii,
            strs=[scale],
        )

    # dtf2d warnings (+1 dubious year, +2 after end of day, +3 both)
    for label, (scale, iy, im, id_, ihr, imn, sec) in [
        ("dubious_1950", ("UTC", 1950, 6, 15, 12, 0, 0.0)),
        ("dubious_2040", ("UTC", 2040, 6, 15, 12, 0, 0.0)),
        ("after_end_nonleap", ("UTC", 2017, 1, 2, 23, 59, 60.5)),
        ("tt_sec60_after_end", ("TT", 1994, 6, 30, 23, 59, 60.0)),
        ("after_end_leap", ("UTC", 2016, 12, 31, 23, 59, 61.5)),
        ("both_2040", ("UTC", 2040, 1, 1, 23, 59, 60.5)),
    ]:
        ii = b.add_i64s(iy, im, id_, ihr, imn)
        fi = b.add_f64s(sec)
        d1, d2 = erfa.dtf2d(scale, iy, im, id_, ihr, imn, sec)
        b.add_f64_case(
            g, f"dtf2d/warn/{label}", "dtf2d", [float(d1), float(d2)], fi=fi, ii=ii, strs=[scale]
        )

    # utctai, taiutc, utcut1, ut1utc, apco13 dubious year (+1)
    for label, (d1, d2) in [("1950", (2400000.5, 33282.0)), ("2040", (2400000.5, 66154.0))]:
        for op in ("utctai", "taiutc"):
            fn = getattr(erfa, op)
            fi = b.add_f64s(d1, d2)
            r1, r2 = fn(d1, d2)
            b.add_f64_case(g, f"{op}/warn/{label}", op, [float(r1), float(r2)], fi=fi)
        for op in ("utcut1", "ut1utc"):
            fn = getattr(erfa, op)
            fi = b.add_f64s(d1, d2, 0.1)
            r1, r2 = fn(d1, d2, 0.1)
            b.add_f64_case(g, f"{op}/warn/{label}", op, [float(r1), float(r2)], fi=fi)
        args = (d1, d2, 0.1, -2.7, 0.34, 3000.0, 0.0, 0.0, 700.0, 0.0, 0.5, 0.55)
        fi_co13 = b.add_f64s(*args)
        ast_co13, eo_co13 = erfa.apco13(*args)
        b.add_astrom_case(
            g,
            f"apco13/warn/{label}",
            "apco13",
            ast_co13,
            "full",
            extra_eo=float(eo_co13),
            fi=fi_co13,
        )

    # epv00 warning (+1 outside 1900-2100)
    for label, d1 in [("1800", 2378496.5), ("2500", 2634167.5)]:
        fi = b.add_f64s(d1, 0.0)
        pvh, pvb = erfa.epv00(d1, 0.0)
        b.add_f64_case(g, f"epv00/warn/{label}", "epv00", flatten_pv(pvh) + flatten_pv(pvb), fi=fi)

    # starpv, starpm, pmsafe warnings (+1, +2, +3)
    for label, args in [
        ("px_override", (0.1, 0.2, 0.0, 0.0, 1e-8, 0.0)),
        ("px_zero", (0.1, 0.2, 0.0, 0.0, 0.0, 0.0)),
        ("neg_px", (0.1, 0.2, 0.0, 0.0, -0.5, 0.0)),
        ("excessive_speed", (0.1, 0.2, 0.0, 0.0, 1e-6, 200000.0)),
        ("neg_excessive_speed", (0.1, 0.2, 0.0, 0.0, 1e-6, -200000.0)),
        ("both", (0.1, 0.2, 0.0, 0.0, 1e-8, 200000.0)),
    ]:
        fi_spv = b.add_f64s(*args)
        b.add_f64_case(
            g, f"starpv/warn/{label}", "starpv", flatten_pv(erfa.starpv(*args)), fi=fi_spv
        )
        pm_args = (*args, 2451545.0, 0.0, 2451545.0, 365.25)
        fi_pm = b.add_f64s(*pm_args)
        b.add_f64_case(
            g,
            f"starpm/warn/{label}",
            "starpm",
            [float(x) for x in erfa.starpm(*pm_args)],
            fi=fi_pm,
        )
        b.add_f64_case(
            g,
            f"pmsafe/warn/{label}",
            "pmsafe",
            [float(x) for x in erfa.pmsafe(*pm_args)],
            fi=fi_pm,
        )


def build_constants() -> list[dict[str, Any]]:
    """Records exact reference values for all 30 ERFA constants."""
    consts: list[dict[str, Any]] = []
    for name in FLOAT_CONSTANTS:
        val = float(getattr(erfa, name))
        consts.append({"name": name, "kind": "f64", "hex": pack_f64s(val)})
    for name in INT_CONSTANTS:
        val = int(getattr(erfa, name))
        consts.append({"name": name, "kind": "i64", "value": val})
    return consts


def main() -> None:
    """Generates `tranche1_inputs.bin`, `tranche1_ints.bin`, and `tranche1.json`."""
    warnings.simplefilter("ignore")
    out_dir = pathlib.Path(__file__).resolve().parent
    b = Builder()
    build_vectors(b)
    build_time(b)
    build_models(b)
    build_astrometry(b)
    build_stars_geo(b)
    build_statuses(b)

    inputs_path = out_dir / "tranche1_inputs.bin"
    ints_path = out_dir / "tranche1_ints.bin"
    manifest_path = out_dir / "tranche1.json"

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
        "constants": build_constants(),
        "groups": b.groups,
    }
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(
        f"Generated {manifest['metadata']['total_cases']} cases "
        f"({len(b.f64s)} f64s, {len(b.i64s)} i64s) with pyerfa {erfa.__version__}."
    )


if __name__ == "__main__":
    main()
