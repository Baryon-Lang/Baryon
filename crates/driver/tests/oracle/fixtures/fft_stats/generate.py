"""Deterministic fixture generator for the `fft_stats` oracle differential suite.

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
import scipy.fft as sf

HERE = Path(__file__).resolve().parent
INPUTS_BIN = HERE / "fft_stats_inputs.bin"
INPUTS_JSON = HERE / "inputs.json"
FFT_1D_JSON = HERE / "fft_1d.json"
FFT_ND_JSON = HERE / "fft_nd.json"
STATS_JSON = HERE / "stats_oracle.json"

mp.mp.dps = 50


class BinaryPool:
    """Packs 16-byte-aligned little-endian array payloads into `fft_stats_inputs.bin`."""

    def __init__(self) -> None:
        self.buf = bytearray()
        self.records: dict[str, dict[str, Any]] = {}

    def add(self, name: str, arr: np.ndarray, dtype_tag: str) -> str:
        """Records `arr` under unique `name` and returns `name`."""
        if name in self.records:
            raise ValueError(f"duplicate input array `{name}`")
        le_map = {
            "f64": "<f8",
            "f32": "<f4",
            "c128": "<c16",
            "i64": "<i8",
            "i32": "<i4",
            "u8": "|u1",
        }
        raw = np.ascontiguousarray(arr.astype(le_map[dtype_tag], copy=False)).tobytes()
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
    """Returns exact little-endian IEEE-754 or integer hex bytes for `arr`."""
    le_map = {"f64": "<f8", "f32": "<f4", "c128": "<c16", "i64": "<i8", "i32": "<i4", "u8": "|u1"}
    return np.ascontiguousarray(arr.astype(le_map[dtype_tag], copy=False)).tobytes().hex()


def scalar_hex(val: Any, dtype_tag: str) -> str:
    """Returns exact little-endian bytes for one scalar."""
    le_map = {"f64": "<f8", "f32": "<f4", "c128": "<c16", "i64": "<i8"}
    return np.array([val], dtype=le_map[dtype_tag]).tobytes().hex()


def mp_dft_1d(arr: np.ndarray, sign: int = -1) -> np.ndarray:
    """Computes a 50-digit reference 1D DFT (unscaled) via mpmath."""
    n = len(arr)
    xs = [mp.mpc(float(z.real), float(z.imag)) for z in np.asarray(arr, dtype=np.complex128)]
    out = np.empty(n, dtype=np.complex128)
    two_pi_over_n = 2 * mp.pi / n
    for k in range(n):
        acc = mp.mpc(0, 0)
        for j in range(n):
            angle = sign * two_pi_over_n * ((j * k) % n)
            acc += xs[j] * mp.expj(angle)
        out[k] = complex(float(acc.real), float(acc.imag))
    return out


def mp_energy(arr: np.ndarray) -> float:
    """Computes scaled `sum |x|^2` without intermediate overflow via float64."""
    flat = np.asarray(arr).ravel()
    if flat.size == 0:
        return 0.0
    mags = np.abs(flat)
    scale = float(np.max(mags))
    if scale == 0.0:
        return 0.0
    if not np.isfinite(scale):
        return float("inf")
    scaled = mags / scale
    return float(scale * scale * float(np.sum(scaled * scaled)))


def mp_mean_var_std(arr: np.ndarray, ddof: int = 0) -> tuple[float, float, float]:
    """Computes 50-digit reference mean, variance, and std via mpmath."""
    xs = [mp.mpf(float(v)) for v in np.asarray(arr, dtype=np.float64).ravel()]
    n = len(xs)
    mean = mp.fsum(xs) / n
    sq = mp.fsum([(x - mean) ** 2 for x in xs])
    var = sq / (n - ddof)
    std = mp.sqrt(var)
    return float(mean), float(var), float(std)


def mp_cov_corr(x: np.ndarray, y: np.ndarray) -> tuple[list[float], list[float]]:
    """Computes 50-digit reference 2x2 cov and corrcoef via mpmath."""
    xs = [mp.mpf(float(v)) for v in x]
    ys = [mp.mpf(float(v)) for v in y]
    n = len(xs)
    mx = mp.fsum(xs) / n
    my = mp.fsum(ys) / n
    dx = [v - mx for v in xs]
    dy = [v - my for v in ys]
    scale = mp.mpf(1) / (n - 1)
    cxx = mp.fsum([a * a for a in dx]) * scale
    cxy = mp.fsum([a * b for a, b in zip(dx, dy)]) * scale
    cyy = mp.fsum([b * b for b in dy]) * scale
    cov_vals = [float(cxx), float(cxy), float(cxy), float(cyy)]
    sx = mp.sqrt(cxx)
    sy = mp.sqrt(cyy)
    rxx = float(max(mp.mpf(-1), min(mp.mpf(1), cxx / sx / sx))) if cxx > 0 else float("nan")
    ryy = float(max(mp.mpf(-1), min(mp.mpf(1), cyy / sy / sy))) if cyy > 0 else float("nan")
    if cxx > 0 and cyy > 0:
        rxy = float(max(mp.mpf(-1), min(mp.mpf(1), cxy / sx / sy)))
    else:
        rxy = float("nan")
    return cov_vals, [rxx, rxy, rxy, ryy]


def build_fft_1d(pool: BinaryPool) -> dict[str, Any]:
    """Generates 1D `fft`, `ifft`, `rfft`, `irfft`, `fftfreq`, `rfftfreq` fixtures."""
    rng = np.random.default_rng(31008_01)
    fft_cases: list[dict[str, Any]] = []
    rfft_cases: list[dict[str, Any]] = []
    irfft_cases: list[dict[str, Any]] = []
    freq_cases: list[dict[str, Any]] = []

    def add_fft(cid: str, kind: str, z: np.ndarray, include_mp: bool = False) -> None:
        arr_id = pool.add(f"fft1d_{cid}", z, "c128")
        f_np = np.fft.fft(z)
        f_sp = sf.fft(z)
        i_np = np.fft.ifft(z)
        i_sp = sf.ifft(z)
        entry: dict[str, Any] = {
            "id": cid,
            "kind": kind,
            "x": arr_id,
            "n": int(len(z)),
            "fft_np_hex": to_hex(f_np, "c128"),
            "fft_sp_hex": to_hex(f_sp, "c128"),
            "ifft_np_hex": to_hex(i_np, "c128"),
            "ifft_sp_hex": to_hex(i_sp, "c128"),
            "max_x_abs": float(np.max(np.abs(z))) if z.size else 0.0,
            "max_fft_abs": float(np.max(np.abs(f_np))) if f_np.size else 0.0,
            "max_ifft_abs": float(np.max(np.abs(i_np))) if i_np.size else 0.0,
        }
        if include_mp:
            entry["mpmath_fft_hex"] = to_hex(mp_dft_1d(z, -1), "c128")
            entry["mpmath_ifft_hex"] = to_hex(mp_dft_1d(z, 1) / len(z), "c128")
        fft_cases.append(entry)

    # Power-of-two, Stockham mixed-radix (factors <= 23), and Bluestein lengths
    for n in [1, 2, 4, 8, 16, 64, 128]:
        z = rng.normal(0.0, 1.0, n) + 1j * rng.normal(0.0, 1.0, n)
        add_fft(f"pow2_{n}", "pow2", z, include_mp=(n <= 16))

    for n in [3, 5, 6, 7, 9, 10, 11, 12, 13, 15, 17, 19, 23, 25, 30, 46, 1000]:
        z = rng.normal(0.0, 1.0, n) + 1j * rng.normal(0.0, 1.0, n)
        add_fft(f"stockham_{n}", "stockham", z, include_mp=(n in (3, 12, 15, 23)))

    for n in [29, 31, 37, 58, 62, 97, 101]:
        z = rng.normal(0.0, 1.0, n) + 1j * rng.normal(0.0, 1.0, n)
        add_fft(f"bluestein_{n}", "bluestein", z, include_mp=(n in (29, 31, 37)))

    # Zero, constant, impulse, pure exponential, Hermitian, extreme scales, high dynamic range
    add_fft("zero_12", "zero", np.zeros(12, dtype=np.complex128), include_mp=True)
    add_fft("zero_29", "zero", np.zeros(29, dtype=np.complex128), include_mp=True)
    add_fft("const_16", "const", np.full(16, 2.5 - 1.25j, dtype=np.complex128), include_mp=True)
    add_fft("const_15", "const", np.full(15, -0.75 + 3.0j, dtype=np.complex128), include_mp=True)
    add_fft("const_31", "const", np.full(31, 1.25 - 0.5j, dtype=np.complex128), include_mp=True)

    for n, pos in [(8, 0), (15, 0), (29, 0), (10, 3), (31, 7)]:
        imp = np.zeros(n, dtype=np.complex128)
        imp[pos] = 1.0 + 0.0j
        add_fft(f"impulse_{n}_at_{pos}", "impulse", imp, include_mp=True)

    for n, freq in [(16, 3), (15, 4), (29, 5)]:
        j = np.arange(n, dtype=np.float64)
        exp_sig = np.exp(1j * 2.0 * np.pi * freq * j / n)
        add_fft(f"exp_{n}_k{freq}", "exp", exp_sig, include_mp=True)

    for n in [8, 15, 29]:
        base = rng.uniform(-1.0, 1.0, n) + 1j * rng.uniform(-1.0, 1.0, n)
        add_fft(f"huge_1e150_{n}", "extreme", base * 1e150)
        add_fft(f"tiny_1e_150_{n}", "extreme", base * 1e-150)

    for n in [8, 15]:
        base = rng.uniform(-1.0, 1.0, n) + 1j * rng.uniform(-1.0, 1.0, n)
        add_fft(f"subnormal_1e_310_{n}", "extreme", base * 1e-310)

    for n in [16, 15, 29]:
        j = np.arange(n, dtype=np.float64)
        dyn = (1e8 + 0j) + 1e-4 * np.exp(1j * 2.0 * np.pi * 2.0 * j / n)
        add_fft(f"dynamic_{n}", "dynamic", dyn, include_mp=True)

    for n in [16, 15, 29]:
        real_sig = rng.normal(0.0, 1.0, n)
        herm = np.fft.fft(real_sig)
        add_fft(f"hermitian_{n}", "hermitian", herm, include_mp=True)

    # rfft cases
    def add_rfft(cid: str, x: np.ndarray, include_mp: bool = False) -> None:
        arr_id = pool.add(f"rfft1d_{cid}", x, "f64")
        r_np = np.fft.rfft(x)
        r_sp = sf.rfft(x)
        full_np = np.fft.fft(x.astype(np.complex128))
        entry: dict[str, Any] = {
            "id": cid,
            "x": arr_id,
            "n": int(len(x)),
            "rfft_np_hex": to_hex(r_np, "c128"),
            "rfft_sp_hex": to_hex(r_sp, "c128"),
            "full_fft_np_hex": to_hex(full_np, "c128"),
            "max_x_abs": float(np.max(np.abs(x))),
            "max_rfft_abs": float(np.max(np.abs(r_np))),
        }
        if include_mp:
            entry["mpmath_rfft_hex"] = to_hex(mp_dft_1d(x, -1)[: len(x) // 2 + 1], "c128")
        rfft_cases.append(entry)

    rfft_lengths = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15, 23, 29, 30, 31, 37, 64, 97, 101, 1000]
    for n in rfft_lengths:
        add_rfft(f"len_{n}", rng.normal(0.0, 1.0, n), include_mp=(n in (1, 7, 15, 23, 29, 37)))

    j64 = np.arange(64, dtype=np.float64)
    add_rfft("cos_64", np.cos(2.0 * np.pi * 5.0 * j64 / 64.0))
    add_rfft("const_15", np.full(15, -3.25, dtype=np.float64), include_mp=True)
    add_rfft("zero_29", np.zeros(29, dtype=np.float64))
    add_rfft("huge_1e150_15", rng.uniform(-1.0, 1.0, 15) * 1e150)
    add_rfft("tiny_1e_150_29", rng.uniform(-1.0, 1.0, 29) * 1e-150)
    add_rfft("dynamic_23", 1e8 + 1e-4 * np.cos(2.0 * np.pi * 3.0 * np.arange(23) / 23.0), True)

    # irfft edge cases (even default, explicit even/odd, n=1, DC/Nyquist imag ignored, pad/cut)
    def add_irfft(cid: str, spec: np.ndarray, n_arg: int | None) -> None:
        arr_id = pool.add(f"irfft1d_{cid}", spec, "c128")
        out_np = np.fft.irfft(spec, n=n_arg)
        out_sp = sf.irfft(spec, n=n_arg)
        irfft_cases.append(
            {
                "id": cid,
                "spec": arr_id,
                "n_arg": n_arg,
                "expected_len": int(len(out_np)),
                "expected_np_hex": to_hex(out_np, "f64"),
                "expected_sp_hex": to_hex(out_sp, "f64"),
                "max_spec_abs": float(np.max(np.abs(spec))),
            }
        )

    for n in [4, 6, 8, 10, 12, 30, 64, 1000]:
        sig = rng.normal(0.0, 1.0, n)
        add_irfft(f"rt_default_even_{n}", np.fft.rfft(sig), None)
    for n in [1, 3, 5, 7, 9, 15, 23, 29, 31, 37, 97, 101]:
        sig = rng.normal(0.0, 1.0, n)
        add_irfft(f"rt_explicit_odd_{n}", np.fft.rfft(sig), n)
    for n in [2, 8, 12]:
        sig = rng.normal(0.0, 1.0, n)
        add_irfft(f"rt_explicit_even_{n}", np.fft.rfft(sig), n)

    spec_dc_nyq = np.array([2.5 + 9.0j, -1.0 + 0.5j, 0.25 - 0.75j, 1.5 - 4.0j, -0.5 + 7.5j])
    add_irfft("ignore_dc_nyq_imag_even8", spec_dc_nyq, None)
    add_irfft("ignore_dc_imag_odd7", spec_dc_nyq[:4], 7)
    add_irfft("ignore_dc_imag_n1", np.array([3.5 + 99.0j]), 1)
    add_irfft("truncate_to_8", rng.normal(0.0, 1.0, 7) + 1j * rng.normal(0.0, 1.0, 7), 8)
    add_irfft("truncate_to_7", rng.normal(0.0, 1.0, 7) + 1j * rng.normal(0.0, 1.0, 7), 7)
    add_irfft("pad_to_12", rng.normal(0.0, 1.0, 5) + 1j * rng.normal(0.0, 1.0, 5), 12)
    add_irfft("pad_to_13", rng.normal(0.0, 1.0, 5) + 1j * rng.normal(0.0, 1.0, 5), 13)
    add_irfft("len1_pad_to_5", np.array([2.5 + 1.0j]), 5)

    # fftfreq & rfftfreq
    for n in [1, 2, 3, 4, 5, 8, 9, 15, 23, 29, 64, 1000]:
        for d_tag, d in [("1", 1.0), ("0p1", 0.1), ("2", 2.0), ("1e_6", 1e-6), ("neg0p5", -0.5)]:
            freq_cases.append(
                {
                    "id": f"fftfreq_{n}_d{d_tag}",
                    "kind": "fftfreq",
                    "n": n,
                    "d": d,
                    "expected_np_hex": to_hex(np.fft.fftfreq(n, d), "f64"),
                    "expected_sp_hex": to_hex(sf.fftfreq(n, d), "f64"),
                }
            )
            freq_cases.append(
                {
                    "id": f"rfftfreq_{n}_d{d_tag}",
                    "kind": "rfftfreq",
                    "n": n,
                    "d": d,
                    "expected_np_hex": to_hex(np.fft.rfftfreq(n, d), "f64"),
                    "expected_sp_hex": to_hex(sf.rfftfreq(n, d), "f64"),
                }
            )

    return {
        "fft_cases": fft_cases,
        "rfft_cases": rfft_cases,
        "irfft_cases": irfft_cases,
        "freq_cases": freq_cases,
    }


def build_fft_nd(pool: BinaryPool) -> dict[str, Any]:
    """Generates 2D and N-D (`fft2`, `ifft2`, `rfft2`, `irfft2`, `fftn`, `ifftn`) fixtures."""
    rng = np.random.default_rng(31008_02)
    fft2_cases: list[dict[str, Any]] = []
    rfft2_cases: list[dict[str, Any]] = []
    irfft2_cases: list[dict[str, Any]] = []
    fftn_cases: list[dict[str, Any]] = []

    def add_fft2(cid: str, z: np.ndarray) -> None:
        arr_id = pool.add(f"fft2_{cid}", z, "c128")
        f_np = np.fft.fft2(z)
        f_sp = sf.fft2(z)
        i_np = np.fft.ifft2(z)
        i_sp = sf.ifft2(z)
        fft2_cases.append(
            {
                "id": cid,
                "x": arr_id,
                "shape": [int(d) for d in z.shape],
                "fft2_np_hex": to_hex(f_np, "c128"),
                "fft2_sp_hex": to_hex(f_sp, "c128"),
                "ifft2_np_hex": to_hex(i_np, "c128"),
                "ifft2_sp_hex": to_hex(i_sp, "c128"),
                "max_x_abs": float(np.max(np.abs(z))),
                "max_fft_abs": float(np.max(np.abs(f_np))),
                "max_ifft_abs": float(np.max(np.abs(i_np))),
            }
        )

    shapes_2d = [
        (1, 1),
        (1, 7),
        (7, 1),
        (1, 29),
        (29, 1),
        (4, 8),
        (3, 5),
        (6, 10),
        (12, 15),
        (3, 29),
        (29, 15),
        (29, 31),
        (37, 23),
    ]
    for rows, cols in shapes_2d:
        z = rng.normal(0.0, 1.0, (rows, cols)) + 1j * rng.normal(0.0, 1.0, (rows, cols))
        add_fft2(f"{rows}x{cols}", z)

    add_fft2("zero_3x5", np.zeros((3, 5), dtype=np.complex128))
    add_fft2("const_4x6", np.full((4, 6), 1.5 - 2.0j, dtype=np.complex128))
    base_3x5 = rng.uniform(-1.0, 1.0, (3, 5)) + 1j * rng.uniform(-1.0, 1.0, (3, 5))
    add_fft2("huge_1e150_3x5", base_3x5 * 1e150)
    add_fft2("tiny_1e_150_3x5", base_3x5 * 1e-150)

    def add_rfft2(cid: str, x: np.ndarray) -> None:
        arr_id = pool.add(f"rfft2_{cid}", x, "f64")
        r_np = np.fft.rfft2(x)
        r_sp = sf.rfft2(x)
        rfft2_cases.append(
            {
                "id": cid,
                "x": arr_id,
                "shape": [int(d) for d in x.shape],
                "rfft2_np_hex": to_hex(r_np, "c128"),
                "rfft2_sp_hex": to_hex(r_sp, "c128"),
                "max_x_abs": float(np.max(np.abs(x))),
                "max_rfft_abs": float(np.max(np.abs(r_np))),
            }
        )

    rfft2_shapes = [
        (1, 1),
        (1, 7),
        (7, 1),
        (3, 5),
        (3, 6),
        (4, 8),
        (3, 29),
        (29, 15),
        (23, 30),
        (31, 32),
    ]
    for rows, cols in rfft2_shapes:
        add_rfft2(f"{rows}x{cols}", rng.normal(0.0, 1.0, (rows, cols)))
    ii, jj = np.meshgrid(np.arange(8), np.arange(8), indexing="ij")
    add_rfft2("wave_8x8", np.cos(2.0 * np.pi * (2 * ii + 3 * jj) / 8.0))
    add_rfft2("const_5x7", np.full((5, 7), 4.5, dtype=np.float64))

    def add_irfft2(cid: str, spec: np.ndarray, s_arg: tuple[int, int] | None) -> None:
        arr_id = pool.add(f"irfft2_{cid}", spec, "c128")
        out_np = np.fft.irfft2(spec, s=s_arg)
        out_sp = sf.irfft2(spec, s=s_arg)
        irfft2_cases.append(
            {
                "id": cid,
                "spec": arr_id,
                "s_arg": list(s_arg) if s_arg is not None else None,
                "expected_shape": [int(d) for d in out_np.shape],
                "expected_np_hex": to_hex(out_np, "f64"),
                "expected_sp_hex": to_hex(out_sp, "f64"),
                "max_spec_abs": float(np.max(np.abs(spec))),
            }
        )

    for rows, cols in [(3, 6), (4, 8), (23, 30), (31, 32)]:
        add_irfft2(f"rt_default_{rows}x{cols}", np.fft.rfft2(rng.normal(0.0, 1.0, (rows, cols))), None)
    for rows, cols in [(1, 1), (1, 7), (7, 1), (3, 5), (3, 29), (29, 15)]:
        add_irfft2(
            f"rt_explicit_{rows}x{cols}",
            np.fft.rfft2(rng.normal(0.0, 1.0, (rows, cols))),
            (rows, cols),
        )

    spec_2x5 = rng.normal(0.0, 1.0, (2, 5)) + 1j * rng.normal(0.0, 1.0, (2, 5))
    add_irfft2("pad_cut_3x4", spec_2x5, (3, 4))
    add_irfft2("cut_both_1x3", spec_2x5, (1, 3))
    add_irfft2("pad_both_5x11", spec_2x5, (5, 11))
    add_irfft2("col1_2x1", spec_2x5, (2, 1))
    spec_4x4 = rng.normal(0.0, 1.0, (4, 4)) + 1j * rng.normal(0.0, 1.0, (4, 4))
    spec_4x4[0, 0] += 5.0j
    spec_4x4[2, 0] -= 3.0j
    spec_4x4[0, 3] += 2.0j
    spec_4x4[2, 3] -= 1.0j
    add_irfft2("nyquist_imag_4x6", spec_4x4, (4, 6))

    # fftn / ifftn ranks 1..4
    nd_shapes = [
        (1,),
        (8,),
        (15,),
        (29,),
        (1, 7),
        (4, 8),
        (3, 29),
        (29, 15),
        (1, 1, 1),
        (1, 5, 1),
        (2, 3, 5),
        (2, 4, 8),
        (3, 1, 29),
        (5, 7, 11),
        (2, 29, 3),
        (1, 1, 1, 1),
        (1, 2, 1, 3),
        (2, 3, 5, 7),
        (2, 2, 3, 4),
        (2, 1, 3, 29),
        (3, 2, 5, 11),
    ]
    for shape in nd_shapes:
        z = rng.normal(0.0, 1.0, shape) + 1j * rng.normal(0.0, 1.0, shape)
        tag = "x".join(str(d) for d in shape)
        arr_id = pool.add(f"fftn_{tag}", z, "c128")
        f_np = np.fft.fftn(z)
        f_sp = sf.fftn(z)
        i_np = np.fft.ifftn(z)
        i_sp = sf.ifftn(z)
        fftn_cases.append(
            {
                "id": f"r{len(shape)}_{tag}",
                "x": arr_id,
                "rank": len(shape),
                "shape": list(shape),
                "fftn_np_hex": to_hex(f_np, "c128"),
                "fftn_sp_hex": to_hex(f_sp, "c128"),
                "ifftn_np_hex": to_hex(i_np, "c128"),
                "ifftn_sp_hex": to_hex(i_sp, "c128"),
                "max_x_abs": float(np.max(np.abs(z))),
                "max_fft_abs": float(np.max(np.abs(f_np))),
                "max_ifft_abs": float(np.max(np.abs(i_np))),
            }
        )

    return {
        "fft2_cases": fft2_cases,
        "rfft2_cases": rfft2_cases,
        "irfft2_cases": irfft2_cases,
        "fftn_cases": fftn_cases,
    }


def _apply_view(arr: np.ndarray, view_kind: str) -> np.ndarray:
    """Applies a deterministic slice/view transform in Python matching Baryon."""
    if view_kind in ("whole", "expr_scale", "fixed1d", "fixed2d"):
        return arr
    if view_kind == "rev":
        return arr[::-1]
    if view_kind == "stride3":
        return arr[1::3]
    if view_kind == "col1":
        return arr[:, 1]
    if view_kind == "slice2d":
        return arr[:, 1:12:3]
    if view_kind == "slice2d_rev":
        return arr[::-1, ::2]
    if view_kind == "slice3d":
        return arr[::-1, :, ::2]
    raise ValueError(f"unknown view_kind `{view_kind}`")


def build_stats_oracle(pool: BinaryPool) -> dict[str, Any]:
    """Generates `stats` and array reduction (`mean`, `var`, `std`) fixtures."""
    rng = np.random.default_rng(31008_03)
    median_cases: list[dict[str, Any]] = []
    quantile_cases: list[dict[str, Any]] = []
    average_cases: list[dict[str, Any]] = []
    histogram_cases: list[dict[str, Any]] = []
    cov_cases: list[dict[str, Any]] = []
    reduction_cases: list[dict[str, Any]] = []

    def add_median(cid: str, arr: np.ndarray, view_kind: str = "whole") -> None:
        arr_id = pool.add(f"med_{cid}", arr, "f64")
        viewed = _apply_view(arr, view_kind)
        expected = np.median(viewed)
        median_cases.append(
            {
                "id": cid,
                "a": arr_id,
                "view_kind": view_kind,
                "expected_hex": scalar_hex(expected, "f64"),
            }
        )

    for n in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 16, 127, 128, 129, 1000, 1001]:
        add_median(f"rand_{n}", rng.normal(0.0, 10.0, n))

    add_median("empty", np.zeros(0, dtype=np.float64))
    add_median("sorted_8", np.arange(8, dtype=np.float64))
    add_median("rev_sorted_9", np.arange(9, 0, -1, dtype=np.float64))
    add_median("ties_even", np.array([3.0, 1.0, 3.0, 3.0, 2.0, 3.0, 3.0, 5.0]))
    add_median("ties_odd", np.array([4.0, 4.0, 1.0, 4.0, 9.0, 4.0, 2.0]))
    add_median("all_equal", np.full(11, -7.25, dtype=np.float64))
    add_median("neg_zeros_even", np.array([-0.0, -0.0, -0.0, -0.0]))
    add_median("pos_neg_zero", np.array([-0.0, 0.0]))
    add_median("nan_first", np.array([np.nan, 2.0, 3.0, 4.0]))
    add_median("nan_middle", np.array([1.0, 5.0, np.nan, 2.0, 4.0]))
    add_median("nan_last", np.array([1.0, 2.0, 3.0, np.nan]))
    add_median("all_nan", np.array([np.nan, np.nan, np.nan]))
    add_median("inf_pair", np.array([1.0, np.inf]))
    add_median("both_inf", np.array([np.inf, np.inf]))
    add_median("opp_inf", np.array([-np.inf, np.inf]))
    add_median("huge_pair", np.array([1e308, 1e308]))
    add_median("opp_huge_pair", np.array([-1e308, 1e308]))
    add_median("scale_huge_5", np.array([1e150, -3e150, 2e150, 4e150, -1e150]))
    add_median("scale_tiny_4", np.array([1e-150, 3e-150, -2e-150, 5e-150]))
    add_median("subnormal_5", np.array([3e-320, 1e-320, 5e-320, 2e-320, 4e-320]))
    add_median("view_rev", rng.normal(0.0, 5.0, 21), view_kind="rev")
    add_median("view_stride3", rng.normal(0.0, 5.0, 40), view_kind="stride3")
    add_median("view_col1", rng.normal(0.0, 5.0, (12, 3)), view_kind="col1")

    # Quantile & percentile
    q_data = {
        "n1": np.array([5.0]),
        "n2": np.array([2.5, -1.5]),
        "n7": rng.normal(0.0, 3.0, 7),
        "n10": rng.normal(0.0, 3.0, 10),
        "n1000": rng.normal(0.0, 5.0, 1000),
        "ties": np.array([1.0, 5.0, 5.0, 5.0, 5.0, 9.0, 10.0]),
        "negzero2": np.array([-0.0, -0.0]),
        "inf2": np.array([1.0, np.inf]),
        "inf3": np.array([-np.inf, 1.0, np.inf]),
        "subnormal": np.array([1e-320, 2e-320, 3e-320, 4e-320]),
        "huge": np.array([1e150, -2e150, 3e150, 5e150]),
        "nan_mid": np.array([1.0, np.nan, 3.0, 4.0]),
    }
    q_ids = {k: pool.add(f"quant_{k}", v, "f64") for k, v in q_data.items()}
    for name, arr in q_data.items():
        for q in [0.0, 0.25, 0.5, 0.75, 1.0, 0.333]:
            val = np.quantile(arr, q)
            quantile_cases.append(
                {
                    "id": f"q_{name}_{q}",
                    "a": q_ids[name],
                    "view_kind": "whole",
                    "q": q,
                    "q_lit": repr(float(q)),
                    "is_percentile": False,
                    "expected_hex": scalar_hex(val, "f64"),
                }
            )
    for p in [0.0, 12.5, 25.0, 33.3, 50.0, 75.0, 95.0, 100.0]:
        for name in ["n7", "n10", "n1000", "ties"]:
            val = np.percentile(q_data[name], p)
            quantile_cases.append(
                {
                    "id": f"p_{name}_{p}",
                    "a": q_ids[name],
                    "view_kind": "whole",
                    "q": p,
                    "q_lit": repr(float(p)),
                    "is_percentile": True,
                    "expected_hex": scalar_hex(val, "f64"),
                }
            )
    q_near1 = 1.0 - 1e-16
    quantile_cases.append(
        {
            "id": "q_n7_near1",
            "a": q_ids["n7"],
            "view_kind": "whole",
            "q": q_near1,
            "q_lit": repr(float(q_near1)),
            "is_percentile": False,
            "expected_hex": scalar_hex(np.quantile(q_data["n7"], q_near1), "f64"),
        }
    )
    q_view_arr = rng.normal(0.0, 2.0, 35)
    q_view_id = pool.add("quant_view_src", q_view_arr, "f64")
    quantile_cases.append(
        {
            "id": "q_stride3_0p37",
            "a": q_view_id,
            "view_kind": "stride3",
            "q": 0.37,
            "q_lit": repr(0.37),
            "is_percentile": False,
            "expected_hex": scalar_hex(np.quantile(q_view_arr[1::3], 0.37), "f64"),
        }
    )

    # Average
    def add_average(cid: str, a: np.ndarray, w: np.ndarray, view_kind: str = "whole") -> None:
        a_id = pool.add(f"avg_a_{cid}", a, "f64")
        w_id = pool.add(f"avg_w_{cid}", w, "f64")
        av = _apply_view(a, view_kind)
        wv = _apply_view(w, view_kind)
        expected = np.average(av, weights=wv)
        average_cases.append(
            {
                "id": cid,
                "a": a_id,
                "w": w_id,
                "view_kind": view_kind,
                "expected_hex": scalar_hex(expected, "f64"),
            }
        )

    for n in [1, 2, 7, 8, 9, 127, 128, 129, 256, 257, 1001]:
        add_average(f"rand_{n}", rng.normal(0.0, 5.0, n), rng.uniform(0.1, 3.0, n))
    add_average("zero_some_w", np.array([10.0, 20.0, 30.0, 40.0]), np.array([0.0, 1.0, 0.0, 3.0]))
    add_average("neg_weights", np.array([2.0, 5.0, 8.0, 11.0]), np.array([-1.0, 2.0, -0.5, 3.5]))
    add_average("huge_1e150", np.array([1e150, -2e150, 3e150]), np.array([1.0, 2.0, 3.0]))
    add_average("tiny_1e_150", np.array([1e-150, 2e-150, 3e-150]), np.array([0.5, 1.5, 2.5]))
    add_average("nan_data", np.array([1.0, np.nan, 3.0]), np.array([1.0, 2.0, 3.0]))
    add_average("nan_weight", np.array([1.0, 2.0, 3.0]), np.array([1.0, np.nan, 3.0]))
    add_average("view_rev", rng.normal(0.0, 2.0, 20), rng.uniform(0.5, 2.0, 20), view_kind="rev")

    # Histogram
    def add_hist(cid: str, a: np.ndarray, bins: int, view_kind: str = "whole") -> None:
        a_id = pool.add(f"hist_{cid}", a, "f64")
        av = _apply_view(a, view_kind)
        try:
            counts, edges = np.histogram(av, bins=bins)
            histogram_cases.append(
                {
                    "id": cid,
                    "a": a_id,
                    "view_kind": view_kind,
                    "bins": bins,
                    "expect_ok": True,
                    "counts_hex": to_hex(counts, "i64"),
                    "edges_hex": to_hex(edges, "f64"),
                }
            )
        except ValueError as exc:
            histogram_cases.append(
                {
                    "id": cid,
                    "a": a_id,
                    "view_kind": view_kind,
                    "bins": bins,
                    "expect_ok": False,
                    "numpy_error": str(exc),
                }
            )

    hist_base = rng.normal(0.0, 10.0, 1003)
    for bins in [1, 2, 3, 7, 10, 37, 100]:
        add_hist(f"rand_b{bins}", hist_base, bins)

    # Exact bin-edge and nextafter-1-ULP boundary tests
    for bins in [3, 7, 10, 37]:
        lo, hi = -12.345, 67.89
        edges = np.linspace(lo, hi, bins + 1, endpoint=True)
        pts = [lo, hi]
        for e in edges[1:-1]:
            pts.extend([e, np.nextafter(e, -np.inf), np.nextafter(e, np.inf)])
        pts.extend([np.nextafter(lo, np.inf), np.nextafter(hi, -np.inf)])
        add_hist(f"exact_edges_b{bins}", np.array(pts, dtype=np.float64), bins)

    add_hist("empty_b1", np.zeros(0, dtype=np.float64), 1)
    add_hist("empty_b5", np.zeros(0, dtype=np.float64), 5)
    add_hist("const_pos", np.full(5, 2.0, dtype=np.float64), 4)
    add_hist("const_zero", np.zeros(4, dtype=np.float64), 3)
    add_hist("const_neg", np.full(6, -5.5, dtype=np.float64), 4)
    add_hist("neg_pos_zero", np.array([-0.0, 0.0, -0.0]), 2)
    add_hist("subnormal_b10", np.array([0.0, 1e-320, 2e-320, 1.5e-320]), 10)
    add_hist("tiny_1e_308", np.array([1e-308, 2e-308, 1.5e-308]), 5)
    add_hist("huge_1e150", np.array([-1e150, 0.0, 0.5e150, 1e150]), 5)
    add_hist("span_max_307_308", np.array([-1e307, 0.0, 1e308]), 2)
    add_hist("view_stride3", rng.normal(0.0, 3.0, 60), 8, view_kind="stride3")

    # cov and corrcoef
    def add_cov(
        cid: str, x: np.ndarray, y: np.ndarray, view_kind: str = "whole", do_mp: bool = True
    ) -> None:
        x_id = pool.add(f"cov_x_{cid}", x, "f64")
        y_id = pool.add(f"cov_y_{cid}", y, "f64")
        xv = _apply_view(x, view_kind)
        yv = _apply_view(y, view_kind)
        c_np = np.cov(xv, yv)
        r_np = np.corrcoef(xv, yv)
        entry: dict[str, Any] = {
            "id": cid,
            "x": x_id,
            "y": y_id,
            "view_kind": view_kind,
            "cov_np_hex": to_hex(c_np, "f64"),
            "corr_np_hex": to_hex(r_np, "f64"),
        }
        if do_mp and xv.size >= 2 and np.all(np.isfinite(xv)) and np.all(np.isfinite(yv)):
            c_mp, r_mp = mp_cov_corr(xv, yv)
            entry["cov_mp_hex"] = to_hex(np.array(c_mp, dtype=np.float64), "f64")
            entry["corr_mp_hex"] = to_hex(np.array(r_mp, dtype=np.float64), "f64")
        cov_cases.append(entry)

    for n in [2, 3, 7, 8, 9, 127, 128, 129, 300, 1003]:
        x = rng.normal(0.0, 10.0, n)
        y = 0.4 * x + rng.normal(0.0, 2.0, n)
        add_cov(f"rand_{n}", x, y, do_mp=(n <= 300))

    base_x = rng.normal(0.0, 1.0, 20)
    add_cov("perfect_pos", base_x, 2.5 * base_x - 3.0)
    add_cov("perfect_neg", base_x, -3.0 * base_x + 7.0)
    add_cov("const_x", np.full(10, 4.0), rng.normal(0.0, 1.0, 10))
    add_cov("const_y", rng.normal(0.0, 1.0, 10), np.full(10, -2.0))
    add_cov("both_const", np.full(5, 3.0), np.full(5, 9.0))
    add_cov("empty", np.zeros(0, dtype=np.float64), np.zeros(0, dtype=np.float64), do_mp=False)
    add_cov("len1", np.array([3.5]), np.array([-2.0]), do_mp=False)
    add_cov("cancel_1e9", 1e9 + np.array([1.0, 2.0, 3.0, 4.0, 5.0]), 1e9 + np.array([2.0, 3.5, 6.0, 7.5, 10.0]))
    add_cov("cancel_1e12", 1e12 + np.array([1.0, 2.0, 3.0, 4.0]), 1e12 + np.array([4.0, 3.0, 2.0, 1.0]))
    add_cov("huge_1e150", np.array([1.0, 2.0, 3.0, 4.0]) * 1e150, np.array([2.0, 1.0, 4.0, 3.0]) * 1e150)
    add_cov("tiny_1e_150", np.array([1.0, 2.0, 3.0, 4.0]) * 1e-150, np.array([2.0, 1.0, 4.0, 3.0]) * 1e-150)
    add_cov("huge_200", np.array([1e200, 2e200, 3e200]), np.array([1e200, 3e200, 2e200]), do_mp=False)
    add_cov("tiny_200", np.array([1e-200, 2e-200, 3e-200]), np.array([1e-200, 3e-200, 2e-200]), do_mp=False)
    add_cov("nan_x", np.array([1.0, np.nan, 3.0]), np.array([2.0, 4.0, 6.0]), do_mp=False)
    add_cov("inf_x", np.array([1.0, np.inf, 3.0]), np.array([2.0, 4.0, 6.0]), do_mp=False)
    add_cov("view_rev", rng.normal(0.0, 2.0, 25), rng.normal(0.0, 2.0, 25), view_kind="rev")

    # Array reductions: mean, var, std (whole and along axes)
    def add_red(
        cid: str,
        arr: np.ndarray,
        dtype: str,
        op: str,
        axis: int | None = None,
        ddof: int | None = None,
        view_kind: str = "whole",
        include_mp: bool = False,
        stored_name: str | None = None,
    ) -> None:
        arr_id = stored_name if stored_name is not None else pool.add(f"red_{cid}_{dtype}", arr, dtype)
        v = _apply_view(arr, view_kind)
        if view_kind == "expr_scale":
            v = v * 3.0 - 1.0
        kwargs: dict[str, Any] = {}
        if axis is not None:
            kwargs["axis"] = axis
        if ddof is not None:
            kwargs["ddof"] = ddof
        if op == "mean":
            out = v.mean(**kwargs)
            out_dt = "f64" if dtype in ("f64", "i64", "i32", "u8") else "f32"
        elif op == "var":
            out = v.var(**kwargs)
            out_dt = dtype
        else:
            out = v.std(**kwargs)
            out_dt = dtype
        out_arr = np.asarray(out, dtype=np.float64 if out_dt == "f64" else np.float32)
        entry: dict[str, Any] = {
            "id": cid,
            "a": arr_id,
            "op": op,
            "dtype": dtype,
            "out_dtype": out_dt,
            "rank": int(arr.ndim),
            "shape": [int(d) for d in arr.shape],
            "axis": axis,
            "ddof": ddof,
            "view_kind": view_kind,
            "expected_shape": [int(d) for d in out_arr.shape],
            "expected_hex": to_hex(out_arr.reshape(-1), out_dt),
        }
        if include_mp and axis is None and dtype == "f64" and arr.size > 0:
            m_mp, v_mp, s_mp = mp_mean_var_std(v, ddof or 0)
            mp_val = {"mean": m_mp, "var": v_mp, "std": s_mp}[op]
            entry["mp_hex"] = scalar_hex(mp_val, "f64")
        reduction_cases.append(entry)

    # 1D f64 & f32 across pairwise boundaries
    for n in [0, 1, 7, 8, 9, 127, 128, 129, 256, 257, 1000]:
        a64 = rng.normal(0.0, 5.0, n)
        name64 = pool.add(f"red_1d_f64_{n}", a64, "f64")
        for op in ["mean", "var", "std"]:
            for ddof in ([None] if op == "mean" else [None, 1]):
                add_red(
                    f"1d_f64_{n}_{op}_d{ddof}",
                    a64,
                    "f64",
                    op,
                    ddof=ddof,
                    stored_name=name64,
                )
        if n in [0, 1, 7, 8, 9, 127, 128, 129, 300]:
            a32 = rng.normal(0.0, 5.0, n).astype(np.float32)
            name32 = pool.add(f"red_1d_f32_{n}", a32, "f32")
            for op in ["mean", "var", "std"]:
                add_red(
                    f"1d_f32_{n}_{op}",
                    a32,
                    "f32",
                    op,
                    ddof=(1 if op != "mean" else None),
                    stored_name=name32,
                )

    # 1D axis=0 / axis=-1 and ddof edge cases (ddof=n, ddof=n+1, ddof=-1)
    edge1d = np.array([1.5, -2.25, 4.75, 0.5, 3.0], dtype=np.float64)
    edge1d_id = pool.add("red_edge1d", edge1d, "f64")
    add_red("1d_ax0_mean", edge1d, "f64", "mean", axis=0, stored_name=edge1d_id)
    add_red("1d_axm1_var", edge1d, "f64", "var", axis=-1, ddof=1, stored_name=edge1d_id)
    add_red("1d_ddof_n", edge1d, "f64", "var", ddof=5, stored_name=edge1d_id)
    add_red("1d_ddof_np1", edge1d, "f64", "std", ddof=6, stored_name=edge1d_id)
    add_red("1d_ddof_neg1", edge1d, "f64", "var", ddof=-1, stored_name=edge1d_id)
    add_red("1d_expr_var", edge1d, "f64", "var", view_kind="expr_scale", stored_name=edge1d_id)
    add_red("1d_rev_std", edge1d, "f64", "std", ddof=1, view_kind="rev", stored_name=edge1d_id)
    add_red("1d_stride3_mean", rng.normal(0.0, 2.0, 40), "f64", "mean", view_kind="stride3")

    # Constant, cancellation, extreme scales, subnormals, NaNs, infs
    const1d = np.full(130, 3.141592653589793, dtype=np.float64)
    const1d_id = pool.add("red_const1d", const1d, "f64")
    add_red("const_var", const1d, "f64", "var", stored_name=const1d_id)
    add_red("const_std", const1d, "f64", "std", ddof=1, stored_name=const1d_id)

    cancel1d = 1e9 + np.array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0])
    cancel1d_id = pool.add("red_cancel1d", cancel1d, "f64")
    for op in ["mean", "var", "std"]:
        add_red(f"cancel_{op}", cancel1d, "f64", op, ddof=(1 if op != "mean" else None), include_mp=True, stored_name=cancel1d_id)

    huge1d = rng.uniform(0.5, 2.0, 12) * 1e150
    tiny1d = rng.uniform(0.5, 2.0, 12) * 1e-150
    sub1d = np.array([1e-320, 2e-320, 4e-320, 8e-320], dtype=np.float64)
    nan1d = np.array([1.0, np.nan, 3.0, 4.0], dtype=np.float64)
    inf1d = np.array([1.0, np.inf, 3.0], dtype=np.float64)
    add_red("huge_mean", huge1d, "f64", "mean")
    add_red("huge_var", huge1d, "f64", "var")
    add_red("tiny_mean", tiny1d, "f64", "mean")
    add_red("tiny_std", tiny1d, "f64", "std")
    add_red("subnormal_mean", sub1d, "f64", "mean")
    add_red("nan_var", nan1d, "f64", "var")
    add_red("inf_std", inf1d, "f64", "std")

    # Integer mean (whole array)
    for dt, arr in [
        ("i64", np.array([10, -3, 7, 25, 0, -11, 42, 9, 13], dtype=np.int64)),
        ("i64", np.zeros(0, dtype=np.int64)),
        ("i64", np.array([2**45 + 1, 2**45 + 2, 2**45 + 3], dtype=np.int64)),
        ("i32", np.array([100, -200, 350, 400, -50], dtype=np.int32)),
        ("u8", np.array([10, 20, 30, 40, 50], dtype=np.uint8)),
    ]:
        tag = f"int_{dt}_{len(arr)}_{'big' if arr.size and arr[0] > 1000 else 's'}"
        add_red(tag, arr, dt, "mean")

    # Fixed arrays (1D len 3, 1D len 8, 2D (3, 4))
    fix1d_3 = np.array([1.0, 2.5, 4.25], dtype=np.float64)
    fix1d_8 = np.array([0.5, -1.25, 3.0, 4.5, -2.0, 6.25, 1.75, -0.5], dtype=np.float64)
    fix2d = np.array([[0.0, -0.25, -1.0, -2.25], [0.5, 0.25, -0.5, -1.75], [1.0, 0.75, 0.0, -1.25]], dtype=np.float64)
    fix1d_3_id = pool.add("red_fix1d_3", fix1d_3, "f64")
    fix1d_8_id = pool.add("red_fix1d_8", fix1d_8, "f64")
    fix2d_id = pool.add("red_fix2d", fix2d, "f64")
    add_red("fixed1d_3_mean", fix1d_3, "f64", "mean", view_kind="fixed1d", stored_name=fix1d_3_id)
    add_red("fixed1d_3_var1", fix1d_3, "f64", "var", ddof=1, view_kind="fixed1d", stored_name=fix1d_3_id)
    add_red("fixed1d_8_std", fix1d_8, "f64", "std", view_kind="fixed1d", stored_name=fix1d_8_id)
    for ax in [0, 1, -1]:
        add_red(f"fixed2d_mean_ax{ax}", fix2d, "f64", "mean", axis=ax, view_kind="fixed2d", stored_name=fix2d_id)
        add_red(f"fixed2d_var_ax{ax}", fix2d, "f64", "var", axis=ax, ddof=1, view_kind="fixed2d", stored_name=fix2d_id)
        add_red(f"fixed2d_std_ax{ax}", fix2d, "f64", "std", axis=ax, ddof=0, view_kind="fixed2d", stored_name=fix2d_id)

    # 2D & 3D arrays along all axes (including > 128 on axis=0 and last axis, plus views & empty)
    m_5x300 = rng.normal(0.0, 4.0, (5, 300))
    m_300x5 = rng.normal(0.0, 4.0, (300, 5))
    m_7x13 = rng.normal(0.0, 2.0, (7, 13))
    m32_5x200 = rng.normal(0.0, 3.0, (5, 200)).astype(np.float32)
    m32_200x5 = rng.normal(0.0, 3.0, (200, 5)).astype(np.float32)
    c_3x4x5 = rng.normal(0.0, 3.0, (3, 4, 5))
    c_2x150x4 = rng.normal(0.0, 3.0, (2, 150, 4))
    c_3x4x150 = rng.normal(0.0, 3.0, (3, 4, 150))
    c32_2x3x150 = rng.normal(0.0, 3.0, (2, 3, 150)).astype(np.float32)

    for tag, arr, dt in [
        ("2d_5x300", m_5x300, "f64"),
        ("2d_300x5", m_300x5, "f64"),
        ("2d_7x13", m_7x13, "f64"),
        ("2d_f32_5x200", m32_5x200, "f32"),
        ("2d_f32_200x5", m32_200x5, "f32"),
        ("3d_3x4x5", c_3x4x5, "f64"),
        ("3d_2x150x4", c_2x150x4, "f64"),
        ("3d_3x4x150", c_3x4x150, "f64"),
        ("3d_f32_2x3x150", c32_2x3x150, "f32"),
    ]:
        arr_id = pool.add(f"red_{tag}", arr, dt)
        add_red(f"{tag}_whole_var", arr, dt, "var", ddof=1, stored_name=arr_id)
        for ax in range(arr.ndim):
            add_red(f"{tag}_mean_ax{ax}", arr, dt, "mean", axis=ax, stored_name=arr_id)
            add_red(f"{tag}_var_ax{ax}", arr, dt, "var", axis=ax, ddof=1, stored_name=arr_id)
            add_red(f"{tag}_std_ax{ax}", arr, dt, "std", axis=ax, ddof=0, stored_name=arr_id)

    add_red("2d_7x13_slice_std", m_7x13, "f64", "std", view_kind="slice2d")
    add_red("2d_7x13_slice_ax1", m_7x13, "f64", "var", axis=1, ddof=1, view_kind="slice2d_rev")
    add_red("3d_3x4x5_slice_ax1", c_3x4x5, "f64", "mean", axis=1, view_kind="slice3d")

    # Empty axis shapes
    for tag, shape in [("0x4", (0, 4)), ("3x0", (3, 0)), ("0x0", (0, 0)), ("2x0x3", (2, 0, 3))]:
        emp = np.zeros(shape, dtype=np.float64)
        emp_id = pool.add(f"red_emp_{tag}", emp, "f64")
        for ax in range(len(shape)):
            add_red(f"emp_{tag}_mean_ax{ax}", emp, "f64", "mean", axis=ax, stored_name=emp_id)
            add_red(f"emp_{tag}_var_ax{ax}", emp, "f64", "var", axis=ax, ddof=1, stored_name=emp_id)

    return {
        "median_cases": median_cases,
        "quantile_cases": quantile_cases,
        "average_cases": average_cases,
        "histogram_cases": histogram_cases,
        "cov_cases": cov_cases,
        "reduction_cases": reduction_cases,
    }


def main() -> None:
    """Builds binary pool and writes deterministic JSON oracle manifests."""
    pool = BinaryPool()
    fft_1d = build_fft_1d(pool)
    fft_nd = build_fft_nd(pool)
    stats_oracle = build_stats_oracle(pool)

    INPUTS_BIN.write_bytes(pool.buf)
    INPUTS_JSON.write_text(json.dumps({"arrays": pool.records}, indent=2) + "\n")
    FFT_1D_JSON.write_text(json.dumps(fft_1d, indent=2) + "\n")
    FFT_ND_JSON.write_text(json.dumps(fft_nd, indent=2) + "\n")
    STATS_JSON.write_text(json.dumps(stats_oracle, indent=2) + "\n")


if __name__ == "__main__":
    main()
