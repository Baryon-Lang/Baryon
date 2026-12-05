"""Deterministic fixture generator for the HDF5 (`h5by`) oracle differential suite.

Run with:
    uv run --with numpy==2.5.5 --with h5py==3.16.0 python3 generate.py
"""

from __future__ import annotations

import hashlib
import json
import os
import tempfile
from pathlib import Path
from typing import Any

import h5py
import numpy as np

HERE = Path(__file__).resolve().parent


def fnv1a64(data: bytes) -> str:
    """Computes the 64-bit FNV-1a digest of `data` as 16 lowercase hex chars."""
    digest = 0xCBF29CE484222325
    for byte in data:
        digest = ((digest ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{digest:016x}"


def sha256_hex(data: bytes) -> str:
    """Computes the SHA-256 hex digest of `data`."""
    return hashlib.sha256(data).hexdigest()


def array_hex(arr: np.ndarray) -> str:
    """Returns little-endian native-order bytes as lowercase hex for an ndarray."""
    # Ensure standard little-endian representation matching x86_64/arm64 native Baryon.
    dtype = arr.dtype.newbyteorder("<") if arr.dtype.byteorder == ">" else arr.dtype
    return np.ascontiguousarray(arr.astype(dtype)).tobytes().hex()


def build_dtypes_files() -> dict[str, Any]:
    """Generates `dtypes_earliest.h5` and `dtypes_latest.h5` with all 10 dtypes x endianness."""
    datasets_spec: list[tuple[str, np.ndarray]] = [
        ("i8_le", np.array([-128, -1, 0, 1, 127], dtype="|i1")),
        ("i16_le", np.array([-32768, -257, 0, 257, 32767], dtype="<i2")),
        ("i16_be", np.array([-32768, -257, 0, 257, 32767], dtype=">i2")),
        ("i32_le", np.array([-2147483648, -65537, 0, 65537, 2147483647], dtype="<i4")),
        ("i32_be", np.array([-2147483648, -65537, 0, 65537, 2147483647], dtype=">i4")),
        (
            "i64_le",
            np.array([-9223372036854775808, -4294967297, 0, 4294967297, 9223372036854775807], dtype="<i8"),
        ),
        (
            "i64_be",
            np.array([-9223372036854775808, -4294967297, 0, 4294967297, 9223372036854775807], dtype=">i8"),
        ),
        ("u8_le", np.array([0, 1, 127, 128, 255], dtype="|u1")),
        ("u16_le", np.array([0, 1, 32767, 32768, 65535], dtype="<u2")),
        ("u16_be", np.array([0, 1, 32767, 32768, 65535], dtype=">u2")),
        ("u32_le", np.array([0, 1, 2147483647, 2147483648, 4294967295], dtype="<u4")),
        ("u32_be", np.array([0, 1, 2147483647, 2147483648, 4294967295], dtype=">u4")),
        (
            "u64_le",
            np.array([0, 1, 9223372036854775807, 9223372036854775808, 18446744073709551615], dtype="<u8"),
        ),
        (
            "u64_be",
            np.array([0, 1, 9223372036854775807, 9223372036854775808, 18446744073709551615], dtype=">u8"),
        ),
        (
            "f32_le",
            np.array(
                [0.0, -0.0, float("inf"), float("-inf"), float("nan"), 1e-40, -3.1415927, 3.4028235e38],
                dtype="<f4",
            ),
        ),
        (
            "f32_be",
            np.array(
                [0.0, -0.0, float("inf"), float("-inf"), float("nan"), 1e-40, -3.1415927, 3.4028235e38],
                dtype=">f4",
            ),
        ),
        (
            "f64_le",
            np.array(
                [
                    0.0,
                    -0.0,
                    float("inf"),
                    float("-inf"),
                    float("nan"),
                    5e-324,
                    2.225073858507201e-308,
                    -1.7976931348623157e308,
                    1.2345678901234567,
                ],
                dtype="<f8",
            ),
        ),
        (
            "f64_be",
            np.array(
                [
                    0.0,
                    -0.0,
                    float("inf"),
                    float("-inf"),
                    float("nan"),
                    5e-324,
                    2.225073858507201e-308,
                    -1.7976931348623157e308,
                    1.2345678901234567,
                ],
                dtype=">f8",
            ),
        ),
    ]

    oracle: dict[str, Any] = {"datasets": {}, "widen": {}}
    for libver, fname in [("earliest", "dtypes_earliest.h5"), ("latest", "dtypes_latest.h5")]:
        path = HERE / fname
        with h5py.File(path, "w", libver=libver) as f:
            for name, arr in datasets_spec:
                f.create_dataset(name, data=arr)
                # Also store a chunked big-endian dataset for selected dtypes.
                if name.endswith("_be"):
                    f.create_dataset(f"{name}_chunk", data=arr, chunks=(3,))
        with h5py.File(path, "r") as f:
            if libver == "latest":
                for name, _ in datasets_spec:
                    d = f[name]
                    oracle["datasets"][name] = {
                        "dtype": d.dtype.str,
                        "shape": list(d.shape),
                        "hex": array_hex(d[...]),
                    }
                    if f"{name}_chunk" in f:
                        dc = f[f"{name}_chunk"]
                        oracle["datasets"][f"{name}_chunk"] = {
                            "dtype": dc.dtype.str,
                            "shape": list(dc.shape),
                            "hex": array_hex(dc[...]),
                        }
                # Widening / float rounding conversions verified against NumPy/h5py astype.
                import warnings

                with warnings.catch_warnings():
                    warnings.simplefilter("ignore", RuntimeWarning)
                    f64_to_f32_hex = array_hex(f["f64_le"][...].astype("<f4"))
                oracle["widen"] = {
                    "u8_to_i16": array_hex(f["u8_le"][...].astype("<i2")),
                    "u8_to_u64": array_hex(f["u8_le"][...].astype("<u8")),
                    "u8_to_f64": array_hex(f["u8_le"][...].astype("<f8")),
                    "i8_to_i64": array_hex(f["i8_le"][...].astype("<i8")),
                    "i8_to_f32": array_hex(f["i8_le"][...].astype("<f4")),
                    "f32_to_f64": array_hex(f["f32_le"][...].astype("<f8")),
                    "f64_to_f32": f64_to_f32_hex,
                    "i64_to_f64": array_hex(f["i64_le"][...].astype("<f8")),
                    "u64_to_f64": array_hex(f["u64_le"][...].astype("<f8")),
                }
    return oracle


def build_layouts_files() -> dict[str, Any]:
    """Generates `layouts.h5` (latest) and `layouts_earliest.h5` (earliest)."""
    oracle: dict[str, Any] = {"latest": {}, "earliest": {}}

    latest_path = HERE / "layouts.h5"
    with h5py.File(latest_path, "w", libver="latest") as f:
        # 1. Implicit chunk index: fixed shape, ALLOC_TIME_EARLY + FILL_TIME_ALLOC, no filters.
        dcpl_imp = h5py.h5p.create(h5py.h5p.DATASET_CREATE)
        dcpl_imp.set_obj_track_times(False)
        dcpl_imp.set_chunk((2, 3))
        dcpl_imp.set_alloc_time(h5py.h5d.ALLOC_TIME_EARLY)
        dcpl_imp.set_fill_time(h5py.h5d.FILL_TIME_ALLOC)
        dcpl_imp.set_fill_value(np.array([77], dtype="<i4"))
        space_imp = h5py.h5s.create_simple((4, 6))
        did_imp = h5py.h5d.create(f.id, b"implicit_partial", h5py.h5t.STD_I32LE, space_imp, dcpl=dcpl_imp)
        dset_imp = h5py.Dataset(did_imp)
        dset_imp[0:2, 0:3] = np.arange(6, dtype="<i4").reshape(2, 3) + 10

        dcpl_imp2 = h5py.h5p.create(h5py.h5p.DATASET_CREATE)
        dcpl_imp2.set_obj_track_times(False)
        dcpl_imp2.set_chunk((2, 2))
        dcpl_imp2.set_alloc_time(h5py.h5d.ALLOC_TIME_EARLY)
        dcpl_imp2.set_fill_time(h5py.h5d.FILL_TIME_ALLOC)
        space_imp2 = h5py.h5s.create_simple((4, 4))
        did_imp2 = h5py.h5d.create(f.id, b"implicit_full", h5py.h5t.IEEE_F64LE, space_imp2, dcpl=dcpl_imp2)
        h5py.Dataset(did_imp2)[...] = np.arange(16, dtype="<f8").reshape(4, 4) * 0.5

        # 2. Custom fill values: chunked partial, chunked empty, contiguous late/early/nan.
        cf = f.create_dataset("chunked_fill", shape=(4, 4), chunks=(2, 2), dtype="<i4", fillvalue=42)
        cf[0:2, 0:2] = np.array([[1, 2], [3, 4]], dtype="<i4")
        cf[2:4, 2:4] = np.array([[5, 6], [7, 8]], dtype="<i4")

        f.create_dataset("chunked_empty_fill", shape=(3, 3), chunks=(2, 2), dtype="<f8", fillvalue=-3.25)

        dcpl_late = h5py.h5p.create(h5py.h5p.DATASET_CREATE)
        dcpl_late.set_obj_track_times(False)
        dcpl_late.set_alloc_time(h5py.h5d.ALLOC_TIME_LATE)
        dcpl_late.set_fill_time(h5py.h5d.FILL_TIME_ALLOC)
        dcpl_late.set_fill_value(np.array([99], dtype="<i2"))
        h5py.h5d.create(f.id, b"contig_late_fill", h5py.h5t.STD_I16LE, h5py.h5s.create_simple((5,)), dcpl=dcpl_late)

        dcpl_early = h5py.h5p.create(h5py.h5p.DATASET_CREATE)
        dcpl_early.set_obj_track_times(False)
        dcpl_early.set_alloc_time(h5py.h5d.ALLOC_TIME_EARLY)
        dcpl_early.set_fill_time(h5py.h5d.FILL_TIME_ALLOC)
        dcpl_early.set_fill_value(np.array([99], dtype="<i2"))
        h5py.h5d.create(f.id, b"contig_early_fill", h5py.h5t.STD_I16LE, h5py.h5s.create_simple((5,)), dcpl=dcpl_early)

        f.create_dataset("contig_nan_fill", shape=(4,), dtype="<f4", fillvalue=np.float32("nan"))

        # 3. Resized datasets: grown and shrunk on extensible array & v2 B-tree.
        g_ext = f.create_dataset("grow_ext", data=np.array([10, 11, 12, 13], dtype="<i4"), chunks=(3,), maxshape=(None,), fillvalue=-7)
        g_ext.resize((10,))
        g_ext[7:9] = np.array([70, 80], dtype="<i4")

        s_ext = f.create_dataset("shrink_ext", data=np.arange(10, dtype="<i4"), chunks=(3,), maxshape=(None,))
        s_ext.resize((5,))

        g_bt2 = f.create_dataset("grow_bt2", data=np.arange(4, dtype="<i4").reshape(2, 2), chunks=(2, 2), maxshape=(None, None), fillvalue=123)
        g_bt2.resize((5, 5))
        g_bt2[3:5, 3:5] = np.array([[50, 51], [52, 53]], dtype="<i4")

        # 4. 4D datasets (chunked and contiguous).
        f.create_dataset("d4_chunk", data=np.arange(120, dtype="<f4").reshape(2, 3, 4, 5) * 0.25, chunks=(1, 2, 2, 3))
        f.create_dataset("d4_contig", data=np.arange(48, dtype="<i4").reshape(2, 2, 3, 4))

        # 5. Zero-sized datasets (contiguous & chunked).
        f.create_dataset("zero_1d_contig", data=np.zeros((0,), dtype="<f8"))
        f.create_dataset("zero_1d_chunk", shape=(0,), maxshape=(None,), chunks=(3,), dtype="<f8")
        f.create_dataset("zero_3d_contig", data=np.zeros((3, 0, 4), dtype="<i4"))
        f.create_dataset("zero_3d_chunk", shape=(3, 0, 4), maxshape=(None, None, None), chunks=(2, 2, 2), dtype="<i4")

        # 6. 1-element 1D/2D/3D (contiguous & chunked).
        f.create_dataset("one_1d_contig", data=np.array([-42], dtype="<i8"))
        f.create_dataset("one_1d_chunk", data=np.array([99], dtype="<i8"), chunks=(1,))
        f.create_dataset("one_2d_contig", data=np.array([[3.5]], dtype="<f8"))
        f.create_dataset("one_2d_chunk", data=np.array([[-1.25]], dtype="<f8"), chunks=(1, 1))
        f.create_dataset("one_3d_contig", data=np.array([[[200]]], dtype="|u1"))
        f.create_dataset("one_3d_chunk", data=np.array([[[7]]], dtype="|u1"), chunks=(1, 1, 1))

        # 7. Non-divisible 3D edge chunks (7, 5, 3) with chunks (4, 3, 2).
        f.create_dataset("edge_3d_i16", data=np.arange(105, dtype="<i2").reshape(7, 5, 3) - 50, chunks=(4, 3, 2))
        f.create_dataset("edge_3d_f64", data=np.arange(105, dtype="<f8").reshape(7, 5, 3) * 0.125, chunks=(4, 3, 2))

        # 8. Compact datasets: f64, u8, 2D i32.
        for cname, ctype, h5t, arr in [
            (b"compact_f64", "<f8", h5py.h5t.IEEE_F64LE, np.array([1.5, -2.5, 0.0, -0.0, 4.25], dtype="<f8")),
            (b"compact_u8", "|u1", h5py.h5t.STD_U8LE, np.array([0, 1, 127, 128, 254, 255], dtype="|u1")),
            (b"compact_2d", "<i4", h5py.h5t.STD_I32LE, np.arange(6, dtype="<i4").reshape(2, 3) * 10 - 15),
        ]:
            dcpl = h5py.h5p.create(h5py.h5p.DATASET_CREATE)
            dcpl.set_obj_track_times(False)
            dcpl.set_layout(h5py.h5d.COMPACT)
            space = h5py.h5s.create_simple(arr.shape)
            h5py.h5d.create(f.id, cname, h5t, space, dcpl=dcpl).write(h5py.h5s.ALL, h5py.h5s.ALL, arr)

    with h5py.File(latest_path, "r") as f:
        for name in f.keys():
            d = f[name]
            oracle["latest"][name] = {
                "dtype": d.dtype.str,
                "shape": list(d.shape),
                "hex": array_hex(d[...]),
            }

    earliest_path = HERE / "layouts_earliest.h5"
    with h5py.File(earliest_path, "w", libver="earliest") as f:
        cf = f.create_dataset("chunked_fill", shape=(4, 4), chunks=(2, 2), dtype="<i4", fillvalue=42)
        cf[0:2, 0:2] = np.array([[1, 2], [3, 4]], dtype="<i4")
        cf[2:4, 2:4] = np.array([[5, 6], [7, 8]], dtype="<i4")

        s_bt1 = f.create_dataset("shrink_bt1", data=np.arange(36, dtype="<i4").reshape(6, 6), chunks=(2, 2), maxshape=(None, None))
        s_bt1.resize((3, 4))

        g_bt1 = f.create_dataset("grow_bt1", data=np.arange(4, dtype="<i4").reshape(2, 2), chunks=(2, 2), maxshape=(None, None), fillvalue=-9)
        g_bt1.resize((5, 5))
        g_bt1[3:5, 3:5] = np.array([[10, 11], [12, 13]], dtype="<i4")

        f.create_dataset("edge_3d_i16", data=np.arange(105, dtype="<i2").reshape(7, 5, 3) - 50, chunks=(4, 3, 2))
        f.create_dataset("zero_3d_contig", data=np.zeros((3, 0, 4), dtype="<i4"))
        f.create_dataset("d4_chunk", data=np.arange(120, dtype="<f4").reshape(2, 3, 4, 5) * 0.25, chunks=(1, 2, 2, 3))

    with h5py.File(earliest_path, "r") as f:
        for name in f.keys():
            d = f[name]
            oracle["earliest"][name] = {
                "dtype": d.dtype.str,
                "shape": list(d.shape),
                "hex": array_hex(d[...]),
            }

    return oracle


def build_filters_files() -> dict[str, Any]:
    """Generates `filters_earliest.h5` and `filters_latest.h5` covering all filter pipelines."""
    grid_f64 = np.arange(30, dtype="<f8").reshape(6, 5) * 0.5
    grid_i32 = (np.arange(35, dtype="<i4").reshape(7, 5) - 12)
    grid_u16 = (np.arange(30, dtype="<u2").reshape(6, 5) * 17)
    grid_i16 = (np.arange(30, dtype="<i2").reshape(6, 5) - 10)
    odd_u8 = np.arange(11, dtype="|u1") * 19
    odd_i8 = (np.arange(11, dtype="|i1") - 5) * 7
    f725_u8 = np.full(725, 255, dtype="|u1")
    ff2_u8 = np.array([255, 255], dtype="|u1")
    rng = np.random.default_rng(20261205)
    incomp = rng.integers(0, 256, size=(64,), dtype="|u1")

    oracle: dict[str, Any] = {"datasets": {}}
    for libver, fname in [("earliest", "filters_earliest.h5"), ("latest", "filters_latest.h5")]:
        path = HERE / fname
        with h5py.File(path, "w", libver=libver) as f:
            f.create_dataset("shuffle_only_f64", data=grid_f64, chunks=(4, 2), shuffle=True)
            f.create_dataset("shuffle_only_i32", data=grid_i32, chunks=(3, 2), shuffle=True)
            f.create_dataset("fletcher_only_f64", data=grid_f64, chunks=(4, 2), fletcher32=True)
            f.create_dataset("shuffle_gzip_f64", data=grid_f64, chunks=(4, 2), shuffle=True, compression="gzip")
            f.create_dataset("shuffle_gzip_i32", data=grid_i32, chunks=(3, 2), shuffle=True, compression="gzip")
            f.create_dataset("shuffle_gzip_u16", data=grid_u16, chunks=(4, 2), shuffle=True, compression="gzip")
            f.create_dataset("gzip_fletcher_f64", data=grid_f64, chunks=(4, 2), compression="gzip", fletcher32=True)
            f.create_dataset("gzip_fletcher_i32", data=grid_i32, chunks=(3, 2), compression="gzip", fletcher32=True)
            f.create_dataset(
                "all_filters_f64",
                data=grid_f64,
                chunks=(4, 2),
                shuffle=True,
                compression="gzip",
                fletcher32=True,
            )
            f.create_dataset(
                "all_filters_i16",
                data=grid_i16,
                chunks=(4, 2),
                shuffle=True,
                compression="gzip",
                fletcher32=True,
            )
            f.create_dataset("gzip_lvl0", data=grid_f64, chunks=(4, 2), compression="gzip", compression_opts=0)
            f.create_dataset("gzip_lvl1", data=grid_f64, chunks=(4, 2), compression="gzip", compression_opts=1)
            f.create_dataset("gzip_lvl9", data=grid_f64, chunks=(4, 2), compression="gzip", compression_opts=9)
            f.create_dataset(
                "be_shuffle_gzip_f8",
                data=grid_f64.astype(">f8"),
                chunks=(4, 2),
                shuffle=True,
                compression="gzip",
            )
            f.create_dataset(
                "be_shuffle_gzip_i4",
                data=grid_i32.astype(">i4"),
                chunks=(3, 2),
                shuffle=True,
                compression="gzip",
            )
            f.create_dataset(
                "be_shuffle_fletch_i4",
                data=grid_i32.astype(">i4"),
                chunks=(3, 2),
                shuffle=True,
                fletcher32=True,
            )
            f.create_dataset("u8_odd_shuf_fletch", data=odd_u8, chunks=(7,), shuffle=True, fletcher32=True)
            f.create_dataset("i8_odd_shuf_fletch", data=odd_i8, chunks=(7,), shuffle=True, fletcher32=True)
            f.create_dataset("u8_odd_fletch", data=odd_u8, chunks=(7,), fletcher32=True)
            f.create_dataset(
                "u8_odd_all",
                data=odd_u8,
                chunks=(7,),
                shuffle=True,
                compression="gzip",
                fletcher32=True,
            )
            f.create_dataset("u8_725_fletch", data=f725_u8, chunks=(725,), fletcher32=True)
            f.create_dataset("u8_ff2_fletch", data=ff2_u8, chunks=(2,), fletcher32=True)
            f.create_dataset(
                "incomp_gzip",
                data=incomp,
                chunks=(32,),
                compression="gzip",
                compression_opts=9,
            )
            f.create_dataset("lzf_dset", data=np.arange(8, dtype="<f8"), chunks=(4,), compression="lzf")

        with h5py.File(path, "r") as f:
            if libver == "latest":
                for name in f.keys():
                    d = f[name]
                    oracle["datasets"][name] = {
                        "dtype": d.dtype.str,
                        "shape": list(d.shape),
                        "hex": array_hex(d[...]),
                    }

    # Minimal file with a deliberately corrupted Fletcher-32 checksum trailer byte.
    corrupt_path = HERE / "corrupt_fletcher.h5"
    with h5py.File(corrupt_path, "w") as f:
        f.create_dataset("bad", data=np.arange(8, dtype="<i4"), chunks=(4,), fletcher32=True)
    with h5py.File(corrupt_path, "r") as f:
        info = f["bad"].id.get_chunk_info(0)
        flip_at = info.byte_offset + info.size - 1
    raw_corrupt = bytearray(corrupt_path.read_bytes())
    raw_corrupt[flip_at] ^= 0x01
    corrupt_path.write_bytes(bytes(raw_corrupt))
    return oracle


def build_edges_files() -> dict[str, Any]:
    """Generates `edges.h5` (latest) and `edges_earliest.h5` (earliest) for subscripts, attrs, groups."""
    oracle: dict[str, Any] = {
        "subscripts": {},
        "subscript_errors": {},
        "attributes": {},
        "groups": {},
    }

    for libver, fname in [("latest", "edges.h5"), ("earliest", "edges_earliest.h5")]:
        path = HERE / fname
        with h5py.File(path, "w", libver=libver) as f:
            # Subscript datasets.
            s1d = f.create_dataset("s1d", data=np.arange(10, dtype="<i4") * 3 - 5)
            s1d_chunks = f.create_dataset("s1d_chunks", data=np.arange(20, dtype="<i8") * 10, chunks=(2,))
            s2d = f.create_dataset("s2d", data=np.arange(30, dtype="<f8").reshape(6, 5) * 0.5, chunks=(2, 2))
            s3d = f.create_dataset("s3d", data=np.arange(120, dtype="<i4").reshape(4, 5, 6), chunks=(2, 2, 2))
            f.create_dataset("s3d_contig", data=np.arange(120, dtype="<f8").reshape(4, 5, 6) * 0.25)
            empty1d = f.create_dataset("empty1d", data=np.zeros((0,), dtype="<f8"))

            # Attributes on root.
            f.attrs["u64_big"] = np.uint64(2**63 + 123)
            f.attrs["u64_max"] = np.uint64(2**64 - 1)
            f.attrs["i64_min"] = np.int64(-(2**63))
            f.attrs["s_vlen_empty"] = ""
            f.attrs["s_vlen_unicode"] = "αβγ 🚀 café"
            f.attrs["s_vlen_tab_nl"] = "a\tb\nc"
            f.attrs["s_fixed_nullpad"] = np.bytes_(b"hello")
            f.attrs["s_fixed_empty"] = np.bytes_(b"")

            aid_nt = h5py.h5t.C_S1.copy()
            aid_nt.set_size(10)
            aid_nt.set_strpad(h5py.h5t.STR_NULLTERM)
            aspace = h5py.h5s.create(h5py.h5s.SCALAR)
            h5py.h5a.create(f.id, b"s_fixed_nullterm", aid_nt, aspace).write(
                np.frombuffer(b"abc\x00XYZ123", dtype="|S10")
            )

            aid_sp = h5py.h5t.C_S1.copy()
            aid_sp.set_size(10)
            aid_sp.set_strpad(h5py.h5t.STR_SPACEPAD)
            h5py.h5a.create(f.id, b"s_fixed_spacepad", aid_sp, aspace).write(
                np.frombuffer(b"hi        ", dtype="|S10")
            )

            f.attrs["f_nan"] = np.float64("nan")
            f.attrs["f_pos_inf"] = np.float64("inf")
            f.attrs["f_neg_inf"] = np.float64("-inf")
            f.attrs["f_neg_zero"] = np.float64(-0.0)
            f.attrs["f32_neg_zero"] = np.float32(-0.0)
            f.attrs["be_i4"] = np.int32(-123456).astype(">i4")
            f.attrs["be_u4"] = np.uint32(3000000000).astype(">u4")
            f.attrs["be_f8"] = np.float64(12.345).astype(">f8")
            f.attrs["be_f4"] = np.float32(-3.5).astype(">f4")
            f.attrs["arr_2d_f64"] = np.array([[1.0, 2.5, -3.0], [4.0, 5.5, 6.0]], dtype="<f8")
            f.attrs["arr_2d_i32"] = np.array([[10, -20], [30, 40]], dtype="<i4")
            f.attrs["arr_be_f8"] = np.array([1.25, -2.5, 3.75], dtype=">f8")
            f.attrs["attr_bool"] = np.bool_(True)
            f.attrs["attr_compound"] = np.array((1, 2.5), dtype=[("a", "<i4"), ("b", "<f8")])
            f.attrs["attr_str_arr"] = np.array(["alpha", "beta"], dtype=h5py.string_dtype())

            # Dense attrs (> 8) on a group and a dataset.
            deep = f.create_group("deep/b/c/d")
            leaf = deep.create_dataset("leaf", data=np.array([10, 20], dtype="<i4"))
            for idx in range(12):
                leaf.attrs[f"da_{idx:02d}"] = np.int32(idx * 5 - 10)
                deep.attrs[f"ga_{idx:02d}"] = f"val_{idx}"

            f.create_group("empty_grp")
            nested_outer = f.create_group("nested_outer")
            nested_dense = nested_outer.create_group("dense_grp")
            for idx in range(12):
                nested_dense.create_dataset(f"m{idx:02d}", data=np.array([idx], dtype="<i4"))

            # Target group/dataset and hard + soft links (alphabetically before & after target_grp).
            tgrp = f.create_group("target_grp")
            tdset = tgrp.create_dataset("target_dset", data=np.array([11, 22, 33], dtype="<i4"))
            f["a_hard_early"] = tdset
            f["z_hard_late"] = tdset
            f["z_hard_grp"] = tgrp
            f["soft_dset"] = h5py.SoftLink("/target_grp/target_dset")
            f["soft_grp"] = h5py.SoftLink("/target_grp")
            f["soft_dangling"] = h5py.SoftLink("/no_such_target")

            if libver == "latest":
                subs = {
                    "s1d_neg_idx": s1d[-1],
                    "s1d_neg_slice": s1d[-5:-1],
                    "s1d_wide_slice": s1d[-100:100],
                    "s1d_big_step": s1d[::50],
                    "s1d_empty_eq": s1d[2:2],
                    "s1d_empty_rev": s1d[4:1],
                    "s1d_empty_neg": s1d[-1:-3],
                    "s1d_skip_chunks": s1d_chunks[::7],
                    "s2d_neg_idx": np.array([s2d[-1, -2]], dtype="<f8"),
                    "s2d_neg_row": s2d[-1],
                    "s2d_neg_el": s2d[-1, -2:-1],
                    "s2d_slices": s2d[1:-1, -3:],
                    "s2d_big_step": s2d[1::50, ::50],
                    "s3d_partial_1": s3d[1],
                    "s3d_partial_2": s3d[1, 2],
                    "s3d_partial_slice": s3d[1:3],
                    "s3d_ellipsis_mid": s3d[1, ..., 0],
                    "s3d_ellipsis_trail": s3d[0, ...],
                    "s3d_ellipsis_lead": s3d[..., -1],
                    "s3d_neg": np.array([s3d[-4, -1, -6]], dtype="<i4"),
                    "s3d_neg_row": s3d[-4, -1],
                }
                for key, val in subs.items():
                    arr = np.asarray(val)
                    oracle["subscripts"][key] = {
                        "shape": list(arr.shape),
                        "hex": array_hex(arr),
                    }

                def capture_err(fn: Any) -> dict[str, str]:
                    try:
                        fn()
                        raise AssertionError("expected subscript error")
                    except Exception as exc:
                        return {"type": type(exc).__name__, "message": str(exc)}

                oracle["subscript_errors"] = {
                    "oob_pos": capture_err(lambda: s1d[10]),
                    "oob_neg": capture_err(lambda: s1d[-11]),
                    "empty_0": capture_err(lambda: empty1d[0]),
                    "empty_neg": capture_err(lambda: empty1d[-1]),
                    "step_zero": capture_err(lambda: s1d[::0]),
                    "step_neg": capture_err(lambda: s1d[::-1]),
                    "too_many": capture_err(lambda: s3d[0, 0, 0, 0]),
                }

                oracle["attributes"] = {
                    "u64_big": int(f.attrs["u64_big"]),
                    "u64_max": str(int(f.attrs["u64_max"])),
                    "i64_min": int(f.attrs["i64_min"]),
                    "s_vlen_empty": str(f.attrs["s_vlen_empty"]),
                    "s_vlen_unicode": str(f.attrs["s_vlen_unicode"]),
                    "s_vlen_tab_nl": str(f.attrs["s_vlen_tab_nl"]),
                    "s_fixed_nullpad": f.attrs["s_fixed_nullpad"].decode("utf-8"),
                    "s_fixed_empty": f.attrs["s_fixed_empty"].decode("utf-8"),
                    "s_fixed_nullterm": f.attrs["s_fixed_nullterm"].decode("utf-8"),
                    "s_fixed_spacepad": f.attrs["s_fixed_spacepad"].decode("utf-8"),
                    "f_neg_zero_hex": array_hex(np.array([f.attrs["f_neg_zero"]], dtype="<f8")),
                    "f32_neg_zero_hex": array_hex(np.array([float(f.attrs["f32_neg_zero"])], dtype="<f8")),
                    "be_i4": int(f.attrs["be_i4"]),
                    "be_u4": int(f.attrs["be_u4"]),
                    "be_f8": float(f.attrs["be_f8"]),
                    "be_f4": float(f.attrs["be_f4"]),
                    "arr_2d_f64_hex": array_hex(f.attrs["arr_2d_f64"].ravel()),
                    "arr_2d_i32_hex": array_hex(f.attrs["arr_2d_i32"].astype("<f8").ravel()),
                    "arr_be_f8_hex": array_hex(f.attrs["arr_be_f8"].ravel()),
                    "root_keys": sorted(list(f.attrs.keys())),
                    "leaf_keys": sorted(list(leaf.attrs.keys())),
                    "deep_keys": sorted(list(deep.attrs.keys())),
                }
                oracle["groups"] = {
                    "root_keys": sorted(list(f.keys())),
                    "nested_dense_keys": sorted(list(nested_dense.keys())),
                    "empty_grp_keys": sorted(list(f["empty_grp"].keys())),
                    "hard_dset_hex": array_hex(f["target_grp/target_dset"][...]),
                    "hard_early_hex": array_hex(f["a_hard_early"][...]),
                    "hard_late_hex": array_hex(f["z_hard_late"][...]),
                    "soft_dset_hex": array_hex(f["soft_dset"][...]),
                    "soft_grp_keys": sorted(list(f["soft_grp"].keys())),
                }
    return oracle


def build_writing_oracle() -> dict[str, Any]:
    """Computes `h5py` reference file sizes/digests and metadata for end-to-end `h5by` writing tests."""
    scenarios: dict[str, Any] = {}

    def record_uncompressed(name: str, builder: Any) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            p = os.path.join(tmp, f"{name}.h5")
            with h5py.File(p, "w") as f:
                builder(f)
            raw = Path(p).read_bytes()
            scenarios[name] = {
                "size": len(raw),
                "fnv1a64": fnv1a64(raw),
                "sha256": sha256_hex(raw),
            }

    # 1. All 10 dtypes + 1D-4D + nested groups + attrs + overwriting attrs.
    def write_all_dtypes(f: h5py.File) -> None:
        f.attrs["title"] = "all dtypes"
        f.attrs["empty_s"] = ""
        f.attrs["unicode_s"] = "αβγ 🚀"
        f.attrs["tab_nl"] = "a\tb\nc"
        f.attrs["count"] = np.int64(42)
        f.attrs["scale"] = np.float64(-0.5)
        f.attrs["weights"] = np.array([1.5, -2.5, 0.0], dtype="<f8")
        # Overwrite attrs on root: same kind and different kind.
        f.attrs["overwrite"] = "first"
        f.attrs["overwrite"] = "second"
        f.attrs["retype"] = "text"
        f.attrs["retype"] = np.int64(99)

        f.create_group("nested/sub")
        f.create_dataset("dtypes/i8", data=np.array([-128, 0, 127], dtype="|i1"))
        f.create_dataset("dtypes/i16", data=np.array([-32768, 0, 32767], dtype="<i2"))
        f.create_dataset("dtypes/i32", data=np.array([-2147483648, 0, 2147483647], dtype="<i4"))
        f.create_dataset("dtypes/i64", data=np.array([-9223372036854775808, 0, 9223372036854775807], dtype="<i8"))
        f.create_dataset("dtypes/u8", data=np.array([0, 128, 255], dtype="|u1"))
        f.create_dataset("dtypes/u16", data=np.array([0, 32768, 65535], dtype="<u2"))
        f.create_dataset("dtypes/u32", data=np.array([0, 2147483648, 4294967295], dtype="<u4"))
        f.create_dataset("dtypes/u64", data=np.array([0, 9223372036854775808, 18446744073709551615], dtype="<u8"))
        f.create_dataset("dtypes/f32", data=np.array([0.0, -0.0, float("inf"), float("-inf"), 1.5], dtype="<f4"))
        f.create_dataset("dtypes/f64", data=np.array([0.0, -0.0, float("inf"), float("-inf"), -2.25], dtype="<f8"))
        f["nested/sub"].create_dataset("d2", data=np.arange(6, dtype="<i4").reshape(2, 3))
        f["nested/sub"].create_dataset("d3", data=np.arange(24, dtype="<f4").reshape(2, 3, 4) * 0.5)
        f["nested"].create_dataset("d4", data=np.arange(24, dtype="<i2").reshape(2, 2, 3, 2))
        f["nested"].attrs["grp_attr"] = np.array([10, 20, 30], dtype="<i4")
        f["nested/d4"].attrs["dset_attr"] = "4d"
        f["nested/d4"].attrs["dset_attr"] = "4d_v2"

    # 2. Uncompressed chunked & filter pipelines.
    def write_uncompressed_filters(f: h5py.File) -> None:
        grid = np.arange(30, dtype="<f8").reshape(6, 5) * 0.5
        d3 = np.arange(24, dtype="<i4").reshape(2, 3, 4)
        d4 = np.arange(24, dtype="<f4").reshape(2, 2, 3, 2)
        odd = np.arange(11, dtype="|u1") * 3
        ff2 = np.array([255, 255], dtype="|u1")
        f.create_dataset("c_explicit", data=grid, chunks=(4, 2))
        f.create_dataset("c_true", data=grid, chunks=True)
        f.create_dataset("c_3d", data=d3, chunks=(1, 2, 3))
        f.create_dataset("c_4d", data=d4, chunks=(1, 2, 2, 1))
        f.create_dataset("shuf_only", data=grid, chunks=(4, 2), shuffle=True)
        f.create_dataset("fletch_only", data=grid, chunks=(4, 2), fletcher32=True)
        f.create_dataset("shuf_fletch", data=grid, chunks=(4, 2), shuffle=True, fletcher32=True)
        f.create_dataset("odd_u8_sf", data=odd, chunks=(7,), shuffle=True, fletcher32=True)
        f.create_dataset("ff2_fletch", data=ff2, chunks=(2,), fletcher32=True)
        f.create_dataset("auto_sf", data=grid, shuffle=True, fletcher32=True)

    # 3. Zero-sized datasets (contiguous & chunks=True).
    def write_zero_contig(f: h5py.File) -> None:
        f.create_dataset("z1", data=np.zeros((0,), dtype="<f8"))
        f.create_dataset("z3", data=np.zeros((2, 0, 3), dtype="<i4"))

    def write_zero_chunk_true(f: h5py.File) -> None:
        f.create_dataset("z1_ct", data=np.zeros((0,), dtype="<f8"), chunks=True)

    record_uncompressed("all_dtypes_attrs", write_all_dtypes)
    record_uncompressed("uncompressed_filters", write_uncompressed_filters)
    record_uncompressed("zero_contig", write_zero_contig)
    record_uncompressed("zero_chunk_true", write_zero_chunk_true)

    # 4. Gzip files: record expected structure & data SHA-256 from h5py.
    def build_gzip(f: h5py.File) -> None:
        grid = np.arange(35, dtype="<f8").reshape(7, 5) * 0.5
        vec = np.arange(100, dtype="<i4") - 40
        odd = np.arange(11, dtype="|u1") * 7
        f.attrs["kind"] = "gzip"
        f.create_dataset("g0", data=grid, chunks=(4, 2), compression="gzip", compression_opts=0)
        f.create_dataset("g4_shuf", data=grid, chunks=(4, 2), compression="gzip", compression_opts=4, shuffle=True)
        f.create_dataset("g9_all", data=vec, chunks=True, compression="gzip", compression_opts=9, shuffle=True, fletcher32=True)
        f.create_dataset("g_odd_all", data=odd, chunks=(7,), compression="gzip", shuffle=True, fletcher32=True)
        f["g0"].attrs["units"] = "m/s"

    with tempfile.TemporaryDirectory() as tmp:
        p = os.path.join(tmp, "gzip.h5")
        with h5py.File(p, "w") as f:
            build_gzip(f)
        with h5py.File(p, "r") as f:
            gzip_meta: dict[str, Any] = {"attrs": {"kind": "gzip"}, "datasets": {}}
            for name in ["g0", "g4_shuf", "g9_all", "g_odd_all"]:
                d = f[name]
                gzip_meta["datasets"][name] = {
                    "dtype": d.dtype.str,
                    "shape": list(d.shape),
                    "chunks": list(d.chunks),
                    "compression": d.compression,
                    "compression_opts": d.compression_opts,
                    "shuffle": bool(d.shuffle),
                    "fletcher32": bool(d.fletcher32),
                    "hex": array_hex(d[...]),
                }
            scenarios["gzip_pipelines"] = gzip_meta

    return scenarios


def main() -> None:
    """Generates all HDF5 fixture files and JSON oracle manifests."""
    reading_oracle = {
        "dtypes": build_dtypes_files(),
        "layouts": build_layouts_files(),
        "filters": build_filters_files(),
    }
    edges_oracle = build_edges_files()
    writing_oracle = build_writing_oracle()

    (HERE / "reading.json").write_text(json.dumps(reading_oracle, indent=2, sort_keys=True) + "\n")
    (HERE / "edges.json").write_text(json.dumps(edges_oracle, indent=2, sort_keys=True) + "\n")
    (HERE / "writing.json").write_text(json.dumps(writing_oracle, indent=2, sort_keys=True) + "\n")
    print("Generated HDF5 oracle fixtures successfully.")


if __name__ == "__main__":
    main()
