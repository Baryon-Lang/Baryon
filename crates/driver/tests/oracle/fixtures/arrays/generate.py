"""Deterministic NumPy 2.5.5 oracle fixture generator for `crates/driver/tests/oracle/arrays/`.

Run from this directory (or anywhere, targeting this script) with:
    PYTHONDONTWRITEBYTECODE=1 uv run --with numpy==2.5.5 python3 generate.py

Writes `expected.json` in this directory containing expected `dtype`, `shape`, and little-endian
IEEE-754 / two's-complement / boolean byte payloads (`tobytes(order="C")`) for all differential
cases across:
- `views_and_stores`: `.T` & `reshape` views (#722) and masked list stores & `**=` (#723)
- `clip_nonzero_in`: one-bound & keyword `clip` (#724), arbitrary-rank `nonzero` (#725),
  and `x in a` / `x not in a` (#726)
- `reductions`: `prod`, `sum`, `min`, `max`, `mean`, `any`, `all` with `keepdims` and tuple axes
  (#707, #714, #715)
"""

from __future__ import annotations

import json
import math
from pathlib import Path
from typing import Any

import numpy as np

OUT_PATH = Path(__file__).resolve().parent / "expected.json"

assert np.__version__ == "2.5.5", f"expected numpy 2.5.5, got {np.__version__}"

DTYPE_NAMES = {
    np.dtype(np.float64): "f64",
    np.dtype(np.float32): "f32",
    np.dtype(np.int64): "i64",
    np.dtype(np.int32): "i32",
    np.dtype(np.uint8): "u8",
    np.dtype(np.bool_): "bool",
}


def rec(case: str, value: Any, *, dtype_override: str | None = None) -> dict[str, Any]:
    """Encode a NumPy array or scalar as a deterministic JSON record."""
    arr = np.asarray(value)
    dtype = dtype_override or DTYPE_NAMES[arr.dtype]
    if dtype_override is not None:
        np_dt = {
            "f64": np.float64,
            "f32": np.float32,
            "i64": np.int64,
            "i32": np.int32,
            "u8": np.uint8,
            "bool": np.bool_,
        }[dtype_override]
        arr = arr.astype(np_dt)
    return {
        "case": case,
        "dtype": dtype,
        "shape": list(arr.shape),
        "hex": np.ascontiguousarray(arr).tobytes(order="C").hex(),
    }


def build_views_and_stores() -> list[dict[str, Any]]:
    """Generate expected outputs for `.T`, `reshape`, masked list stores, and `**=`."""
    out: list[dict[str, Any]] = []

    # 1. .T and reshape views (#722)
    v1 = np.array([1.0, -0.0, 3.5, math.inf, -math.inf, math.nan], dtype=np.float64)
    out.append(rec("reshape_1d_to_2d_pos", v1.reshape(2, 3)))
    out.append(rec("reshape_1d_to_2d_tup", v1.reshape((3, 2))))

    v24 = np.arange(24, dtype=np.float64)
    out.append(rec("reshape_1d_to_3d", v24.reshape(2, 3, 4)))
    out.append(rec("reshape_1d_to_4d", v24.reshape(2, 3, 2, 2)))
    out.append(rec("reshape_1d_to_2d_inferred", v24.reshape(4, -1)))

    m23 = np.array([[10, 20, 30], [40, 50, 60]], dtype=np.int64)
    out.append(rec("reshape_2d_to_1d", m23.reshape(6)))
    out.append(rec("reshape_2d_to_2d", m23.reshape(3, 2)))
    out.append(rec("transpose_2d_i64", m23.T))

    c3 = np.arange(24, dtype=np.int64).reshape(2, 3, 4)
    out.append(rec("reshape_3d_to_2d", c3.reshape(4, 6)))
    out.append(rec("reshape_3d_to_4d", c3.reshape(2, 2, 3, 2)))

    d4 = np.arange(24, dtype=np.int32).reshape(2, 3, 2, 2)
    out.append(rec("reshape_4d_to_1d_i32", d4.reshape(24)))
    out.append(rec("reshape_4d_to_3d_i32", d4.reshape(4, 3, 2)))

    out.append(rec("view_f32_t", np.array([1.5, -2.5, 3.0, 0.25], dtype=np.float32).reshape(2, 2).T))
    out.append(rec("view_u8_t", np.array([1, 2, 3, 4, 5, 6], dtype=np.uint8).reshape(3, 2).T))
    out.append(rec("view_bool_t", np.array([True, False, False, True], dtype=np.bool_).reshape(2, 2).T))

    fm = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], dtype=np.float64)
    out.append(rec("fixed_t", fm.T))
    out.append(rec("fixed_reshape_2d", fm.reshape(3, 2)))
    out.append(rec("fixed_reshape_1d", fm.reshape(6)))

    z03 = np.zeros((0, 3), dtype=np.float64)
    out.append(rec("zero_03_to_0", z03.reshape(0)))
    out.append(rec("zero_03_to_05", z03.reshape(0, 5)))
    out.append(rec("zero_03_t", z03.T))

    z20 = np.zeros((2, 0), dtype=np.int64)
    out.append(rec("zero_20_to_0", z20.reshape(0)))
    out.append(rec("zero_20_to_020", z20.reshape(0, 2, 0)))
    out.append(rec("zero_20_t", z20.T))

    z0 = np.zeros(0, dtype=np.int32)
    out.append(rec("zero_0_to_03", z0.reshape(0, 3)))
    out.append(rec("zero_0_to_203", z0.reshape(2, 0, 3)))

    # Chained .T / reshape / strided views
    out.append(rec("chain_reshape_t", v24.reshape(6, 4).T))
    out.append(rec("chain_t_copy_reshape_1d", m23.T.copy().reshape(6)))
    out.append(rec("chain_t_copy_reshape_2d", m23.T.copy().reshape(2, 3)))

    g45 = np.arange(20, dtype=np.float64).reshape(4, 5)
    out.append(rec("slice_rev_stride_t", g45[::-1, ::2].T))
    out.append(rec("slice_sub_stride_t", g45[1:4, 1::2].T))
    out.append(rec("slice_rev_stride_t_copy_reshape", g45[::-1, ::2].T.copy().reshape(2, 6)))
    out.append(rec("expr_reshape_t", (g45 + 1.5).reshape(5, 4).T))

    # Aliasing / mutation through views and independent copies
    p = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], dtype=np.float64)
    p.T[0, 1] = 50.0
    out.append(rec("mut_t_elem_parent", p.copy()))
    out.append(rec("mut_t_elem_view", p.T.copy()))
    p[0, 2] = 99.0
    out.append(rec("mut_parent_in_t", p.T.copy()))
    p.T[1, :] += 10.0
    out.append(rec("mut_t_slice_add_parent", p.copy()))
    cp = p.T.copy()
    cp[0, 0] = -999.0
    out.append(rec("copy_t_parent_unchanged", p.copy()))
    out.append(rec("copy_t_copy_changed", cp))

    flat = np.array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0], dtype=np.float64)
    flat.reshape(2, 3)[1, :] = -1.0
    out.append(rec("mut_reshape_row_parent", flat.copy()))
    flat[2] = 42.0
    out.append(rec("mut_parent_in_reshape", flat.reshape(2, 3).copy()))
    flat.reshape(3, 2).T[0, 0] = 77.0
    out.append(rec("mut_inout_reshape_t_parent", flat.copy()))
    flat_cp = flat.reshape(2, 3).copy()
    flat_cp[0, 0] = -555.0
    out.append(rec("copy_reshape_parent_unchanged", flat.copy()))
    out.append(rec("copy_reshape_copy_changed", flat_cp))

    # 2. Masked list stores & **= (#723)
    s1 = np.array([1.0, -2.0, 3.0, -4.0, 5.0], dtype=np.float64)
    s1[s1 < 0.0] = [20.0, 40.0]
    out.append(rec("store_1d_list_lit", s1.copy()))
    s1[np.array([True, False, False, True, False])] = [7.0, 8.0]
    out.append(rec("store_1d_list_var", s1.copy()))
    s1[s1 > 10.0] = [0.5]
    out.append(rec("store_1d_list_single_bcast", s1.copy()))
    s1[s1 > 100.0] = []
    out.append(rec("store_1d_all_false_empty", s1.copy()))
    s1[np.array([True, True, True, True, True])] = [1.0, 2.0, 3.0, 4.0, 5.0]
    out.append(rec("store_1d_all_true", s1.copy()))

    si = np.array([10, 20, 30, 40], dtype=np.int64)
    si[si >= 20] = [1, 2, 3]
    out.append(rec("store_1d_i64_list", si))

    su = np.array([1, 2, 3, 4], dtype=np.uint8)
    su[su > np.uint8(2)] = [np.uint8(9), np.uint8(8)]
    out.append(rec("store_1d_u8_list", su))

    sb = np.array([True, False, True, False], dtype=np.bool_)
    sb[~sb] = [True, True]
    out.append(rec("store_1d_bool_list", sb))

    s2 = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], dtype=np.float64)
    s2[s2 % 2.0 == 0.0] = [10.0, 20.0, 30.0]
    out.append(rec("store_2d_elem_list", s2.copy()))
    s2[np.array([True, False])] = [[9.0, 8.0, 7.0]]
    out.append(rec("store_2d_row_nested_lit", s2.copy()))
    s2[np.array([True, True])] = [[-1.0, -2.0, -3.0], [-4.0, -5.0, -6.0]]
    out.append(rec("store_2d_row_nested_var", s2.copy()))
    s2[np.array([True, False])] = [100.0, 200.0, 300.0]
    out.append(rec("store_2d_row_bcast_1d", s2.copy()))

    s3 = np.array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]], dtype=np.int64)
    s3[s3 > 4] = [50, 60, 70, 80]
    out.append(rec("store_3d_elem_list", s3.copy()))
    s3[np.array([False, True])] = [[[11, 12], [13, 14]]]
    out.append(rec("store_3d_row_nested_list", s3.copy()))

    sv = np.array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0], dtype=np.float64)
    sv[::2][np.array([True, False, True])] = [10.0, 30.0]
    out.append(rec("store_slice_mask_list", sv))

    sm = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], dtype=np.float64)
    sm.T[np.array([True, False, True])] = [[11.0, 14.0], [13.0, 16.0]]
    out.append(rec("store_transpose_row_mask_list", sm.copy()))
    sm2 = np.array([[1.0, 2.0], [3.0, 4.0]], dtype=np.float64)
    sm2.T[sm2.T > 2.0] = [30.0, 40.0]
    out.append(rec("store_transpose_elem_mask_list", sm2))

    # Masked **=
    p1 = np.array([2.0, -2.0, 0.0, 4.0, 9.0, math.nan], dtype=np.float64)
    p1[np.array([True, False, False, False, False, False])] **= 3.0
    p1[np.array([False, True, False, False, False, False])] **= 0.0
    p1[np.array([False, False, True, False, False, False])] **= 0.0
    p1[np.array([False, False, False, True, False, False])] **= -1.0
    p1[np.array([False, False, False, False, True, False])] **= 0.5
    p1[np.array([False, False, False, False, False, True])] **= 0.0
    out.append(rec("pow_1d_f64_edges", p1))

    pf = np.array([-4.0, 4.0], dtype=np.float64)
    pf[pf < 0.0] **= 0.5
    out.append(rec("pow_1d_neg_frac", pf))

    pa = np.array([2.0, 3.0, 4.0, 5.0], dtype=np.float64)
    pa[np.array([True, False, True, False])] **= np.array([3.0, 0.5], dtype=np.float64)
    out.append(rec("pow_1d_array_rhs", pa))

    pf32 = np.array([2.0, 4.0, 9.0], dtype=np.float32)
    pf32[pf32 > np.float32(2.0)] **= np.float32(0.5)
    out.append(rec("pow_1d_f32", pf32))

    pi64 = np.array([0, -2, 3, 5], dtype=np.int64)
    pi64[np.array([True, True, False, True])] **= np.array([0, 3, 2], dtype=np.int64)
    out.append(rec("pow_1d_i64_arr", pi64))

    pi32 = np.array([2, -3, 4], dtype=np.int32)
    pi32[pi32 != np.int32(0)] **= np.int32(2)
    out.append(rec("pow_1d_i32", pi32))

    pu8 = np.array([2, 3, 4], dtype=np.uint8)
    pu8[pu8 > np.uint8(2)] **= np.uint8(3)
    out.append(rec("pow_1d_u8", pu8))

    p2 = np.array([[1.0, 2.0], [3.0, 4.0]], dtype=np.float64)
    p2[p2 > 1.5] **= 2.0
    p2[np.array([True, False])] **= np.array([[3.0, 2.0]], dtype=np.float64)
    out.append(rec("pow_2d_elem_and_row", p2))

    p3 = np.array([[[2, 3], [4, 5]], [[6, 7], [8, 9]]], dtype=np.int64)
    p3[p3 % 2 == 0] **= 2
    out.append(rec("pow_3d_i64", p3))

    p1_af = np.array([1.0, 2.0], dtype=np.float64)
    p1_af[p1_af > 10.0] **= 2.0
    out.append(rec("pow_all_false", p1_af))

    pv = np.array([2.0, 3.0, 4.0, 5.0], dtype=np.float64)
    pv[::2][np.array([True, True])] **= 3.0
    out.append(rec("pow_slice_view", pv))

    pm = np.array([[2.0, 3.0], [4.0, 5.0]], dtype=np.float64)
    pm.T[pm.T > 2.0] **= 2.0
    out.append(rec("pow_transpose_view", pm))

    return out


def build_clip_nonzero_in() -> list[dict[str, Any]]:
    """Generate expected outputs for `clip`, `nonzero`, and `in` / `not in`."""
    out: list[dict[str, Any]] = []

    # 3. One-bound & keyword clip (#724)
    a = np.array([-math.inf, -3.5, -0.0, 0.0, 0.5, 2.5, math.inf, math.nan], dtype=np.float64)
    out.append(rec("clip_pos_both", a.clip(-1.0, 1.5)))
    out.append(rec("clip_pos_one", a.clip(0.0)))
    out.append(rec("clip_pos_lo_none", a.clip(0.0, None)))
    out.append(rec("clip_pos_none_hi", a.clip(None, 1.0)))
    cp = a.clip()
    out.append(rec("clip_copy", cp))
    cp[0] = 42.0
    out.append(rec("clip_copy_parent_unchanged", a))
    out.append(rec("clip_kw_both", a.clip(min=-1.0, max=1.5)))
    out.append(rec("clip_kw_swapped", a.clip(max=1.5, min=-1.0)))
    out.append(rec("clip_kw_min_only", a.clip(min=0.0)))
    out.append(rec("clip_kw_max_only", a.clip(max=1.0)))
    out.append(rec("clip_mixed_pos_kw", a.clip(-1.0, max=1.5)))
    out.append(rec("clip_kw_min_none", a.clip(min=None, max=1.0)))
    out.append(rec("clip_kw_max_none", a.clip(min=0.0, max=None)))
    out.append(rec("clip_kw_none_none", a.clip(min=None, max=None)))

    lo_hi = np.array([-5.0, 0.5, 5.0, math.nan], dtype=np.float64)
    out.append(rec("clip_lo_gt_hi", lo_hi.clip(2.0, -1.0)))
    out.append(rec("clip_lo_gt_hi_kw", np.array([-5.0, 0.5, 5.0]).clip(min=2.0, max=-1.0)))

    sz = np.array([-0.0, 0.0, -1.0, 1.0], dtype=np.float64)
    out.append(rec("clip_neg_zero_bounds", sz.clip(-0.0, -0.0)))
    out.append(rec("clip_pos_zero_bound", sz.clip(0.0, 1.0)))
    out.append(rec("clip_one_max_neg0", sz.clip(None, -0.0)))
    out.append(rec("clip_one_max_pos0", sz.clip(max=0.0)))

    nf = np.array([-math.inf, 0.0, 5.0], dtype=np.float64)
    out.append(rec("clip_nan_lo", nf.clip(math.nan, 2.0)))
    out.append(rec("clip_nan_hi", nf.clip(0.0, math.nan)))
    out.append(rec("clip_nan_kw_min", nf.clip(min=math.nan)))
    out.append(rec("clip_nan_kw_max", nf.clip(max=math.nan)))

    ib = np.array([-math.inf, -1.0, 1.0, math.inf], dtype=np.float64)
    out.append(rec("clip_inf_bounds", ib.clip(-math.inf, math.inf)))
    out.append(rec("clip_inf_crossed", ib.clip(math.inf, -math.inf)))

    ni64 = np.array([-10, 0, 5, 20], dtype=np.int64)
    out.append(rec("clip_i64_int", ni64.clip(-2, 10)))
    out.append(rec("clip_i64_min", ni64.clip(min=0)))
    out.append(rec("clip_i64_none_float", ni64.clip(None, 4.5)))
    out.append(rec("clip_i64_min_float", ni64.clip(min=2.5)))

    ni32 = np.array([-10, 0, 5, 20], dtype=np.int32)
    out.append(rec("clip_i32_bounds", ni32.clip(np.int32(-2), np.int32(10))))
    out.append(rec("clip_i32_max", ni32.clip(max=np.int32(4))))
    out.append(rec("clip_i32_float_promo", ni32.clip(None, 4.5)))

    nu8 = np.array([0, 5, 10, 250], dtype=np.uint8)
    out.append(rec("clip_u8_bounds", nu8.clip(np.uint8(3), np.uint8(200))))
    out.append(rec("clip_u8_min", nu8.clip(min=np.uint8(8))))
    out.append(rec("clip_u8_max", nu8.clip(max=np.uint8(10))))

    nf32 = np.array([-3.5, -0.0, 0.0, 1.5, math.inf, math.nan], dtype=np.float32)
    out.append(rec("clip_f32_bounds", nf32.clip(np.float32(-1.0), np.float32(1.0))))
    out.append(rec("clip_f32_min", nf32.clip(min=np.float32(0.0))))

    g2 = np.array([[1.0, 5.0, -3.0], [0.5, -0.0, math.nan]], dtype=np.float64)
    out.append(rec("clip_2d", g2.clip(0.0, 2.0)))
    out.append(rec("clip_2d_t", g2.T.clip(0.0, 2.0)))
    out.append(rec("clip_2d_strided", g2[::-1, ::2].clip(min=0.0)))

    g3 = np.array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]], dtype=np.int64)
    out.append(rec("clip_3d_i64", g3.clip(2, 6)))

    out.append(rec("clip_empty_1d", np.zeros(0, dtype=np.float64).clip(0.0, 1.0)))
    out.append(rec("clip_empty_2d_i32", np.zeros((0, 3), dtype=np.int32).clip(min=np.int32(1))))
    out.append(rec("clip_empty_2d_copy", np.zeros((2, 0), dtype=np.float64).clip()))

    # 4. Arbitrary-rank nonzero (#725)
    for tag, arr in [
        ("nz_1d_f64", np.array([0.0, -0.0, 3.0, math.nan, math.inf, -math.inf, 5e-324])),
        ("nz_1d_f32", np.array([0.0, -0.0, 1.5, math.nan], dtype=np.float32)),
        ("nz_1d_i64", np.array([0, -5, 0, 7], dtype=np.int64)),
        ("nz_1d_i32", np.array([0, 1, 0, -2], dtype=np.int32)),
        ("nz_1d_u8", np.array([0, 1, 0, 255], dtype=np.uint8)),
        ("nz_1d_bool", np.array([False, True, False, True], dtype=np.bool_)),
        ("nz_2d_f64", np.array([[0.0, -0.0, 1.5], [math.nan, 0.0, -math.inf]])),
        ("nz_2d_all_zero", np.zeros((2, 3), dtype=np.int32)),
        ("nz_2d_all_nz", np.array([[1, 2], [3, 4]], dtype=np.int64)),
        ("nz_3d_bool", np.array([[[False, True], [False, False]], [[True, False], [False, True]]])),
        ("nz_empty_1d", np.zeros(0, dtype=np.float64)),
        ("nz_empty_2d", np.zeros((0, 3), dtype=np.int64)),
        ("nz_empty_3d", np.zeros((2, 0, 3), dtype=np.bool_)),
    ]:
        for axis_idx, part in enumerate(arr.nonzero()):
            out.append(rec(f"{tag}_d{axis_idx}", part.astype(np.int64)))

    s3 = np.zeros((2, 2, 2), dtype=np.uint8)
    s3[1, 0, 1] = 9
    for axis_idx, part in enumerate(s3.nonzero()):
        out.append(rec(f"nz_3d_single_d{axis_idx}", part.astype(np.int64)))

    d4 = np.zeros((2, 2, 2, 2), dtype=np.int32)
    d4[0, 1, 0, 1] = -3
    d4[1, 0, 1, 0] = 7
    for axis_idx, part in enumerate(d4.nonzero()):
        out.append(rec(f"nz_4d_i32_d{axis_idx}", part.astype(np.int64)))

    nz_m = np.array([[0.0, 1.0, 0.0], [-0.0, 2.0, 3.0], [4.0, 0.0, -0.0]], dtype=np.float64)
    for axis_idx, part in enumerate(nz_m.T.nonzero()):
        out.append(rec(f"nz_2d_t_d{axis_idx}", part.astype(np.int64)))
    for axis_idx, part in enumerate(nz_m[::-1, ::2].nonzero()):
        out.append(rec(f"nz_2d_strided_d{axis_idx}", part.astype(np.int64)))

    nz_c = np.arange(12, dtype=np.int64).reshape(2, 2, 3)
    for axis_idx, part in enumerate(nz_c[:, ::-1, ::2].nonzero()):
        out.append(rec(f"nz_3d_strided_d{axis_idx}", part.astype(np.int64)))

    # 5. x in a and x not in a (#726)
    i64_min = -9223372036854775808
    i64_max = 9223372036854775807
    ai64 = np.array([i64_min, 0, i64_max], dtype=np.int64)
    out.append(rec("in_i64_min", np.bool_(i64_min in ai64)))
    out.append(rec("in_i64_max", np.bool_(i64_max in ai64)))
    out.append(rec("in_i64_miss", np.bool_(1 in ai64)))
    out.append(rec("notin_i64_miss", np.bool_(1 not in ai64)))

    ai32 = np.array([-10, 5, 42], dtype=np.int32)
    out.append(rec("in_i32_hit", np.bool_(np.int32(5) in ai32)))
    out.append(rec("notin_i32_miss", np.bool_(np.int32(99) not in ai32)))
    out.append(rec("in_i32_int_promo", np.bool_(5 in ai32)))

    au8 = np.array([0, 12, 255], dtype=np.uint8)
    out.append(rec("in_u8_255", np.bool_(np.uint8(255) in au8)))
    out.append(rec("in_u8_neg", np.bool_(-1 in au8)))
    out.append(rec("in_u8_over", np.bool_(300 in au8)))
    out.append(rec("notin_u8_255", np.bool_(255 not in au8)))

    af64 = np.array([0.0, 2.0, -math.inf, math.inf, math.nan], dtype=np.float64)
    out.append(rec("in_neg_zero_in_pos_zero", np.bool_(-0.0 in np.array([0.0]))))
    out.append(rec("in_pos_zero_in_neg_zero", np.bool_(0.0 in np.array([-0.0]))))
    out.append(rec("in_nan_in_nan", np.bool_(math.nan in np.array([math.nan, 1.0]))))
    out.append(rec("notin_nan_in_nan", np.bool_(math.nan not in np.array([math.nan, 1.0]))))
    out.append(rec("in_inf", np.bool_(math.inf in af64)))
    out.append(rec("in_neg_inf", np.bool_(-math.inf in af64)))
    out.append(rec("in_int_in_f64", np.bool_(2 in af64)))
    out.append(rec("in_float_in_i64", np.bool_(2.0 in np.array([1, 2], dtype=np.int64))))
    out.append(rec("in_frac_in_i64", np.bool_(2.5 in np.array([1, 2], dtype=np.int64))))

    af32 = np.array([0.1, 0.5], dtype=np.float32)
    out.append(rec("in_f32_exact", np.bool_(np.float32(0.1) in af32)))
    out.append(rec("in_f32_f64_lit", np.bool_(0.5 in af32)))
    out.append(rec("in_f32_nan", np.bool_(math.nan in np.array([math.nan], dtype=np.float32))))

    ab = np.array([False, True], dtype=np.bool_)
    out.append(rec("in_bool_true", np.bool_(True in ab)))
    out.append(rec("notin_bool_false", np.bool_(False not in np.array([True, True]))))
    out.append(rec("in_zero_in_bool", np.bool_(0 in ab)))

    m2 = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], dtype=np.float64)
    out.append(rec("in_slice_miss", np.bool_(4.0 in m2[0, :])))
    out.append(rec("in_slice_hit", np.bool_(3.0 in m2[0, :])))
    out.append(rec("in_transpose", np.bool_(5.0 in m2.T)))
    out.append(rec("in_reshape", np.bool_(6.0 in m2.reshape(3, 2))))
    out.append(rec("in_strided_miss", np.bool_(2.0 in m2[::-1, ::2])))

    d3_in = np.arange(8, dtype=np.int64).reshape(2, 2, 2)
    out.append(rec("in_3d_hit", np.bool_(7 in d3_in)))
    out.append(rec("notin_3d_miss", np.bool_(8 not in d3_in)))

    d4_in = np.arange(16, dtype=np.int32).reshape(2, 2, 2, 2)
    out.append(rec("in_4d_i32_hit", np.bool_(np.int32(15) in d4_in)))
    out.append(rec("notin_4d_i32_miss", np.bool_(np.int32(16) not in d4_in)))

    e0_f = np.zeros(0, dtype=np.float64)
    out.append(rec("in_empty_1d", np.bool_(0.0 in e0_f)))
    out.append(rec("notin_empty_1d", np.bool_(0.0 not in e0_f)))
    out.append(rec("notin_empty_nan", np.bool_(math.nan not in e0_f)))
    out.append(rec("in_empty_2d_i64", np.bool_(0 in np.zeros((0, 3), dtype=np.int64))))
    out.append(rec("in_empty_2d_bool", np.bool_(False in np.zeros((2, 0), dtype=np.bool_))))

    return out


def build_reductions() -> list[dict[str, Any]]:
    """Generate expected outputs for `prod`, `keepdims`, tuple axes, and reductions."""
    out: list[dict[str, Any]] = []

    # 1D
    v1 = np.array([1.5, -2.0, 0.25, -0.0, 3.0, 0.5, 1.25, 0.75, 2.0, 0.125], dtype=np.float64)
    out.append(rec("r1_prod", v1.prod()))
    out.append(rec("r1_sum", v1.sum()))
    out.append(rec("r1_min", v1.min()))
    out.append(rec("r1_max", v1.max()))
    out.append(rec("r1_mean", v1.mean()))
    out.append(rec("r1_prod_kd", v1.prod(keepdims=True)))
    out.append(rec("r1_sum_kd", v1.sum(keepdims=True)))
    out.append(rec("r1_min_kd", v1.min(keepdims=True)))
    out.append(rec("r1_max_kd", v1.max(keepdims=True)))
    out.append(rec("r1_mean_kd", v1.mean(keepdims=True)))
    out.append(rec("r1_prod_ax0", v1.prod(axis=0)))
    out.append(rec("r1_prod_neg1_kd", v1.prod(axis=-1, keepdims=True)))
    out.append(rec("r1_sum_tup0_kd", v1.sum(axis=(0,), keepdims=True)))

    vi = np.array([2, -3, 4, 5], dtype=np.int64)
    out.append(rec("r1_i64_prod", vi.prod()))
    out.append(rec("r1_i64_sum", vi.sum()))
    out.append(rec("r1_i64_min", vi.min()))
    out.append(rec("r1_i64_max", vi.max()))
    out.append(rec("r1_i64_mean", vi.mean()))

    vb = np.array([True, False, True], dtype=np.bool_)
    out.append(rec("r1_bool_prod", np.int64(vb.prod())))
    out.append(rec("r1_bool_sum", np.int64(vb.sum())))
    out.append(rec("r1_bool_min", vb.min()))
    out.append(rec("r1_bool_max", vb.max()))
    out.append(rec("r1_bool_any", vb.any()))
    out.append(rec("r1_bool_all", vb.all()))
    out.append(rec("r1_bool_tt_prod", np.int64(np.array([True, True]).prod())))
    out.append(rec("r1_bool_tt_all", np.array([True, True]).all()))
    out.append(rec("r1_bool_ff_any", np.array([False, False]).any()))

    # 2D floats (3, 12) for pairwise + non-last axis order
    a2 = np.zeros((3, 12), dtype=np.float64)
    for i in range(3):
        for j in range(12):
            a2[i, j] = 0.85 + 0.03 * i + 0.02 * j - (0.05 if (i + j) % 3 == 0 else 0.0)
    out.append(rec("r2_prod", a2.prod()))
    out.append(rec("r2_prod_ax0", a2.prod(axis=0)))
    out.append(rec("r2_prod_ax1", a2.prod(axis=1)))
    out.append(rec("r2_prod_ax1_kf", a2.prod(axis=1, keepdims=False)))
    out.append(rec("r2_prod_ax_neg1", a2.prod(axis=-1)))
    out.append(rec("r2_prod_ax0_kd", a2.prod(axis=0, keepdims=True)))
    out.append(rec("r2_prod_ax1_kd", a2.prod(axis=1, keepdims=True)))
    out.append(rec("r2_prod_kd", a2.prod(keepdims=True)))
    out.append(rec("r2_sum_ax0", a2.sum(axis=0)))
    out.append(rec("r2_sum_ax1", a2.sum(axis=1)))
    out.append(rec("r2_sum_tup01", a2.sum(axis=(0, 1))))
    out.append(rec("r2_sum_ax1_kd", a2.sum(axis=1, keepdims=True)))
    out.append(rec("r2_min_ax0_kd", a2.min(axis=0, keepdims=True)))
    out.append(rec("r2_max_neg1_kd", a2.max(axis=-1, keepdims=True)))
    out.append(rec("r2_mean_ax0", a2.mean(axis=0)))
    out.append(rec("r2_mean_ax1_kd", a2.mean(axis=1, keepdims=True)))
    out.append(rec("r2_mean_tup01_kd", a2.mean(axis=(0, 1), keepdims=True)))
    mask2 = a2 > 0.9
    out.append(rec("r2_bool_any", mask2.any()))
    out.append(rec("r2_bool_all", mask2.all()))
    out.append(rec("r2_bool_prod_ax0", mask2.prod(axis=0).astype(np.int64)))
    out.append(rec("r2_bool_sum_ax1_kd", mask2.sum(axis=1, keepdims=True).astype(np.int64)))

    # 3D floats (3, 4, 5)
    a3 = np.zeros((3, 4, 5), dtype=np.float64)
    for i in range(3):
        for j in range(4):
            for k in range(5):
                a3[i, j, k] = 0.7 + 0.05 * i - 0.03 * j + 0.04 * k
    out.append(rec("r3_prod_ax0", a3.prod(axis=0)))
    out.append(rec("r3_prod_ax1", a3.prod(axis=1)))
    out.append(rec("r3_prod_ax_neg1", a3.prod(axis=-1)))
    out.append(rec("r3_sum_ax1_kd", a3.sum(axis=1, keepdims=True)))
    out.append(rec("r3_min_ax0", a3.min(axis=0)))
    out.append(rec("r3_max_ax_neg2", a3.max(axis=-2)))
    out.append(rec("r3_mean_ax2", a3.mean(axis=2)))
    out.append(rec("r3_prod_tup02", a3.prod(axis=(0, 2))))
    out.append(rec("r3_prod_tup20", a3.prod(axis=(2, 0))))
    out.append(rec("r3_sum_tup_neg1_0_kd", a3.sum(axis=(-1, 0), keepdims=True)))
    out.append(rec("r3_min_tup01", a3.min(axis=(0, 1))))
    out.append(rec("r3_max_tup12_kd", a3.max(axis=(1, 2), keepdims=True)))
    out.append(rec("r3_mean_tup01", a3.mean(axis=(0, 1))))
    out.append(rec("r3_prod_tup012", a3.prod(axis=(0, 1, 2))))
    out.append(rec("r3_prod_tup012_kd", a3.prod(axis=(0, 1, 2), keepdims=True)))
    out.append(rec("r3_sum_tup02_kf", a3.sum(axis=(0, 2), keepdims=False)))
    fx = np.array([[[1.5, -2.0, 0.5], [0.25, 4.0, -1.0]], [[2.0, 0.5, -0.5], [1.0, -1.5, 3.0]]])
    out.append(rec("rfx_prod", fx.prod()))
    out.append(rec("rfx_prod_ax0", fx.prod(axis=0)))
    out.append(rec("rfx_sum_tup02", fx.sum(axis=(0, 2))))

    # 4D floats (2, 3, 2, 4) and i32 / u8 / bool (2, 2, 2, 3)
    a4 = np.zeros((2, 3, 2, 4), dtype=np.float64)
    for i in range(2):
        for j in range(3):
            for k in range(2):
                for m in range(4):
                    a4[i, j, k, m] = 0.8 + 0.04 * i + 0.02 * j - 0.03 * k + 0.015 * m
    out.append(rec("r4_prod", a4.prod()))
    out.append(rec("r4_prod_tup02", a4.prod(axis=(0, 2))))
    out.append(rec("r4_prod_tup13_kd", a4.prod(axis=(1, 3), keepdims=True)))
    out.append(rec("r4_prod_all", a4.prod(axis=(0, 1, 2, 3))))
    out.append(rec("r4_sum_tup03", a4.sum(axis=(0, 3))))
    out.append(rec("r4_sum_tup123_kd", a4.sum(axis=(1, 2, 3), keepdims=True)))
    out.append(rec("r4_sum_tup_neg1_0", a4.sum(axis=(-1, 0))))
    out.append(rec("r4_min_tup02_kd", a4.min(axis=(0, 2), keepdims=True)))
    out.append(rec("r4_max_tup1_neg1", a4.max(axis=(1, -1))))
    out.append(rec("r4_mean_tup013", a4.mean(axis=(0, 1, 3))))

    a4_i32 = (np.arange(24, dtype=np.int32) % 5 + 1).reshape(2, 2, 2, 3)
    # Baryon keeps i32 for sum/prod on i32 (documented in array-methods.md).
    out.append(rec("r4_i32_prod_tup02", a4_i32.prod(axis=(0, 2)), dtype_override="i32"))
    out.append(rec("r4_i32_sum_tup13", a4_i32.sum(axis=(1, 3)), dtype_override="i32"))

    a4_u8 = (np.arange(24, dtype=np.uint8) % 3 + np.uint8(1)).reshape(2, 2, 2, 3)
    # Baryon keeps u8 for sum/prod on u8 (documented in array-methods.md).
    out.append(rec("r4_u8_prod_tup01", a4_u8.prod(axis=(0, 1)), dtype_override="u8"))
    out.append(rec("r4_u8_sum_tup23", a4_u8.sum(axis=(2, 3)), dtype_override="u8"))

    a4_b = (np.arange(24) % 3 != 0).reshape(2, 2, 2, 3)
    out.append(rec("r4_bool_prod_tup02", a4_b.prod(axis=(0, 2)).astype(np.int64)))
    out.append(rec("r4_bool_sum_tup13", a4_b.sum(axis=(1, 3)).astype(np.int64)))
    out.append(rec("r4_bool_any", a4_b.any()))
    out.append(rec("r4_bool_all", a4_b.all()))

    # Views (.T, strided slices, reshape)
    out.append(rec("rv_t_prod_ax0", a2.T.prod(axis=0)))
    out.append(rec("rv_t_sum_ax1_kd", a2.T.sum(axis=1, keepdims=True)))
    out.append(rec("rv_t_mean_ax0", a2.T.mean(axis=0)))
    out.append(rec("rv_slice2_prod_ax1", a2[::-1, ::2].prod(axis=1)))
    out.append(rec("rv_slice2_sum_ax0_kd", a2[::-1, ::2].sum(axis=0, keepdims=True)))
    out.append(rec("rv_slice3_sum_tup02", a3[:, ::-1, ::2].sum(axis=(0, 2))))
    out.append(rec("rv_slice3_prod_tup12_kd", a3[:, ::-1, ::2].prod(axis=(1, 2), keepdims=True)))
    flat12 = np.arange(1, 13, dtype=np.float64) * 0.25
    out.append(rec("rv_reshape2_prod_ax1", flat12.reshape(3, 4).prod(axis=1)))
    out.append(rec("rv_reshape3_sum_tup02_kd", flat12.reshape(2, 2, 3).sum(axis=(0, 2), keepdims=True)))

    # Empty reductions along zero-length axes
    e0 = np.zeros(0, dtype=np.float64)
    out.append(rec("re_0_prod", e0.prod()))
    out.append(rec("re_0_sum", e0.sum()))
    out.append(rec("re_0_prod_kd", e0.prod(keepdims=True)))
    out.append(rec("re_0_sum_kd", e0.sum(keepdims=True)))

    e0b = np.zeros(0, dtype=np.bool_)
    out.append(rec("re_0b_prod", np.int64(e0b.prod())))
    out.append(rec("re_0b_sum", np.int64(e0b.sum())))
    out.append(rec("re_0b_any", e0b.any()))
    out.append(rec("re_0b_all", e0b.all()))

    e03 = np.zeros((0, 3), dtype=np.float64)
    out.append(rec("re_03_prod_ax0", e03.prod(axis=0)))
    out.append(rec("re_03_prod_ax1", e03.prod(axis=1)))
    out.append(rec("re_03_sum_ax0_kd", e03.sum(axis=0, keepdims=True)))
    out.append(rec("re_03_sum_ax1", e03.sum(axis=1)))

    e203 = np.zeros((2, 0, 3), dtype=np.float64)
    out.append(rec("re_203_prod_ax1", e203.prod(axis=1)))
    out.append(rec("re_203_prod_tup01", e203.prod(axis=(0, 1))))
    out.append(rec("re_203_prod_tup12", e203.prod(axis=(1, 2))))
    out.append(rec("re_203_prod_tup02", e203.prod(axis=(0, 2))))
    out.append(rec("re_203_prod_ax1_kd", e203.prod(axis=1, keepdims=True)))
    out.append(rec("re_203_sum_tup01", e203.sum(axis=(0, 1))))
    out.append(rec("re_203_sum_tup12", e203.sum(axis=(1, 2))))
    out.append(rec("re_203_min_ax2", e203.min(axis=2)))

    e20b = np.zeros((2, 0), dtype=np.bool_)
    out.append(rec("re_20b_prod_ax1", e20b.prod(axis=1).astype(np.int64)))
    out.append(rec("re_20b_sum_ax0", e20b.sum(axis=0).astype(np.int64)))
    out.append(rec("re_20b_any", e20b.any()))
    out.append(rec("re_20b_all", e20b.all()))

    # Special float edge values + f32
    f32a = np.array([[1.25, -0.5, 2.0], [0.5, 4.0, -1.5]], dtype=np.float32)
    out.append(rec("rf32_prod", f32a.prod()))
    out.append(rec("rf32_prod_ax1", f32a.prod(axis=1)))
    out.append(rec("rf32_sum_ax0_kd", f32a.sum(axis=0, keepdims=True)))
    out.append(rec("rf32_mean_ax1", f32a.mean(axis=1)))
    out.append(rec("rf32_min_ax0", f32a.min(axis=0)))
    out.append(rec("rf32_max_ax1", f32a.max(axis=1)))

    nz_prod = np.array([[-0.0, 2.0], [3.0, -0.0]], dtype=np.float64)
    out.append(rec("rz_prod_ax1", nz_prod.prod(axis=1)))
    out.append(rec("rz_sum_neg0", np.array([-0.0, -0.0], dtype=np.float64).sum()))
    all_neg0 = np.full((2, 3), -0.0, dtype=np.float64)
    out.append(rec("rz_min_all_neg0", all_neg0.min(axis=1)))
    out.append(rec("rz_sum_all_neg0", all_neg0.sum(axis=(0, 1))))

    edge = np.array([[1.0, math.nan, 2.0], [math.inf, -math.inf, 0.0]], dtype=np.float64)
    out.append(rec("redge_prod_ax1", edge.prod(axis=1)))
    out.append(rec("redge_sum_ax1", edge.sum(axis=1)))
    out.append(rec("redge_min_ax1", edge.min(axis=1)))
    out.append(rec("redge_max_ax1", edge.max(axis=1)))
    out.append(rec("redge_mean_ax1", edge.mean(axis=1)))
    out.append(rec("redge_prod_pos_inf", np.array([1.0, math.inf, 2.0]).prod()))
    out.append(rec("redge_prod_neg_inf", np.array([-2.0, math.inf]).prod()))

    return out


def format_manifest(payload: dict[str, Any]) -> str:
    """Serialize `payload` deterministically with one compact line per oracle case."""
    lines = ["{", f'  "numpy": {json.dumps(payload["numpy"])},', '  "suites": {']
    suite_items = list(payload["suites"].items())
    for s_idx, (suite_name, cases) in enumerate(suite_items):
        lines.append(f'    {json.dumps(suite_name)}: [')
        for c_idx, case in enumerate(cases):
            comma = "," if c_idx + 1 < len(cases) else ""
            lines.append(f"      {json.dumps(case, separators=(',', ':'))}{comma}")
        suite_comma = "," if s_idx + 1 < len(suite_items) else ""
        lines.append(f"    ]{suite_comma}")
    lines.append("  }")
    lines.append("}")
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write `expected.json` deterministically."""
    with np.errstate(invalid="ignore"):
        payload = {
            "numpy": np.__version__,
            "suites": {
                "views_and_stores": build_views_and_stores(),
                "clip_nonzero_in": build_clip_nonzero_in(),
                "reductions": build_reductions(),
            },
        }
    OUT_PATH.write_text(format_manifest(payload), encoding="utf-8")
    total = sum(len(cases) for cases in payload["suites"].values())
    print(f"wrote {OUT_PATH} ({OUT_PATH.stat().st_size} bytes, {total} cases)")


if __name__ == "__main__":
    main()
