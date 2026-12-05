"""Deterministic PyArrow 26.0.1 / NumPy 2.5.5 oracle fixture generator for
`crates/driver/tests/oracle/parquet/`.

Run from the repository root (or any working directory) with:

    uv run --with numpy==2.5.5 --with pyarrow==26.0.1 python3 \
        crates/driver/tests/oracle/fixtures/parquet/generate.py

Generates:
- `read/*.parquet`: PyArrow-authored Parquet files covering codecs, page versions,
  page indexes, dictionary fallback, `BYTE_STREAM_SPLIT` on integers and floats,
  delta encodings, `RLE` booleans, all-null pages, 0-row / 1-row / boundary /
  multi-row-group files, widening, logical types, invalid UTF-8, and error paths.
- `read_expected.json`: Golden per-column null flags, little-endian value bytes
  (preserving `-0.0` and NaN payloads bit-for-bit), and UTF-8 string lists read
  from PyArrow for every readable fixture.
- `writing_expected.json`: PyArrow inspection results (schema, physical/logical
  types, encodings, values, null bitmaps, float bits, row-group statistics, and
  two-run determinism SHA-256 digests) for Baryon's `DataFrame.to_parquet`
  output across all write scenarios. (Invokes `baryon build` once during fixture
  generation; CI tests do not run Python.)
"""

from __future__ import annotations

import datetime
import hashlib
import json
import math
import os
import shutil
import struct
import subprocess
import tempfile
from decimal import Decimal
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq

HERE = Path(__file__).resolve().parent
READ_DIR = HERE / "read"
REPO_ROOT = HERE.parents[4]

# Verify pinned oracle versions.
assert pa.__version__ == "26.0.1", f"expected pyarrow 26.0.1, got {pa.__version__}"
assert np.__version__ == "2.5.5", f"expected numpy 2.5.5, got {np.__version__}"


# ---------------------------------------------------------------------------
# Minimal Thrift Compact Protocol page-header walker for structural checks
# ---------------------------------------------------------------------------


def _read_varint(buf: bytes, pos: int) -> tuple[int, int]:
    value = 0
    shift = 0
    while True:
        byte = buf[pos]
        pos += 1
        value |= (byte & 0x7F) << shift
        if byte < 0x80:
            return value, pos
        shift += 7


def _read_zigzag(buf: bytes, pos: int) -> tuple[int, int]:
    value, pos = _read_varint(buf, pos)
    return (value >> 1) ^ -(value & 1), pos


def _skip_thrift(buf: bytes, pos: int, ftype: int) -> int:
    if ftype in (1, 2):
        return pos
    if ftype == 3:
        return pos + 1
    if ftype in (4, 5, 6):
        _, pos = _read_varint(buf, pos)
        return pos
    if ftype == 7:
        return pos + 8
    if ftype == 8:
        size, pos = _read_varint(buf, pos)
        return pos + size
    if ftype in (9, 10):
        head = buf[pos]
        pos += 1
        count = head >> 4
        elem = head & 0x0F
        if count == 15:
            count, pos = _read_varint(buf, pos)
        for _ in range(count):
            if elem in (1, 2):
                pos += 1
            else:
                pos = _skip_thrift(buf, pos, elem)
        return pos
    if ftype == 12:
        while True:
            head = buf[pos]
            pos += 1
            if head == 0:
                break
            delta = head >> 4
            ft = head & 0x0F
            if delta == 0:
                _, pos = _read_zigzag(buf, pos)
            pos = _skip_thrift(buf, pos, ft)
        return pos
    raise ValueError(f"unsupported thrift field type {ftype}")


def _parse_page_header(buf: bytes, pos: int) -> tuple[int, int, int, int, int]:
    """Returns `(page_type, compressed_size, encoding, num_values, body_offset)`."""
    last = 0
    page_type = -1
    comp_size = -1
    encoding = -1
    num_values = -1
    while True:
        head = buf[pos]
        pos += 1
        if head == 0:
            break
        delta = head >> 4
        ft = head & 0x0F
        if delta == 0:
            fid, pos = _read_zigzag(buf, pos)
        else:
            fid = last + delta
        last = fid
        if fid == 1:
            page_type, pos = _read_zigzag(buf, pos)
        elif fid == 3:
            comp_size, pos = _read_zigzag(buf, pos)
        elif fid in (5, 7, 8) and ft == 12:
            ilast = 0
            while True:
                ih = buf[pos]
                pos += 1
                if ih == 0:
                    break
                idelta = ih >> 4
                ift = ih & 0x0F
                if idelta == 0:
                    ifid, pos = _read_zigzag(buf, pos)
                else:
                    ifid = ilast + idelta
                ilast = ifid
                if ifid == 1:
                    num_values, pos = _read_zigzag(buf, pos)
                elif (fid == 8 and ifid == 4) or (fid != 8 and ifid == 2):
                    encoding, pos = _read_zigzag(buf, pos)
                else:
                    pos = _skip_thrift(buf, pos, ift)
        else:
            pos = _skip_thrift(buf, pos, ft)
    return page_type, comp_size, encoding, num_values, pos


def inspect_chunk_pages(raw: bytes, col_meta: pq.ColumnChunkMetaData) -> list[tuple[int, int, int]]:
    """Returns `[(page_type, encoding, num_values), ...]` for one column chunk."""
    offsets = [
        off
        for off in (col_meta.dictionary_page_offset, col_meta.data_page_offset)
        if off is not None and off > 0
    ]
    start = min(offsets)
    end = start + col_meta.total_compressed_size
    pos = start
    pages = []
    while pos < end:
        ptype, comp, enc, nvals, body = _parse_page_header(raw, pos)
        pages.append((ptype, enc, nvals))
        pos = body + comp
    assert pos == end, f"page walk ended at {pos}, expected {end}"
    return pages


# ---------------------------------------------------------------------------
# Golden expectation extraction from PyArrow
# ---------------------------------------------------------------------------


def _baryon_kind_for_arrow(arrow_type: pa.DataType, widen_to: str | None = None) -> tuple[str, int]:
    if widen_to is not None:
        widths = {
            "f64": 8,
            "f32": 4,
            "i8": 1,
            "i16": 2,
            "i32": 4,
            "i64": 8,
            "u8": 1,
            "u16": 2,
            "u32": 4,
            "u64": 8,
            "bool": 1,
            "str": 0,
        }
        return widen_to, widths[widen_to]
    if pa.types.is_float64(arrow_type) or pa.types.is_decimal(arrow_type):
        return "f64", 8
    if pa.types.is_float32(arrow_type):
        return "f32", 4
    if pa.types.is_int8(arrow_type):
        return "i8", 1
    if pa.types.is_int16(arrow_type):
        return "i16", 2
    if pa.types.is_int32(arrow_type) or pa.types.is_date32(arrow_type):
        return "i32", 4
    if pa.types.is_int64(arrow_type) or pa.types.is_timestamp(arrow_type):
        return "i64", 8
    if pa.types.is_uint8(arrow_type):
        return "u8", 1
    if pa.types.is_uint16(arrow_type):
        return "u16", 2
    if pa.types.is_uint32(arrow_type):
        return "u32", 4
    if pa.types.is_uint64(arrow_type):
        return "u64", 8
    if pa.types.is_boolean(arrow_type):
        return "bool", 1
    if pa.types.is_string(arrow_type) or pa.types.is_large_string(arrow_type) or pa.types.is_binary(arrow_type):
        return "str", 0
    raise TypeError(f"unsupported Arrow type {arrow_type}")


def extract_table_expectation(
    table: pa.Table,
    selected_columns: list[str] | None = None,
    target_types: dict[str, tuple[str, bool]] | None = None,
) -> dict:
    """Extracts exact bit-level expected bytes and strings from a PyArrow table."""
    names = selected_columns if selected_columns is not None else list(table.column_names)
    cols_out = []
    for name in names:
        field = table.schema.field(name)
        arr = table.column(name).combine_chunks()
        widen_to, nullable_target = (
            target_types[name] if target_types and name in target_types else (None, field.nullable)
        )
        bkind, width = _baryon_kind_for_arrow(field.type, widen_to)
        n = len(arr)
        is_null = arr.is_null().to_pylist()
        if not nullable_target and bkind in ("f64", "f32"):
            # Documented behavior: missing float into non-optional column becomes NaN.
            null_flags = bytes([0] * n)
        else:
            null_flags = bytes(1 if x else 0 for x in is_null)

        entry: dict = {
            "name": name,
            "kind": bkind,
            "nullable": nullable_target,
            "null_hex": null_flags.hex(),
        }
        if bkind == "str":
            py_vals = arr.to_pylist()
            strings: list[str | None] = []
            for v in py_vals:
                if v is None:
                    strings.append(None)
                elif isinstance(v, bytes):
                    strings.append(v.decode("utf-8"))
                else:
                    strings.append(v)
            entry["strings"] = strings
        elif bkind == "bool":
            py_vals = arr.to_pylist()
            entry["val_hex"] = bytes(1 if v else 0 for v in py_vals).hex()
        else:
            dtype_map = {
                "f64": np.float64,
                "f32": np.float32,
                "i8": np.int8,
                "i16": np.int16,
                "i32": np.int32,
                "i64": np.int64,
                "u8": np.uint8,
                "u16": np.uint16,
                "u32": np.uint32,
                "u64": np.uint64,
            }
            np_dtype = dtype_map[bkind]
            out_bytes = bytearray(n * width)
            if pa.types.is_decimal(field.type):
                py_vals = arr.to_pylist()
                scale = field.type.scale
                denom = 10.0**scale
                for i, v in enumerate(py_vals):
                    if v is None:
                        val = math.nan if not nullable_target else 0.0
                    else:
                        unscaled = int(v.scaleb(scale))
                        val = float(unscaled) / denom
                    out_bytes[i * 8 : (i + 1) * 8] = struct.pack("<d", val)
            elif pa.types.is_date32(field.type):
                raw_i32 = arr.cast(pa.int32()).to_pylist()
                for i, val in enumerate(raw_i32):
                    if val is not None:
                        out_bytes[i * 4 : (i + 1) * 4] = struct.pack("<i", int(val))
            elif pa.types.is_timestamp(field.type):
                raw_i64 = arr.cast(pa.int64()).to_pylist()
                for i, val in enumerate(raw_i64):
                    if val is not None:
                        out_bytes[i * 8 : (i + 1) * 8] = struct.pack("<q", int(val))
            else:
                # Extract raw little-endian bytes for every non-null element.
                if pa.types.is_float32(field.type) and bkind == "f64":
                    raw_np = arr.to_numpy(zero_copy_only=False)
                    for i in range(n):
                        if is_null[i]:
                            if not nullable_target:
                                out_bytes[i * 8 : (i + 1) * 8] = struct.pack("<d", math.nan)
                        else:
                            f32_val = np.float32(raw_np[i])
                            out_bytes[i * 8 : (i + 1) * 8] = struct.pack("<d", float(f32_val))
                elif bkind in ("f64", "f32"):
                    raw_np = arr.to_numpy(zero_copy_only=False)
                    for i in range(n):
                        if is_null[i]:
                            if not nullable_target:
                                fmt = "<d" if bkind == "f64" else "<f"
                                out_bytes[i * width : (i + 1) * width] = struct.pack(fmt, math.nan)
                        else:
                            v = np_dtype(raw_np[i])
                            out_bytes[i * width : (i + 1) * width] = v.tobytes()
                else:
                    py_vals = arr.to_pylist()
                    for i, v in enumerate(py_vals):
                        if v is not None:
                            out_bytes[i * width : (i + 1) * width] = np_dtype(v).tobytes()
            entry["val_hex"] = bytes(out_bytes).hex()
        cols_out.append(entry)
    return {"rows": table.num_rows, "columns": cols_out}


# ---------------------------------------------------------------------------
# PyArrow read fixture generators
# ---------------------------------------------------------------------------


def build_matrix_table(rows: int = 48) -> pa.Table:
    """Builds the 24-column (all 12 types x required/nullable) + ignored column table."""
    f64_payload_nan = struct.unpack("<d", bytes.fromhex("010000000000f87f"))[0]
    f64_neg_nan = struct.unpack("<d", bytes.fromhex("010000000000f8ff"))[0]
    f32_payload_nan = struct.unpack("<f", bytes.fromhex("0100c07f"))[0]
    f32_neg_nan = struct.unpack("<f", bytes.fromhex("0100c0ff"))[0]

    f64_pool = [
        0.0,
        -0.0,
        math.inf,
        -math.inf,
        f64_payload_nan,
        f64_neg_nan,
        5e-324,
        2.2250738585072014e-308,
        1.7976931348623157e308,
        -1.7976931348623157e308,
        1.25,
        -3.5,
    ]
    f32_pool = [
        np.float32(0.0),
        np.float32(-0.0),
        np.float32(math.inf),
        np.float32(-math.inf),
        np.float32(f32_payload_nan),
        np.float32(f32_neg_nan),
        np.float32(1.401298464324817e-45),
        np.float32(1.1754943508222875e-38),
        np.float32(3.4028234663852886e38),
        np.float32(-3.4028234663852886e38),
        np.float32(1.5),
        np.float32(-2.25),
    ]
    i8_pool = [-128, 127, 0, -1, 1, 42, -42, 100]
    i16_pool = [-32768, 32767, 0, -1, 1, 1234, -1234, 30000]
    i32_pool = [-(2**31), 2**31 - 1, 0, -1, 1, 1234567, -1234567, 999]
    i64_pool = [-(2**63), 2**63 - 1, 0, -1, 1, 9007199254740993, -9007199254740993, 7]
    u8_pool = [0, 255, 1, 127, 128, 200, 17, 99]
    u16_pool = [0, 65535, 1, 32767, 32768, 50000, 123, 999]
    u32_pool = [0, 2**32 - 1, 1, 2**31 - 1, 2**31, 3000000000, 77, 123456]
    u64_pool = [0, 2**64 - 1, 1, 2**63 - 1, 2**63, 2**63 + 7, 123456789012345, 9]
    bool_pool = [True, False, True, True, False, False, True, False]
    str_pool = [
        "",
        "a",
        "héllo",
        "日本語",
        "line\nbreak",
        'q"r',
        "x,y",
        "🚀",
        "<none>",
        "long_" * 16,
    ]

    def req(pool, r):
        return [pool[(i * 5 + i // 7) % len(pool)] for i in range(r)]

    def opt(pool, r, null_mod):
        return [None if (i % null_mod == 1) else pool[(i * 3 + 1) % len(pool)] for i in range(r)]

    fields = [
        pa.field("req_f64", pa.float64(), nullable=False),
        pa.field("opt_f64", pa.float64(), nullable=True),
        pa.field("req_f32", pa.float32(), nullable=False),
        pa.field("opt_f32", pa.float32(), nullable=True),
        pa.field("req_i8", pa.int8(), nullable=False),
        pa.field("opt_i8", pa.int8(), nullable=True),
        pa.field("req_i16", pa.int16(), nullable=False),
        pa.field("opt_i16", pa.int16(), nullable=True),
        pa.field("req_i32", pa.int32(), nullable=False),
        pa.field("opt_i32", pa.int32(), nullable=True),
        pa.field("req_i64", pa.int64(), nullable=False),
        pa.field("opt_i64", pa.int64(), nullable=True),
        pa.field("req_u8", pa.uint8(), nullable=False),
        pa.field("opt_u8", pa.uint8(), nullable=True),
        pa.field("req_u16", pa.uint16(), nullable=False),
        pa.field("opt_u16", pa.uint16(), nullable=True),
        pa.field("req_u32", pa.uint32(), nullable=False),
        pa.field("opt_u32", pa.uint32(), nullable=True),
        pa.field("req_u64", pa.uint64(), nullable=False),
        pa.field("opt_u64", pa.uint64(), nullable=True),
        pa.field("req_bool", pa.bool_(), nullable=False),
        pa.field("opt_bool", pa.bool_(), nullable=True),
        pa.field("req_str", pa.string(), nullable=False),
        pa.field("opt_str", pa.string(), nullable=True),
        pa.field("extra_list", pa.list_(pa.int64()), nullable=True),
    ]
    data = {
        "req_f64": req(f64_pool, rows),
        "opt_f64": opt(f64_pool, rows, 4),
        "req_f32": req(f32_pool, rows),
        "opt_f32": opt(f32_pool, rows, 5),
        "req_i8": req(i8_pool, rows),
        "opt_i8": opt(i8_pool, rows, 3),
        "req_i16": req(i16_pool, rows),
        "opt_i16": opt(i16_pool, rows, 4),
        "req_i32": req(i32_pool, rows),
        "opt_i32": opt(i32_pool, rows, 5),
        "req_i64": req(i64_pool, rows),
        "opt_i64": opt(i64_pool, rows, 3),
        "req_u8": req(u8_pool, rows),
        "opt_u8": opt(u8_pool, rows, 4),
        "req_u16": req(u16_pool, rows),
        "opt_u16": opt(u16_pool, rows, 5),
        "req_u32": req(u32_pool, rows),
        "opt_u32": opt(u32_pool, rows, 3),
        "req_u64": req(u64_pool, rows),
        "opt_u64": opt(u64_pool, rows, 4),
        "req_bool": req(bool_pool, rows),
        "opt_bool": opt(bool_pool, rows, 3),
        "req_str": req(str_pool, rows),
        "opt_str": opt(str_pool, rows, 4),
        "extra_list": [[i, i + 1] if i % 2 == 0 else None for i in range(rows)],
    }
    return pa.table(data, schema=pa.schema(fields))


def generate_read_fixtures() -> dict:
    if READ_DIR.exists():
        shutil.rmtree(READ_DIR)
    READ_DIR.mkdir(parents=True, exist_ok=True)
    expected: dict[str, dict] = {}

    matrix = build_matrix_table(48)
    matrix_selected = [f.name for f in matrix.schema if f.name != "extra_list"]
    matrix_exp = extract_table_expectation(matrix, selected_columns=matrix_selected)

    codecs = [
        ("none", "NONE"),
        ("snappy", "SNAPPY"),
        ("gzip", "GZIP"),
        ("zstd", "ZSTD"),
        ("lz4_raw", "LZ4_RAW"),
    ]
    for slug, codec in codecs:
        p1 = READ_DIR / f"matrix_v1_{slug}.parquet"
        pq.write_table(
            matrix,
            p1,
            version="1.0",
            data_page_version="1.0",
            compression=codec,
            row_group_size=19,
            data_page_size=64,
            write_batch_size=11,
            use_dictionary=True,
        )
        expected[f"matrix_v1_{slug}"] = matrix_exp

        p2 = READ_DIR / f"matrix_v2_{slug}.parquet"
        pq.write_table(
            matrix,
            p2,
            version="2.6",
            data_page_version="2.0",
            compression=codec,
            row_group_size=19,
            data_page_size=64,
            write_batch_size=11,
            use_dictionary=True,
            write_page_index=True,
        )
        expected[f"matrix_v2_{slug}"] = matrix_exp

    # Plain encoding (v1 & v2)
    for ver, dpv, slug in [("1.0", "1.0", "enc_plain_v1"), ("2.6", "2.0", "enc_plain_v2")]:
        pq.write_table(
            matrix,
            READ_DIR / f"{slug}.parquet",
            version=ver,
            data_page_version=dpv,
            use_dictionary=False,
            row_group_size=24,
            data_page_size=64,
            write_batch_size=11,
            write_page_index=(ver == "2.6"),
        )
        expected[slug] = matrix_exp

    # Dictionary encoding (v1 PLAIN_DICTIONARY & v2 RLE_DICTIONARY)
    dict_schema = pa.schema(
        [
            pa.field("f64_req", pa.float64(), nullable=False),
            pa.field("f64_opt", pa.float64(), nullable=True),
            pa.field("f32_opt", pa.float32(), nullable=True),
            pa.field("i32_req", pa.int32(), nullable=False),
            pa.field("i64_opt", pa.int64(), nullable=True),
            pa.field("u32_req", pa.uint32(), nullable=False),
            pa.field("u64_opt", pa.uint64(), nullable=True),
            pa.field("s_req", pa.string(), nullable=False),
            pa.field("s_opt", pa.string(), nullable=True),
        ]
    )
    n_dict = 96
    dict_tbl = pa.table(
        {
            "f64_req": [[-0.0, 0.0, math.nan, math.inf, -math.inf, 1.5][i % 6] for i in range(n_dict)],
            "f64_opt": [None if i % 5 == 0 else [-0.0, 0.0, math.nan, 2.5][i % 4] for i in range(n_dict)],
            "f32_opt": [None if i % 4 == 1 else np.float32([-0.0, 1.5, math.nan][i % 3]) for i in range(n_dict)],
            "i32_req": [[-10, 0, 10, 2**31 - 1][i % 4] for i in range(n_dict)],
            "i64_opt": [None if i % 6 == 2 else [-(2**63), 0, 2**63 - 1][i % 3] for i in range(n_dict)],
            "u32_req": [[0, 2**31, 2**32 - 1][i % 3] for i in range(n_dict)],
            "u64_opt": [None if i % 7 == 0 else [0, 2**63, 2**64 - 1][i % 3] for i in range(n_dict)],
            "s_req": [["AAPL", "MSFT", "", "héllo", "🚀"][i % 5] for i in range(n_dict)],
            "s_opt": [None if i % 3 == 0 else ["", "日本", "x,y", "a"][i % 4] for i in range(n_dict)],
        },
        schema=dict_schema,
    )
    dict_exp = extract_table_expectation(dict_tbl)
    for ver, dpv, slug in [("1.0", "1.0", "enc_dict_v1"), ("2.6", "2.0", "enc_dict_v2")]:
        p = READ_DIR / f"{slug}.parquet"
        pq.write_table(
            dict_tbl,
            p,
            version=ver,
            data_page_version=dpv,
            use_dictionary=True,
            row_group_size=48,
            data_page_size=64,
            write_batch_size=13,
            write_page_index=(ver == "2.6"),
        )
        expected[slug] = dict_exp

    # Mid-row-group dictionary fallback (v1 & v2)
    fb_rows = 192
    fb_schema = pa.schema(
        [
            pa.field("s_req", pa.string(), nullable=False),
            pa.field("s_opt", pa.string(), nullable=True),
            pa.field("i64_req", pa.int64(), nullable=False),
            pa.field("i64_opt", pa.int64(), nullable=True),
            pa.field("f64_req", pa.float64(), nullable=False),
            pa.field("f64_opt", pa.float64(), nullable=True),
        ]
    )
    fb_tbl = pa.table(
        {
            "s_req": ["rep"] * 64 + [f"unique_{i:04d}_" + ("x" * 16) for i in range(fb_rows - 64)],
            "s_opt": [
                None if i % 9 == 4 else ("rep_opt" if i < 64 else f"opt_{i:04d}_" + ("y" * 16))
                for i in range(fb_rows)
            ],
            "i64_req": [7] * 64 + [100000 + i for i in range(fb_rows - 64)],
            "i64_opt": [None if i % 7 == 3 else (42 if i < 64 else 200000 + i) for i in range(fb_rows)],
            "f64_req": [-0.0] * 64 + [float(i) + 0.25 for i in range(fb_rows - 64)],
            "f64_opt": [None if i % 5 == 2 else (1.5 if i < 64 else float(i) * 1.125) for i in range(fb_rows)],
        },
        schema=fb_schema,
    )
    fb_exp = extract_table_expectation(fb_tbl)
    for ver, dpv, dict_enc, slug in [
        ("1.0", "1.0", 2, "enc_dict_fallback_v1"),
        ("2.6", "2.0", 8, "enc_dict_fallback_v2"),
    ]:
        p = READ_DIR / f"{slug}.parquet"
        pq.write_table(
            fb_tbl,
            p,
            version=ver,
            data_page_version=dpv,
            use_dictionary=True,
            dictionary_pagesize_limit=128,
            data_page_size=64,
            write_batch_size=32,
            row_group_size=fb_rows,
            compression="NONE",
        )
        raw = p.read_bytes()
        pf = pq.ParquetFile(p)
        assert pf.metadata.num_row_groups == 1
        for col_idx in range(len(fb_schema)):
            pages = inspect_chunk_pages(raw, pf.metadata.row_group(0).column(col_idx))
            data_encs = {enc for ptype, enc, _ in pages if ptype in (0, 3)}
            assert dict_enc in data_encs and 0 in data_encs, (
                f"{slug} col {col_idx} did not fall back mid-row-group: {pages}"
            )
        expected[slug] = fb_exp

    # BYTE_STREAM_SPLIT on INT32, INT64, FLOAT, DOUBLE (with nulls, v1 & v2)
    bss_rows = 64
    bss_schema = pa.schema(
        [
            pa.field("i32_req", pa.int32(), nullable=False),
            pa.field("i32_opt", pa.int32(), nullable=True),
            pa.field("i64_req", pa.int64(), nullable=False),
            pa.field("i64_opt", pa.int64(), nullable=True),
            pa.field("f32_req", pa.float32(), nullable=False),
            pa.field("f32_opt", pa.float32(), nullable=True),
            pa.field("f64_req", pa.float64(), nullable=False),
            pa.field("f64_opt", pa.float64(), nullable=True),
        ]
    )
    bss_tbl = pa.table(
        {
            "i32_req": [-(2**31), 2**31 - 1, -1, 0] * 16,
            "i32_opt": [None if i % 4 == 1 else (i * 1000 - 20000) for i in range(bss_rows)],
            "i64_req": [-(2**63), 2**63 - 1, -99, 1234567890123] * 16,
            "i64_opt": [None if i % 3 == 0 else (i * 987654321 - 10**11) for i in range(bss_rows)],
            "f32_req": [np.float32(x) for x in ([0.0, -0.0, math.nan, math.inf, -math.inf, 1e-45, 1.5, -2.5] * 8)],
            "f32_opt": [None if i % 5 == 2 else np.float32([-0.0, math.nan, 3.25][i % 3]) for i in range(bss_rows)],
            "f64_req": [0.0, -0.0, math.nan, math.inf, -math.inf, 5e-324, 1.5, -2.5] * 8,
            "f64_opt": [None if i % 6 == 4 else [-0.0, math.nan, 1.7976931348623157e308][i % 3] for i in range(bss_rows)],
        },
        schema=bss_schema,
    )
    bss_exp = extract_table_expectation(bss_tbl)
    for ver, dpv, slug in [("1.0", "1.0", "enc_bss_v1"), ("2.6", "2.0", "enc_bss_v2")]:
        p = READ_DIR / f"{slug}.parquet"
        pq.write_table(
            bss_tbl,
            p,
            version=ver,
            data_page_version=dpv,
            use_dictionary=False,
            use_byte_stream_split=True,
            data_page_size=64,
            write_batch_size=13,
            compression="SNAPPY",
        )
        pf = pq.ParquetFile(p)
        for col_idx in range(len(bss_schema)):
            assert "BYTE_STREAM_SPLIT" in pf.metadata.row_group(0).column(col_idx).encodings
        expected[slug] = bss_exp

    # Delta encodings (DELTA_BINARY_PACKED, DELTA_LENGTH_BYTE_ARRAY, DELTA_BYTE_ARRAY)
    delta_rows = 300
    delta_schema = pa.schema(
        [
            pa.field("i32_req", pa.int32(), nullable=False),
            pa.field("i32_opt", pa.int32(), nullable=True),
            pa.field("i64_req", pa.int64(), nullable=False),
            pa.field("i64_opt", pa.int64(), nullable=True),
            pa.field("u32_req", pa.uint32(), nullable=False),
            pa.field("u32_opt", pa.uint32(), nullable=True),
            pa.field("u64_req", pa.uint64(), nullable=False),
            pa.field("u64_opt", pa.uint64(), nullable=True),
            pa.field("s_dlba_req", pa.string(), nullable=False),
            pa.field("s_dlba_opt", pa.string(), nullable=True),
            pa.field("s_dba_req", pa.string(), nullable=False),
            pa.field("s_dba_opt", pa.string(), nullable=True),
        ]
    )
    stems = ["", "inter", "interval", "international", "日本", "日本語", "🚀"]
    delta_tbl = pa.table(
        {
            "i32_req": [-(2**31) if i % 5 == 0 else (2**31 - 1 if i % 5 == 1 else i - 150) for i in range(delta_rows)],
            "i32_opt": [None if i % 7 == 0 else (42 if i < 50 else i * 3 - 500) for i in range(delta_rows)],
            "i64_req": [-(2**63) if i % 6 == 0 else (2**63 - 1 if i % 6 == 1 else 7) for i in range(delta_rows)],
            "i64_opt": [None if i % 4 == 3 else (-(2**63) + i * 10**12) for i in range(delta_rows)],
            "u32_req": [0 if i % 3 == 0 else (2**32 - 1 if i % 3 == 1 else 2**31 + i) for i in range(delta_rows)],
            "u32_opt": [None if i % 5 == 4 else (i * 10000000) for i in range(delta_rows)],
            "u64_req": [0 if i % 4 == 0 else (2**64 - 1 if i % 4 == 1 else 2**63 + i) for i in range(delta_rows)],
            "u64_opt": [None if i % 8 == 1 else (2**63 + i * 10**13) for i in range(delta_rows)],
            "s_dlba_req": [stems[i % len(stems)] + str(i) for i in range(delta_rows)],
            "s_dlba_opt": [None if i % 6 == 5 else (stems[(i * 3) % len(stems)]) for i in range(delta_rows)],
            "s_dba_req": [stems[i % len(stems)] + ("_tail" if i % 2 == 0 else "_other") for i in range(delta_rows)],
            "s_dba_opt": [None if i % 5 == 0 else (stems[i % len(stems)] + f"-{i % 11}") for i in range(delta_rows)],
        },
        schema=delta_schema,
    )
    pq.write_table(
        delta_tbl,
        READ_DIR / "enc_delta_v2.parquet",
        version="2.6",
        data_page_version="2.0",
        use_dictionary=False,
        data_page_size=128,
        write_batch_size=40,
        compression="ZSTD",
        column_encoding={
            "i32_req": "DELTA_BINARY_PACKED",
            "i32_opt": "DELTA_BINARY_PACKED",
            "i64_req": "DELTA_BINARY_PACKED",
            "i64_opt": "DELTA_BINARY_PACKED",
            "u32_req": "DELTA_BINARY_PACKED",
            "u32_opt": "DELTA_BINARY_PACKED",
            "u64_req": "DELTA_BINARY_PACKED",
            "u64_opt": "DELTA_BINARY_PACKED",
            "s_dlba_req": "DELTA_LENGTH_BYTE_ARRAY",
            "s_dlba_opt": "DELTA_LENGTH_BYTE_ARRAY",
            "s_dba_req": "DELTA_BYTE_ARRAY",
            "s_dba_opt": "DELTA_BYTE_ARRAY",
        },
    )
    expected["enc_delta_v2"] = extract_table_expectation(delta_tbl)

    # RLE booleans under v1 & v2
    rle_rows = 137
    rle_schema = pa.schema(
        [
            pa.field("b_req", pa.bool_(), nullable=False),
            pa.field("b_opt", pa.bool_(), nullable=True),
        ]
    )
    rle_tbl = pa.table(
        {
            "b_req": [(True if (i // 20) % 2 == 0 else (i % 2 == 0)) for i in range(rle_rows)],
            "b_opt": [None if i % 9 == 2 else ((i * 3) % 2 == 0) for i in range(rle_rows)],
        },
        schema=rle_schema,
    )
    rle_exp = extract_table_expectation(rle_tbl)
    for ver, dpv, slug in [("1.0", "1.0", "enc_rle_bool_v1"), ("2.6", "2.0", "enc_rle_bool_v2")]:
        pq.write_table(
            rle_tbl,
            READ_DIR / f"{slug}.parquet",
            version=ver,
            data_page_version=dpv,
            use_dictionary=False,
            data_page_size=32,
            write_batch_size=19,
            column_encoding={"b_req": "RLE", "b_opt": "RLE"},
            compression="SNAPPY",
        )
        expected[slug] = rle_exp

    # All-null pages across EVERY encoding (v1 + v2)
    an_rows = 25
    an_schema = pa.schema(
        [
            pa.field("b_rle", pa.bool_(), nullable=True),
            pa.field("i32_dbp", pa.int32(), nullable=True),
            pa.field("i64_dbp", pa.int64(), nullable=True),
            pa.field("s_dlba", pa.string(), nullable=True),
            pa.field("s_dba", pa.string(), nullable=True),
            pa.field("f32_bss", pa.float32(), nullable=True),
            pa.field("f64_bss", pa.float64(), nullable=True),
            pa.field("i32_bss", pa.int32(), nullable=True),
            pa.field("i64_bss", pa.int64(), nullable=True),
            pa.field("i32_plain", pa.int32(), nullable=True),
            pa.field("s_plain", pa.string(), nullable=True),
        ]
    )
    an_tbl = pa.table({f.name: pa.array([None] * an_rows, type=f.type) for f in an_schema}, schema=an_schema)
    an_exp = extract_table_expectation(an_tbl)
    for ver, dpv, slug in [("1.0", "1.0", "all_null_v1"), ("2.6", "2.0", "all_null_v2")]:
        pq.write_table(
            an_tbl,
            READ_DIR / f"{slug}.parquet",
            version=ver,
            data_page_version=dpv,
            use_dictionary=False,
            compression="SNAPPY",
            column_encoding={
                "b_rle": "RLE",
                "i32_dbp": "DELTA_BINARY_PACKED",
                "i64_dbp": "DELTA_BINARY_PACKED",
                "s_dlba": "DELTA_LENGTH_BYTE_ARRAY",
                "s_dba": "DELTA_BYTE_ARRAY",
                "f32_bss": "BYTE_STREAM_SPLIT",
                "f64_bss": "BYTE_STREAM_SPLIT",
                "i32_bss": "BYTE_STREAM_SPLIT",
                "i64_bss": "BYTE_STREAM_SPLIT",
                "i32_plain": "PLAIN",
                "s_plain": "PLAIN",
            },
        )
        expected[slug] = an_exp

    an_dict_schema = pa.schema(
        [
            pa.field("i32_dict", pa.int32(), nullable=True),
            pa.field("f64_dict", pa.float64(), nullable=True),
            pa.field("s_dict", pa.string(), nullable=True),
        ]
    )
    an_dict_tbl = pa.table(
        {f.name: pa.array([None] * an_rows, type=f.type) for f in an_dict_schema},
        schema=an_dict_schema,
    )
    an_dict_exp = extract_table_expectation(an_dict_tbl)
    for ver, dpv, slug in [("1.0", "1.0", "all_null_dict_v1"), ("2.6", "2.0", "all_null_dict_v2")]:
        pq.write_table(
            an_dict_tbl,
            READ_DIR / f"{slug}.parquet",
            version=ver,
            data_page_version=dpv,
            use_dictionary=True,
            compression="NONE",
        )
        expected[slug] = an_dict_exp

    # Mixed all-null page + populated page + all-null page inside ONE row group
    mix_schema = pa.schema(
        [
            pa.field("b_rle", pa.bool_(), nullable=True),
            pa.field("i32_dbp", pa.int32(), nullable=True),
            pa.field("s_dlba", pa.string(), nullable=True),
            pa.field("s_dba", pa.string(), nullable=True),
            pa.field("f64_bss", pa.float64(), nullable=True),
            pa.field("i32_plain", pa.int32(), nullable=True),
        ]
    )
    mix_tbl = pa.table(
        {
            "b_rle": [None] * 16 + [i % 2 == 0 for i in range(16)] + [None] * 16,
            "i32_dbp": [None] * 16 + [i * 17 - 100 for i in range(16)] + [None] * 16,
            "s_dlba": [None] * 16 + [f"w{i}" for i in range(16)] + [None] * 16,
            "s_dba": [None] * 16 + [f"prefix_{i}" for i in range(16)] + [None] * 16,
            "f64_bss": [None] * 16 + [float(i) - 0.5 for i in range(16)] + [None] * 16,
            "i32_plain": [None] * 16 + [i + 1 for i in range(16)] + [None] * 16,
        },
        schema=mix_schema,
    )
    p_mix = READ_DIR / "all_null_mixed_pages.parquet"
    pq.write_table(
        mix_tbl,
        p_mix,
        version="2.6",
        data_page_version="2.0",
        use_dictionary=False,
        row_group_size=48,
        data_page_size=32,
        write_batch_size=16,
        compression="NONE",
        column_encoding={
            "b_rle": "RLE",
            "i32_dbp": "DELTA_BINARY_PACKED",
            "s_dlba": "DELTA_LENGTH_BYTE_ARRAY",
            "s_dba": "DELTA_BYTE_ARRAY",
            "f64_bss": "BYTE_STREAM_SPLIT",
            "i32_plain": "PLAIN",
        },
    )
    expected["all_null_mixed_pages"] = extract_table_expectation(mix_tbl)

    # Empty 0-row files
    empty_dict_schema = pa.schema(
        [
            pa.field("a", pa.int64(), nullable=False),
            pa.field("b", pa.f64() if False else pa.float64(), nullable=True),
            pa.field("s", pa.string(), nullable=True),
        ]
    )
    empty_dict_tbl = pa.Table.from_pylist([], schema=empty_dict_schema)
    pq.write_table(empty_dict_tbl, READ_DIR / "empty_dict.parquet", use_dictionary=True)
    expected["empty_dict"] = extract_table_expectation(empty_dict_tbl)

    empty_bool_schema = pa.schema(
        [
            pa.field("a", pa.int64(), nullable=False),
            pa.field("flag", pa.bool_(), nullable=True),
            pa.field("s", pa.string(), nullable=True),
        ]
    )
    empty_bool_tbl = pa.Table.from_pylist([], schema=empty_bool_schema)
    pq.write_table(empty_bool_tbl, READ_DIR / "empty_bool.parquet", use_dictionary=True)
    expected["empty_bool"] = extract_table_expectation(empty_bool_tbl)

    pq.write_table(empty_dict_tbl, READ_DIR / "empty_plain.parquet", use_dictionary=False)
    expected["empty_plain"] = extract_table_expectation(empty_dict_tbl)

    # 1-row and boundary row-count files (1, 7, 8, 9, 127, 128, 129, 256)
    one_tbl = build_matrix_table(1)
    pq.write_table(one_tbl, READ_DIR / "one_row.parquet", version="2.6", data_page_version="2.0")
    expected["one_row"] = extract_table_expectation(one_tbl, selected_columns=matrix_selected)

    bnd_schema = pa.schema(
        [
            pa.field("i32_plain", pa.int32(), nullable=True),
            pa.field("b_rle", pa.bool_(), nullable=True),
            pa.field("i64_dbp", pa.int64(), nullable=True),
            pa.field("s_dba", pa.string(), nullable=True),
            pa.field("f64_bss", pa.float64(), nullable=True),
        ]
    )
    for n in [7, 8, 9, 127, 128, 129, 256]:
        btbl = pa.table(
            {
                "i32_plain": [None if i % 4 == 0 else i - 50 for i in range(n)],
                "b_rle": [None if i % 5 == 1 else (i % 2 == 0) for i in range(n)],
                "i64_dbp": [None if i % 6 == 2 else (i * 1000 - 5000) for i in range(n)],
                "s_dba": [None if i % 7 == 3 else f"row_{i:03d}" for i in range(n)],
                "f64_bss": [None if i % 8 == 4 else (float(i) * 0.5 - 3.0) for i in range(n)],
            },
            schema=bnd_schema,
        )
        slug = f"boundary_{n}"
        pq.write_table(
            btbl,
            READ_DIR / f"{slug}.parquet",
            version="2.6",
            data_page_version="2.0",
            use_dictionary=False,
            column_encoding={
                "i32_plain": "PLAIN",
                "b_rle": "RLE",
                "i64_dbp": "DELTA_BINARY_PACKED",
                "s_dba": "DELTA_BYTE_ARRAY",
                "f64_bss": "BYTE_STREAM_SPLIT",
            },
        )
        expected[slug] = extract_table_expectation(btbl)

    # Multi-row-group: RG0 all-null + RG1 populated + RG2 all-null
    mrg_schema = pa.schema(
        [
            pa.field("n", pa.int64(), nullable=True),
            pa.field("x", pa.float64(), nullable=True),
            pa.field("b", pa.bool_(), nullable=True),
            pa.field("s", pa.string(), nullable=True),
        ]
    )
    mrg_tbl = pa.table(
        {
            "n": [None] * 17 + [i * 10 - 50 for i in range(17)] + [None] * 9,
            "x": [None] * 17 + [float(i) - 0.25 for i in range(17)] + [None] * 9,
            "b": [None] * 17 + [i % 2 == 0 for i in range(17)] + [None] * 9,
            "s": [None] * 17 + [f"v{i}" for i in range(17)] + [None] * 9,
        },
        schema=mrg_schema,
    )
    pq.write_table(mrg_tbl, READ_DIR / "multi_rg_nulls.parquet", row_group_size=17)
    expected["multi_rg_nulls"] = extract_table_expectation(mrg_tbl)

    # Multi-row-group: RG0 dictionary + RG1 PLAIN fallback
    mrg_dp_schema = pa.schema(
        [
            pa.field("s", pa.string(), nullable=True),
            pa.field("n", pa.int64(), nullable=True),
        ]
    )
    mrg_dp_tbl = pa.table(
        {
            "s": ["rep"] * 32 + [f"uniq_{i:04d}_" + ("z" * 20) for i in range(32)],
            "n": [7] * 32 + [1000 + i for i in range(32)],
        },
        schema=mrg_dp_schema,
    )
    pq.write_table(
        mrg_dp_tbl,
        READ_DIR / "multi_rg_dict_plain.parquet",
        version="2.6",
        data_page_version="2.0",
        row_group_size=32,
        dictionary_pagesize_limit=32,
        data_page_size=64,
        write_batch_size=8,
        compression="NONE",
    )
    expected["multi_rg_dict_plain"] = extract_table_expectation(mrg_dp_tbl)

    # Widening & null-float-to-NaN paths
    wide_schema = pa.schema(
        [
            pa.field("f32_to_f64_req", pa.float32(), nullable=False),
            pa.field("f32_to_f64_opt", pa.float32(), nullable=True),
            pa.field("f32_null_to_nan", pa.float32(), nullable=True),
            pa.field("f64_null_to_nan", pa.float64(), nullable=True),
            pa.field("u8_to_i16", pa.uint8(), nullable=False),
            pa.field("u8_to_u64", pa.uint8(), nullable=True),
            pa.field("i8_to_i64", pa.int8(), nullable=False),
            pa.field("i32_to_i64", pa.int32(), nullable=True),
            pa.field("u32_to_u64", pa.uint32(), nullable=False),
            pa.field("i64_to_i16", pa.int64(), nullable=True),
        ]
    )
    wide_tbl = pa.table(
        {
            "f32_to_f64_req": [np.float32(x) for x in [0.0, -0.0, math.inf, -math.inf, math.nan, 1.401298e-45, 3.4028235e38, -1.5]],
            "f32_to_f64_opt": [np.float32(-0.0), None, np.float32(math.nan), np.float32(2.25), None, np.float32(-3.5), np.float32(math.inf), None],
            "f32_null_to_nan": [np.float32(1.5), None, np.float32(-0.0), None, np.float32(math.nan), np.float32(-2.25), None, np.float32(4.0)],
            "f64_null_to_nan": [1.5, None, -0.0, None, math.nan, -2.25, None, 4.0],
            "u8_to_i16": [0, 1, 127, 128, 255, 42, 99, 200],
            "u8_to_u64": [0, None, 255, 1, None, 128, 7, None],
            "i8_to_i64": [-128, -1, 0, 1, 127, -42, 42, 100],
            "i32_to_i64": [-(2**31), None, 0, 2**31 - 1, None, -1, 1, 42],
            "u32_to_u64": [0, 1, 2**31 - 1, 2**31, 2**32 - 1, 123, 456, 789],
            "i64_to_i16": [-32768, None, 0, 32767, None, -1, 1, 1234],
        },
        schema=wide_schema,
    )
    pq.write_table(wide_tbl, READ_DIR / "widening.parquet")
    expected["widening"] = extract_table_expectation(
        wide_tbl,
        target_types={
            "f32_to_f64_req": ("f64", False),
            "f32_to_f64_opt": ("f64", True),
            "f32_null_to_nan": ("f32", False),
            "f64_null_to_nan": ("f64", False),
            "u8_to_i16": ("i16", False),
            "u8_to_u64": ("u64", True),
            "i8_to_i64": ("i64", False),
            "i32_to_i64": ("i64", True),
            "u32_to_u64": ("u64", False),
            "i64_to_i16": ("i16", True),
        },
    )

    # Logical types (date32, timestamps, store_decimal_as_integer, large_string, binary UTF-8)
    d = datetime.date
    dt = datetime.datetime
    log_schema = pa.schema(
        [
            pa.field("d32_req", pa.date32(), nullable=False),
            pa.field("d32_opt", pa.date32(), nullable=True),
            pa.field("ts_ms", pa.timestamp("ms"), nullable=False),
            pa.field("ts_us", pa.timestamp("us"), nullable=True),
            pa.field("ts_ns", pa.timestamp("ns"), nullable=False),
            pa.field("ts_utc", pa.timestamp("us", tz="UTC"), nullable=True),
            pa.field("ts_ny", pa.timestamp("ns", tz="America/New_York"), nullable=True),
            pa.field("dec_5_2", pa.decimal128(5, 2), nullable=True),
            pa.field("dec_9_0", pa.decimal128(9, 0), nullable=False),
            pa.field("dec_9_9", pa.decimal128(9, 9), nullable=True),
            pa.field("dec_10_2", pa.decimal128(10, 2), nullable=True),
            pa.field("dec_18_0", pa.decimal128(18, 0), nullable=False),
            pa.field("dec_18_18", pa.decimal128(18, 18), nullable=True),
            pa.field("lstr_req", pa.large_string(), nullable=False),
            pa.field("lstr_opt", pa.large_string(), nullable=True),
            pa.field("bin_req", pa.binary(), nullable=False),
            pa.field("bin_opt", pa.binary(), nullable=True),
        ]
    )
    log_tbl = pa.table(
        {
            "d32_req": [d(1970, 1, 1), d(2026, 1, 2), d(1969, 12, 31), d(1, 1, 1), d(9999, 12, 31)],
            "d32_opt": [d(2026, 1, 2), None, d(1969, 12, 31), None, d(2000, 2, 29)],
            "ts_ms": [
                dt(1970, 1, 1),
                dt(2026, 1, 2, 3, 4, 5, 678000),
                dt(1969, 12, 31, 23, 59, 59, 999000),
                dt(1, 1, 1),
                dt(9999, 12, 31, 23, 59, 59),
            ],
            "ts_us": [
                dt(1970, 1, 1),
                None,
                dt(1969, 12, 31, 23, 59, 59, 999999),
                dt(1, 1, 1),
                dt(2000, 2, 29, 12, 30, 0),
            ],
            "ts_ns": [0, 1767323045678901234, -1000, -8520336000000000000, 7289654399000000000],
            "ts_utc": [
                dt(2026, 1, 2, 3, 4, 5, tzinfo=datetime.timezone.utc),
                None,
                dt(1970, 1, 1, 0, 0, 1, tzinfo=datetime.timezone.utc),
                None,
                dt(1969, 12, 31, 23, 59, 59, tzinfo=datetime.timezone.utc),
            ],
            "ts_ny": [0, 1767323045678901000, None, -1000000, 951782400000000000],
            "dec_5_2": [Decimal("12.34"), Decimal("-0.05"), None, Decimal("999.99"), Decimal("-999.99")],
            "dec_9_0": [Decimal("0"), Decimal("123456789"), Decimal("-999999999"), Decimal("1"), Decimal("-1")],
            "dec_9_9": [Decimal("0.123456789"), Decimal("-0.000000001"), None, Decimal("0.000000000"), Decimal("-0.999999999")],
            "dec_10_2": [Decimal("12345678.90"), None, Decimal("-12345678.90"), Decimal("0.01"), Decimal("-0.01")],
            "dec_18_0": [
                Decimal("0"),
                Decimal("123456789012345678"),
                Decimal("-123456789012345678"),
                Decimal("1"),
                Decimal("-1"),
            ],
            "dec_18_18": [
                Decimal("0.123456789012345678"),
                Decimal("-0.000000000000000001"),
                None,
                Decimal("0.000000000000000000"),
                Decimal("-0.500000000000000000"),
            ],
            "lstr_req": ["", "alpha", "héllo", "日本語", "🚀"],
            "lstr_opt": ["x", None, "", "y", None],
            "bin_req": [b"", b"ascii", b"\xc3\xa9", b"\xe6\x97\xa5\xe6\x9c\xac", b"\xf0\x9f\x9a\x80"],
            "bin_opt": [b"ok", None, b"", b"\xc3\xa9", None],
        },
        schema=log_schema,
    )
    pq.write_table(log_tbl, READ_DIR / "logical_types.parquet", store_decimal_as_integer=True)
    expected["logical_types"] = extract_table_expectation(log_tbl)

    dec_flba_schema = pa.schema(
        [
            pa.field("dec_5_2", pa.decimal128(5, 2), nullable=False),
            pa.field("dec_10_2", pa.decimal128(10, 2), nullable=True),
            pa.field("dec_38_6", pa.decimal128(38, 6), nullable=True),
        ]
    )
    dec_flba_tbl = pa.table(
        {
            "dec_5_2": [Decimal("12.34"), Decimal("-0.05"), Decimal("999.99"), Decimal("-999.99"), Decimal("0.00")],
            "dec_10_2": [Decimal("12345678.90"), None, Decimal("-12345678.90"), Decimal("0.01"), Decimal("-0.01")],
            "dec_38_6": [
                Decimal("123456.789012"),
                Decimal("-0.000001"),
                None,
                Decimal("0.000000"),
                Decimal("-987654321.123456"),
            ],
        },
        schema=dec_flba_schema,
    )
    pq.write_table(dec_flba_tbl, READ_DIR / "decimal_flba.parquet", store_decimal_as_integer=False)
    expected["decimal_flba"] = extract_table_expectation(dec_flba_tbl)

    # Invalid UTF-8 in binary columns
    pq.write_table(
        pa.table({"b": pa.array([b"ok", b"\xff", b"tail"], type=pa.binary())}),
        READ_DIR / "bad_utf8_single.parquet",
        use_dictionary=False,
    )
    pq.write_table(
        pa.table({"b": pa.array([b"ok", b"\xff", b"tail"], type=pa.binary())}),
        READ_DIR / "bad_utf8_single_dict.parquet",
        use_dictionary=True,
    )
    pq.write_table(
        pa.table({"b": pa.array([b"\xc3", b"\xa9"], type=pa.binary())}),
        READ_DIR / "bad_utf8_split.parquet",
        use_dictionary=False,
    )
    pq.write_table(
        pa.table({"b": pa.array([b"\xc3", None, b"\xa9"], type=pa.binary())}),
        READ_DIR / "bad_utf8_split_opt.parquet",
        use_dictionary=True,
    )

    # Documented ValueError rejections
    pq.write_table(
        pa.table({"d": pa.array([Decimal("12.34"), Decimal("-5.67")], type=pa.decimal256(40, 2))}),
        READ_DIR / "err_decimal_over38.parquet",
        store_decimal_as_integer=False,
    )
    pq.write_table(
        pa.table({"ts": pa.array([1767323045678901234, None], type=pa.timestamp("ns"))}),
        READ_DIR / "err_int96.parquet",
        use_deprecated_int96_timestamps=True,
    )
    pq.write_table(
        pa.table({"t": pa.array([datetime.time(1, 2, 3)], type=pa.time32("ms"))}),
        READ_DIR / "err_time32.parquet",
    )
    pq.write_table(
        pa.table({"t": pa.array([datetime.time(1, 2, 3, 456000)], type=pa.time64("us"))}),
        READ_DIR / "err_time64.parquet",
    )
    pq.write_table(
        pa.table({"xs": pa.array([[1, 2], []], type=pa.list_(pa.int64()))}),
        READ_DIR / "err_list.parquet",
    )
    pq.write_table(
        pa.table(
            {
                "st": pa.array(
                    [{"x": 1, "y": "a"}, {"x": 2, "y": "b"}],
                    type=pa.struct([("x", pa.int64()), ("y", pa.string())]),
                )
            }
        ),
        READ_DIR / "err_struct.parquet",
    )
    pq.write_table(
        pa.table({"x": pa.array([1, 2, 3], type=pa.int64())}),
        READ_DIR / "err_brotli.parquet",
        compression="brotli",
    )

    return expected


# ---------------------------------------------------------------------------
# Baryon to_parquet writer oracle verification via PyArrow
# ---------------------------------------------------------------------------

WRITER_PROGRAM = r'''
from math import inf, nan


class AllTypes(Struct):
    req_f64: f64
    opt_f64: f64 | None
    req_f32: f32
    opt_f32: f32 | None
    req_i8: i8
    opt_i8: i8 | None
    req_i16: i16
    opt_i16: i16 | None
    req_i32: i32
    opt_i32: i32 | None
    req_i64: i64
    opt_i64: i64 | None
    req_u8: u8
    opt_u8: u8 | None
    req_u16: u16
    opt_u16: u16 | None
    req_u32: u32
    opt_u32: u32 | None
    req_u64: u64
    opt_u64: u64 | None
    req_bool: bool
    opt_bool: bool | None
    req_str: str
    opt_str: str | None


class AllNull(Struct):
    f64_n: f64 | None
    f32_n: f32 | None
    i8_n: i8 | None
    i16_n: i16 | None
    i32_n: i32 | None
    i64_n: i64 | None
    u8_n: u8 | None
    u16_n: u16 | None
    u32_n: u32 | None
    u64_n: u64 | None
    bool_n: bool | None
    str_n: str | None


class AllNan(Struct):
    f64_req: f64
    f64_opt: f64 | None
    f32_req: f32
    f32_opt: f32 | None


class MultiPage(Struct):
    b_req: bool
    b_opt: bool | None
    n_i8: i8 | None
    s_dict: str | None
    s_null_p0: str | None
    s_null_p1: str | None
    n_null_p1: i64 | None


class DictPlain(Struct):
    s_dict: str
    s_plain: str
    n_dict: i64
    n_plain: i64
    n_16k: i32


class StatsCase(Struct):
    pos_zero: f64
    neg_zero: f64
    both_zeros: f64
    only_neg_zero: f64
    f32_zeros: f32
    mixed_nan: f64
    all_nan: f64
    all_null: i64 | None
    u64_edge: u64
    u32_edge: u32
    i8_edge: i8
    flag: bool
    utf8_order: str
    str_4096: str
    str_4097: str


def build_all_types() -> DataFrame[AllTypes]:
    # Payload NaNs + negative NaN + signed zeros + subnormals
    f64_raw = Array([
        u8(1), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(127),
        u8(1), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(255),
        u8(0), u8(0), u8(0), u8(0), u8(0), u8(0), u8(0), u8(128),
        u8(1), u8(0), u8(0), u8(0), u8(0), u8(0), u8(0), u8(0),
    ])
    f64_specials = Array.frombuffer(f64_raw, f64)
    f32_raw = Array([
        u8(1), u8(0), u8(192), u8(127),
        u8(1), u8(0), u8(192), u8(255),
        u8(0), u8(0), u8(0), u8(128),
        u8(1), u8(0), u8(0), u8(0),
    ])
    f32_specials = Array.frombuffer(f32_raw, f32)

    req_f64 = Array([f64_specials[0], f64_specials[1], f64_specials[2], f64_specials[3], 0.0, inf, -inf, 1.7976931348623157e308])
    opt_f64: list[f64 | None] = [f64_specials[0], None, f64_specials[2], f64_specials[3], None, -inf, 1.5, -2.5]
    req_f32 = Array([f32_specials[0], f32_specials[1], f32_specials[2], f32_specials[3], f32(0.0), f32(inf), f32(-inf), f32(3.4028234e38)])
    opt_f32: list[f32 | None] = [f32_specials[0], None, f32_specials[2], None, f32(0.0), f32(-1.5), f32(2.25), None]

    u64_max = u64(9223372036854775807) * u64(2) + u64(1)
    u64_hi = u64(9223372036854775807) + u64(1)

    return DataFrame({
        "req_f64": req_f64,
        "opt_f64": Array(opt_f64),
        "req_f32": req_f32,
        "opt_f32": Array(opt_f32),
        "req_i8": Array([i8(-128), i8(127), i8(0), i8(-1), i8(1), i8(42), i8(-42), i8(99)]),
        "opt_i8": Array([i8(-128), None, i8(127), None, i8(0), i8(-1), i8(1), None]),
        "req_i16": Array([i16(-32768), i16(32767), i16(0), i16(-1), i16(1), i16(1234), i16(-1234), i16(5)]),
        "opt_i16": Array([None, i16(-32768), i16(32767), None, i16(0), i16(-5), i16(7), i16(9)]),
        "req_i32": Array([i32(-2147483648), i32(2147483647), i32(0), i32(-1), i32(1), i32(100), i32(-100), i32(7)]),
        "opt_i32": Array([i32(-2147483648), None, i32(2147483647), i32(0), None, i32(-7), i32(7), None]),
        "req_i64": Array([-9223372036854775807 - 1, 9223372036854775807, 0, -1, 1, 9007199254740993, -99, 42]),
        "opt_i64": Array([None, -9223372036854775807 - 1, 9223372036854775807, None, 0, -1, 1, None]),
        "req_u8": Array([u8(0), u8(255), u8(1), u8(127), u8(128), u8(200), u8(3), u8(9)]),
        "opt_u8": Array([u8(0), None, u8(255), u8(128), None, u8(1), u8(42), None]),
        "req_u16": Array([u16(0), u16(65535), u16(1), u16(32767), u16(32768), u16(50000), u16(2), u16(3)]),
        "opt_u16": Array([None, u16(0), u16(65535), None, u16(32768), u16(1), u16(2), None]),
        "req_u32": Array([u32(0), u32(4294967295), u32(1), u32(2147483648), u32(7), u32(8), u32(9), u32(10)]),
        "opt_u32": Array([u32(0), None, u32(4294967295), u32(2147483648), None, u32(1), u32(2), None]),
        "req_u64": Array([u64(0), u64_max, u64_hi, u64(1), u64(2), u64(3), u64(4), u64(5)]),
        "opt_u64": Array([None, u64(0), u64_max, u64_hi, None, u64(7), u64(8), None]),
        "req_bool": Array([True, False, True, True, False, False, True, False]),
        "opt_bool": Array([True, None, False, None, True, False, None, True]),
        "req_str": Array(["", "a", "héllo", "日本語", "x,y", "q\"r", "line\nbreak", "🚀"]),
        "opt_str": Array(["", None, "héllo", None, "🚀", "ab", None, "z"]),
    })


def make_all_null(n_null: int) -> DataFrame[AllNull]:
    f64_n: list[f64 | None] = []
    f32_n: list[f32 | None] = []
    i8_n: list[i8 | None] = []
    i16_n: list[i16 | None] = []
    i32_n: list[i32 | None] = []
    i64_n: list[i64 | None] = []
    u8_n: list[u8 | None] = []
    u16_n: list[u16 | None] = []
    u32_n: list[u32 | None] = []
    u64_n: list[u64 | None] = []
    bool_n: list[bool | None] = []
    str_n: list[str | None] = []
    for _ in range(n_null):
        f64_n.append(None)
        f32_n.append(None)
        i8_n.append(None)
        i16_n.append(None)
        i32_n.append(None)
        i64_n.append(None)
        u8_n.append(None)
        u16_n.append(None)
        u32_n.append(None)
        u64_n.append(None)
        bool_n.append(None)
        str_n.append(None)
    return DataFrame({
        "f64_n": Array(f64_n),
        "f32_n": Array(f32_n),
        "i8_n": Array(i8_n),
        "i16_n": Array(i16_n),
        "i32_n": Array(i32_n),
        "i64_n": Array(i64_n),
        "u8_n": Array(u8_n),
        "u16_n": Array(u16_n),
        "u32_n": Array(u32_n),
        "u64_n": Array(u64_n),
        "bool_n": Array(bool_n),
        "str_n": Array(str_n),
    })


def main() -> Raises[None, OSError]:
    all_df = build_all_types()
    all_df.to_parquet("write_all_types.parquet")
    all_df.head(0).to_parquet("write_empty.parquet")

    all_null = make_all_null(16)
    all_null.to_parquet("write_all_null.parquet")

    nan64_raw = Array([
        u8(1), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(127),
        u8(2), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(255),
        u8(0), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(127),
        u8(3), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(255),
    ])
    nan64 = Array.frombuffer(nan64_raw, f64)
    nan32_raw = Array([
        u8(1), u8(0), u8(192), u8(127),
        u8(2), u8(0), u8(192), u8(255),
        u8(0), u8(0), u8(192), u8(127),
        u8(3), u8(0), u8(192), u8(255),
    ])
    nan32 = Array.frombuffer(nan32_raw, f32)
    all_nan: DataFrame[AllNan] = DataFrame({
        "f64_req": nan64.copy(),
        "f64_opt": Array([nan64[0], None, nan64[1], None]),
        "f32_req": nan32.copy(),
        "f32_opt": Array([None, nan32[0], nan32[1], None]),
    })
    all_nan.to_parquet("write_all_nan.parquet")

    mp_rows = 66000
    b_req = Array.fill((mp_rows,), False)
    b_opt_list: list[bool | None] = []
    n_i8_list: list[i8 | None] = []
    s_dict_list: list[str | None] = []
    s_null_p0_list: list[str | None] = []
    s_null_p1_list: list[str | None] = []
    n_null_p1_list: list[i64 | None] = []
    words = ["AAPL", "MSFT", "GOOG", "🚀", ""]
    for i in range(mp_rows):
        b_req[i] = (i % 3 == 0)
        b_opt_list.append(None if i % 7 == 2 else (i % 2 == 0))
        n_i8_list.append(None if i % 11 == 5 else i8((i % 251) - 125))
        s_dict_list.append(None if i % 13 == 4 else words[i % 5].copy())
        s_null_p0_list.append(None if i < 65536 else words[i % 5].copy())
        s_null_p1_list.append(words[i % 5].copy() if i < 65536 else None)
        n_null_p1_list.append((i % 5) * 10 if i < 65536 else None)
    mp_df: DataFrame[MultiPage] = DataFrame({
        "b_req": b_req,
        "b_opt": Array(b_opt_list),
        "n_i8": Array(n_i8_list),
        "s_dict": Array(s_dict_list),
        "s_null_p0": Array(s_null_p0_list),
        "s_null_p1": Array(s_null_p1_list),
        "n_null_p1": Array(n_null_p1_list),
    })
    mp_df.to_parquet("write_multipage.parquet")

    # Dictionary vs plain-fallback (text > 1 MiB, numbers > limit and > 16384 distinct)
    dp_rows = 17000
    pad_parts = ["a" for _ in range(70)]
    pad_str = "".join(pad_parts)
    s_dict_col: list[str] = []
    s_plain_col: list[str] = []
    n_dict_col = Array.zeros(dp_rows, i64)
    n_plain_col = Array.zeros(dp_rows, i64)
    n_16k_col = Array.zeros(dp_rows, i32)
    for i in range(dp_rows):
        s_dict_col.append(words[i % 5].copy())
        s_plain_col.append(f"id_{i:05d}_{pad_str}")
        n_dict_col[i] = (i % 7) * 10
        n_plain_col[i] = i * 1000003
        n_16k_col[i] = i32(i)
    dp_df: DataFrame[DictPlain] = DataFrame({
        "s_dict": Array(s_dict_col),
        "s_plain": Array(s_plain_col),
        "n_dict": n_dict_col,
        "n_plain": n_plain_col,
        "n_16k": n_16k_col,
    })
    dp_df.to_parquet("write_dict_plain.parquet")

    # Statistics edge cases (-0.0 / +0.0 / NaN / u64 / 4096 vs 4097 bytes)
    s4096 = "".join(["z" for _ in range(4096)])
    s4097 = "".join(["z" for _ in range(4097)])
    u64_max = u64(9223372036854775807) * u64(2) + u64(1)
    u64_hi = u64(9223372036854775807) + u64(1)
    stats_df: DataFrame[StatsCase] = DataFrame({
        "pos_zero": Array([0.0, 1.0, 2.0]),
        "neg_zero": Array([-3.0, -0.0, -1.0]),
        "both_zeros": Array([0.0, -0.0, 0.0]),
        "only_neg_zero": Array([-0.0, -0.0, -0.0]),
        "f32_zeros": Array([f32(0.0), f32(-0.0), f32(1.0)]),
        "mixed_nan": Array([nan, 2.0, -inf]),
        "all_nan": Array([nan, nan, nan]),
        "all_null": Array([None, None, None]),
        "u64_edge": Array([u64(0), u64_max, u64_hi]),
        "u32_edge": Array([u32(0), u32(4294967295), u32(2147483648)]),
        "i8_edge": Array([i8(-128), i8(0), i8(127)]),
        "flag": Array([True, False, True]),
        "utf8_order": Array(["ab", "a", "é"]),
        "str_4096": Array([s4096, "a", "b"]),
        "str_4097": Array([s4097, "a", "b"]),
    })
    stats_df.to_parquet("write_statistics.parquet")
    print("WROTE_ALL")
'''


def _find_baryon() -> Path:
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR", REPO_ROOT / "target"))
    baryon = target_dir / "debug" / "baryon"
    runtime = target_dir / "debug" / "libruntime.a"
    if not (baryon.is_file() and runtime.is_file()):
        subprocess.run(
            ["cargo", "build", "--quiet", "--package", "driver", "--package", "runtime"],
            cwd=REPO_ROOT,
            check=True,
        )
    assert baryon.is_file() and runtime.is_file(), "missing baryon or libruntime.a"
    return baryon


def _float_bits(val: float, width: int) -> str:
    fmt = "<d" if width == 8 else "<f"
    return struct.pack(fmt, val).hex()


def inspect_baryon_parquet_files(out_dir: Path) -> dict:
    """Reads Baryon-written Parquet files with PyArrow and records full inspection details."""
    scenarios: dict[str, dict] = {}
    files = sorted(p for p in out_dir.glob("write_*.parquet"))

    for path in files:
        name = path.stem
        raw = path.read_bytes()
        sha256 = hashlib.sha256(raw).hexdigest()
        mismatches: list[str] = []

        pf = pq.ParquetFile(path)
        tbl = pq.read_table(path)

        schema_info = [
            {"name": f.name, "type": str(f.type), "nullable": f.nullable}
            for f in tbl.schema
        ]
        rg_info = []
        for rg_idx in range(pf.metadata.num_row_groups):
            rg = pf.metadata.row_group(rg_idx)
            cols = []
            for col_idx in range(rg.num_columns):
                c = rg.column(col_idx)
                st = c.statistics
                stat_rec = None
                if st is not None:
                    min_hex = None
                    max_hex = None
                    if st.has_min_max and isinstance(st.min, float):
                        is_f32 = pa.types.is_float32(tbl.schema.field(col_idx).type)
                        min_hex = _float_bits(st.min, 4 if is_f32 else 8)
                        max_hex = _float_bits(st.max, 4 if is_f32 else 8)
                    stat_rec = {
                        "has_min_max": st.has_min_max,
                        "null_count": st.null_count,
                        "min_repr": repr(st.min) if st.has_min_max else None,
                        "max_repr": repr(st.max) if st.has_min_max else None,
                        "min_hex": min_hex,
                        "max_hex": max_hex,
                    }
                cols.append(
                    {
                        "name": c.path_in_schema,
                        "physical_type": c.physical_type,
                        "compression": c.compression,
                        "encodings": list(c.encodings),
                        "num_values": c.num_values,
                        "statistics": stat_rec,
                    }
                )
            rg_info.append({"num_rows": rg.num_rows, "columns": cols})

        # Scenario-specific PyArrow ground-truth assertions
        if name == "write_all_types":
            expected_types = [
                ("req_f64", "double", False),
                ("opt_f64", "double", True),
                ("req_f32", "float", False),
                ("opt_f32", "float", True),
                ("req_i8", "int8", False),
                ("opt_i8", "int8", True),
                ("req_i16", "int16", False),
                ("opt_i16", "int16", True),
                ("req_i32", "int32", False),
                ("opt_i32", "int32", True),
                ("req_i64", "int64", False),
                ("opt_i64", "int64", True),
                ("req_u8", "uint8", False),
                ("opt_u8", "uint8", True),
                ("req_u16", "uint16", False),
                ("opt_u16", "uint16", True),
                ("req_u32", "uint32", False),
                ("opt_u32", "uint32", True),
                ("req_u64", "uint64", False),
                ("opt_u64", "uint64", True),
                ("req_bool", "bool", False),
                ("opt_bool", "bool", True),
                ("req_str", "string", False),
                ("opt_str", "string", True),
            ]
            actual_types = [(f.name, str(f.type), f.nullable) for f in tbl.schema]
            if actual_types != expected_types:
                mismatches.append(f"schema mismatch: {actual_types} != {expected_types}")
            if tbl.num_rows != 8:
                mismatches.append(f"rows={tbl.num_rows} != 8")
            # Check exact IEEE-754 bits for payload NaNs, -0.0, subnormals, and optional floats
            req_f64_hex = [np.float64(x).tobytes().hex() for x in tbl["req_f64"].to_numpy()]
            want_f64_hex = [
                "010000000000f87f",
                "010000000000f8ff",
                "0000000000000080",
                "0100000000000000",
                "0000000000000000",
                "000000000000f07f",
                "000000000000f0ff",
                struct.pack("<d", 1.7976931348623157e308).hex(),
            ]
            if req_f64_hex != want_f64_hex:
                mismatches.append(f"req_f64 bits {req_f64_hex} != {want_f64_hex}")
            opt_f64_nulls = tbl["opt_f64"].is_null().to_pylist()
            if opt_f64_nulls != [False, True, False, False, True, False, False, False]:
                mismatches.append(f"opt_f64 nulls={opt_f64_nulls}")
            opt_f64_arr = tbl["opt_f64"].to_numpy(zero_copy_only=False)
            opt_f64_bits = [None if opt_f64_nulls[i] else np.float64(opt_f64_arr[i]).tobytes().hex() for i in range(8)]
            want_opt_f64 = [
                "010000000000f87f",
                None,
                "0000000000000080",
                "0100000000000000",
                None,
                "000000000000f0ff",
                struct.pack("<d", 1.5).hex(),
                struct.pack("<d", -2.5).hex(),
            ]
            if opt_f64_bits != want_opt_f64:
                mismatches.append(f"opt_f64 bits {opt_f64_bits} != {want_opt_f64}")

            req_f32_hex = [np.float32(x).tobytes().hex() for x in tbl["req_f32"].to_numpy()]
            want_f32_hex = [
                "0100c07f",
                "0100c0ff",
                "00000080",
                "01000000",
                "00000000",
                "0000807f",
                "000080ff",
                struct.pack("<f", 3.4028234e38).hex(),
            ]
            if req_f32_hex != want_f32_hex:
                mismatches.append(f"req_f32 bits {req_f32_hex} != {want_f32_hex}")
            opt_f32_nulls = tbl["opt_f32"].is_null().to_pylist()
            if opt_f32_nulls != [False, True, False, True, False, False, False, True]:
                mismatches.append(f"opt_f32 nulls={opt_f32_nulls}")
            opt_f32_arr = tbl["opt_f32"].to_numpy(zero_copy_only=False)
            opt_f32_bits = [None if opt_f32_nulls[i] else np.float32(opt_f32_arr[i]).tobytes().hex() for i in range(8)]
            want_opt_f32 = [
                "0100c07f",
                None,
                "00000080",
                None,
                "00000000",
                struct.pack("<f", -1.5).hex(),
                struct.pack("<f", 2.25).hex(),
                None,
            ]
            if opt_f32_bits != want_opt_f32:
                mismatches.append(f"opt_f32 bits {opt_f32_bits} != {want_opt_f32}")

            expected_cols = {
                "req_i8": [-128, 127, 0, -1, 1, 42, -42, 99],
                "opt_i8": [-128, None, 127, None, 0, -1, 1, None],
                "req_i16": [-32768, 32767, 0, -1, 1, 1234, -1234, 5],
                "opt_i16": [None, -32768, 32767, None, 0, -5, 7, 9],
                "req_i32": [-(2**31), 2**31 - 1, 0, -1, 1, 100, -100, 7],
                "opt_i32": [-(2**31), None, 2**31 - 1, 0, None, -7, 7, None],
                "req_i64": [-(2**63), 2**63 - 1, 0, -1, 1, 9007199254740993, -99, 42],
                "opt_i64": [None, -(2**63), 2**63 - 1, None, 0, -1, 1, None],
                "req_u8": [0, 255, 1, 127, 128, 200, 3, 9],
                "opt_u8": [0, None, 255, 128, None, 1, 42, None],
                "req_u16": [0, 65535, 1, 32767, 32768, 50000, 2, 3],
                "opt_u16": [None, 0, 65535, None, 32768, 1, 2, None],
                "req_u32": [0, 2**32 - 1, 1, 2**31, 7, 8, 9, 10],
                "opt_u32": [0, None, 2**32 - 1, 2**31, None, 1, 2, None],
                "req_u64": [0, 2**64 - 1, 2**63, 1, 2, 3, 4, 5],
                "opt_u64": [None, 0, 2**64 - 1, 2**63, None, 7, 8, None],
                "req_bool": [True, False, True, True, False, False, True, False],
                "opt_bool": [True, None, False, None, True, False, None, True],
                "req_str": ["", "a", "héllo", "日本語", "x,y", 'q"r', "line\nbreak", "🚀"],
                "opt_str": ["", None, "héllo", None, "🚀", "ab", None, "z"],
            }
            for cname, want in expected_cols.items():
                got = tbl[cname].to_pylist()
                if got != want:
                    mismatches.append(f"{cname}: {got} != {want}")

        elif name == "write_empty":
            if tbl.num_rows != 0 or tbl.num_columns != 24:
                mismatches.append(f"empty shape ({tbl.num_rows}, {tbl.num_columns})")
            if pf.metadata.num_row_groups != 0:
                mismatches.append(f"empty row_groups={pf.metadata.num_row_groups} != 0")

        elif name == "write_all_null":
            if tbl.num_rows != 16:
                mismatches.append(f"all_null rows={tbl.num_rows}")
            for col_idx, col_name in enumerate(tbl.column_names):
                if tbl[col_name].null_count != 16:
                    mismatches.append(f"{col_name} null_count={tbl[col_name].null_count} != 16")
                st = pf.metadata.row_group(0).column(col_idx).statistics
                if st.null_count != 16 or st.has_min_max:
                    mismatches.append(f"{col_name} stats null={st.null_count} has_mm={st.has_min_max}")

        elif name == "write_all_nan":
            for col_idx, col_name in enumerate(tbl.column_names):
                st = pf.metadata.row_group(0).column(col_idx).statistics
                if st.has_min_max:
                    mismatches.append(f"{col_name} all-NaN has_min_max={st.has_min_max}")

        elif name == "write_multipage":
            if tbl.num_rows != 66000:
                mismatches.append(f"multipage rows={tbl.num_rows}")
            if tbl["b_req"].to_pylist() != [i % 3 == 0 for i in range(66000)]:
                mismatches.append("multipage b_req mismatch")
            if tbl["b_opt"].to_pylist() != [None if i % 7 == 2 else (i % 2 == 0) for i in range(66000)]:
                mismatches.append("multipage b_opt mismatch")
            if tbl["n_i8"].to_pylist() != [None if i % 11 == 5 else (i % 251) - 125 for i in range(66000)]:
                mismatches.append("multipage n_i8 mismatch")
            words = ["AAPL", "MSFT", "GOOG", "🚀", ""]
            if tbl["s_dict"].to_pylist() != [None if i % 13 == 4 else words[i % 5] for i in range(66000)]:
                mismatches.append("multipage s_dict mismatch")
            if tbl["s_null_p0"].to_pylist() != [None if i < 65536 else words[i % 5] for i in range(66000)]:
                mismatches.append("multipage s_null_p0 mismatch")
            if tbl["s_null_p1"].to_pylist() != [words[i % 5] if i < 65536 else None for i in range(66000)]:
                mismatches.append("multipage s_null_p1 mismatch")
            if tbl["n_null_p1"].to_pylist() != [(i % 5) * 10 if i < 65536 else None for i in range(66000)]:
                mismatches.append("multipage n_null_p1 mismatch")

        elif name == "write_dict_plain":
            rg0 = pf.metadata.row_group(0)
            encs = {tbl.schema.field(i).name: set(rg0.column(i).encodings) for i in range(5)}
            if "RLE_DICTIONARY" not in encs["s_dict"]:
                mismatches.append(f"s_dict not dictionary encoded: {encs['s_dict']}")
            if "RLE_DICTIONARY" in encs["s_plain"]:
                mismatches.append(f"s_plain unexpectedly dictionary encoded: {encs['s_plain']}")
            if "RLE_DICTIONARY" not in encs["n_dict"]:
                mismatches.append(f"n_dict not dictionary encoded: {encs['n_dict']}")
            if "RLE_DICTIONARY" in encs["n_plain"]:
                mismatches.append(f"n_plain unexpectedly dictionary encoded: {encs['n_plain']}")
            if "RLE_DICTIONARY" in encs["n_16k"]:
                mismatches.append(f"n_16k unexpectedly dictionary encoded: {encs['n_16k']}")
            words = ["AAPL", "MSFT", "GOOG", "🚀", ""]
            pad = "a" * 70
            if tbl["s_dict"].to_pylist() != [words[i % 5] for i in range(17000)]:
                mismatches.append("write_dict_plain s_dict value mismatch")
            if tbl["s_plain"].to_pylist() != [f"id_{i:05d}_{pad}" for i in range(17000)]:
                mismatches.append("write_dict_plain s_plain value mismatch")
            if tbl["n_dict"].to_pylist() != [(i % 7) * 10 for i in range(17000)]:
                mismatches.append("write_dict_plain n_dict value mismatch")
            if tbl["n_plain"].to_pylist() != [i * 1000003 for i in range(17000)]:
                mismatches.append("write_dict_plain n_plain value mismatch")
            if tbl["n_16k"].to_pylist() != list(range(17000)):
                mismatches.append("write_dict_plain n_16k value mismatch")

        elif name == "write_statistics":
            rg0 = pf.metadata.row_group(0)
            stats_by_name = {
                tbl.schema.field(i).name: rg0.column(i).statistics for i in range(rg0.num_columns)
            }
            for cname in ("pos_zero", "both_zeros", "only_neg_zero"):
                st = stats_by_name[cname]
                if _float_bits(st.min, 8) != "0000000000000080":
                    mismatches.append(f"{cname} min={_float_bits(st.min, 8)} != -0.0")
            for cname in ("neg_zero", "both_zeros", "only_neg_zero"):
                st = stats_by_name[cname]
                if _float_bits(st.max, 8) != "0000000000000000":
                    mismatches.append(f"{cname} max={_float_bits(st.max, 8)} != +0.0")
            if stats_by_name["pos_zero"].max != 2.0 or stats_by_name["neg_zero"].min != -3.0:
                mismatches.append("pos_zero/neg_zero non-zero bound mismatch")
            st32 = stats_by_name["f32_zeros"]
            if _float_bits(st32.min, 4) != "00000080" or st32.max != 1.0:
                mismatches.append(f"f32_zeros stats: min={_float_bits(st32.min, 4)}, max={st32.max}")
            if stats_by_name["mixed_nan"].min != -math.inf or stats_by_name["mixed_nan"].max != 2.0:
                mismatches.append(f"mixed_nan min/max wrong: {stats_by_name['mixed_nan'].min}, {stats_by_name['mixed_nan'].max}")
            if stats_by_name["all_nan"].has_min_max:
                mismatches.append("all_nan has_min_max should be False")
            if stats_by_name["all_null"].null_count != 3 or stats_by_name["all_null"].has_min_max:
                mismatches.append("all_null statistics wrong")
            if stats_by_name["u64_edge"].min != 0 or stats_by_name["u64_edge"].max != 2**64 - 1:
                mismatches.append(f"u64_edge stats: {stats_by_name['u64_edge'].min}, {stats_by_name['u64_edge'].max}")
            if stats_by_name["u32_edge"].min != 0 or stats_by_name["u32_edge"].max != 2**32 - 1:
                mismatches.append(f"u32_edge stats: {stats_by_name['u32_edge'].min}, {stats_by_name['u32_edge'].max}")
            if stats_by_name["i8_edge"].min != -128 or stats_by_name["i8_edge"].max != 127:
                mismatches.append(f"i8_edge stats: {stats_by_name['i8_edge'].min}, {stats_by_name['i8_edge'].max}")
            if stats_by_name["flag"].min is not False or stats_by_name["flag"].max is not True:
                mismatches.append(f"flag stats: {stats_by_name['flag'].min}, {stats_by_name['flag'].max}")
            if stats_by_name["utf8_order"].min != "a" or stats_by_name["utf8_order"].max != "é":
                mismatches.append(f"utf8_order stats: {stats_by_name['utf8_order'].min!r}, {stats_by_name['utf8_order'].max!r}")
            if not stats_by_name["str_4096"].has_min_max:
                mismatches.append("str_4096 should keep min/max statistics at 4096 bytes")
            if stats_by_name["str_4097"].has_min_max:
                mismatches.append("str_4097 should omit min/max statistics past 4096 bytes")

        scenarios[name] = {
            "bytes": len(raw),
            "sha256": sha256,
            "num_rows": tbl.num_rows,
            "num_row_groups": pf.metadata.num_row_groups,
            "schema": schema_info,
            "row_groups": rg_info,
            "mismatches": mismatches,
        }
    return scenarios


def generate_write_expectations() -> dict:
    baryon = _find_baryon()
    with tempfile.TemporaryDirectory(prefix="baryon-parquet-gen-") as tmp:
        tmp_path = Path(tmp)
        pkg = tmp_path / "pkg"
        pkg.mkdir()
        (pkg / "main.byn").write_text(WRITER_PROGRAM, encoding="utf-8")
        exe = tmp_path / "writer"
        subprocess.run([str(baryon), "build", str(pkg), str(exe)], check=True)

        run1 = tmp_path / "run1"
        run2 = tmp_path / "run2"
        run1.mkdir()
        run2.mkdir()
        subprocess.run([str(exe)], cwd=run1, check=True)
        subprocess.run([str(exe)], cwd=run2, check=True)

        for p1 in sorted(run1.glob("write_*.parquet")):
            p2 = run2 / p1.name
            assert p1.read_bytes() == p2.read_bytes(), f"{p1.name} is not deterministic across runs"

        return inspect_baryon_parquet_files(run1)


def deduplicate_read_expected(raw_expected: dict[str, dict]) -> dict:
    """Packs identical expected tables once in `datasets` and maps each fixture to its key."""
    datasets: dict[str, dict] = {}
    by_digest: dict[str, str] = {}
    fixtures: dict[str, str] = {}
    for fixture_name, table_exp in raw_expected.items():
        canonical = json.dumps(table_exp, sort_keys=True, ensure_ascii=False)
        digest = hashlib.sha256(canonical.encode("utf-8")).hexdigest()
        if digest not in by_digest:
            ds_name = fixture_name
            by_digest[digest] = ds_name
            datasets[ds_name] = table_exp
        fixtures[fixture_name] = by_digest[digest]
    return {"datasets": datasets, "fixtures": fixtures}


def main() -> None:
    raw_read_expected = generate_read_fixtures()
    packed_read = deduplicate_read_expected(raw_read_expected)
    (HERE / "read_expected.json").write_text(
        json.dumps(packed_read, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    write_expected = generate_write_expectations()
    (HERE / "writing_expected.json").write_text(
        json.dumps(write_expected, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )

    total_bytes = sum(p.stat().st_size for p in HERE.rglob("*") if p.is_file())
    print(
        f"Generated {len(raw_read_expected)} readable fixtures "
        f"({len(packed_read['datasets'])} unique datasets) + {len(write_expected)} write inspections."
    )
    print(f"Total fixture directory size: {total_bytes / 1024:.1f} KiB")
    for sname, sdata in write_expected.items():
        status = "OK" if not sdata["mismatches"] else f"MISMATCHES: {sdata['mismatches']}"
        print(f"  {sname}: {sdata['bytes']} bytes, {sdata['num_rows']} rows -> {status}")


if __name__ == "__main__":
    main()

