//! `PyArrow` 26.0.1 differential edge-case, logical-type, invalid-UTF-8, and error-rejection
//! tests for `DataFrame.read_parquet` (`ROADMAP.md` row `3.100.2`).

use super::{DUMP_BYN, FIXTURES, MATRIX_BYN, check_case_dump, load_read_expectations};
use crate::harness::{run_program, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fs;
use std::path::Path;

/// Known differential mismatches in [`edge_cases_logical_types_and_errors`].
const KNOWN: &[KnownMismatch] = &[
    KnownMismatch {
        case: "empty_dict",
        roadmap: "1.9.550",
        summary: "DataFrame.read_parquet rejects 0-row PyArrow file with data_page_offset == 0",
    },
    KnownMismatch {
        case: "empty_bool",
        roadmap: "1.9.550",
        summary: "DataFrame.read_parquet rejects 0-row PyArrow file with data_page_offset == 0",
    },
    KnownMismatch {
        case: "empty_plain",
        roadmap: "1.9.550",
        summary: "DataFrame.read_parquet rejects 0-row PyArrow file with data_page_offset == 0",
    },
    KnownMismatch {
        case: "bad_utf8_split",
        roadmap: "1.9.551",
        summary: "DataFrame.read_parquet validates concatenated UTF-8 bytes instead of per row",
    },
    KnownMismatch {
        case: "bad_utf8_split_opt",
        roadmap: "1.9.551",
        summary: "DataFrame.read_parquet validates concatenated UTF-8 bytes instead of per row",
    },
];

/// Readable cases checked bit-for-bit against `read_expected.json`.
const READ_CASES: &[&str] = &[
    "all_null_v1",
    "all_null_v2",
    "all_null_dict_v1",
    "all_null_dict_v2",
    "all_null_mixed_pages",
    "empty_dict",
    "empty_bool",
    "empty_plain",
    "one_row",
    "boundary_7",
    "boundary_8",
    "boundary_9",
    "boundary_127",
    "boundary_128",
    "boundary_129",
    "boundary_256",
    "multi_rg_nulls",
    "multi_rg_dict_plain",
    "widening",
    "logical_types",
];

/// Rejection cases that must raise `ValueError`.
const REJECT_CASES: &[&str] = &[
    "bad_utf8_single",
    "bad_utf8_single_dict",
    "bad_utf8_split",
    "bad_utf8_split_opt",
    "err_decimal_over38",
    "err_int96",
    "err_time32",
    "err_time64",
    "err_list",
    "err_struct",
    "err_brotli",
];

/// Baryon program executing all edge-case reads, logical types, invalid UTF-8, and error paths.
const PROGRAM: &str = r#"
class AllNullEncRow(Struct):
    b_rle: bool | None
    i32_dbp: i32 | None
    i64_dbp: i64 | None
    s_dlba: str | None
    s_dba: str | None
    f32_bss: f32 | None
    f64_bss: f64 | None
    i32_bss: i32 | None
    i64_bss: i64 | None
    i32_plain: i32 | None
    s_plain: str | None

class AllNullDictRow(Struct):
    i32_dict: i32 | None
    f64_dict: f64 | None
    s_dict: str | None

class AllNullMixedRow(Struct):
    b_rle: bool | None
    i32_dbp: i32 | None
    s_dlba: str | None
    s_dba: str | None
    f64_bss: f64 | None
    i32_plain: i32 | None

class EmptyDictRow(Struct):
    a: i64
    b: f64 | None
    s: str | None

class EmptyBoolRow(Struct):
    a: i64
    flag: bool | None
    s: str | None

class BoundaryRow(Struct):
    i32_plain: i32 | None
    b_rle: bool | None
    i64_dbp: i64 | None
    s_dba: str | None
    f64_bss: f64 | None

class MultiRgNullRow(Struct):
    n: i64 | None
    x: f64 | None
    b: bool | None
    s: str | None

class MultiRgDpRow(Struct):
    s: str | None
    n: i64 | None

class WideningRow(Struct):
    f32_to_f64_req: f64
    f32_to_f64_opt: f64 | None
    f32_null_to_nan: f32
    f64_null_to_nan: f64
    u8_to_i16: i16
    u8_to_u64: u64 | None
    i8_to_i64: i64
    i32_to_i64: i64 | None
    u32_to_u64: u64
    i64_to_i16: i16 | None

class LogicalRow(Struct):
    d32_req: i32
    d32_opt: i32 | None
    ts_ms: i64
    ts_us: i64 | None
    ts_ns: i64
    ts_utc: i64 | None
    ts_ny: i64 | None
    dec_5_2: f64 | None
    dec_9_0: f64
    dec_9_9: f64 | None
    dec_10_2: f64 | None
    dec_18_0: f64
    dec_18_18: f64 | None
    lstr_req: str
    lstr_opt: str | None
    bin_req: str
    bin_opt: str | None

class Utf8Col(Struct):
    b: str | None

class DecBytesCol(Struct):
    d: f64

class Int96Col(Struct):
    ts: i64 | None

class TimeCol(Struct):
    t: i64

class ListCol(Struct):
    xs: i64

class StructCol(Struct):
    st: i64

class BrotliCol(Struct):
    x: i64

def run_all_null_enc(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[AllNullEncRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        dump_opt(out, df.b_rle.isna(), df.b_rle.fillna(False).tobytes())
        dump_opt(out, df.i32_dbp.isna(), df.i32_dbp.fillna(i32(0)).tobytes())
        dump_opt(out, df.i64_dbp.isna(), df.i64_dbp.fillna(0).tobytes())
        dump_opt_str(out, df.s_dlba)
        dump_opt_str(out, df.s_dba)
        dump_opt(out, df.f32_bss.isna(), df.f32_bss.fillna(f32(0.0)).tobytes())
        dump_opt(out, df.f64_bss.isna(), df.f64_bss.fillna(0.0).tobytes())
        dump_opt(out, df.i32_bss.isna(), df.i32_bss.fillna(i32(0)).tobytes())
        dump_opt(out, df.i64_bss.isna(), df.i64_bss.fillna(0).tobytes())
        dump_opt(out, df.i32_plain.isna(), df.i32_plain.fillna(i32(0)).tobytes())
        dump_opt_str(out, df.s_plain)
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_all_null_dict(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[AllNullDictRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        dump_opt(out, df.i32_dict.isna(), df.i32_dict.fillna(i32(0)).tobytes())
        dump_opt(out, df.f64_dict.isna(), df.f64_dict.fillna(0.0).tobytes())
        dump_opt_str(out, df.s_dict)
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_all_null_mixed() -> Raises[None, OSError]:
    slug = "all_null_mixed_pages"
    try:
        df: DataFrame[AllNullMixedRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        dump_opt(out, df.b_rle.isna(), df.b_rle.fillna(False).tobytes())
        dump_opt(out, df.i32_dbp.isna(), df.i32_dbp.fillna(i32(0)).tobytes())
        dump_opt_str(out, df.s_dlba)
        dump_opt_str(out, df.s_dba)
        dump_opt(out, df.f64_bss.isna(), df.f64_bss.fillna(0.0).tobytes())
        dump_opt(out, df.i32_plain.isna(), df.i32_plain.fillna(i32(0)).tobytes())
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_empty_dict(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[EmptyDictRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        dump_req(out, len(df), df.a.tobytes())
        dump_opt(out, df.b.isna(), df.b.fillna(0.0).tobytes())
        dump_opt_str(out, df.s)
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_empty_bool() -> Raises[None, OSError]:
    slug = "empty_bool"
    try:
        df: DataFrame[EmptyBoolRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        dump_req(out, len(df), df.a.tobytes())
        dump_opt(out, df.flag.isna(), df.flag.fillna(False).tobytes())
        dump_opt_str(out, df.s)
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_boundary(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[BoundaryRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        dump_opt(out, df.i32_plain.isna(), df.i32_plain.fillna(i32(0)).tobytes())
        dump_opt(out, df.b_rle.isna(), df.b_rle.fillna(False).tobytes())
        dump_opt(out, df.i64_dbp.isna(), df.i64_dbp.fillna(0).tobytes())
        dump_opt_str(out, df.s_dba)
        dump_opt(out, df.f64_bss.isna(), df.f64_bss.fillna(0.0).tobytes())
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_multi_rg() -> Raises[None, OSError]:
    try:
        df: DataFrame[MultiRgNullRow] = DataFrame.read_parquet("read/multi_rg_nulls.parquet")
        out: list[u8] = []
        dump_opt(out, df.n.isna(), df.n.fillna(0).tobytes())
        dump_opt(out, df.x.isna(), df.x.fillna(0.0).tobytes())
        dump_opt(out, df.b.isna(), df.b.fillna(False).tobytes())
        dump_opt_str(out, df.s)
        Array(out).tofile("multi_rg_nulls.bin")
    except ValueError as err:
        write_text("multi_rg_nulls.err", err.message)
    except OSError as err:
        write_text("multi_rg_nulls.err", err.strerror)

    try:
        dp: DataFrame[MultiRgDpRow] = DataFrame.read_parquet("read/multi_rg_dict_plain.parquet")
        out2: list[u8] = []
        dump_opt_str(out2, dp.s)
        dump_opt(out2, dp.n.isna(), dp.n.fillna(0).tobytes())
        Array(out2).tofile("multi_rg_dict_plain.bin")
    except ValueError as err:
        write_text("multi_rg_dict_plain.err", err.message)
    except OSError as err:
        write_text("multi_rg_dict_plain.err", err.strerror)


def run_widening() -> Raises[None, OSError]:
    slug = "widening"
    try:
        df: DataFrame[WideningRow] = DataFrame.read_parquet("read/widening.parquet")
        out: list[u8] = []
        n = len(df)
        dump_req(out, n, df.f32_to_f64_req.tobytes())
        dump_opt(out, df.f32_to_f64_opt.isna(), df.f32_to_f64_opt.fillna(0.0).tobytes())
        dump_req(out, n, df.f32_null_to_nan.tobytes())
        dump_req(out, n, df.f64_null_to_nan.tobytes())
        dump_req(out, n, df.u8_to_i16.tobytes())
        dump_opt(out, df.u8_to_u64.isna(), df.u8_to_u64.fillna(u64(0)).tobytes())
        dump_req(out, n, df.i8_to_i64.tobytes())
        dump_opt(out, df.i32_to_i64.isna(), df.i32_to_i64.fillna(0).tobytes())
        dump_req(out, n, df.u32_to_u64.tobytes())
        dump_opt(out, df.i64_to_i16.isna(), df.i64_to_i16.fillna(i16(0)).tobytes())
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_logical() -> Raises[None, OSError]:
    slug = "logical_types"
    try:
        df: DataFrame[LogicalRow] = DataFrame.read_parquet("read/logical_types.parquet")
        out: list[u8] = []
        n = len(df)
        dump_req(out, n, df.d32_req.tobytes())
        dump_opt(out, df.d32_opt.isna(), df.d32_opt.fillna(i32(0)).tobytes())
        dump_req(out, n, df.ts_ms.tobytes())
        dump_opt(out, df.ts_us.isna(), df.ts_us.fillna(0).tobytes())
        dump_req(out, n, df.ts_ns.tobytes())
        dump_opt(out, df.ts_utc.isna(), df.ts_utc.fillna(0).tobytes())
        dump_opt(out, df.ts_ny.isna(), df.ts_ny.fillna(0).tobytes())
        dump_opt(out, df.dec_5_2.isna(), df.dec_5_2.fillna(0.0).tobytes())
        dump_req(out, n, df.dec_9_0.tobytes())
        dump_opt(out, df.dec_9_9.isna(), df.dec_9_9.fillna(0.0).tobytes())
        dump_opt(out, df.dec_10_2.isna(), df.dec_10_2.fillna(0.0).tobytes())
        dump_req(out, n, df.dec_18_0.tobytes())
        dump_opt(out, df.dec_18_18.isna(), df.dec_18_18.fillna(0.0).tobytes())
        dump_str(out, df.lstr_req)
        dump_opt_str(out, df.lstr_opt)
        dump_str(out, df.bin_req)
        dump_opt_str(out, df.bin_opt)
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_utf8_reject(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[Utf8Col] = DataFrame.read_parquet(f"read/{slug}.parquet")
        write_text(f"{slug}.reject", f"UNEXPECTED_OK:{len(df)}")
    except ValueError as err:
        write_text(f"{slug}.reject", f"VALUE_ERROR:{err.message}")
    except OSError as err:
        write_text(f"{slug}.reject", f"OS_ERROR:{err.strerror}")


def reject_other(idx: int) -> Raises[None, OSError | ValueError]:
    if idx == 0:
        a: DataFrame[DecBytesCol] = DataFrame.read_parquet("read/err_decimal_over38.parquet")
        write_text("err_decimal_over38.reject", f"UNEXPECTED_OK:{len(a)}")
    elif idx == 1:
        b: DataFrame[Int96Col] = DataFrame.read_parquet("read/err_int96.parquet")
        write_text("err_int96.reject", f"UNEXPECTED_OK:{len(b)}")
    elif idx == 2:
        c: DataFrame[TimeCol] = DataFrame.read_parquet("read/err_time32.parquet")
        write_text("err_time32.reject", f"UNEXPECTED_OK:{len(c)}")
    elif idx == 3:
        d: DataFrame[TimeCol] = DataFrame.read_parquet("read/err_time64.parquet")
        write_text("err_time64.reject", f"UNEXPECTED_OK:{len(d)}")
    elif idx == 4:
        e: DataFrame[ListCol] = DataFrame.read_parquet("read/err_list.parquet")
        write_text("err_list.reject", f"UNEXPECTED_OK:{len(e)}")
    elif idx == 5:
        f: DataFrame[StructCol] = DataFrame.read_parquet("read/err_struct.parquet")
        write_text("err_struct.reject", f"UNEXPECTED_OK:{len(f)}")
    else:
        g: DataFrame[BrotliCol] = DataFrame.read_parquet("read/err_brotli.parquet")
        write_text("err_brotli.reject", f"UNEXPECTED_OK:{len(g)}")


def run_errors() -> Raises[None, OSError]:
    names = [
        "err_decimal_over38", "err_int96", "err_time32", "err_time64",
        "err_list", "err_struct", "err_brotli",
    ]
    for idx in range(7):
        slug = names[idx].copy()
        try:
            reject_other(idx)
        except ValueError as err:
            write_text(f"{slug}.reject", f"VALUE_ERROR:{err.message}")
        except OSError as err:
            write_text(f"{slug}.reject", f"OS_ERROR:{err.strerror}")

def main() -> Raises[None, OSError]:
    run_all_null_enc("all_null_v1")
    run_all_null_enc("all_null_v2")
    run_all_null_dict("all_null_dict_v1")
    run_all_null_dict("all_null_dict_v2")
    run_all_null_mixed()
    run_empty_dict("empty_dict")
    run_empty_dict("empty_plain")
    run_empty_bool()
    run_matrix("one_row")
    boundaries = [
        "boundary_7", "boundary_8", "boundary_9", "boundary_127",
        "boundary_128", "boundary_129", "boundary_256",
    ]
    for b in boundaries:
        run_boundary(b)
    run_multi_rg()
    run_widening()
    run_logical()
    for u in ["bad_utf8_single", "bad_utf8_single_dict", "bad_utf8_split", "bad_utf8_split_opt"]:
        run_utf8_reject(u)
    run_errors()
"#;

/// Checks that a rejection test produced a `VALUE_ERROR:` marker file.
///
/// # Errors
///
/// Returns an error if the marker file is missing or did not start with `VALUE_ERROR:`.
fn check_rejection(scratch: &Path, slug: &str) -> Result<(), String> {
    let path = scratch.join(format!("{slug}.reject"));
    let text = fs::read_to_string(&path)
        .map_err(|err| format!("missing rejection marker `{}`: {err}", path.display()))?;
    if text.starts_with("VALUE_ERROR:") {
        Ok(())
    } else {
        Err(format!(
            "expected ValueError for `{slug}`, got `{}`",
            text.trim()
        ))
    }
}

/// Runs every edge-case, logical-type, invalid-UTF-8, and error-rejection oracle test against
/// `PyArrow` expectations and verifies outcomes via [`KNOWN`].
#[test]
fn edge_cases_logical_types_and_errors() {
    let expectations = load_read_expectations().expect("load read_expected.json");
    let files: Vec<String> = READ_CASES
        .iter()
        .chain(REJECT_CASES.iter())
        .map(|case| format!("read/{case}.parquet"))
        .collect();
    let file_refs: Vec<&str> = files.iter().map(String::as_str).collect();
    let full_program = format!("{DUMP_BYN}\n{MATRIX_BYN}\n{PROGRAM}");
    let (ran, scratch) = run_program(
        "parquet_oracle_edges",
        &full_program,
        Path::new(FIXTURES),
        &file_refs,
    )
    .expect("run parquet edge oracle");
    assert_eq!(stderr(&ran), "", "unexpected stderr: {}", stderr(&ran));
    assert!(ran.status.success(), "program exited with {:?}", ran.status);

    let mut results = Vec::with_capacity(READ_CASES.len() + REJECT_CASES.len());
    for &case in READ_CASES {
        let outcome = expectations
            .get(case)
            .and_then(|exp| check_case_dump(&scratch, case, exp));
        results.push((case.to_owned(), outcome));
    }
    for &case in REJECT_CASES {
        results.push((case.to_owned(), check_rejection(&scratch, case)));
    }
    assert_oracle_results("parquet::edges", KNOWN, &results);
}
