//! Differential oracle tests for `fits.writeto` byte-for-byte fidelity across all 10 dtypes,
//! 3D shapes, `Header` edits and additions, `overwrite=` handling, and read-back verification
//! against `astropy.io.fits`.

use super::{
    BARYON_HEX_HELPERS, check_eq, check_err, check_image_map, fnv1a64, load_manifest, parse_cases,
    push_try_read_images, run_baryon, sha256_hex,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Known mismatches in `fits_writing_matches_astropy`.
const KNOWN_WRITING: &[KnownMismatch] = &[];

/// Baryon helpers writing all 10 dtypes, a 3D array, and a mutated header matching `generate.py`.
const WRITING_BODY: &str = r#"
def write_all_dtypes() -> Raises[None, OSError]:
    fits.writeto("write_u8.fits", Array([[u8(0), u8(1), u8(127)], [u8(128), u8(200), u8(255)]]))
    fits.writeto("write_i8.fits", Array([[i8(-128), i8(-1), i8(0)], [i8(1), i8(42), i8(127)]]))
    fits.writeto("write_i16.fits", Array([[i16(-32768), i16(-257), i16(0)], [i16(1), i16(257), i16(32767)]]))
    fits.writeto("write_u16.fits", Array([[u16(0), u16(1), u16(32767)], [u16(32768), u16(50000), u16(65535)]]))
    fits.writeto("write_i32.fits", Array([[i32(-2147483648), i32(-65537), i32(0)], [i32(1), i32(65537), i32(2147483647)]]))
    fits.writeto("write_u32.fits", Array([[u32(0), u32(1), u32(2147483647)], [u32(2147483648), u32(3000000000), u32(4294967295)]]))
    i64_min = i64(-9223372036854775807) - 1
    fits.writeto("write_i64.fits", Array([[i64_min, i64(-4294967297), i64(0)], [i64(1), i64(4294967297), i64(9223372036854775807)]]))
    u64_mid = u64(9223372036854775807) + u64(1)
    u64_big = u64(1200000000) * u64(10000000000)
    u64_max = u64(9223372036854775807) * u64(2) + u64(1)
    fits.writeto("write_u64.fits", Array([[u64(0), u64(1), u64(9223372036854775807)], [u64_mid, u64_big, u64_max]]))
    fits.writeto("write_f32.fits", Array([[f32(0.0), f32(-0.0), f32(-3.5)], [f32(1.25e-5), f32(math.inf), f32(-math.inf)]]))
    fits.writeto("write_f64.fits", Array([[0.0, -0.0, 1.2345678901234567], [-1e-200, math.inf, -math.inf]]))

    arr3d = Array.zeros((2, 3, 4), dtype=f32)
    for i in range(2):
        for j in range(3):
            for k in range(4):
                arr3d[i, j, k] = f32(i * 12 + j * 4 + k - 3) * f32(0.25)
    fits.writeto("write_3d.fits", arr3d)


def write_edited_case() -> Raises[None, OSError | KeyError]:
    img: Array[u16, 2] = Array.zeros((3, 4), dtype=u16)
    for r in range(3):
        for c in range(4):
            img[r, c] = u16((r * 4 + c) * 1000)
"#;

/// Builds the full Baryon `fits.writeto` + readback + `overwrite=` oracle program.
fn build_writing_program() -> String {
    let mut out = format!(
        "import fits\nimport math\n\n{BARYON_HEX_HELPERS}\n{WRITING_BODY}\n\
         \x20   hdr = fits.getheader(\"edit_base.fits\")\n\
         \x20   hdr[\"exptime\"] = 31.5\n\
         \x20   hdr[\"NCOMBINE\"] = (5, \"recombined\")\n\
         \x20   hdr[\"FILTER\"] = (\"V\", \"band\")\n\
         \x20   hdr[\"EMPTY\"] = \"\"\n\
         \x20   hdr[\"QUOTE\"] = \"O'Brien\"\n\
         \x20   hdr[\"NEWINT\"] = -99\n\
         \x20   hdr[\"FLAG\"] = False\n\
         \x20   fits.writeto(\"edited.fits\", img, hdr)\n\n\n\
         def main() -> Raises[None, OSError | KeyError]:\n\
         \x20   write_all_dtypes()\n\
         \x20   write_edited_case()\n\
         \x20   try:\n\
         \x20       fits.writeto(\"edited.fits\", Array([[1, 2], [3, 4]]))\n\
         \x20       print(\"CASE\\terr.overwrite_false\\tOK\")\n\
         \x20   except OSError as e:\n\
         \x20       print(f\"CASE\\terr.overwrite_false\\tERR\\t{{e.kind}}\\t{{e.strerror}}\")\n\
         \x20   fits.writeto(\"write_u8.fits\", Array([[u8(0), u8(1), u8(127)], [u8(128), u8(200), u8(255)]]), overwrite=True)\n\
         \x20   eh = fits.getheader(\"edited.fits\")\n\
         \x20   et: float = eh[\"EXPTIME\"]\n\
         \x20   nc: int = eh[\"NCOMBINE\"]\n\
         \x20   fl: str = eh[\"FILTER\"]\n\
         \x20   em: str = eh[\"EMPTY\"]\n\
         \x20   qt: str = eh[\"QUOTE\"]\n\
         \x20   ni: int = eh[\"NEWINT\"]\n\
         \x20   fg: bool = eh[\"FLAG\"]\n\
         \x20   print(f\"CASE\\tedit.EXPTIME\\t{{et}}\")\n\
         \x20   print(f\"CASE\\tedit.NCOMBINE\\t{{nc}}\")\n\
         \x20   print(f\"CASE\\tedit.FILTER\\t{{fl}}\")\n\
         \x20   print(f\"CASE\\tedit.EMPTY\\t{{em}}\")\n\
         \x20   print(f\"CASE\\tedit.QUOTE\\t{{qt}}\")\n\
         \x20   print(f\"CASE\\tedit.NEWINT\\t{{ni}}\")\n\
         \x20   print(f\"CASE\\tedit.FLAG\\t{{fg}}\")\n"
    );
    push_try_read_images(
        &mut out,
        "rb",
        &[
            ("readback.u8", "write_u8.fits", 0, "u8", 2),
            ("readback.i8", "write_i8.fits", 0, "i8", 2),
            ("readback.i16", "write_i16.fits", 0, "i16", 2),
            ("readback.u16", "write_u16.fits", 0, "u16", 2),
            ("readback.i32", "write_i32.fits", 0, "i32", 2),
            ("readback.u32", "write_u32.fits", 0, "u32", 2),
            ("readback.i64", "write_i64.fits", 0, "i64", 2),
            ("readback.u64", "write_u64.fits", 0, "u64", 2),
            ("readback.f32", "write_f32.fits", 0, "f32", 2),
            ("readback.f64", "write_f64.fits", 0, "f64", 2),
            ("readback.shape_3d", "write_3d.fits", 0, "f32", 3),
            ("readback.edited", "edited.fits", 0, "u16", 2),
        ],
    );
    out
}

/// Checks a written `.fits` file at `path` against `size`, `fnv1a64`, and `sha256` from `expected`.
fn check_file_digest(
    results: &mut Vec<(String, Result<(), String>)>,
    case: &str,
    path: &Path,
    expected: &Value,
) {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            results.push((case.to_owned(), Err(format!("missing output file: {err}"))));
            return;
        }
    };
    let (Some(exp_size), Some(exp_fnv), Some(exp_sha)) = (
        expected["size"].as_u64(),
        expected["fnv1a64"].as_str(),
        expected["sha256"].as_str(),
    ) else {
        results.push((case.to_owned(), Err("malformed digest manifest".to_owned())));
        return;
    };
    let act_size = bytes.len() as u64;
    let act_fnv = fnv1a64(&bytes);
    let act_sha = sha256_hex(&bytes);
    let outcome = if (act_size, act_fnv.as_str(), act_sha.as_str()) == (exp_size, exp_fnv, exp_sha)
    {
        Ok(())
    } else {
        Err(format!(
            "byte mismatch: expected ({exp_size}, {exp_fnv}, {exp_sha}), \
             got ({act_size}, {act_fnv}, {act_sha})"
        ))
    };
    results.push((case.to_owned(), outcome));
}

/// Verifies written digests, readback pixels, and mutated header values against `writing.json`.
fn check_written_outputs(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    scratch: &Path,
    oracle: &Value,
) {
    let files: &[(&str, &str, &str)] = &[
        ("dtype.u8", "write_u8.fits", "readback.u8"),
        ("dtype.i8", "write_i8.fits", "readback.i8"),
        ("dtype.i16", "write_i16.fits", "readback.i16"),
        ("dtype.u16", "write_u16.fits", "readback.u16"),
        ("dtype.i32", "write_i32.fits", "readback.i32"),
        ("dtype.u32", "write_u32.fits", "readback.u32"),
        ("dtype.i64", "write_i64.fits", "readback.i64"),
        ("dtype.u64", "write_u64.fits", "readback.u64"),
        ("dtype.f32", "write_f32.fits", "readback.f32"),
        ("dtype.f64", "write_f64.fits", "readback.f64"),
        ("shape_3d", "write_3d.fits", "readback.shape_3d"),
        ("edited_header", "edited.fits", "readback.edited"),
    ];
    let mut readback_manifest = serde_json::Map::new();
    let mut readback_keys = Vec::new();
    for &(key, file_name, rb_case) in files {
        check_file_digest(
            results,
            &format!("{key}.bytes"),
            &scratch.join(file_name),
            &oracle[key]["file"],
        );
        readback_manifest.insert(rb_case.to_owned(), oracle[key]["readback"].clone());
        readback_keys.push(rb_case);
    }
    check_image_map(
        results,
        map,
        &Value::Object(readback_manifest),
        &readback_keys,
    );
    check_err(results, map, "err.overwrite_false", "ErrorKind.FILE_EXISTS");
    for (case, expected) in [
        ("edit.EXPTIME", "31.5"),
        ("edit.NCOMBINE", "5"),
        ("edit.FILTER", "V"),
        ("edit.EMPTY", ""),
        ("edit.QUOTE", "O'Brien"),
        ("edit.NEWINT", "-99"),
        ("edit.FLAG", "False"),
    ] {
        check_eq(results, map, case, expected);
    }
}

/// Tests `fits.writeto` byte-for-byte identity across all 10 dtypes, 3D arrays, and `Header`
/// mutations against `astropy.io.fits`.
#[test]
fn fits_writing_matches_astropy() {
    let oracle = load_manifest("writing.json").expect("read writing.json");
    let program = build_writing_program();
    let (stdout, scratch) =
        run_baryon("fits_writing", &program, &["edit_base.fits"]).expect("run fits_writing");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    check_written_outputs(&mut results, &map, &scratch, &oracle);
    assert_oracle_results("fits::writing", KNOWN_WRITING, &results);
}
