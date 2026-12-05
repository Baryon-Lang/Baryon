# Parquet oracle fixtures (`pyarrow`)

Pre-computed Parquet fixtures and golden expectations for the `parquet` differential oracle suite
([`crates/driver/tests/oracle/parquet/`](../../parquet/mod.rs),
[ROADMAP.md](../../../../../../ROADMAP.md) row `3.100.2`).

## Reference library versions

- `pyarrow`: `26.0.1`
- `numpy`: `2.5.5`
- Python: `3.12` (`uv run --with numpy==2.5.5 --with pyarrow==26.0.1`)

## Regenerating

From the repository root (requires `uv` and a built `baryon` binary / `libruntime.a`, or Cargo
will build them):

```bash
CARGO_TARGET_DIR=target uv run --with numpy==2.5.5 --with pyarrow==26.0.1 python3 \
    crates/driver/tests/oracle/fixtures/parquet/generate.py
```

## Contents

- `generate.py`: deterministic generator for all `read/*.parquet` fixtures, `read_expected.json`,
  and `writing_expected.json` (which invokes `baryon build`, checks two-run byte determinism of
  `DataFrame.to_parquet`, and verifies schema, values, null bitmaps, IEEE-754 float bits,
  encodings, and row-group statistics directly with `pyarrow.parquet`).
- `read/*.parquet`: PyArrow-authored files covering:
  - `matrix_v{1,2}_{none,snappy,gzip,zstd,lz4_raw}.parquet`: all 12 column types (required and
    nullable), ignored nested column, special floats (`-0.0`, `+0.0`, payload `NaN`, `-NaN`,
    `±inf`, subnormals), integer bounds, UTF-8 text, page v1 (`PLAIN_DICTIONARY`) and page v2
    (`RLE_DICTIONARY`) with `write_page_index=True`.
  - `enc_plain_v{1,2}.parquet`, `enc_dict_v{1,2}.parquet`, `enc_dict_fallback_v{1,2}.parquet`
    (verified mid-row-group dictionary-to-`PLAIN` fallback), `enc_bss_v{1,2}.parquet`
    (`BYTE_STREAM_SPLIT` on `INT32`, `INT64`, `FLOAT`, `DOUBLE` with nulls), `enc_delta_v2.parquet`
    (`DELTA_BINARY_PACKED`, `DELTA_LENGTH_BYTE_ARRAY`, `DELTA_BYTE_ARRAY`), and
    `enc_rle_bool_v{1,2}.parquet` (`RLE` booleans).
  - `all_null_v{1,2}.parquet`, `all_null_dict_v{1,2}.parquet`, `all_null_mixed_pages.parquet`,
    `empty_{dict,bool,plain}.parquet`, `one_row.parquet`, `boundary_{7,8,9,127,128,129,256}.parquet`,
    `multi_rg_nulls.parquet`, `multi_rg_dict_plain.parquet`, `widening.parquet`,
    `logical_types.parquet` and `decimal_flba.parquet` (dates, timestamps with/without time
    zones, integer and `FIXED_LEN_BYTE_ARRAY` decimals up to 38 digits, `large_string`, valid
    UTF-8 `binary`), `bad_utf8_*.parquet`, and `err_*.parquet`
    (documented `ValueError` rejections per
    [parquet-files.md](../../../../../../docs/reference/parquet-files.md)).
- `read_expected.json`: deduplicated PyArrow golden null flags, little-endian raw bytes, and text
  lists for every readable fixture.
- `writing_expected.json`: PyArrow inspection report and SHA-256 digests for `to_parquet` output.
