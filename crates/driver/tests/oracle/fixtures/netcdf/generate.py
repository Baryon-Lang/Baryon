"""Deterministic fixture generator for the NetCDF (`netCDF4`) oracle differential suite.

Run with:
    uv run --with numpy==2.5.5 --with netCDF4==1.7.5.1.post1 python3 generate.py
"""

from __future__ import annotations

import hashlib
import json
import os
import tempfile
from pathlib import Path
from typing import Any

import netCDF4 as nc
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
    dtype = arr.dtype.newbyteorder("<") if arr.dtype.byteorder == ">" else arr.dtype
    return np.ascontiguousarray(arr.astype(dtype)).tobytes().hex()


def var_entry(var: nc.Variable, target_dtype: str | None = None) -> dict[str, Any]:
    """Extracts expected shape, stored dtype, and little-endian hex bytes from `var`."""
    data = np.asarray(var[:])
    if target_dtype is not None:
        data = data.astype(target_dtype)
    return {
        "stored_dtype": str(var.dtype),
        "dtype": str(data.dtype),
        "shape": list(data.shape),
        "dimensions": list(var.dimensions),
        "hex": array_hex(data),
    }


def sub_entry(arr: np.ndarray) -> dict[str, Any]:
    """Serializes a sliced NumPy result into expected dtype, shape, and hex bytes."""
    data = np.asarray(arr)
    return {
        "dtype": str(data.dtype),
        "shape": list(data.shape),
        "hex": array_hex(data),
    }


def populate_standard_dataset(ds: nc.Dataset, *, format_kind: str) -> None:
    """Populates common dimensions, variables, attributes, and scaled arrays into `ds`."""
    classic_only = format_kind != "NETCDF4"
    allow_short_rec = format_kind in ("NETCDF3_CLASSIC", "NETCDF3_64BIT_OFFSET")

    ds.setncattr("title", "Baryon NetCDF oracle")
    ds.setncattr("empty_str", "")
    ds.setncattr("unicode_str", "αβγ Δθλ")
    ds.setncattr("tab_nl", "row1\tcol2\nrow2")
    ds.setncattr("count", np.int32(42))
    ds.setncattr("small_i8", np.int8(-42))
    ds.setncattr("small_i16", np.int16(1234))
    ds.setncattr("neg_i32", np.int32(-2147483648))
    ds.setncattr("max_i32", np.int32(2147483647))
    ds.setncattr("scale_attr", np.float64(-1.25))
    ds.setncattr("f32_attr", np.float32(-0.5))
    ds.setncattr("neg_zero_attr", np.float64(-0.0))
    ds.setncattr("nan_attr", np.float64("nan"))
    ds.setncattr("inf_attr", np.float64("inf"))
    ds.setncattr("ninf_attr", np.float64("-inf"))
    ds.setncattr("weights", np.array([1.5, -2.5, 0.25], dtype="f8"))
    ds.setncattr("ints", np.array([-3, 0, 7], dtype="i4"))

    ds.createDimension("t", None)
    ds.createDimension("x", 5)
    ds.createDimension("y", 3)
    ds.createDimension("z", 2)
    ds.createDimension("one", 1)

    v_i1 = ds.createVariable("v_i1", "i1", ("x",))
    v_i1[:] = np.array([-128, -1, 0, 1, 127], dtype="i1")

    v_i2 = ds.createVariable("v_i2", "i2", ("x",))
    v_i2[:] = np.array([-32768, -257, 0, 257, 32767], dtype="i2")
    v_i2.setncattr("units", "K")
    v_i2.setncattr("offset_i32", np.int32(10))
    v_i2.setncattr("gain_f64", np.float64(0.5))

    v_i4 = ds.createVariable("v_i4", "i4", ("x",))
    v_i4[:] = np.array([-2147483648, -65537, 0, 65537, 2147483647], dtype="i4")

    v_f4 = ds.createVariable("v_f4", "f4", ("x",))
    v_f4[:] = np.array([0.0, -0.0, -3.5, 1.25e-5, 3.4028235e38], dtype="f4")

    v_f8 = ds.createVariable("v_f8", "f8", ("x",))
    v_f8[:] = np.array([0.0, -0.0, 1.2345678901234567, -1e-200, 1e200], dtype="f8")

    v_special_f4 = ds.createVariable("v_special_f4", "f4", ("y",))
    v_special_f4[:] = np.array([float("inf"), float("-inf"), float("nan")], dtype="f4")

    v_special_f8 = ds.createVariable("v_special_f8", "f8", ("y",))
    v_special_f8[:] = np.array([float("inf"), float("-inf"), float("nan")], dtype="f8")

    # 2D, 3D, and 4D fixed arrays.
    grid_i2 = ds.createVariable("grid_i2", "i2", ("y", "x"))
    grid_i2[:] = np.arange(15, dtype="i2").reshape((3, 5)) - 7

    cube_f4 = ds.createVariable("cube_f4", "f4", ("y", "x", "z"))
    cube_f4[:] = (np.arange(30, dtype="f4").reshape((3, 5, 2)) - 10.0) * np.float32(0.25)

    grid_4d = ds.createVariable("grid_4d", "i4", ("one", "z", "y", "x"))
    grid_4d[:] = np.arange(30, dtype="i4").reshape((1, 2, 3, 5)) * 10 - 50

    # Record (unlimited) variables, testing 4-byte classic padding and gaps/fill values.
    rec_i1 = ds.createVariable("rec_i1", "i1", ("t", "y"))
    rec_i2 = ds.createVariable("rec_i2", "i2", ("t", "x"))
    rec_f8 = ds.createVariable("rec_f8", "f8", ("t",))
    rec_i1[0] = np.array([10, -20, 30], dtype="i1")
    rec_i1[2] = np.array([-1, 0, 1], dtype="i1")
    rec_i2[0] = np.array([100, 200, 300, 400, 500], dtype="i2")
    if not allow_short_rec:
        # NetCDF-4 requires all unlimited variables to span the full unlimited dimension.
        rec_i2[2] = np.array([-10, -20, -30, -40, -50], dtype="i2")
    rec_f8[1] = 3.25
    rec_f8[2] = -7.5

    # Scaled variables (decision 0047: scale_factor & add_offset, no auto-masking).
    scaled_both = ds.createVariable("scaled_both", "i2", ("x",))
    scaled_both.set_auto_maskandscale(False)
    scaled_both.scale_factor = np.float64(0.01)
    scaled_both.add_offset = np.float64(273.15)
    scaled_both[:] = np.array([-500, 0, 250, 1000, -1000], dtype="i2")

    scaled_gain_only = ds.createVariable("scaled_gain_only", "i1", ("y",))
    scaled_gain_only.set_auto_maskandscale(False)
    scaled_gain_only.scale_factor = np.float64(-0.5)
    scaled_gain_only[:] = np.array([-4, 0, 7], dtype="i1")

    scaled_offset_only = ds.createVariable("scaled_offset_only", "f4", ("y",))
    scaled_offset_only.set_auto_maskandscale(False)
    scaled_offset_only.add_offset = np.float64(100.0)
    scaled_offset_only[:] = np.array([-2.5, 0.0, 5.25], dtype="f4")

    scaled_f32_i2 = ds.createVariable("scaled_f32_i2", "i2", ("x",))
    scaled_f32_i2.set_auto_maskandscale(False)
    scaled_f32_i2.scale_factor = np.float32(0.1)
    scaled_f32_i2.add_offset = np.float32(10.0)
    scaled_f32_i2[:] = np.array([-10, 0, 3, 7, 15], dtype="i2")

    scaled_f32_f4 = ds.createVariable("scaled_f32_f4", "f4", ("y",))
    scaled_f32_f4.set_auto_maskandscale(False)
    scaled_f32_f4.scale_factor = np.float32(2.0)
    scaled_f32_f4.add_offset = np.float32(-1.5)
    scaled_f32_f4[:] = np.array([-1.25, 0.5, 3.75], dtype="f4")

    # Explicit _FillValue with no auto-masking (Baryon returns raw storage values).
    fill_raw = ds.createVariable("fill_raw", "i2", ("y",), fill_value=np.int16(-999))
    fill_raw.set_auto_mask(False)
    fill_raw[0] = 11
    fill_raw[2] = 33

    # NetCDF-4 filtered datasets (all using supported classic numeric dtypes).
    if not classic_only:
        v_zlib = ds.createVariable(
            "v_zlib", "f8", ("y", "x"), zlib=True, complevel=4, shuffle=False
        )
        v_zlib[:] = np.arange(15, dtype="f8").reshape((3, 5)) * 0.5 - 2.0

        v_zlib_shuf = ds.createVariable(
            "v_zlib_shuf", "i4", ("y", "x"), zlib=True, complevel=6, shuffle=True
        )
        v_zlib_shuf[:] = np.arange(15, dtype="i4").reshape((3, 5)) * 100 - 300

        v_zlib_edge = ds.createVariable(
            "v_zlib_edge",
            "f8",
            ("y", "x"),
            zlib=True,
            complevel=4,
            shuffle=True,
            chunksizes=(2, 3),
        )
        v_zlib_edge[:] = np.arange(15, dtype="f8").reshape((3, 5)) * -1.25 + 3.0

        v_shuf_only = ds.createVariable(
            "v_shuf_only", "i2", ("x",), zlib=False, shuffle=True, chunksizes=(3,)
        )
        v_shuf_only[:] = np.array([11, -22, 33, -44, 55], dtype="i2")


def collect_reading_manifest(path: Path, *, classic_only: bool) -> dict[str, Any]:
    """Reads `path` back via `netCDF4` with `set_auto_mask(False)` and records expectations."""
    with nc.Dataset(path, "r") as ds:
        ds.set_auto_mask(False)
        dims = {
            name: {"size": int(len(dim)), "unlimited": bool(dim.isunlimited())}
            for name, dim in ds.dimensions.items()
        }
        variables: dict[str, Any] = {}
        exact_names = [
            ("v_i1", None),
            ("v_i2", None),
            ("v_i4", None),
            ("v_f4", None),
            ("v_f8", None),
            ("v_special_f4", "f4"),
            ("v_special_f8", "f8"),
            ("grid_i2", None),
            ("cube_f4", None),
            ("grid_4d", None),
            ("rec_i1", None),
            ("rec_i2", None),
            ("rec_f8", None),
            ("fill_raw", None),
            ("scaled_f32_i2", None),
            ("scaled_f32_f4", None),
        ]
        if not classic_only:
            exact_names.extend(
                [
                    ("v_zlib", None),
                    ("v_zlib_shuf", None),
                    ("v_zlib_edge", None),
                    ("v_shuf_only", None),
                ]
            )
        for vname, td in exact_names:
            variables[vname] = var_entry(ds.variables[vname], td)

        # Scaled variables match netCDF4 dtype and promoted f64 reads.
        for sname in ["scaled_both", "scaled_gain_only", "scaled_offset_only"]:
            variables[sname] = var_entry(ds.variables[sname], "f8")
        variables["scaled_f32_i2_as_f64"] = var_entry(ds.variables["scaled_f32_i2"], "f8")
        variables["scaled_f32_f4_as_f64"] = var_entry(ds.variables["scaled_f32_f4"], "f8")

        # Widening targets matching context typing.
        variables["v_i1_as_i64"] = var_entry(ds.variables["v_i1"], "i8")
        variables["v_i2_as_i64"] = var_entry(ds.variables["v_i2"], "i8")
        variables["v_i4_as_i64"] = var_entry(ds.variables["v_i4"], "i8")
        variables["v_i2_as_f64"] = var_entry(ds.variables["v_i2"], "f8")
        variables["v_f4_as_f64"] = var_entry(ds.variables["v_f4"], "f8")

        return {
            "format": ds.data_model,
            "dimensions": dims,
            "ncattrs": list(ds.ncattrs()),
            "v_i2_ncattrs": list(ds.variables["v_i2"].ncattrs()),
            "variables": variables,
        }


def build_standard_fixtures() -> dict[str, Any]:
    """Generates `classic.nc`, `cdf2.nc`, `nc4.nc`, `nc4_classic.nc`, and `reading.json`."""
    specs = [
        ("classic", "classic.nc", "NETCDF3_CLASSIC", True),
        ("cdf2", "cdf2.nc", "NETCDF3_64BIT_OFFSET", True),
        ("nc4", "nc4.nc", "NETCDF4", False),
        ("nc4_classic", "nc4_classic.nc", "NETCDF4_CLASSIC", True),
    ]
    manifest: dict[str, Any] = {}
    for key, filename, fmt, classic_only in specs:
        out_path = HERE / filename
        with nc.Dataset(out_path, "w", format=fmt) as ds:
            populate_standard_dataset(ds, format_kind=fmt)
        manifest[key] = collect_reading_manifest(out_path, classic_only=classic_only)
    return manifest


def build_unsupported_fixtures() -> None:
    """Generates dedicated fixture files for documented unsupported NetCDF features."""
    with nc.Dataset(HERE / "nc4_short_rec.nc", "w", format="NETCDF4") as ds:
        ds.createDimension("t", None)
        ds.createDimension("x", 2)
        short_v = ds.createVariable("short_v", "i2", ("t",))
        long_v = ds.createVariable("long_v", "i2", ("t", "x"))
        short_v[0] = 5
        long_v[2] = np.array([1, 2], dtype="i2")

    with nc.Dataset(HERE / "nc4_u1.nc", "w", format="NETCDF4") as ds:
        ds.createDimension("x", 3)
        v = ds.createVariable("u", "u1", ("x",))
        v[:] = np.array([0, 1, 255], dtype="u1")

    with nc.Dataset(HERE / "nc4_i8.nc", "w", format="NETCDF4") as ds:
        ds.createDimension("x", 2)
        v = ds.createVariable("i8v", "i8", ("x",))
        v[:] = np.array([-10, 10], dtype="i8")

    with nc.Dataset(HERE / "nc4_group.nc", "w", format="NETCDF4") as ds:
        ds.createDimension("x", 2)
        v = ds.createVariable("top", "f8", ("x",))
        v[:] = np.array([1.0, 2.0], dtype="f8")
        sub = ds.createGroup("sub")
        sub.createDimension("y", 2)
        sv = sub.createVariable("inner", "f8", ("y",))
        sv[:] = np.array([3.0, 4.0], dtype="f8")

    with nc.Dataset(HERE / "nc4_fletcher32.nc", "w", format="NETCDF4") as ds:
        ds.createDimension("x", 4)
        v = ds.createVariable("fletch", "f8", ("x",), fletcher32=True)
        v[:] = np.array([1.0, 2.0, 3.0, 4.0], dtype="f8")

    with nc.Dataset(HERE / "cdf5.nc", "w", format="NETCDF3_64BIT_DATA") as ds:
        ds.createDimension("x", 2)
        v = ds.createVariable("v", "i4", ("x",))
        v[:] = np.array([1, 2], dtype="i4")

    with nc.Dataset(HERE / "classic_char.nc", "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("x", 3)
        v = ds.createVariable("txt", "S1", ("x",))
        v[:] = np.array([b"a", b"b", b"c"], dtype="S1")

    (HERE / "bad_magic.nc").write_bytes(b"1.5 2.5\n")
    (HERE / "bad_cdf_ver.nc").write_bytes(b"CDF\x05\x00\x00\x00\x00\x00\x00\x00\x00")


def build_edges_fixture() -> dict[str, Any]:
    """Generates `edges.nc`, `zero_rec.nc`, and `edges.json`."""
    edges_path = HERE / "edges.nc"
    with nc.Dataset(edges_path, "w", format="NETCDF3_CLASSIC") as ds:
        ds.setncattr("title", "edges")
        ds.setncattr("n_i32", np.int32(-17))
        ds.setncattr("x_f64", np.float64(6.25))
        ds.setncattr("x_f32", np.float32(-0.5))
        ds.setncattr("x_neg0", np.float64(-0.0))
        ds.setncattr("empty", "")
        ds.setncattr("vec_f", np.array([1.0, 2.0], dtype="f8"))

        ds.createDimension("t", None)
        ds.createDimension("a", 4)
        ds.createDimension("b", 5)
        ds.createDimension("c", 3)

        s1d = ds.createVariable("s1d", "i4", ("b",))
        s1d[:] = np.array([10, 20, 30, 40, 50], dtype="i4")

        s2d = ds.createVariable("s2d", "f8", ("a", "b"))
        s2d[:] = np.arange(20, dtype="f8").reshape((4, 5)) * 0.5

        s3d = ds.createVariable("s3d", "i2", ("a", "b", "c"))
        s3d[:] = np.arange(60, dtype="i2").reshape((4, 5, 3))

        scalar = ds.createVariable("scalar_f8", "f8", ())
        scalar[...] = np.float64(42.5)

        rec = ds.createVariable("rec", "i4", ("t", "c"))
        rec[0] = np.array([1, 2, 3], dtype="i4")
        rec[1] = np.array([4, 5, 6], dtype="i4")
        rec[2] = np.array([7, 8, 9], dtype="i4")

        ds.createVariable("empty_rec", "f8", ("t",))

    zero_path = HERE / "zero_rec.nc"
    with nc.Dataset(zero_path, "w", format="NETCDF3_CLASSIC") as zds:
        zds.createDimension("t", None)
        zds.createDimension("x", 3)
        zds.createVariable("zr", "i2", ("t", "x"))

    with nc.Dataset(edges_path, "r") as ds, nc.Dataset(zero_path, "r") as zds:
        ds.set_auto_mask(False)
        zds.set_auto_mask(False)
        s1d = ds.variables["s1d"]
        s2d = ds.variables["s2d"]
        s3d = ds.variables["s3d"]
        rec = ds.variables["rec"]
        empty_rec = ds.variables["empty_rec"]
        zr = zds.variables["zr"]
        subs = {
            "s1d_all": sub_entry(s1d[:]),
            "s1d_neg_slice": sub_entry(s1d[-4:-1]),
            "s1d_wide_slice": sub_entry(s1d[-100:100]),
            "s1d_big_step": sub_entry(s1d[::50]),
            "s1d_empty_eq": sub_entry(s1d[2:2]),
            "s1d_empty_rev": sub_entry(s1d[4:1]),
            "s1d_empty_neg": sub_entry(s1d[-1:-3]),
            "s1d_step2": sub_entry(s1d[1::2]),
            "s1d_neg_step": sub_entry(s1d[::-1]),
            "s1d_neg_step2": sub_entry(s1d[::-2]),
            "s1d_rev_slice": sub_entry(s1d[3:0:-1]),
            "s1d_empty_negstep": sub_entry(s1d[1:4:-1]),
            "s2d_neg_row": sub_entry(s2d[-1]),
            "s2d_neg_slice": sub_entry(s2d[-1, -3:-1]),
            "s2d_col": sub_entry(s2d[:, 2]),
            "s2d_sub": sub_entry(s2d[1:-1, 1::2]),
            "s2d_neg_step": sub_entry(s2d[::-1, ::-2]),
            "s3d_partial_1": sub_entry(s3d[1]),
            "s3d_partial_2": sub_entry(s3d[1, 2]),
            "s3d_partial_slice": sub_entry(s3d[1:3]),
            "s3d_neg": sub_entry(s3d[-2, -1]),
            "rec_last": sub_entry(rec[-1]),
            "rec_stride": sub_entry(rec[0:3:2, 1:]),
            "rec_neg_step": sub_entry(rec[::-1]),
            "empty_rec_all": sub_entry(empty_rec[0:]),
            "zero_rec_slice": sub_entry(zr[0:]),
        }
        return {
            "subscripts": subs,
            "scalar_f8": float(ds.variables["scalar_f8"][:]),
            "ncattrs": list(ds.ncattrs()),
        }


def file_digest(path: Path) -> dict[str, Any]:
    """Computes `size`, `fnv1a64`, and `sha256` for `path`."""
    data = path.read_bytes()
    return {
        "size": len(data),
        "fnv1a64": fnv1a64(data),
        "sha256": sha256_hex(data),
    }


def write_classic_case(path: Path) -> None:
    """Identical classic writing sequence used for byte-for-byte writer check."""
    with nc.Dataset(path, "w", format="NETCDF3_CLASSIC") as ds:
        ds.setncattr("n", np.int32(3))
        ds.setncattr("x", np.float64(2.5))
        ds.setncattr("s", "hi")
        ds.createDimension("t", None)
        ds.createDimension("x", 3)
        v = ds.createVariable("v", "i2", ("t", "x"))
        v[:] = np.array([[1, 2, 3]], dtype="i2")
        ds.createVariable("w", "f4", ("x",))
        ds.createVariable("z", "f8", ("t",))


def write_cdf2_case(path: Path) -> None:
    """Identical 64-bit offset writing sequence used for byte-for-byte writer check."""
    with nc.Dataset(path, "w", format="NETCDF3_64BIT_OFFSET") as ds:
        ds.createDimension("t", None)
        ds.createDimension("x", 3)
        a = ds.createVariable("a", "i2", ("t", "x"))
        ds.createVariable("b", "i1", ("t",))
        ds.createVariable("c", "i2", ("x",))
        d = ds.createVariable("d", "f8", ("t",))
        d[:] = np.array([1.0, 2.0], dtype="f8")
        a.setncattr("units", "m")


def write_rows_case(path: Path) -> None:
    """Identical slice-writing sequence with gap filling and 4-byte record padding."""
    with nc.Dataset(path, "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("t", None)
        ds.createDimension("x", 3)
        a = ds.createVariable("a", "i2", ("t", "x"))
        ds.createVariable("b", "i1", ("t",))
        a[2] = np.array([4, 5, 6], dtype="i2")
        a[0, ::2] = np.array([7, 8], dtype="i2")


def write_append_case(path: Path) -> None:
    """Creates classic file, closes, reopens in `"a"`, adds variable & values & attr."""
    with nc.Dataset(path, "w", format="NETCDF3_CLASSIC") as ds:
        ds.setncattr("origin", "first")
        ds.createDimension("x", 3)
        u = ds.createVariable("u", "i4", ("x",))
        u[:] = np.array([10, 20, 30], dtype="i4")
    with nc.Dataset(path, "a") as more:
        more.createDimension("y", 2)
        v = more.createVariable("v", "f8", ("x", "y"))
        v[:] = np.array([[1.5, -2.5], [3.0, 4.5], [-5.25, 0.0]], dtype="f8")
        v.setncattr("units", "m/s")


def write_rplus_case(path: Path) -> None:
    """Creates classic file, closes, reopens in `"r+"`, edits slices in place and adds attr."""
    with nc.Dataset(path, "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("x", 4)
        v = ds.createVariable("v", "f4", ("x",))
        v[:] = np.array([1.0, 2.0, 3.0, 4.0], dtype="f4")
    with nc.Dataset(path, "r+") as edit:
        edit.setncattr("edited", np.int32(1))
        edit.variables["v"][1:3] = np.array([20.5, 30.25], dtype="f4")


def write_attrs_edge_case(path: Path) -> None:
    """Writes empty, Unicode, tab/newline, and overwritten attributes."""
    with nc.Dataset(path, "w", format="NETCDF3_CLASSIC") as ds:
        ds.setncattr("empty", "")
        ds.setncattr("unicode", "αβγ Δθλ")
        ds.setncattr("tab_nl", "row1\tcol2\nrow2")
        ds.setncattr("over", "first")
        ds.setncattr("over", "second")
        ds.createDimension("x", 2)
        v = ds.createVariable("v", "f8", ("x",))
        v[:] = np.array([1.25, -2.5], dtype="f8")
        v.setncattr("tag", "one")
        v.setncattr("tag", "two")


def write_scaled_case(path: Path) -> None:
    """Writes a packed variable using `scale_factor` and `add_offset`."""
    with nc.Dataset(path, "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("x", 5)
        v = ds.createVariable("temp", "i2", ("x",))
        v.setncattr("scale_factor", np.float64(0.01))
        v.setncattr("add_offset", np.float64(273.15))
        v[:] = np.array([268.15, 273.15, 275.65, 283.15, 263.15], dtype="f8")


def write_slices_extra_case(path: Path) -> None:
    """Writes negative-step fixed slices, past-end record, and open-ended unlimited slices."""
    with nc.Dataset(path, "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("t", None)
        ds.createDimension("x", 4)
        fixed = ds.createVariable("fixed", "i4", ("x",))
        fixed[:] = np.array([1, 2, 3, 4], dtype="i4")
        fixed[::-2] = np.array([40, 20], dtype="i4")
        rec = ds.createVariable("rec", "i4", ("t", "x"))
        rec[1] = np.array([10, 20, 30, 40], dtype="i4")
        rec[2:4] = np.array([[50, 60, 70, 80], [90, 100, 110, 120]], dtype="i4")
        rec[4] = np.array([1, 2, 3, 4], dtype="i4")


def build_writing_manifest() -> dict[str, Any]:
    """Generates `writing.json` byte digests and expected readback values from `netCDF4`."""
    out: dict[str, Any] = {}
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        for name, fn in [
            ("classic_written", write_classic_case),
            ("cdf2_filled", write_cdf2_case),
            ("rows_slices", write_rows_case),
            ("append_mode", write_append_case),
            ("rplus_mode", write_rplus_case),
            ("attrs_edge", write_attrs_edge_case),
            ("scaled_write", write_scaled_case),
            ("slices_extra", write_slices_extra_case),
        ]:
            target = tmp_dir / f"{name}.nc"
            fn(target)
            entry: dict[str, Any] = {"file": file_digest(target)}
            with nc.Dataset(target, "r") as ds:
                ds.set_auto_mask(False)
                entry["variables"] = {
                    vname: var_entry(var) for vname, var in ds.variables.items()
                }
                entry["dimensions"] = {
                    dname: {"size": int(len(dim)), "unlimited": bool(dim.isunlimited())}
                    for dname, dim in ds.dimensions.items()
                }
                entry["ncattrs"] = list(ds.ncattrs())
            out[name] = entry
    return out


def main() -> None:
    """Generates all NetCDF oracle fixtures and JSON reference manifests deterministically."""
    os.environ["TZ"] = "UTC"
    reading = build_standard_fixtures()
    build_unsupported_fixtures()
    edges = build_edges_fixture()
    writing = build_writing_manifest()

    (HERE / "reading.json").write_text(json.dumps(reading, indent=2, sort_keys=True) + "\n")
    (HERE / "edges.json").write_text(json.dumps(edges, indent=2, sort_keys=True) + "\n")
    (HERE / "writing.json").write_text(json.dumps(writing, indent=2, sort_keys=True) + "\n")
    print(
        f"Generated NetCDF oracle fixtures with netCDF4 {nc.__version__} / numpy {np.__version__}"
    )


if __name__ == "__main__":
    main()
