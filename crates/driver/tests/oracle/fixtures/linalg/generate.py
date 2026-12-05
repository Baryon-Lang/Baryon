"""Deterministic fixture generator for the `linalg` oracle differential suite.

Run with:
    PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 --with scipy==1.18.1 \
        --with mpmath==1.4.1 python3 generate.py
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import mpmath as mp
import numpy as np
import scipy.linalg as sl

HERE = Path(__file__).resolve().parent
INPUTS_BIN = HERE / "linalg_inputs.bin"
SOLVE_LU_JSON = HERE / "solve_lu.json"
DECOMP_JSON = HERE / "decompositions.json"

mp.mp.dps = 50


class BinaryPool:
    """Packs little-endian IEEE-754 array payloads into `linalg_inputs.bin`."""

    def __init__(self) -> None:
        self.buf = bytearray()
        self.records: dict[str, dict[str, Any]] = {}

    def add(self, name: str, arr: np.ndarray, dtype_tag: str) -> str:
        """Records `arr` under unique `name` and returns `name`."""
        if name in self.records:
            raise ValueError(f"duplicate input array `{name}`")
        le_map = {"f64": "<f8", "f32": "<f4", "c128": "<c16"}
        raw = np.ascontiguousarray(arr.astype(le_map[dtype_tag], copy=False)).tobytes()
        # Pad to 16-byte alignment so offsets stay clean and deterministic.
        while len(self.buf) % 16 != 0:
            self.buf.append(0)
        offset = len(self.buf)
        self.buf.extend(raw)
        self.records[name] = {
            "offset": offset,
            "byte_len": len(raw),
            "shape": [int(d) for d in arr.shape],
            "dtype": dtype_tag,
            "hex": raw.hex(),
        }
        return name


def to_hex(arr: np.ndarray, dtype_tag: str) -> str:
    """Returns exact little-endian IEEE-754 hex bytes for `arr`."""
    le_map = {"f64": "<f8", "f32": "<f4", "c128": "<c16", "c64": "<c8", "i64": "<i8"}
    return np.ascontiguousarray(arr.astype(le_map[dtype_tag], copy=False)).tobytes().hex()


def scalar_hex(val: Any, dtype_tag: str) -> str:
    """Returns little-endian IEEE-754 hex bytes for a scalar."""
    le_map = {"f64": "<f8", "f32": "<f4", "c128": "<c16"}
    return np.array([val], dtype=le_map[dtype_tag]).tobytes().hex()


def hilbert(n: int, dtype: Any = np.float64) -> np.ndarray:
    """Returns the n x n Hilbert matrix."""
    i = np.arange(1, n + 1, dtype=np.float64)[:, None]
    j = np.arange(0, n, dtype=np.float64)[None, :]
    return (1.0 / (i + j)).astype(dtype)


def vandermonde(xs: np.ndarray, dtype: Any = np.float64) -> np.ndarray:
    """Returns increasing-power Vandermonde matrix `xs[:, None] ** k`."""
    n = len(xs)
    cols = [xs**k for k in range(n)]
    return np.column_stack(cols).astype(dtype)


def permutation_matrix(perm: list[int], dtype: Any = np.float64) -> np.ndarray:
    """Builds permutation matrix `P` with `P[i, perm[i]] = 1`."""
    n = len(perm)
    p = np.zeros((n, n), dtype=dtype)
    for i, j in enumerate(perm):
        p[i, j] = 1.0
    return p


def wilkinson_tridiag(m: int) -> np.ndarray:
    """Builds the symmetric Wilkinson tridiagonal matrix `W_{2m+1}+`."""
    n = 2 * m + 1
    diag = np.abs(np.arange(-m, m + 1, dtype=np.float64))
    off = np.ones(n - 1, dtype=np.float64)
    return np.diag(diag) + np.diag(off, 1) + np.diag(off, -1)


def wilkinson_companion(n: int) -> np.ndarray:
    """Builds companion matrix of `(x - 1)(x - 2)...(x - n)`."""
    coeffs = np.poly(np.arange(1.0, n + 1.0))  # monic descending
    mat = np.zeros((n, n), dtype=np.float64)
    mat[0, :] = -coeffs[1:]
    for i in range(1, n):
        mat[i, i - 1] = 1.0
    return mat


def cond_num(a: np.ndarray) -> float:
    """Returns finite condition number in float64 (or 1.0 for empty/zero/singular)."""
    if a.size == 0:
        return 1.0
    arr = a.astype(np.complex128 if np.iscomplexobj(a) else np.float64)
    scale = float(np.max(np.abs(arr)))
    if scale == 0.0 or not np.isfinite(scale):
        return 1.0
    c = float(np.linalg.cond(arr / scale))
    if not np.isfinite(c):
        return 1e300
    return c


def fnorm(a: np.ndarray) -> float:
    """Returns scaled Frobenius norm in float64 without squaring overflow."""
    if a.size == 0:
        return 0.0
    arr = a.astype(np.complex128 if np.iscomplexobj(a) else np.float64)
    scale = float(np.max(np.abs(arr)))
    if scale == 0.0:
        return 0.0
    if not np.isfinite(scale):
        return 1e300
    return scale * float(np.linalg.norm(arr / scale))


def build_solve_lu(pool: BinaryPool) -> dict[str, Any]:
    """Generates `solve`, `lu_factor`, `lu_solve`, `det`, `inv`, `cholesky` fixtures."""
    rng = np.random.default_rng(31006_01)
    solve_cases: list[dict[str, Any]] = []
    lu_cases: list[dict[str, Any]] = []
    det_cases: list[dict[str, Any]] = []
    inv_cases: list[dict[str, Any]] = []
    chol_cases: list[dict[str, Any]] = []

    def add_solve(cid: str, dt: str, a: np.ndarray, b: np.ndarray, mp_x: np.ndarray | None = None) -> None:
        a_id = pool.add(f"solve_{cid}_a", a, dt)
        b_id = pool.add(f"solve_{cid}_b", b, dt)
        x = np.linalg.solve(a, b)
        entry: dict[str, Any] = {
            "id": cid,
            "dtype": dt,
            "a": a_id,
            "b": b_id,
            "b_rank": b.ndim,
            "expected_hex": to_hex(x, dt),
            "expected_shape": [int(d) for d in x.shape],
            "cond": cond_num(a),
            "norm_a": fnorm(a),
            "norm_b": fnorm(b),
        }
        if mp_x is not None:
            entry["mpmath_hex"] = to_hex(mp_x, dt)
        solve_cases.append(entry)

    # --- solve f64 ---
    pivot4 = np.array(
        [[0.0, 2.0, 1.0, -1.0], [3.0, -1.0, 0.5, 2.0], [1.0, 1.0, 1.0, 1.0], [-2.0, 4.0, 0.0, 3.0]],
        dtype=np.float64,
    )
    add_solve("f64_pivot_1d", "f64", pivot4, np.array([1.0, -2.0, 0.5, 4.0]))
    add_solve("f64_pivot_multi3", "f64", pivot4, rng.uniform(-2.0, 2.0, (4, 3)))
    add_solve("f64_pivot_multi1", "f64", pivot4, rng.uniform(-2.0, 2.0, (4, 1)))
    add_solve("f64_1x1", "f64", np.array([[4.0]]), np.array([2.5]))
    add_solve("f64_1x1_2d", "f64", np.array([[-2.5]]), np.array([[5.0, -7.5, 1.25]]))
    add_solve("f64_0x0_1d", "f64", np.zeros((0, 0)), np.zeros((0,)))
    add_solve("f64_0x0_2d", "f64", np.zeros((0, 0)), np.zeros((0, 3)))
    add_solve("f64_3x3_rhs0", "f64", np.eye(3), np.zeros((3, 0)))

    perm5 = permutation_matrix([2, 4, 0, 3, 1])
    add_solve("f64_perm5_2d", "f64", perm5, rng.normal(size=(5, 4)))

    q_raw, _ = np.linalg.qr(rng.normal(size=(6, 6)))
    add_solve("f64_orth6_2d", "f64", q_raw, rng.normal(size=(6, 5)))
    add_solve("f64_dense8_multi5", "f64", rng.uniform(-1.0, 1.0, (8, 8)), rng.uniform(-1.0, 1.0, (8, 5)))

    # Ill-conditioned Hilbert and Vandermonde with mpmath ground truth
    h8 = hilbert(8, np.float64)
    b_h8 = np.array([1.0 / ((k + 1) ** 2) for k in range(8)], dtype=np.float64)
    mp_h8 = mp.hilbert(8)
    mp_b8 = mp.matrix([mp.mpf(1) / ((i + 1) ** 2) for i in range(8)])
    mp_x8 = np.array([float(v) for v in mp.lu_solve(mp_h8, mp_b8)], dtype=np.float64)
    add_solve("f64_hilbert8_1d", "f64", h8, b_h8, mp_x=mp_x8)

    h10 = hilbert(10, np.float64)
    b_h10 = np.array([((-1.0) ** k) / (k + 1.0) for k in range(10)], dtype=np.float64)
    mp_h10 = mp.hilbert(10)
    mp_b10 = mp.matrix([mp.mpf((-1) ** i) / (i + 1) for i in range(10)])
    mp_x10 = np.array([float(v) for v in mp.lu_solve(mp_h10, mp_b10)], dtype=np.float64)
    add_solve("f64_hilbert10_1d", "f64", h10, b_h10, mp_x=mp_x10)

    v6 = vandermonde(np.linspace(0.1, 1.0, 6))
    add_solve("f64_vandermonde6_2d", "f64", v6, rng.normal(size=(6, 2)))

    scaled3 = np.diag([1e8, 1.0, 1e-8]) @ rng.uniform(0.5, 1.5, (3, 3))
    add_solve("f64_scaled3_1d", "f64", scaled3, np.array([1e8, 2.0, 3e-8]))

    # --- solve f32 ---
    a32 = rng.uniform(-1.0, 1.0, (5, 5)).astype(np.float32)
    add_solve("f32_dense5_1d", "f32", a32, rng.uniform(-1.0, 1.0, (5,)).astype(np.float32))
    add_solve("f32_dense5_2d", "f32", a32, rng.uniform(-1.0, 1.0, (5, 3)).astype(np.float32))
    add_solve("f32_1x1", "f32", np.array([[3.5]], dtype=np.float32), np.array([-7.0], dtype=np.float32))
    add_solve("f32_0x0", "f32", np.zeros((0, 0), dtype=np.float32), np.zeros((0,), dtype=np.float32))
    add_solve("f32_hilbert4", "f32", hilbert(4, np.float32), np.ones((4, 2), dtype=np.float32))

    # --- solve complex128 ---
    # Pivot choice test: |0.6|+|0.6|=1.2 > |1.0|+|0|=1.0 even though |0.6+0.6j|=0.8485 < 1.0
    cpiv = np.array(
        [[1.0 + 0.0j, 2.0 - 1.0j, 0.5 + 0.5j], [0.6 + 0.6j, -1.5 + 2.0j, 1.0 - 0.5j], [0.2 - 0.1j, 0.4 + 0.8j, 3.0 + 1.0j]],
        dtype=np.complex128,
    )
    cb1 = np.array([1.0 + 2.0j, -0.5 + 1.5j, 3.0 - 1.0j], dtype=np.complex128)
    cb2 = (rng.uniform(-1.0, 1.0, (3, 3)) + 1j * rng.uniform(-1.0, 1.0, (3, 3))).astype(np.complex128)
    add_solve("c128_pivot_taxicab_1d", "c128", cpiv, cb1)
    add_solve("c128_pivot_taxicab_2d", "c128", cpiv, cb2)

    c6 = (rng.uniform(-1.0, 1.0, (6, 6)) + 1j * rng.uniform(-1.0, 1.0, (6, 6))).astype(np.complex128)
    cb6 = (rng.uniform(-1.0, 1.0, (6, 4)) + 1j * rng.uniform(-1.0, 1.0, (6, 4))).astype(np.complex128)
    add_solve("c128_dense6_multi4", "c128", c6, cb6)
    add_solve("c128_1x1", "c128", np.array([[3.0 - 4.0j]]), np.array([1.0 + 2.0j]))
    add_solve("c128_0x0_1d", "c128", np.zeros((0, 0), dtype=np.complex128), np.zeros((0,), dtype=np.complex128))
    add_solve("c128_0x0_2d", "c128", np.zeros((0, 0), dtype=np.complex128), np.zeros((0, 2), dtype=np.complex128))
    add_solve("c128_hilbert5", "c128", hilbert(5) * (1.0 + 0.5j), np.ones(5, dtype=np.complex128) * (1.0 - 0.25j))

    # --- lu_factor & lu_solve ---
    def add_lu(cid: str, dt: str, a: np.ndarray, b1: np.ndarray, b2: np.ndarray) -> None:
        a_id = pool.add(f"lu_{cid}_a", a, dt)
        b1_id = pool.add(f"lu_{cid}_b1", b1, dt)
        b2_id = pool.add(f"lu_{cid}_b2", b2, dt)
        lu, piv = sl.lu_factor(a)
        x1 = sl.lu_solve((lu, piv), b1)
        x2 = sl.lu_solve((lu, piv), b2)
        lu_cases.append(
            {
                "id": cid,
                "dtype": dt,
                "a": a_id,
                "b1": b1_id,
                "b2": b2_id,
                "lu_hex": to_hex(lu, dt),
                "piv_hex": to_hex(piv.astype(np.int64), "i64"),
                "x1_hex": to_hex(x1, dt),
                "x2_hex": to_hex(x2, dt),
                "n": int(a.shape[0]),
                "rhs_cols": int(b2.shape[1]),
                "cond": cond_num(a),
                "norm_a": fnorm(a),
            }
        )

    add_lu("f64_pivot4", "f64", pivot4, np.array([1.0, 2.0, 3.0, 4.0]), rng.uniform(-1.0, 1.0, (4, 3)))
    add_lu("f64_dense7", "f64", rng.uniform(-1.0, 1.0, (7, 7)), rng.normal(size=7), rng.normal(size=(7, 4)))
    add_lu("f64_1x1", "f64", np.array([[6.25]]), np.array([-2.5]), np.array([[1.0, -3.0]]))
    add_lu("f64_0x0", "f64", np.zeros((0, 0)), np.zeros((0,)), np.zeros((0, 2)))
    add_lu("f64_hilbert6", "f64", hilbert(6), np.ones(6), rng.uniform(0.0, 1.0, (6, 2)))
    add_lu("f32_dense5", "f32", a32, rng.normal(size=5).astype(np.float32), rng.normal(size=(5, 2)).astype(np.float32))
    add_lu("f32_0x0", "f32", np.zeros((0, 0), dtype=np.float32), np.zeros((0,), dtype=np.float32), np.zeros((0, 2), dtype=np.float32))
    add_lu("c128_taxicab", "c128", cpiv, cb1, cb2)
    add_lu("c128_dense5", "c128", c6[:5, :5], cb6[:5, 0], cb6[:5, :3])
    add_lu("c128_0x0", "c128", np.zeros((0, 0), dtype=np.complex128), np.zeros((0,), dtype=np.complex128), np.zeros((0, 2), dtype=np.complex128))

    # --- det ---
    def add_det(cid: str, dt: str, a: np.ndarray, mp_val: Any = None) -> None:
        a_id = pool.add(f"det_{cid}_a", a, dt)
        val = np.linalg.det(a)
        entry = {
            "id": cid,
            "dtype": dt,
            "a": a_id,
            "expected_hex": scalar_hex(val, dt),
            "cond": cond_num(a),
            "norm_a": fnorm(a),
        }
        if mp_val is not None:
            entry["mpmath_hex"] = scalar_hex(mp_val, dt)
        det_cases.append(entry)

    add_det("f64_0x0", "f64", np.zeros((0, 0)))
    add_det("f64_1x1_neg", "f64", np.array([[-7.25]]))
    add_det("f64_singular_zero", "f64", np.zeros((3, 3)))
    add_det("f64_singular_rank2", "f64", np.outer([1.0, 2.0, 3.0, 4.0], [1.0, -1.0, 2.0, -2.0]))
    add_det("f64_perm_odd", "f64", permutation_matrix([1, 0, 2, 3]))
    add_det("f64_perm_4cycle", "f64", permutation_matrix([1, 2, 3, 0]))
    add_det("f64_perm_3cycle", "f64", permutation_matrix([1, 2, 0, 3]))
    # Reflection (det = -1) and rotation (det = +1)
    v_ref = np.array([1.0, -2.0, 2.0, 0.0])
    v_ref = v_ref / np.linalg.norm(v_ref)
    add_det("f64_householder_refl", "f64", np.eye(4) - 2.0 * np.outer(v_ref, v_ref))
    add_det("f64_orth6", "f64", q_raw)
    add_det("f64_dense6", "f64", rng.uniform(-1.0, 1.0, (6, 6)))

    mp_h6 = mp.hilbert(6)
    add_det("f64_hilbert6", "f64", hilbert(6), mp_val=float(mp.det(mp_h6)))
    add_det("f64_near_overflow_valid", "f64", np.diag([1e150, -1e150]))
    add_det("f64_near_underflow_valid", "f64", np.diag([1e-150, 1e-150]))
    add_det("f64_pure_overflow", "f64", np.diag([1e200, 1e200]))
    add_det("f64_pure_underflow", "f64", np.diag([1e-200, 1e-200]))
    # Overflow/underflow balancing (slogdet handles, sequential product fails!)
    add_det("f64_balanced_overflow", "f64", np.diag([1e200, 1e200, 1e-200, 1e-200]))
    add_det("f64_balanced_underflow", "f64", np.diag([1e-200, 1e-200, 1e200, 1e200]))

    add_det("f32_0x0", "f32", np.zeros((0, 0), dtype=np.float32))
    add_det("f32_dense5", "f32", a32)
    add_det("f32_perm_odd", "f32", permutation_matrix([1, 0, 2], dtype=np.float32))
    add_det("f32_balanced_overflow", "f32", np.diag(np.array([1e25, 1e25, 1e-25, 1e-25], dtype=np.float32)))
    add_det("f32_balanced_underflow", "f32", np.diag(np.array([1e-25, 1e-25, 1e25, 1e25], dtype=np.float32)))

    add_det("c128_0x0", "c128", np.zeros((0, 0), dtype=np.complex128))
    add_det("c128_1x1", "c128", np.array([[3.5 - 2.25j]]))
    add_det("c128_singular", "c128", np.array([[1 + 1j, 2 + 2j], [2 + 2j, 4 + 4j]]))
    add_det("c128_dense6", "c128", c6)
    add_det("c128_scaled_perm", "c128", permutation_matrix([1, 0, 2]).astype(np.complex128) * np.diag([1j, 2.0, -0.5j]))
    add_det("c128_balanced_overflow", "c128", np.diag(np.array([1e200 + 0j, 1e200 + 0j, 1e-200 + 0j, 1e-200 + 0j])))
    add_det("c128_balanced_underflow", "c128", np.diag(np.array([1e-200 + 0j, 1e-200 + 0j, 1e200 + 0j, 1e200 + 0j])))

    # --- inv ---
    def add_inv(cid: str, dt: str, a: np.ndarray) -> None:
        a_id = pool.add(f"inv_{cid}_a", a, dt)
        inv_a = np.linalg.inv(a)
        inv_cases.append(
            {
                "id": cid,
                "dtype": dt,
                "a": a_id,
                "expected_hex": to_hex(inv_a, dt),
                "cond": cond_num(a),
                "norm_a": fnorm(a),
                "norm_inv": fnorm(inv_a),
            }
        )

    add_inv("f64_0x0", "f64", np.zeros((0, 0)))
    add_inv("f64_1x1", "f64", np.array([[4.0]]))
    add_inv("f64_pivot4", "f64", pivot4)
    add_inv("f64_perm5", "f64", perm5)
    add_inv("f64_orth6", "f64", q_raw)
    add_inv("f64_dense6", "f64", rng.uniform(-1.0, 1.0, (6, 6)))
    add_inv("f64_hilbert5", "f64", hilbert(5))
    add_inv("f64_vandermonde5", "f64", vandermonde(np.linspace(0.2, 1.0, 5)))
    add_inv("f32_0x0", "f32", np.zeros((0, 0), dtype=np.float32))
    add_inv("f32_dense5", "f32", a32)
    add_inv("f32_hilbert4", "f32", hilbert(4, np.float32))
    add_inv("c128_0x0", "c128", np.zeros((0, 0), dtype=np.complex128))
    add_inv("c128_1x1", "c128", np.array([[3.0 + 4.0j]]))
    add_inv("c128_taxicab", "c128", cpiv)
    add_inv("c128_dense6", "c128", c6)

    # --- cholesky ---
    def add_chol(cid: str, dt: str, a: np.ndarray) -> None:
        a_id = pool.add(f"chol_{cid}_a", a, dt)
        l_mat = np.linalg.cholesky(a)
        chol_cases.append(
            {
                "id": cid,
                "dtype": dt,
                "a": a_id,
                "expected_hex": to_hex(l_mat, dt),
                "cond": cond_num(a),
                "norm_a": fnorm(a),
            }
        )

    m5 = rng.uniform(-1.0, 1.0, (5, 5))
    spd5 = m5.T @ m5 + 0.5 * np.eye(5)
    add_chol("f64_0x0", "f64", np.zeros((0, 0)))
    add_chol("f64_1x1", "f64", np.array([[9.0]]))
    add_chol("f64_spd5", "f64", spd5)
    # Upper triangle polluted (must read lower triangle only!)
    spd_dirty = spd5.copy()
    for i in range(5):
        for j in range(i + 1, 5):
            spd_dirty[i, j] = -999.0 * (i + j + 1)
    add_chol("f64_lower_only", "f64", spd_dirty)
    add_chol("f64_hilbert5", "f64", hilbert(5))
    add_chol("f64_graded_spd", "f64", q_raw[:3, :3] @ np.diag([1e8, 1.0, 1e-4]) @ q_raw[:3, :3].T + 1e-8 * np.eye(3))

    m4_32 = rng.uniform(-1.0, 1.0, (4, 4)).astype(np.float32)
    spd4_32 = (m4_32.T @ m4_32 + np.float32(0.5) * np.eye(4, dtype=np.float32)).astype(np.float32)
    add_chol("f32_0x0", "f32", np.zeros((0, 0), dtype=np.float32))
    add_chol("f32_spd4", "f32", spd4_32)
    add_chol("f32_hilbert4", "f32", hilbert(4, np.float32))

    cb_gen = (rng.uniform(-1.0, 1.0, (4, 4)) + 1j * rng.uniform(-1.0, 1.0, (4, 4))).astype(np.complex128)
    hpd4 = cb_gen @ cb_gen.conj().T + 2.0 * np.eye(4, dtype=np.complex128)
    add_chol("c128_0x0", "c128", np.zeros((0, 0), dtype=np.complex128))
    add_chol("c128_1x1_dirty_diag", "c128", np.array([[9.0 + 7.0j]]))
    add_chol("c128_hpd4", "c128", hpd4)
    hpd_dirty = hpd4.copy()
    for i in range(4):
        hpd_dirty[i, i] = complex(hpd_dirty[i, i].real, 12.34 * (i + 1))
        for j in range(i + 1, 4):
            hpd_dirty[i, j] = 88.0 - 77.0j
    add_chol("c128_lower_realdiag_only", "c128", hpd_dirty)

    return {
        "solve": solve_cases,
        "lu": lu_cases,
        "det": det_cases,
        "inv": inv_cases,
        "cholesky": chol_cases,
    }


def build_decompositions(pool: BinaryPool) -> dict[str, Any]:
    """Generates `qr`, `svd`, `eigh`, `eig` fixtures."""
    rng = np.random.default_rng(31006_02)
    qr_cases: list[dict[str, Any]] = []
    svd_cases: list[dict[str, Any]] = []
    eigh_cases: list[dict[str, Any]] = []
    eig_cases: list[dict[str, Any]] = []

    # --- qr ---
    def add_qr(cid: str, dt: str, a: np.ndarray) -> None:
        a_id = pool.add(f"qr_{cid}_a", a, dt)
        q, r = np.linalg.qr(a)
        qr_cases.append(
            {
                "id": cid,
                "dtype": dt,
                "a": a_id,
                "q_hex": to_hex(q, dt),
                "q_shape": [int(d) for d in q.shape],
                "r_hex": to_hex(r, dt),
                "r_shape": [int(d) for d in r.shape],
                "norm_a": fnorm(a),
                "cond": cond_num(a),
            }
        )

    add_qr("f64_square5", "f64", rng.uniform(-1.0, 1.0, (5, 5)))
    add_qr("f64_tall7x4", "f64", rng.uniform(-1.0, 1.0, (7, 4)))
    add_qr("f64_tall5x1", "f64", rng.uniform(-1.0, 1.0, (5, 1)))
    add_qr("f64_wide3x6", "f64", rng.uniform(-1.0, 1.0, (3, 6)))
    add_qr("f64_wide1x4", "f64", rng.uniform(-1.0, 1.0, (1, 4)))
    add_qr("f64_0x0", "f64", np.zeros((0, 0)))
    add_qr("f64_0x3", "f64", np.zeros((0, 3)))
    add_qr("f64_3x0", "f64", np.zeros((3, 0)))
    add_qr("f64_1x1_pos", "f64", np.array([[5.0]]))
    add_qr("f64_1x1_neg", "f64", np.array([[-5.0]]))
    add_qr("f64_upper3", "f64", np.triu(rng.uniform(-2.0, 2.0, (3, 3))))
    add_qr("f64_zero4x3", "f64", np.zeros((4, 3)))
    add_qr("f64_rank_def5x4", "f64", rng.normal(size=(5, 2)) @ rng.normal(size=(2, 4)))
    add_qr("f64_swap2", "f64", np.array([[0.0, 1.0], [1.0, 0.0]]))
    add_qr("f64_hilbert6", "f64", hilbert(6))
    add_qr("f64_scale_tiny", "f64", 1e-200 * np.array([[1.0, 2.0], [3.0, 4.0]]))
    add_qr("f64_scale_huge", "f64", 1e200 * np.array([[1.0, 2.0], [3.0, 4.0]]))

    add_qr("f32_tall6x3", "f32", rng.uniform(-1.0, 1.0, (6, 3)).astype(np.float32))
    add_qr("f32_wide2x5", "f32", rng.uniform(-1.0, 1.0, (2, 5)).astype(np.float32))
    add_qr("f32_0x3", "f32", np.zeros((0, 3), dtype=np.float32))
    add_qr("f32_scale_tiny", "f32", np.float32(1e-25) * np.array([[1.0, 2.0], [3.0, 4.0]], dtype=np.float32))
    add_qr("f32_scale_huge", "f32", np.float32(1e25) * np.array([[1.0, 2.0], [3.0, 4.0]], dtype=np.float32))

    c_tall = (rng.uniform(-1.0, 1.0, (5, 3)) + 1j * rng.uniform(-1.0, 1.0, (5, 3))).astype(np.complex128)
    c_wide = (rng.uniform(-1.0, 1.0, (3, 5)) + 1j * rng.uniform(-1.0, 1.0, (3, 5))).astype(np.complex128)
    add_qr("c128_square4", "c128", (rng.uniform(-1.0, 1.0, (4, 4)) + 1j * rng.uniform(-1.0, 1.0, (4, 4))).astype(np.complex128))
    add_qr("c128_tall5x3", "c128", c_tall)
    add_qr("c128_wide3x5", "c128", c_wide)
    add_qr("c128_1x1_imag", "c128", np.array([[0.0 + 2.0j]]))
    add_qr("c128_1x1_neg", "c128", np.array([[-5.0 + 0.0j]]))
    add_qr("c128_0x3", "c128", np.zeros((0, 3), dtype=np.complex128))
    add_qr("c128_scale_tiny", "c128", 1e-200 * np.array([[1.0 + 1.0j, 2.0], [3.0 - 1.0j, 4.0]]))
    add_qr("c128_scale_huge", "c128", 1e200 * np.array([[1.0 + 1.0j, 2.0], [3.0 - 1.0j, 4.0]]))

    # --- svd & svdvals ---
    def add_svd(cid: str, dt: str, a: np.ndarray, full: bool) -> None:
        a_id = pool.add(f"svd_{cid}_a", a, dt)
        u, s, vh = np.linalg.svd(a, full_matrices=full)
        svd_cases.append(
            {
                "id": cid,
                "dtype": dt,
                "a": a_id,
                "full_matrices": full,
                "u_shape": [int(d) for d in u.shape],
                "s_hex": to_hex(s, dt),
                "s_len": int(len(s)),
                "vh_shape": [int(d) for d in vh.shape],
                "norm_a": fnorm(a),
                "max_s": float(s[0]) if len(s) > 0 else 0.0,
            }
        )

    add_svd("f64_square5_full", "f64", rng.uniform(-1.0, 1.0, (5, 5)), True)
    add_svd("f64_tall7x4_full", "f64", rng.uniform(-1.0, 1.0, (7, 4)), True)
    add_svd("f64_tall7x4_red", "f64", rng.uniform(-1.0, 1.0, (7, 4)), False)
    add_svd("f64_wide3x6_full", "f64", rng.uniform(-1.0, 1.0, (3, 6)), True)
    add_svd("f64_wide3x6_red", "f64", rng.uniform(-1.0, 1.0, (3, 6)), False)
    add_svd("f64_tall5x1_full", "f64", rng.uniform(-1.0, 1.0, (5, 1)), True)
    add_svd("f64_wide1x4_full", "f64", rng.uniform(-1.0, 1.0, (1, 4)), True)
    add_svd("f64_1x1_neg", "f64", np.array([[-3.5]]), True)
    add_svd("f64_1x1_zero", "f64", np.array([[0.0]]), True)
    add_svd("f64_zero4x3_full", "f64", np.zeros((4, 3)), True)
    add_svd("f64_zero3x4_full", "f64", np.zeros((3, 4)), True)
    add_svd("f64_0x0_full", "f64", np.zeros((0, 0)), True)
    add_svd("f64_0x3_full", "f64", np.zeros((0, 3)), True)
    add_svd("f64_3x0_full", "f64", np.zeros((3, 0)), True)
    add_svd("f64_rank1_4x3", "f64", np.outer([1.0, 2.0, 3.0, 4.0], [2.0, 3.0, 4.0]), True)
    # Null vector (1,1,1,1,1)/sqrt(5) has max coordinate 0.4472 < 0.5 -> tests _completed!
    proj5 = np.eye(5) - 0.2 * np.ones((5, 5))
    add_svd("f64_null_ones5x5_full", "f64", proj5, True)
    add_svd("f64_null_ones5x4_full", "f64", proj5[:, :4], True)
    # Orthogonal (all singular values == 1.0) and repeated singular values
    q5, _ = np.linalg.qr(rng.normal(size=(5, 5)))
    q5b, _ = np.linalg.qr(rng.normal(size=(5, 5)))
    add_svd("f64_orth5", "f64", q5, True)
    add_svd("f64_repeated5", "f64", q5 @ np.diag([5.0, 5.0, 2.0, 2.0, 0.0]) @ q5b.T, True)
    graded3 = np.array([[10.0 ** (-4.0 * (i + j)) * (1.0 + i + j * j) for j in range(3)] for i in range(3)])
    add_svd("f64_graded3", "f64", graded3, False)
    add_svd("f64_hilbert8", "f64", hilbert(8), False)
    add_svd("f64_scale_huge", "f64", 1e155 * np.array([[1.0, 2.0], [3.0, 4.0]]), True)
    add_svd("f64_scale_tiny", "f64", 1e-160 * np.array([[1.0, 2.0], [3.0, 4.0]]), True)

    add_svd("f32_tall5x3_full", "f32", rng.uniform(-1.0, 1.0, (5, 3)).astype(np.float32), True)
    add_svd("f32_wide2x5_red", "f32", rng.uniform(-1.0, 1.0, (2, 5)).astype(np.float32), False)
    add_svd("f32_hilbert4", "f32", hilbert(4, np.float32), False)
    add_svd("f32_0x0", "f32", np.zeros((0, 0), dtype=np.float32), True)
    add_svd("f32_scale_huge", "f32", np.float32(1e10) * np.array([[1.0, 2.0], [3.0, 4.0]], dtype=np.float32), True)
    add_svd("f32_scale_tiny", "f32", np.float32(1e-25) * np.array([[1.0, 2.0], [3.0, 4.0]], dtype=np.float32), True)

    # --- eigh & eigvalsh ---
    def add_eigh(cid: str, dt: str, a: np.ndarray) -> None:
        a_id = pool.add(f"eigh_{cid}_a", a, dt)
        w = np.linalg.eigvalsh(a)  # reads lower triangle by default (UPLO='L')
        eigh_cases.append(
            {
                "id": cid,
                "dtype": dt,
                "a": a_id,
                "w_hex": to_hex(w, "f64" if dt == "c128" else dt),
                "w_dtype": "f64" if dt == "c128" else dt,
                "norm_a": fnorm(a),
            }
        )

    add_eigh("f64_0x0", "f64", np.zeros((0, 0)))
    add_eigh("f64_1x1", "f64", np.array([[-3.5]]))
    add_eigh("f64_zero3", "f64", np.zeros((3, 3)))
    add_eigh("f64_diag_unsorted", "f64", np.diag([5.0, -2.0, 0.0, 3.0, -2.0]))
    add_eigh("f64_identity4", "f64", np.eye(4))
    q4, _ = np.linalg.qr(rng.normal(size=(4, 4)))
    add_eigh("f64_degenerate_pairs", "f64", q4 @ np.diag([2.0, 2.0, -1.5, -1.5]) @ q4.T)
    had4 = np.array([[1, 1, 1, 1], [1, -1, 1, -1], [1, 1, -1, -1], [1, -1, -1, 1]], dtype=np.float64)
    add_eigh("f64_hadamard4", "f64", had4)
    v_rk1 = np.array([1.0, -2.0, 0.5, 3.0, -1.5])
    add_eigh("f64_rank1_5", "f64", np.outer(v_rk1, v_rk1))
    # Lower triangle only check
    lower_only = rng.uniform(-1.0, 1.0, (5, 5))
    add_eigh("f64_lower_only5", "f64", lower_only)
    add_eigh("f64_wilkinson21", "f64", wilkinson_tridiag(10))
    add_eigh("f64_hilbert6", "f64", hilbert(6))
    sym3 = np.array([[2.0, 1.0, -1.0], [1.0, 3.0, 0.5], [-1.0, 0.5, 4.0]])
    add_eigh("f64_scale_huge", "f64", 1e200 * sym3)
    add_eigh("f64_scale_tiny", "f64", 1e-200 * sym3)

    sym4_32 = ((rng.uniform(-1.0, 1.0, (4, 4))).astype(np.float32))
    sym4_32 = (sym4_32 + sym4_32.T).astype(np.float32)
    add_eigh("f32_0x0", "f32", np.zeros((0, 0), dtype=np.float32))
    add_eigh("f32_sym4", "f32", sym4_32)
    add_eigh("f32_degenerate4", "f32", had4.astype(np.float32))
    add_eigh("f32_scale_huge", "f32", (np.float32(1e25) * sym3.astype(np.float32)).astype(np.float32))
    add_eigh("f32_scale_tiny", "f32", (np.float32(1e-25) * sym3.astype(np.float32)).astype(np.float32))

    # Complex Hermitian
    cb4 = (rng.uniform(-1.0, 1.0, (4, 4)) + 1j * rng.uniform(-1.0, 1.0, (4, 4))).astype(np.complex128)
    u4, _ = np.linalg.qr(cb4)
    herm_deg = u4 @ np.diag([1.0, 1.0, 3.0, 3.0]) @ u4.conj().T
    add_eigh("c128_0x0", "c128", np.zeros((0, 0), dtype=np.complex128))
    add_eigh("c128_1x1_dirty_diag", "c128", np.array([[2.5 + 9.0j]]))
    add_eigh("c128_zero3", "c128", np.zeros((3, 3), dtype=np.complex128))
    add_eigh("c128_degenerate4", "c128", herm_deg)
    # Pure imaginary Hermitian: i * skew-symmetric
    skew3 = np.array([[0.0, 1.0, -2.0], [-1.0, 0.0, 3.0], [2.0, -3.0, 0.0]])
    add_eigh("c128_imag_herm3", "c128", 1j * skew3)
    herm_dirty = (rng.uniform(-1.0, 1.0, (5, 5)) + 1j * rng.uniform(-1.0, 1.0, (5, 5))).astype(np.complex128)
    add_eigh("c128_lower_realdiag_only", "c128", herm_dirty)
    herm3 = (herm_deg[:3, :3] + herm_deg[:3, :3].conj().T) * 0.5
    add_eigh("c128_scale_huge", "c128", 1e200 * herm3)
    add_eigh("c128_scale_tiny", "c128", 1e-200 * herm3)

    # --- eig & eigvals ---
    def add_eig(cid: str, dt: str, a: np.ndarray, defective: bool = False, max_block: int = 1) -> None:
        a_id = pool.add(f"eig_{cid}_a", a, dt)
        w = np.linalg.eigvals(a)
        out_dt = "c128" if dt == "f64" else "c64"
        eig_cases.append(
            {
                "id": cid,
                "dtype": dt,
                "a": a_id,
                "out_dtype": out_dt,
                "w_hex": to_hex(w, out_dt),
                "norm_a": fnorm(a),
                "defective": defective,
                "max_block": max_block,
            }
        )

    add_eig("f64_0x0", "f64", np.zeros((0, 0)))
    add_eig("f64_1x1", "f64", np.array([[7.5]]))
    add_eig("f64_zero2", "f64", np.zeros((2, 2)))
    add_eig("f64_zero3", "f64", np.zeros((3, 3)))
    add_eig("f64_zero4", "f64", np.zeros((4, 4)))
    add_eig("f64_diag4", "f64", np.diag([3.0, -1.0, 0.0, 2.5]))
    add_eig("f64_perm3_cyclic", "f64", permutation_matrix([2, 0, 1]))
    add_eig("f64_perm5_cyclic", "f64", permutation_matrix([4, 0, 1, 2, 3]))
    # 4x4 block permutation: 2-cycle + 2-cycle (eigenvalues 1, 1, -1, -1)
    add_eig("f64_perm4_deg", "f64", permutation_matrix([1, 0, 3, 2]))
    add_eig("f64_skew2", "f64", np.array([[0.0, -2.0], [2.0, 0.0]]))
    add_eig("f64_skew4", "f64", np.array([[0.0, -1.0, 2.0, -0.5], [1.0, 0.0, -1.5, 3.0], [-2.0, 1.5, 0.0, -2.5], [0.5, -3.0, 2.5, 0.0]]))
    add_eig("f64_orth5", "f64", q5)
    add_eig("f64_dense6", "f64", rng.uniform(-1.0, 1.0, (6, 6)))
    add_eig("f64_jordan2", "f64", np.array([[2.0, 1.0], [0.0, 2.0]]), defective=True, max_block=2)
    add_eig("f64_nilp3", "f64", np.array([[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]]), defective=True, max_block=3)
    j4 = np.diag([3.0] * 4) + np.diag([1.0] * 3, 1)
    add_eig("f64_jordan4", "f64", j4, defective=True, max_block=4)
    add_eig("f64_near_repeated", "f64", np.array([[1.0, 1e-8], [0.0, 1.0 + 1e-12]]), defective=True, max_block=2)
    add_eig("f64_wilkinson10", "f64", wilkinson_companion(10))
    add_eig("f64_balanced3", "f64", np.array([[1.0, 1e10, 0.0], [1e-10, 1.0, 1e10], [0.0, 1e-10, 1.0]]))
    add_eig("f64_balanced_extreme", "f64", np.array([[0.0, 1e200], [1e-200, 0.0]]))
    add_eig("f64_huge_nearmax", "f64", np.array([[1e308, 1e308], [1.0, 1e308]]))
    add_eig("f64_hilbert5", "f64", hilbert(5))
    add_eig("f64_vandermonde5", "f64", vandermonde(np.linspace(0.2, 1.0, 5)))

    add_eig("f32_0x0", "f32", np.zeros((0, 0), dtype=np.float32))
    add_eig("f32_zero3", "f32", np.zeros((3, 3), dtype=np.float32))
    add_eig("f32_dense6", "f32", rng.uniform(-1.0, 1.0, (6, 6)).astype(np.float32))
    add_eig("f32_skew4", "f32", np.array([[0.0, -1.0, 2.0, -0.5], [1.0, 0.0, -1.5, 3.0], [-2.0, 1.5, 0.0, -2.5], [0.5, -3.0, 2.5, 0.0]], dtype=np.float32))
    add_eig("f32_perm3", "f32", permutation_matrix([2, 0, 1], dtype=np.float32))
    add_eig("f32_jordan2", "f32", np.array([[2.0, 1.0], [0.0, 2.0]], dtype=np.float32), defective=True, max_block=2)
    add_eig("f32_balanced_extreme", "f32", np.array([[0.0, 1e35], [1e-35, 0.0]], dtype=np.float32))
    add_eig("f32_vandermonde4", "f32", vandermonde(np.linspace(0.2, 1.0, 4), dtype=np.float32))

    return {
        "qr": qr_cases,
        "svd": svd_cases,
        "eigh": eigh_cases,
        "eig": eig_cases,
    }


def main() -> None:
    pool = BinaryPool()
    solve_lu = build_solve_lu(pool)
    decomp = build_decompositions(pool)

    # Error-case special inputs (inf / nan / non-spd)
    err_arrays: dict[str, str] = {}
    err_arrays["f64_inf"] = pool.add("err_f64_inf", np.array([[1.0, np.inf], [0.0, 1.0]]), "f64")
    err_arrays["f64_nan"] = pool.add("err_f64_nan", np.array([[np.nan, 1.0], [0.0, 1.0]]), "f64")
    err_arrays["f32_inf"] = pool.add("err_f32_inf", np.array([[1.0, np.inf], [0.0, 1.0]], dtype=np.float32), "f32")
    err_arrays["f32_nan"] = pool.add("err_f32_nan", np.array([[np.nan, 1.0], [0.0, 1.0]], dtype=np.float32), "f32")

    solve_lu["arrays"] = pool.records
    solve_lu["error_arrays"] = err_arrays

    INPUTS_BIN.write_bytes(bytes(pool.buf))
    SOLVE_LU_JSON.write_text(json.dumps(solve_lu, indent=2) + "\n", encoding="utf-8")
    DECOMP_JSON.write_text(json.dumps(decomp, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
