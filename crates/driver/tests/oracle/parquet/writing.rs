//! `PyArrow` 26.0.1 differential tests for `DataFrame.to_parquet` (`ROADMAP.md` row `3.100.2`).
//!
//! Builds and runs Baryon's writer scenarios, verifies byte determinism and exact SHA-256 match
//! against the `PyArrow`-audited artifacts recorded in `writing_expected.json`, checks that
//! `PyArrow` reported zero schema, value, null-bitmap, float-bit, encoding, or row-group
//! statistics mismatches, and performs a self-roundtrip check via `DataFrame.read_parquet`.

use super::{FIXTURES, decode_hex, sha256};
use crate::harness::{run_program, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Known differential mismatches in [`to_parquet_matches_pyarrow_expectations`].
const KNOWN: &[KnownMismatch] = &[];

/// Write scenarios checked against `writing_expected.json` and self-roundtrip.
const SCENARIOS: &[&str] = &[
    "write_all_types",
    "write_empty",
    "write_all_null",
    "write_all_nan",
    "write_multipage",
    "write_dict_plain",
    "write_statistics",
];

/// Baryon program writing every `to_parquet` scenario and verifying self-roundtrip reads.
const PROGRAM: &str = r#"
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
    f64_raw = Array([
        u8(1), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(127),
        u8(1), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(255),
        u8(0), u8(0), u8(0), u8(0), u8(0), u8(0), u8(0), u8(128),
        u8(1), u8(0), u8(0), u8(0), u8(0), u8(0), u8(0), u8(0),
    ])
    f64_sp = Array.frombuffer(f64_raw, f64)
    f32_raw = Array([
        u8(1), u8(0), u8(192), u8(127), u8(1), u8(0), u8(192), u8(255),
        u8(0), u8(0), u8(0), u8(128), u8(1), u8(0), u8(0), u8(0),
    ])
    f32_sp = Array.frombuffer(f32_raw, f32)
    req_f64 = Array([
        f64_sp[0], f64_sp[1], f64_sp[2], f64_sp[3], 0.0, inf, -inf, 1.7976931348623157e308,
    ])
    opt_f64: list[f64 | None] = [
        f64_sp[0], None, f64_sp[2], f64_sp[3], None, -inf, 1.5, -2.5,
    ]
    req_f32 = Array([
        f32_sp[0], f32_sp[1], f32_sp[2], f32_sp[3], f32(0.0), f32(inf), f32(-inf),
        f32(3.4028234e38),
    ])
    opt_f32: list[f32 | None] = [
        f32_sp[0], None, f32_sp[2], None, f32(0.0), f32(-1.5), f32(2.25), None,
    ]
    u64_max = u64(9223372036854775807) * u64(2) + u64(1)
    u64_hi = u64(9223372036854775807) + u64(1)
    return DataFrame({
        "req_f64": req_f64,
        "opt_f64": Array(opt_f64),
        "req_f32": req_f32,
        "opt_f32": Array(opt_f32),
        "req_i8": Array([i8(-128), i8(127), i8(0), i8(-1), i8(1), i8(42), i8(-42), i8(99)]),
        "opt_i8": Array([i8(-128), None, i8(127), None, i8(0), i8(-1), i8(1), None]),
        "req_i16": Array([
            i16(-32768), i16(32767), i16(0), i16(-1), i16(1), i16(1234), i16(-1234), i16(5),
        ]),
        "opt_i16": Array([None, i16(-32768), i16(32767), None, i16(0), i16(-5), i16(7), i16(9)]),
        "req_i32": Array([
            i32(-2147483648), i32(2147483647), i32(0), i32(-1), i32(1), i32(100), i32(-100),
            i32(7),
        ]),
        "opt_i32": Array([
            i32(-2147483648), None, i32(2147483647), i32(0), None, i32(-7), i32(7), None,
        ]),
        "req_i64": Array([
            -9223372036854775807 - 1, 9223372036854775807, 0, -1, 1, 9007199254740993, -99, 42,
        ]),
        "opt_i64": Array([
            None, -9223372036854775807 - 1, 9223372036854775807, None, 0, -1, 1, None,
        ]),
        "req_u8": Array([u8(0), u8(255), u8(1), u8(127), u8(128), u8(200), u8(3), u8(9)]),
        "opt_u8": Array([u8(0), None, u8(255), u8(128), None, u8(1), u8(42), None]),
        "req_u16": Array([
            u16(0), u16(65535), u16(1), u16(32767), u16(32768), u16(50000), u16(2), u16(3),
        ]),
        "opt_u16": Array([None, u16(0), u16(65535), None, u16(32768), u16(1), u16(2), None]),
        "req_u32": Array([
            u32(0), u32(4294967295), u32(1), u32(2147483648), u32(7), u32(8), u32(9), u32(10),
        ]),
        "opt_u32": Array([
            u32(0), None, u32(4294967295), u32(2147483648), None, u32(1), u32(2), None,
        ]),
        "req_u64": Array([u64(0), u64_max, u64_hi, u64(1), u64(2), u64(3), u64(4), u64(5)]),
        "opt_u64": Array([None, u64(0), u64_max, u64_hi, None, u64(7), u64(8), None]),
        "req_bool": Array([True, False, True, True, False, False, True, False]),
        "opt_bool": Array([True, None, False, None, True, False, None, True]),
        "req_str": Array(["", "a", "héllo", "日本語", "x,y", "q\"r", "line\nbreak", "🚀"]),
        "opt_str": Array(["", None, "héllo", None, "🚀", "ab", None, "z"]),
    })


def mark_ok(slug: str, ok: bool, detail: str) -> Raises[None, OSError]:
    msg = "OK" if ok else f"FAIL:{detail}"
    msg.encode().tofile(f"{slug}.roundtrip")


def main() -> Raises[None, OSError | ValueError]:
    all_df = build_all_types()
    all_df.to_parquet("write_all_types.parquet")
    back_all: DataFrame[AllTypes] = DataFrame.read_parquet("write_all_types.parquet")
    opt4_raw = back_all.opt_str.fillna("")[4].encode()
    ok_all = (
        len(back_all) == 8
        and (back_all.req_f64.tobytes() == all_df.req_f64.tobytes()).all()
        and (back_all.req_f32.tobytes() == all_df.req_f32.tobytes()).all()
        and (back_all.opt_f64.isna() == all_df.opt_f64.isna()).all()
        and (back_all.opt_str.isna() == all_df.opt_str.isna()).all()
        and (back_all.req_u64 == all_df.req_u64).all()
        and len(opt4_raw) == 4
        and (opt4_raw == "🚀".encode()).all()
    )
    mark_ok("write_all_types", ok_all, "all_types roundtrip mismatch")

    all_df.head(0).to_parquet("write_empty.parquet")
    back_empty: DataFrame[AllTypes] = DataFrame.read_parquet("write_empty.parquet")
    mark_ok("write_empty", len(back_empty) == 0, f"len={len(back_empty)}")

    all_null: DataFrame[AllNull] = DataFrame({
        "f64_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "f32_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "i8_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "i16_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "i32_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "i64_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "u8_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "u16_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "u32_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "u64_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "bool_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
        "str_n": Array([
            None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None,
        ]),
    })
    all_null.to_parquet("write_all_null.parquet")
    back_null: DataFrame[AllNull] = DataFrame.read_parquet("write_all_null.parquet")
    ok_null = (
        len(back_null) == 16
        and back_null.f64_n.isna().all()
        and back_null.str_n.isna().all()
    )
    mark_ok("write_all_null", ok_null, "all_null")

    nan64_raw = Array([
        u8(1), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(127),
        u8(2), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(255),
        u8(0), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(127),
        u8(3), u8(0), u8(0), u8(0), u8(0), u8(0), u8(248), u8(255),
    ])
    nan64 = Array.frombuffer(nan64_raw, f64)
    nan32_raw = Array([
        u8(1), u8(0), u8(192), u8(127), u8(2), u8(0), u8(192), u8(255),
        u8(0), u8(0), u8(192), u8(127), u8(3), u8(0), u8(192), u8(255),
    ])
    nan32 = Array.frombuffer(nan32_raw, f32)
    all_nan: DataFrame[AllNan] = DataFrame({
        "f64_req": nan64.copy(),
        "f64_opt": Array([nan64[0], None, nan64[1], None]),
        "f32_req": nan32.copy(),
        "f32_opt": Array([None, nan32[0], nan32[1], None]),
    })
    all_nan.to_parquet("write_all_nan.parquet")
    back_nan: DataFrame[AllNan] = DataFrame.read_parquet("write_all_nan.parquet")
    ok_nan = (
        (back_nan.f64_req.tobytes() == nan64.tobytes()).all()
        and (back_nan.f32_req.tobytes() == nan32.tobytes()).all()
    )
    for row in range(4):
        wide = back_nan.f64_opt[row]
        narrow = back_nan.f32_opt[row]
        ok_nan = ok_nan and (wide is None) == (row == 1 or row == 3)
        ok_nan = ok_nan and (narrow is None) == (row == 0 or row == 3)
    mark_ok("write_all_nan", ok_nan, "all_nan")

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
    back_mp: DataFrame[MultiPage] = DataFrame.read_parquet("write_multipage.parquet")
    ok_mp = (
        len(back_mp) == mp_rows
        and (back_mp.b_req == mp_df.b_req).all()
        and back_mp.s_null_p0.count() == 464
        and back_mp.s_null_p1.count() == 65536
        and back_mp.n_null_p1.count() == 65536
    )
    mark_ok("write_multipage", ok_mp, "multipage")

    dp_rows = 17000
    pad_str = "".join(["a" for _ in range(70)])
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
    back_dp: DataFrame[DictPlain] = DataFrame.read_parquet("write_dict_plain.parquet")
    ok_dp = (
        len(back_dp) == dp_rows
        and (back_dp.n_dict == dp_df.n_dict).all()
        and (back_dp.n_plain == dp_df.n_plain).all()
        and (back_dp.n_16k == dp_df.n_16k).all()
        and (back_dp.s_plain[16999].encode() == dp_df.s_plain[16999].encode()).all()
    )
    mark_ok("write_dict_plain", ok_dp, "dict_plain")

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
    back_st: DataFrame[StatsCase] = DataFrame.read_parquet("write_statistics.parquet")
    ok_st = (
        len(back_st) == 3
        and (back_st.u64_edge == stats_df.u64_edge).all()
        and back_st.all_null.isna().all()
        and len(back_st.str_4096[0]) == 4096
        and len(back_st.str_4097[0]) == 4097
    )
    mark_ok("write_statistics", ok_st, "statistics")
"#;

/// Checks one `to_parquet` scenario against `writing_expected.json` and its self-roundtrip.
///
/// # Errors
///
/// Returns a descriptive mismatch if `PyArrow` recorded errors, the written bytes differ from the
/// `PyArrow`-audited artifact, or the Baryon roundtrip failed.
fn verify_scenario(
    scratch: &Path,
    scenario: &str,
    expected: &BTreeMap<String, Value>,
) -> Result<(), String> {
    let record = expected
        .get(scenario)
        .ok_or_else(|| format!("missing `{scenario}` in writing_expected.json"))?;
    let mismatches = record["mismatches"]
        .as_array()
        .ok_or_else(|| format!("missing mismatches array for `{scenario}`"))?;
    if !mismatches.is_empty() {
        let joined: Vec<&str> = mismatches.iter().filter_map(Value::as_str).collect();
        return Err(format!(
            "pyarrow reported mismatches: {}",
            joined.join("; ")
        ));
    }
    let rt_path = scratch.join(format!("{scenario}.roundtrip"));
    let rt_msg = fs::read_to_string(&rt_path)
        .map_err(|err| format!("missing roundtrip status for `{scenario}`: {err}"))?;
    if rt_msg != "OK" {
        return Err(format!("self-roundtrip failed: {rt_msg}"));
    }
    let parquet_path = scratch.join(format!("{scenario}.parquet"));
    let bytes = fs::read(&parquet_path)
        .map_err(|err| format!("missing `{}`: {err}", parquet_path.display()))?;
    let expected_len = usize::try_from(
        record["bytes"]
            .as_u64()
            .ok_or_else(|| format!("missing bytes len for `{scenario}`"))?,
    )
    .map_err(|err| format!("invalid bytes len: {err}"))?;
    if bytes.len() != expected_len {
        return Err(format!(
            "`{scenario}.parquet` length {} != PyArrow-audited {expected_len}; \
             re-run generate.py to re-verify with PyArrow",
            bytes.len()
        ));
    }
    let want_sha = decode_hex(
        record["sha256"]
            .as_str()
            .ok_or_else(|| format!("missing sha256 for `{scenario}`"))?,
    )?;
    let got_sha = sha256::digest(&bytes);
    if got_sha.as_slice() != want_sha.as_slice() {
        return Err(format!(
            "`{scenario}.parquet` SHA-256 changed vs PyArrow-audited baseline; \
             re-run generate.py to re-verify with PyArrow"
        ));
    }
    Ok(())
}

/// Runs every `DataFrame.to_parquet` scenario, verifies determinism against `PyArrow`-audited
/// expectations in `writing_expected.json` plus Baryon self-roundtrip, and checks [`KNOWN`].
#[test]
fn to_parquet_matches_pyarrow_expectations() {
    let text = fs::read_to_string(Path::new(FIXTURES).join("writing_expected.json"))
        .expect("read writing_expected.json");
    let expected: BTreeMap<String, Value> =
        serde_json::from_str(&text).expect("parse writing_expected.json");

    let (ran, scratch) = run_program("parquet_oracle_writing", PROGRAM, Path::new(FIXTURES), &[])
        .expect("run parquet writing oracle");
    assert_eq!(stderr(&ran), "", "unexpected stderr: {}", stderr(&ran));
    assert!(ran.status.success(), "program exited with {:?}", ran.status);

    let results: Vec<(String, Result<(), String>)> = SCENARIOS
        .iter()
        .map(|&name| (name.to_owned(), verify_scenario(&scratch, name, &expected)))
        .collect();
    assert_oracle_results("parquet::writing", KNOWN, &results);
}
