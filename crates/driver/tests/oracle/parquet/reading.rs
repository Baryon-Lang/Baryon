//! `PyArrow` 26.0.1 differential tests for `DataFrame.read_parquet` across codecs, page
//! versions, page indexes, dictionary fallback, `BYTE_STREAM_SPLIT`, delta encodings, and `RLE`
//! booleans (`ROADMAP.md` row `3.100.2`).

use super::{DUMP_BYN, FIXTURES, MATRIX_BYN, check_case_dump, load_read_expectations};
use crate::harness::{run_program, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::path::Path;

/// Known differential mismatches in [`codecs_versions_and_encodings`].
const KNOWN: &[KnownMismatch] = &[];

/// Case slugs for all matrix and encoding fixtures.
const CASES: &[&str] = &[
    "matrix_v1_none",
    "matrix_v1_snappy",
    "matrix_v1_gzip",
    "matrix_v1_zstd",
    "matrix_v1_lz4_raw",
    "matrix_v2_none",
    "matrix_v2_snappy",
    "matrix_v2_gzip",
    "matrix_v2_zstd",
    "matrix_v2_lz4_raw",
    "enc_plain_v1",
    "enc_plain_v2",
    "enc_dict_v1",
    "enc_dict_v2",
    "enc_dict_fallback_v1",
    "enc_dict_fallback_v2",
    "enc_bss_v1",
    "enc_bss_v2",
    "enc_delta_v2",
    "enc_rle_bool_v1",
    "enc_rle_bool_v2",
    "decimal_flba",
];

/// Baryon runner reading every matrix and encoding fixture and dumping exact column bytes.
const PROGRAM: &str = r#"
class DictRow(Struct):
    f64_req: f64
    f64_opt: f64 | None
    f32_opt: f32 | None
    i32_req: i32
    i64_opt: i64 | None
    u32_req: u32
    u64_opt: u64 | None
    s_req: str
    s_opt: str | None


class FallbackRow(Struct):
    s_req: str
    s_opt: str | None
    i64_req: i64
    i64_opt: i64 | None
    f64_req: f64
    f64_opt: f64 | None


class BssRow(Struct):
    i32_req: i32
    i32_opt: i32 | None
    i64_req: i64
    i64_opt: i64 | None
    f32_req: f32
    f32_opt: f32 | None
    f64_req: f64
    f64_opt: f64 | None


class DeltaRow(Struct):
    i32_req: i32
    i32_opt: i32 | None
    i64_req: i64
    i64_opt: i64 | None
    u32_req: u32
    u32_opt: u32 | None
    u64_req: u64
    u64_opt: u64 | None
    s_dlba_req: str
    s_dlba_opt: str | None
    s_dba_req: str
    s_dba_opt: str | None


class RleBoolRow(Struct):
    b_req: bool
    b_opt: bool | None


class DecimalFlbaRow(Struct):
    dec_5_2: f64
    dec_10_2: f64 | None
    dec_38_6: f64 | None


def run_dict(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[DictRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        n = len(df)
        dump_req(out, n, df.f64_req.tobytes())
        dump_opt(out, df.f64_opt.isna(), df.f64_opt.fillna(0.0).tobytes())
        dump_opt(out, df.f32_opt.isna(), df.f32_opt.fillna(f32(0.0)).tobytes())
        dump_req(out, n, df.i32_req.tobytes())
        dump_opt(out, df.i64_opt.isna(), df.i64_opt.fillna(0).tobytes())
        dump_req(out, n, df.u32_req.tobytes())
        dump_opt(out, df.u64_opt.isna(), df.u64_opt.fillna(u64(0)).tobytes())
        dump_str(out, df.s_req)
        dump_opt_str(out, df.s_opt)
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_fallback(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[FallbackRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        n = len(df)
        dump_str(out, df.s_req)
        dump_opt_str(out, df.s_opt)
        dump_req(out, n, df.i64_req.tobytes())
        dump_opt(out, df.i64_opt.isna(), df.i64_opt.fillna(0).tobytes())
        dump_req(out, n, df.f64_req.tobytes())
        dump_opt(out, df.f64_opt.isna(), df.f64_opt.fillna(0.0).tobytes())
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_bss(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[BssRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        n = len(df)
        dump_req(out, n, df.i32_req.tobytes())
        dump_opt(out, df.i32_opt.isna(), df.i32_opt.fillna(i32(0)).tobytes())
        dump_req(out, n, df.i64_req.tobytes())
        dump_opt(out, df.i64_opt.isna(), df.i64_opt.fillna(0).tobytes())
        dump_req(out, n, df.f32_req.tobytes())
        dump_opt(out, df.f32_opt.isna(), df.f32_opt.fillna(f32(0.0)).tobytes())
        dump_req(out, n, df.f64_req.tobytes())
        dump_opt(out, df.f64_opt.isna(), df.f64_opt.fillna(0.0).tobytes())
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_delta(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[DeltaRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        n = len(df)
        dump_req(out, n, df.i32_req.tobytes())
        dump_opt(out, df.i32_opt.isna(), df.i32_opt.fillna(i32(0)).tobytes())
        dump_req(out, n, df.i64_req.tobytes())
        dump_opt(out, df.i64_opt.isna(), df.i64_opt.fillna(0).tobytes())
        dump_req(out, n, df.u32_req.tobytes())
        dump_opt(out, df.u32_opt.isna(), df.u32_opt.fillna(u32(0)).tobytes())
        dump_req(out, n, df.u64_req.tobytes())
        dump_opt(out, df.u64_opt.isna(), df.u64_opt.fillna(u64(0)).tobytes())
        dump_str(out, df.s_dlba_req)
        dump_opt_str(out, df.s_dlba_opt)
        dump_str(out, df.s_dba_req)
        dump_opt_str(out, df.s_dba_opt)
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_rle_bool(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[RleBoolRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        dump_req(out, len(df), df.b_req.tobytes())
        dump_opt(out, df.b_opt.isna(), df.b_opt.fillna(False).tobytes())
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def run_decimal_flba(slug: str) -> Raises[None, OSError]:
    try:
        df: DataFrame[DecimalFlbaRow] = DataFrame.read_parquet(f"read/{slug}.parquet")
        out: list[u8] = []
        dump_req(out, len(df), df.dec_5_2.tobytes())
        dump_opt(out, df.dec_10_2.isna(), df.dec_10_2.fillna(0.0).tobytes())
        dump_opt(out, df.dec_38_6.isna(), df.dec_38_6.fillna(0.0).tobytes())
        Array(out).tofile(f"{slug}.bin")
    except ValueError as err:
        write_text(f"{slug}.err", err.message)
    except OSError as err:
        write_text(f"{slug}.err", err.strerror)


def main() -> Raises[None, OSError]:
    for slug in [
        "matrix_v1_none",
        "matrix_v1_snappy",
        "matrix_v1_gzip",
        "matrix_v1_zstd",
        "matrix_v1_lz4_raw",
        "matrix_v2_none",
        "matrix_v2_snappy",
        "matrix_v2_gzip",
        "matrix_v2_zstd",
        "matrix_v2_lz4_raw",
        "enc_plain_v1",
        "enc_plain_v2",
    ]:
        run_matrix(slug)
    run_dict("enc_dict_v1")
    run_dict("enc_dict_v2")
    run_fallback("enc_dict_fallback_v1")
    run_fallback("enc_dict_fallback_v2")
    run_bss("enc_bss_v1")
    run_bss("enc_bss_v2")
    run_delta("enc_delta_v2")
    run_rle_bool("enc_rle_bool_v1")
    run_rle_bool("enc_rle_bool_v2")
    run_decimal_flba("decimal_flba")
"#;

/// Runs every codec, page version, dictionary fallback, `BYTE_STREAM_SPLIT`, delta, and `RLE`
/// boolean oracle case against `PyArrow` golden bytes and verifies outcomes via [`KNOWN`].
#[test]
fn codecs_versions_and_encodings() {
    let expectations = load_read_expectations().expect("load read_expected.json");
    let files: Vec<String> = CASES
        .iter()
        .map(|case| format!("read/{case}.parquet"))
        .collect();
    let file_refs: Vec<&str> = files.iter().map(String::as_str).collect();
    let full_program = format!("{DUMP_BYN}\n{MATRIX_BYN}\n{PROGRAM}");
    let (ran, scratch) = run_program(
        "parquet_oracle_reading",
        &full_program,
        Path::new(FIXTURES),
        &file_refs,
    )
    .expect("run parquet reading oracle");
    assert_eq!(stderr(&ran), "", "unexpected stderr: {}", stderr(&ran));
    assert!(ran.status.success(), "program exited with {:?}", ran.status);

    let mut results = Vec::with_capacity(CASES.len());
    for &case in CASES {
        let outcome = expectations
            .get(case)
            .and_then(|exp| check_case_dump(&scratch, case, exp));
        results.push((case.to_owned(), outcome));
    }
    assert_oracle_results("parquet::reading", KNOWN, &results);
}
