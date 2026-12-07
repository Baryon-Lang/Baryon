//! Differential oracle tests for `FITS` `Header` parsing (`getheader`, `[]`, `get`, `in`,
//! case-insensitive lookup, `D`-exponents, quoted strings, valueless cards, `CONTINUE`, and
//! `KeyError` paths) against `astropy.io.fits`.

use super::{
    BARYON_HEX_HELPERS, check_eq, check_err, load_manifest, parse_cases, run_baryon, to_hex_utf8,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;

/// Known mismatches in `fits_headers_match_astropy`.
const KNOWN_HEADERS: &[KnownMismatch] = &[KnownMismatch {
    case: "err.continue",
    roadmap: "1.9.700",
    summary: "CONTINUE long-string header cards silently return the truncated first card ending in '&' instead of raising an error naming CONTINUE",
}];

/// Baryon program probing `Header` value parsing, membership, defaults, and `KeyError` paths.
const HEADERS_BODY: &str = r#"
def main() -> Raises[None, OSError | KeyError]:
    hdr = fits.getheader("headers.fits")

    for k in ["OBJECT", "EMPTY", "SPACES", "TRAIL", "QUOTE", "SLASH", "LONG1C"]:
        v: str = hdr[k]
        print(f"CASE\tstr.{k}\t{hex_str(v)}")

    for k in ["NCOMBINE", "NEGI", "IMAX", "IMIN"]:
        n: int = hdr[k]
        print(f"CASE\tint.{k}\t{n}")

    case_ins: float = hdr["exptime"]
    exptime: float = hdr["EXPTIME"]
    sciflt: float = hdr["SCIFLT"]
    decval: float = hdr["DECVAL"]
    nz: float = hdr["NEGZERO"]
    int_as_flt: float = hdr["NEGI"]
    print(f"CASE\tflt.exptime_lower\t{hex_bytes(Array([case_ins]).tobytes())}")
    print(f"CASE\tflt.EXPTIME\t{hex_bytes(Array([exptime]).tobytes())}")
    print(f"CASE\tflt.SCIFLT\t{hex_bytes(Array([sciflt]).tobytes())}")
    print(f"CASE\tflt.DECVAL\t{hex_bytes(Array([decval]).tobytes())}")
    print(f"CASE\tflt.NEGZERO\t{hex_bytes(Array([nz]).tobytes())}")
    print(f"CASE\tflt.int_as_flt\t{int_as_flt}")

    b_t: bool = hdr["DONE"]
    b_f: bool = hdr["SKIPPED"]
    print(f"CASE\tbool.DONE\t{b_t}")
    print(f"CASE\tbool.SKIPPED\t{b_f}")

    print(f"CASE\tin.lower_true\t{'object' in hdr}")
    print(f"CASE\tin.missing_false\t{'NOPE' in hdr}")
    print(f"CASE\tin.not_in_true\t{'NOPE' not in hdr}")
    print(f"CASE\tin.comment_true\t{'COMMENT' in hdr}")

    gs: str = hdr.get("OBJECT", "fallback")
    gs_m: str = hdr.get("NOPE", "fallback")
    gi: int = hdr.get("NCOMBINE", 99)
    gi_m: int = hdr.get("NOPE", 99)
    gf: float = hdr.get("EXPTIME", 1.5)
    gf_m: float = hdr.get("NOPE", 1.5)
    gb: bool = hdr.get("DONE", False)
    gb_m: bool = hdr.get("NOPE", True)
    print(f"CASE\tget.str_hit\t{gs}")
    print(f"CASE\tget.str_miss\t{gs_m}")
    print(f"CASE\tget.int_hit\t{gi}")
    print(f"CASE\tget.int_miss\t{gi_m}")
    print(f"CASE\tget.flt_hit\t{gf}")
    print(f"CASE\tget.flt_miss\t{gf_m}")
    print(f"CASE\tget.bool_hit\t{gb}")
    print(f"CASE\tget.bool_miss\t{gb_m}")

    try:
        m: str = hdr["MISSING_KEY"]
        print(f"CASE\terr.missing\tOK\t{m}")
    except KeyError as e:
        print(f"CASE\terr.missing\tERR\tKeyError\t{e.message}")
    for key in ["COMMENT", "HISTORY"]:
        try:
            cv: str = hdr[key]
            print(f"CASE\terr.{key}\tOK\t{cv}")
        except KeyError as e:
            print(f"CASE\terr.{key}\tERR\tKeyError\t{e.message}")
    try:
        bad_f: float = hdr["OBJECT"]
        print(f"CASE\terr.str_as_flt\tOK\t{bad_f}")
    except KeyError as e:
        print(f"CASE\terr.str_as_flt\tERR\tKeyError\t{e.message}")
    try:
        bad_i: int = hdr["EXPTIME"]
        print(f"CASE\terr.flt_as_int\tOK\t{bad_i}")
    except KeyError as e:
        print(f"CASE\terr.flt_as_int\tERR\tKeyError\t{e.message}")
    try:
        bad_b: bool = hdr["OBJECT"]
        print(f"CASE\terr.str_as_bool\tOK\t{bad_b}")
    except KeyError as e:
        print(f"CASE\terr.str_as_bool\tERR\tKeyError\t{e.message}")

    try:
        ch = fits.getheader("continue_card.fits")
        lc: str = ch["LONGCONT"]
        print(f"CASE\terr.continue\tOK\t{hex_str(lc)}")
    except OSError as e:
        print(f"CASE\terr.continue\tERR\tOSError\t{e.strerror}")
    except KeyError as e:
        print(f"CASE\terr.continue\tERR\tKeyError\t{e.message}")
"#;

/// Verifies `str`, `int`, and `float` card expectations loaded from `headers.json`.
fn check_parsed_header_values(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &std::collections::BTreeMap<String, String>,
    manifest: &Value,
) {
    for key in [
        "OBJECT", "EMPTY", "SPACES", "TRAIL", "QUOTE", "SLASH", "LONG1C",
    ] {
        let Some(text) = manifest[key].as_str() else {
            results.push((
                format!("str.{key}"),
                Err(format!("missing `{key}` in manifest")),
            ));
            continue;
        };
        check_eq(results, map, &format!("str.{key}"), &to_hex_utf8(text));
    }
    for key in ["NCOMBINE", "NEGI", "IMAX", "IMIN"] {
        let Some(num) = manifest[key].as_i64() else {
            results.push((
                format!("int.{key}"),
                Err(format!("missing `{key}` in manifest")),
            ));
            continue;
        };
        check_eq(results, map, &format!("int.{key}"), &num.to_string());
    }
    for (case, key) in [
        ("flt.exptime_lower", "EXPTIME"),
        ("flt.EXPTIME", "EXPTIME"),
        ("flt.SCIFLT", "SCIFLT"),
        ("flt.DECVAL", "DECVAL"),
    ] {
        let Some(val) = manifest[key].as_f64() else {
            results.push((case.to_owned(), Err(format!("missing `{key}` in manifest"))));
            continue;
        };
        let expected_hex: String =
            val.to_le_bytes()
                .iter()
                .fold(String::with_capacity(16), |mut acc, &byte| {
                    use std::fmt::Write;
                    let _ = write!(acc, "{byte:02x}");
                    acc
                });
        check_eq(results, map, case, &expected_hex);
    }
    check_eq(results, map, "flt.NEGZERO", "0000000000000080");
    check_eq(results, map, "flt.int_as_flt", "-42.0");
    check_eq(results, map, "bool.DONE", "True");
    check_eq(results, map, "bool.SKIPPED", "False");
}

/// Tests `fits.getheader` card parsing, defaults, membership, `CONTINUE` handling, and
/// `KeyError` diagnostics against `astropy.io.fits`.
#[test]
fn fits_headers_match_astropy() {
    let manifest = load_manifest("headers.json").expect("read headers.json");
    let program = format!("import fits\n\n{BARYON_HEX_HELPERS}\n{HEADERS_BODY}");
    let (stdout, _scratch) = run_baryon(
        "fits_headers",
        &program,
        &["headers.fits", "continue_card.fits"],
    )
    .expect("run fits_headers");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    check_parsed_header_values(&mut results, &map, &manifest);

    for (case, expected) in [
        ("in.lower_true", "True"),
        ("in.missing_false", "False"),
        ("in.not_in_true", "True"),
        ("in.comment_true", "True"),
        ("get.str_hit", "M31"),
        ("get.str_miss", "fallback"),
        ("get.int_hit", "3"),
        ("get.int_miss", "99"),
        ("get.flt_hit", "30.5"),
        ("get.flt_miss", "1.5"),
        ("get.bool_hit", "True"),
        ("get.bool_miss", "True"),
    ] {
        check_eq(&mut results, &map, case, expected);
    }

    for err_case in [
        "err.missing",
        "err.COMMENT",
        "err.HISTORY",
        "err.str_as_flt",
        "err.flt_as_int",
        "err.str_as_bool",
    ] {
        check_err(&mut results, &map, err_case, "KeyError");
    }
    // `CONTINUE` cards are documented under "Not built yet" (error or explicit message).
    check_err(&mut results, &map, "err.continue", "OSError");

    assert_oracle_results("fits::headers", KNOWN_HEADERS, &results);
}
