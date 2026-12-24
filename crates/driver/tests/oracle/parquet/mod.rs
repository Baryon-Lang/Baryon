//! `PyArrow` 26.0.1 differential oracle suite for `DataFrame.read_parquet` and `to_parquet`
//! (`ROADMAP.md` row `3.100.2`).
//!
//! Submodules test:
//! - [`reading`]: codecs (`NONE`, `SNAPPY`, `GZIP`, `ZSTD`, `LZ4_RAW`), page v1 and v2, page
//!   indexes, dictionary fallback, `BYTE_STREAM_SPLIT` on integers and floats, delta encodings,
//!   and `RLE` booleans.
//! - [`edges`]: all-null pages across every encoding, 0-row and boundary row counts,
//!   multi-row-group files, widening, logical types (dates, timestamps, integer decimals),
//!   invalid UTF-8 edge cases, and documented `ValueError` rejections.
//! - [`writing`]: `DataFrame.to_parquet` verified against `PyArrow`-audited expectations,
//!   row-group statistics, schema types, float bits, and self-roundtrip.

mod edges;
mod reading;
mod sha256;
mod writing;

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Directory containing the pre-computed `PyArrow` Parquet oracle fixtures and JSON golden files.
pub(super) const FIXTURES: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle/fixtures/parquet");

/// Shared Baryon module `dump.byn` copied into oracle reader packages so every test program can
/// serialize decoded `DataFrame` columns bit-for-bit to disk for verification in Rust.
///
/// A float column that may hold `None` goes through `dump_opt_f64` or `dump_opt_f32`, which ask
/// each value `is None`: `isna()` and `fillna()` count NaN as missing too, and the fixtures check
/// that a NaN and a `None` come back as different values.
pub(super) const DUMP_BYN: &str = r"
def push_u32(out: InOut[list[u8]], val: int) -> None:
    out.append(u8(val & 255))
    out.append(u8((val >> 8) & 255))
    out.append(u8((val >> 16) & 255))
    out.append(u8((val >> 24) & 255))


def push_arr(out: InOut[list[u8]], raw: Array[u8, 1]) -> None:
    for b in raw:
        out.append(b)


def dump_req(out: InOut[list[u8]], rows: int, raw: Array[u8, 1]) -> None:
    for _ in range(rows):
        out.append(u8(0))
    push_arr(out, raw)


def dump_opt(out: InOut[list[u8]], nulls: Array[bool, 1], raw: Array[u8, 1]) -> None:
    push_arr(out, nulls.tobytes())
    push_arr(out, raw)


def dump_opt_f64(out: InOut[list[u8]], col: Array[f64 | None, 1]) -> None:
    filled = Array.fill((len(col),), 0.0)
    for row in range(len(col)):
        val = col[row]
        out.append(u8(1) if val is None else u8(0))
        if val is not None:
            filled[row] = val
    push_arr(out, filled.tobytes())


def dump_opt_f32(out: InOut[list[u8]], col: Array[f32 | None, 1]) -> None:
    filled = Array.fill((len(col),), f32(0.0))
    for row in range(len(col)):
        val = col[row]
        out.append(u8(1) if val is None else u8(0))
        if val is not None:
            filled[row] = val
    push_arr(out, filled.tobytes())


def dump_str(out: InOut[list[u8]], col: Array[str, 1]) -> None:
    for row in range(len(col)):
        out.append(u8(0))
        raw = col[row].encode()
        push_u32(out, len(raw))
        push_arr(out, raw)


def write_text(path: str, text: str) -> Raises[None, OSError]:
    text.encode().tofile(path)


def dump_opt_str(out: InOut[list[u8]], col: Array[str | None, 1]) -> None:
    for row in range(len(col)):
        val = col[row]
        if val is None:
            out.append(u8(1))
        else:
            out.append(u8(0))
            raw = val.encode()
            push_u32(out, len(raw))
            push_arr(out, raw)
";

/// Shared `MatrixRow` schema and reader used by both `reading` (`matrix_*`, `enc_plain_*`) and
/// `edges` (`one_row`).
pub(super) const MATRIX_BYN: &str = r#"
class MatrixRow(Struct):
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


def run_matrix(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[MatrixRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        n = len(df)
        dump_req(out, n, df.req_f64.tobytes())
        dump_opt_f64(out, df.opt_f64)
        dump_req(out, n, df.req_f32.tobytes())
        dump_opt_f32(out, df.opt_f32)
        dump_req(out, n, df.req_i8.tobytes())
        dump_opt(out, df.opt_i8.isna(), df.opt_i8.fillna(i8(0)).tobytes())
        dump_req(out, n, df.req_i16.tobytes())
        dump_opt(out, df.opt_i16.isna(), df.opt_i16.fillna(i16(0)).tobytes())
        dump_req(out, n, df.req_i32.tobytes())
        dump_opt(out, df.opt_i32.isna(), df.opt_i32.fillna(i32(0)).tobytes())
        dump_req(out, n, df.req_i64.tobytes())
        dump_opt(out, df.opt_i64.isna(), df.opt_i64.fillna(0).tobytes())
        dump_req(out, n, df.req_u8.tobytes())
        dump_opt(out, df.opt_u8.isna(), df.opt_u8.fillna(u8(0)).tobytes())
        dump_req(out, n, df.req_u16.tobytes())
        dump_opt(out, df.opt_u16.isna(), df.opt_u16.fillna(u16(0)).tobytes())
        dump_req(out, n, df.req_u32.tobytes())
        dump_opt(out, df.opt_u32.isna(), df.opt_u32.fillna(u32(0)).tobytes())
        dump_req(out, n, df.req_u64.tobytes())
        dump_opt(out, df.opt_u64.isna(), df.opt_u64.fillna(u64(0)).tobytes())
        dump_req(out, n, df.req_bool.tobytes())
        dump_opt(out, df.opt_bool.isna(), df.opt_bool.fillna(False).tobytes())
        dump_str(out, df.req_str)
        dump_opt_str(out, df.opt_str)
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)
"#;

/// One column's golden expectation extracted from `PyArrow` in `read_expected.json`.
pub(super) struct ExpectedColumn {
    /// Column name in the Parquet schema.
    pub(super) name: String,
    /// Baryon scalar type slug (`f64`, `f32`, `i8`..`i64`, `u8`..`u64`, `bool`, `str`).
    pub(super) kind: String,
    /// Expected per-row null flags (`0` = valid, `1` = null).
    pub(super) nulls: Vec<u8>,
    /// Expected little-endian bytes for fixed-width columns (`None` for `str`).
    pub(super) values: Option<Vec<u8>>,
    /// Expected UTF-8 text values for `str` columns (`None` for fixed-width columns).
    pub(super) strings: Option<Vec<Option<String>>>,
}

/// Golden expectation for one readable Parquet dataset in `read_expected.json`.
pub(super) struct ExpectedTable {
    /// Number of rows in the table.
    pub(super) rows: usize,
    /// Ordered column expectations.
    pub(super) columns: Vec<ExpectedColumn>,
}

/// Loaded `read_expected.json` mapping each fixture name to its deduplicated [`ExpectedTable`].
pub(super) struct ReadExpectations {
    /// Unique expected tables indexed by dataset key.
    pub(super) datasets: BTreeMap<String, ExpectedTable>,
    /// Mapping from fixture file stem (without `.parquet`) to dataset key.
    pub(super) fixtures: BTreeMap<String, String>,
}

impl ReadExpectations {
    /// Looks up the expected table for `fixture_stem`.
    ///
    /// # Errors
    ///
    /// Returns a descriptive error string if `fixture_stem` or its dataset key is missing.
    pub(super) fn get(&self, fixture_stem: &str) -> Result<&ExpectedTable, String> {
        let key = self
            .fixtures
            .get(fixture_stem)
            .ok_or_else(|| format!("missing fixture key `{fixture_stem}` in read_expected.json"))?;
        self.datasets
            .get(key)
            .ok_or_else(|| format!("missing dataset `{key}` in read_expected.json"))
    }
}

/// Decodes a lowercase hexadecimal string into raw bytes.
///
/// # Errors
///
/// Returns an error if the hex string has odd length or non-hexadecimal digits.
pub(super) fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err(format!("odd hex length: {}", hex.len()));
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    let bytes = hex.as_bytes();
    for pair in bytes.chunks_exact(2) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

/// Converts a single ASCII hex digit byte into its `0..=15` value.
///
/// # Errors
///
/// Returns an error if `byte` is not an ASCII hexadecimal digit.
fn hex_nibble(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("invalid hex byte: {byte}")),
    }
}

/// Loads and parses `read_expected.json` from [`FIXTURES`].
///
/// # Errors
///
/// Returns an error string if `read_expected.json` cannot be read or does not match the expected
/// JSON shape.
pub(super) fn load_read_expectations() -> Result<ReadExpectations, String> {
    let path = Path::new(FIXTURES).join("read_expected.json");
    let text = fs::read_to_string(&path)
        .map_err(|err| format!("failed reading `{}`: {err}", path.display()))?;
    let root: Value = serde_json::from_str(&text).map_err(|err| format!("invalid JSON: {err}"))?;
    let raw_datasets = root["datasets"]
        .as_object()
        .ok_or_else(|| String::from("read_expected.json missing `datasets` object"))?;
    let mut datasets = BTreeMap::new();
    for (name, val) in raw_datasets {
        datasets.insert(name.clone(), parse_expected_table(val)?);
    }
    let raw_fixtures = root["fixtures"]
        .as_object()
        .ok_or_else(|| String::from("read_expected.json missing `fixtures` object"))?;
    let mut fixtures = BTreeMap::new();
    for (fname, ds) in raw_fixtures {
        let ds_key = ds
            .as_str()
            .ok_or_else(|| format!("fixture `{fname}` dataset is not a string"))?
            .to_owned();
        fixtures.insert(fname.clone(), ds_key);
    }
    Ok(ReadExpectations { datasets, fixtures })
}

/// Parses one [`ExpectedTable`] JSON value.
///
/// # Errors
///
/// Returns an error string if required fields are missing or have unexpected JSON types.
fn parse_expected_table(val: &Value) -> Result<ExpectedTable, String> {
    let rows_u64 = val["rows"]
        .as_u64()
        .ok_or_else(|| String::from("expected table missing `rows`"))?;
    let rows = usize::try_from(rows_u64).map_err(|err| format!("rows overflow: {err}"))?;
    let raw_cols = val["columns"]
        .as_array()
        .ok_or_else(|| String::from("expected table missing `columns`"))?;
    let mut columns = Vec::with_capacity(raw_cols.len());
    for col in raw_cols {
        let name = col["name"]
            .as_str()
            .ok_or_else(|| String::from("col missing `name`"))?
            .to_owned();
        let kind = col["kind"]
            .as_str()
            .ok_or_else(|| format!("col `{name}` missing `kind`"))?
            .to_owned();
        let null_hex = col["null_hex"]
            .as_str()
            .ok_or_else(|| format!("col `{name}` missing `null_hex`"))?;
        let nulls = decode_hex(null_hex)?;
        let values = col
            .get("val_hex")
            .and_then(Value::as_str)
            .map(decode_hex)
            .transpose()?;
        let strings = col
            .get("strings")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|cell| {
                        if cell.is_null() {
                            Ok(None)
                        } else {
                            cell.as_str()
                                .map(|s| Some(s.to_owned()))
                                .ok_or_else(|| format!("col `{name}` non-string cell"))
                        }
                    })
                    .collect::<Result<Vec<Option<String>>, String>>()
            })
            .transpose()?;
        columns.push(ExpectedColumn {
            name,
            kind,
            nulls,
            values,
            strings,
        });
    }
    Ok(ExpectedTable { rows, columns })
}

/// Returns the fixed byte width of a non-string Baryon column type.
///
/// # Errors
///
/// Returns an error for unknown type names.
fn scalar_width(kind: &str) -> Result<usize, String> {
    match kind {
        "i8" | "u8" | "bool" => Ok(1),
        "i16" | "u16" => Ok(2),
        "f32" | "i32" | "u32" => Ok(4),
        "f64" | "i64" | "u64" => Ok(8),
        other => Err(format!("unexpected scalar kind `{other}`")),
    }
}

/// Compares a binary dump written by [`DUMP_BYN`] against a `PyArrow`-derived [`ExpectedTable`],
/// checking null flags, UTF-8 string values, and exact bit representations on all non-null cells.
///
/// # Errors
///
/// Returns a descriptive mismatch message if any column length, null flag, string value, or
/// numeric/boolean byte sequence diverges from `expected`.
pub(super) fn verify_binary_dump(expected: &ExpectedTable, actual: &[u8]) -> Result<(), String> {
    let mut cursor = 0usize;
    for col in &expected.columns {
        if col.kind == "str" {
            let expected_strings = col
                .strings
                .as_ref()
                .ok_or_else(|| format!("missing expected strings for `{}`", col.name))?;
            for (row, want_cell) in expected_strings.iter().enumerate().take(expected.rows) {
                let flag = *actual
                    .get(cursor)
                    .ok_or_else(|| format!("truncated null flag for `{}` row {row}", col.name))?;
                cursor += 1;
                if flag != col.nulls[row] {
                    return Err(format!(
                        "column `{}` row {row}: null flag {flag} != expected {}",
                        col.name, col.nulls[row]
                    ));
                }
                if flag == 0 {
                    let len_bytes: [u8; 4] = actual
                        .get(cursor..cursor + 4)
                        .and_then(|s| s.try_into().ok())
                        .ok_or_else(|| {
                            format!("truncated string length `{}` row {row}", col.name)
                        })?;
                    cursor += 4;
                    let len = u32::from_le_bytes(len_bytes) as usize;
                    let slice = actual.get(cursor..cursor + len).ok_or_else(|| {
                        format!("truncated string bytes `{}` row {row}", col.name)
                    })?;
                    cursor += len;
                    let got = std::str::from_utf8(slice).map_err(|err| {
                        format!("column `{}` row {row}: invalid UTF-8: {err}", col.name)
                    })?;
                    let want = want_cell.as_deref().ok_or_else(|| {
                        format!(
                            "internal mismatch: expected Some for `{}` row {row}",
                            col.name
                        )
                    })?;
                    if got != want {
                        return Err(format!(
                            "column `{}` row {row}: got `{got:?}` != expected `{want:?}`",
                            col.name
                        ));
                    }
                }
            }
        } else {
            let width = scalar_width(&col.kind)?;
            let null_slice = actual
                .get(cursor..cursor + expected.rows)
                .ok_or_else(|| format!("truncated null flags for `{}`", col.name))?;
            cursor += expected.rows;
            if null_slice != col.nulls.as_slice() {
                return Err(format!("column `{}`: null bitmap mismatch", col.name));
            }
            let val_bytes = expected.rows * width;
            let val_slice = actual
                .get(cursor..cursor + val_bytes)
                .ok_or_else(|| format!("truncated value bytes for `{}`", col.name))?;
            cursor += val_bytes;
            let expected_vals = col
                .values
                .as_ref()
                .ok_or_else(|| format!("missing expected val bytes for `{}`", col.name))?;
            for row in 0..expected.rows {
                if col.nulls[row] == 0 {
                    let off = row * width;
                    let got = &val_slice[off..off + width];
                    let want = &expected_vals[off..off + width];
                    if got != want {
                        return Err(format!(
                            "column `{}` ({}) row {row}: bytes {:02x?} != expected {:02x?}",
                            col.name, col.kind, got, want
                        ));
                    }
                }
            }
        }
    }
    if cursor != actual.len() {
        return Err(format!(
            "binary dump had trailing bytes: consumed {cursor}, total {}",
            actual.len()
        ));
    }
    Ok(())
}

/// Evaluates a Baryon reader program output (`case.ok` or `case.err` file inside `scratch_dir`)
/// against `expected`.
///
/// # Errors
///
/// Returns an error string if the Baryon reader raised an error or its binary dump diverges from
/// `expected`.
pub(super) fn check_case_dump(
    scratch_dir: &Path,
    case_slug: &str,
    expected: &ExpectedTable,
) -> Result<(), String> {
    let err_path = scratch_dir.join(format!("{case_slug}.err"));
    if err_path.is_file() {
        let msg = fs::read_to_string(&err_path)
            .unwrap_or_else(|err| format!("failed reading err file: {err}"));
        return Err(format!("Baryon raised: {}", msg.trim()));
    }
    let bin_path = scratch_dir.join(format!("{case_slug}.bin"));
    let bytes = fs::read(&bin_path)
        .map_err(|err| format!("missing output `{}`: {err}", bin_path.display()))?;
    verify_binary_dump(expected, &bytes)
}
