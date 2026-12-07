//! Differential tests for end-to-end `h5by` file writing against `h5py` (`3.16.0` / `HDF5 2.0.0`).
//!
//! Uncompressed files are compared byte for byte (`size`, `FNV-1a`, and `SHA-256`) against files
//! written by `h5py` with the identical sequence of calls. Compressed (`gzip`) files use Baryon's
//! native `zlib`, so their round-trip contents and structure are checked against `h5py`'s expected
//! metadata and bytes.

use super::{
    BARYON_HEX_HELPERS, check_eq, fnv1a64, load_manifest, parse_cases, run_baryon, sha256_hex,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fs;
use std::path::Path;

/// Known mismatches in `uncompressed_writing_matches_h5py_byte_for_byte`.
const KNOWN_WRITING_BYTES: &[KnownMismatch] = &[KnownMismatch {
    case: "filters.read_ff2",
    roadmap: "1.9.601",
    summary: "Baryon writes ff2_fletch byte-for-byte identically to h5py (checksum 0xFFFFFFFF), then Baryon's reader rejects its own chunk due to mod-65535 Fletcher-32 bug",
}];

/// Known mismatches in `gzip_and_zero_writing_match_h5py`.
const KNOWN_WRITING_GZIP: &[KnownMismatch] = &[];

/// Baryon test body for [`uncompressed_writing_matches_h5py_byte_for_byte`].
const UNCOMPRESSED_BODY: &str = r#"
def write_all_dtypes() -> Raises[None, OSError | ValueError | KeyError | IndexError]:
    with h5by.File("all_dtypes_attrs.h5", "w") as f:
        f.attrs["title"] = "all dtypes"
        f.attrs["empty_s"] = ""
        f.attrs["unicode_s"] = "αβγ 🚀"
        f.attrs["tab_nl"] = "a\tb\nc"
        f.attrs["count"] = 42
        f.attrs["scale"] = -0.5
        f.attrs["weights"] = Array([1.5, -2.5, 0.0])
        f.attrs["overwrite"] = "first"
        f.attrs["overwrite"] = "second"
        f.attrs["retype"] = "text"
        f.attrs["retype"] = 99

        f.create_group("nested/sub")
        f.create_dataset("dtypes/i8", data=Array([i8(-128), i8(0), i8(127)]))
        f.create_dataset("dtypes/i16", data=Array([i16(-32768), i16(0), i16(32767)]))
        f.create_dataset("dtypes/i32", data=Array([i32(-2147483648), i32(0), i32(2147483647)]))
        i64_min = -9223372036854775807 - 1
        f.create_dataset("dtypes/i64", data=Array([i64_min, 0, 9223372036854775807]))
        f.create_dataset("dtypes/u8", data=Array([u8(0), u8(128), u8(255)]))
        f.create_dataset("dtypes/u16", data=Array([u16(0), u16(32768), u16(65535)]))
        f.create_dataset("dtypes/u32", data=Array([u32(0), u32(2147483648), u32(4294967295)]))
        u64_mid = u64(9223372036854775807) + u64(1)
        u64_max = u64(9223372036854775807) * u64(2) + u64(1)
        f.create_dataset("dtypes/u64", data=Array([u64(0), u64_mid, u64_max]))
        f.create_dataset(
            "dtypes/f32",
            data=Array([f32(0.0), f32(-0.0), f32(math.inf), f32(-math.inf), f32(1.5)]),
        )
        f.create_dataset(
            "dtypes/f64",
            data=Array([0.0, -0.0, math.inf, -math.inf, -2.25]),
        )

        d2 = Array.zeros((2, 3), dtype=i32)
        for i in range(6):
            d2[i // 3, i % 3] = i32(i)
        f["nested/sub"].create_dataset("d2", data=d2)
        d3 = Array.zeros((2, 3, 4), dtype=f32)
        for i in range(2):
            for j in range(3):
                for k in range(4):
                    d3[i, j, k] = f32(i * 12 + j * 4 + k) * f32(0.5)
        f["nested/sub"].create_dataset("d3", data=d3)
        d4 = Array.zeros((2, 2, 3, 2), dtype=i16)
        for a in range(2):
            for b in range(2):
                for c in range(3):
                    for d in range(2):
                        d4[a, b, c, d] = i16(a * 12 + b * 6 + c * 2 + d)
        f["nested"].create_dataset("d4", data=d4)
        f["nested"].attrs["grp_attr"] = Array([i32(10), i32(20), i32(30)])
        f["nested/d4"].attrs["dset_attr"] = "4d"
        f["nested/d4"].attrs["dset_attr"] = "4d_v2"

        ov: str = f.attrs["overwrite"]
        rt: int = f.attrs["retype"]
        da: str = f["nested/d4"].attrs["dset_attr"]
        print(f"CASE\tall_dtypes.live_attrs\t{ov}|{rt}|{da}")


def write_uncompressed_filters() -> Raises[None, OSError | ValueError | KeyError | IndexError]:
    with h5by.File("uncompressed_filters.h5", "w") as g:
        grid = Array.zeros((6, 5), dtype=f64)
        for i in range(6):
            for j in range(5):
                grid[i, j] = float(i * 5 + j) * 0.5
        d3 = Array.zeros((2, 3, 4), dtype=i32)
        for i in range(2):
            for j in range(3):
                for k in range(4):
                    d3[i, j, k] = i32(i * 12 + j * 4 + k)
        d4 = Array.zeros((2, 2, 3, 2), dtype=f32)
        for a in range(2):
            for b in range(2):
                for c in range(3):
                    for d in range(2):
                        d4[a, b, c, d] = f32(a * 12 + b * 6 + c * 2 + d)
        odd = Array.zeros((11,), dtype=u8)
        for i in range(11):
            odd[i] = u8(i * 3)
        ff2 = Array([u8(255), u8(255)])
        g.create_dataset("c_explicit", data=grid, chunks=(4, 2))
        g.create_dataset("c_true", data=grid, chunks=True)
        g.create_dataset("c_3d", data=d3, chunks=(1, 2, 3))
        g.create_dataset("c_4d", data=d4, chunks=(1, 2, 2, 1))
        g.create_dataset("shuf_only", data=grid, chunks=(4, 2), shuffle=True)
        g.create_dataset("fletch_only", data=grid, chunks=(4, 2), fletcher32=True)
        g.create_dataset("shuf_fletch", data=grid, chunks=(4, 2), shuffle=True, fletcher32=True)
        g.create_dataset("odd_u8_sf", data=odd, chunks=(7,), shuffle=True, fletcher32=True)
        g.create_dataset("ff2_fletch", data=ff2, chunks=(2,), fletcher32=True)
        g.create_dataset("auto_sf", data=grid, shuffle=True, fletcher32=True)


def main() -> Raises[None, OSError | ValueError | KeyError | IndexError]:
    write_all_dtypes()
    write_uncompressed_filters()
    with h5by.File("uncompressed_filters.h5", "r") as back:
        b_odd: Array[u8, 1] = back["odd_u8_sf"][...]
        print(f"CASE\tfilters.read_odd\t{hex_bytes(b_odd.tobytes())}")
        try:
            b_ff2: Array[u8, 1] = back["ff2_fletch"][...]
            print(f"CASE\tfilters.read_ff2\t{hex_bytes(b_ff2.tobytes())}")
        except OSError as e:
            print(f"CASE\tfilters.read_ff2\tERR\tOSError\t{e.strerror}")

    with h5by.File("zero_contig.h5", "w") as z:
        z.create_dataset("z1", data=Array.zeros((0,), dtype=f64))
        z.create_dataset("z3", data=Array.zeros((2, 0, 3), dtype=i32))
"#;

/// Checks a written `.h5` file at `path` against `size`, `fnv1a64`, and `sha256` from `expected`.
fn check_file_digest(
    results: &mut Vec<(String, Result<(), String>)>,
    case: &str,
    path: &Path,
    expected: &serde_json::Value,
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

/// Tests end-to-end `h5by.File(..., "w")` for all 10 dtypes, 1D–4D arrays, nested groups,
/// attributes (including overwrites), explicit/guessed chunks, `shuffle`, `fletcher32`, odd-byte
/// `Fletcher-32`, `0xFFFF` `Fletcher-32`, and zero-sized contiguous datasets against `h5py` byte
/// for byte.
#[test]
fn uncompressed_writing_matches_h5py_byte_for_byte() {
    let oracle = load_manifest("writing.json").expect("read writing.json");
    let program = format!("import h5by\nimport math\n\n{BARYON_HEX_HELPERS}\n{UNCOMPRESSED_BODY}");
    let (stdout, scratch) =
        run_baryon("hdf5_writing_bytes", &program, &[]).expect("run hdf5_writing_bytes");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    for (case, file_name, manifest_key) in [
        (
            "bytes.all_dtypes_attrs",
            "all_dtypes_attrs.h5",
            "all_dtypes_attrs",
        ),
        (
            "bytes.uncompressed_filters",
            "uncompressed_filters.h5",
            "uncompressed_filters",
        ),
        ("bytes.zero_contig", "zero_contig.h5", "zero_contig"),
    ] {
        check_file_digest(
            &mut results,
            case,
            &scratch.join(file_name),
            &oracle[manifest_key],
        );
    }
    check_eq(
        &mut results,
        &map,
        "all_dtypes.live_attrs",
        "second|99|4d_v2",
    );
    check_eq(
        &mut results,
        &map,
        "filters.read_odd",
        "000306090c0f1215181b1e",
    );
    check_eq(&mut results, &map, "filters.read_ff2", "ffff");

    assert_oracle_results("hdf5::writing_bytes", KNOWN_WRITING_BYTES, &results);
}

/// Tests `compression="gzip"` pipelines (levels 0, 4, 9, `shuffle`, `fletcher32`, odd-byte
/// `Fletcher-32`) via round-trip read-back against `h5py` metadata/data, plus `chunks=True` on
/// zero-sized arrays.
#[test]
fn gzip_and_zero_writing_match_h5py() {
    let oracle = load_manifest("writing.json").expect("read writing.json");
    let gz = &oracle["gzip_pipelines"];

    let program = format!(
        r#"import h5by

{BARYON_HEX_HELPERS}

def main() -> Raises[None, OSError | ValueError | KeyError | IndexError]:
    grid = Array.zeros((7, 5), dtype=f64)
    for i in range(7):
        for j in range(5):
            grid[i, j] = float(i * 5 + j) * 0.5
    vec = Array.zeros((100,), dtype=i32)
    for i in range(100):
        vec[i] = i32(i - 40)
    odd = Array.zeros((11,), dtype=u8)
    for i in range(11):
        odd[i] = u8(i * 7)

    with h5by.File("gzip_pipelines.h5", "w") as f:
        f.attrs["kind"] = "gzip"
        f.create_dataset("g0", data=grid, chunks=(4, 2), compression="gzip", compression_opts=0)
        f.create_dataset("g4_shuf", data=grid, chunks=(4, 2), compression="gzip", compression_opts=4, shuffle=True)
        f.create_dataset("g9_all", data=vec, chunks=True, compression="gzip", compression_opts=9, shuffle=True, fletcher32=True)
        f.create_dataset("g_odd_all", data=odd, chunks=(7,), compression="gzip", shuffle=True, fletcher32=True)
        f["g0"].attrs["units"] = "m/s"

    with h5by.File("gzip_pipelines.h5", "r") as back:
        k: str = back.attrs["kind"]
        u: str = back["g0"].attrs["units"]
        print(f"CASE\tgzip.attrs\t{{k}}|{{u}}")
        r0: Array[f64, 2] = back["g0"][...]
        print(f"CASE\tgzip.g0\t{{back['g0'].dtype}}\t{{back['g0'].shape}}\t{{hex_bytes(r0.tobytes())}}")
        r1: Array[f64, 2] = back["g4_shuf"][...]
        print(f"CASE\tgzip.g4_shuf\t{{back['g4_shuf'].dtype}}\t{{back['g4_shuf'].shape}}\t{{hex_bytes(r1.tobytes())}}")
        r2: Array[i32, 1] = back["g9_all"][...]
        print(f"CASE\tgzip.g9_all\t{{back['g9_all'].dtype}}\t{{back['g9_all'].shape}}\t{{hex_bytes(r2.tobytes())}}")
        r3: Array[u8, 1] = back["g_odd_all"][...]
        print(f"CASE\tgzip.g_odd_all\t{{back['g_odd_all'].dtype}}\t{{back['g_odd_all'].shape}}\t{{hex_bytes(r3.tobytes())}}")

    try:
        with h5by.File("zero_chunk_true.h5", "w") as zc:
            zc.create_dataset("z1_ct", data=Array.zeros((0,), dtype=f64), chunks=True)
        print("CASE\tzero_chunk_true.write\tOK")
    except ValueError as e:
        print(f"CASE\tzero_chunk_true.write\tERR\tValueError\t{{e.message}}")
"#
    );

    let (stdout, scratch) =
        run_baryon("hdf5_writing_gzip", &program, &[]).expect("run hdf5_writing_gzip");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    check_eq(&mut results, &map, "gzip.attrs", "gzip|m/s");
    for name in ["g0", "g4_shuf", "g9_all", "g_odd_all"] {
        let info = &gz["datasets"][name];
        let dtype = info["dtype"].as_str().expect("dtype");
        let shape_vec: Vec<String> = info["shape"]
            .as_array()
            .expect("shape")
            .iter()
            .map(|n| n.as_u64().expect("dim").to_string())
            .collect();
        let expected = format!(
            "{dtype}\t[{}]\t{}",
            shape_vec.join(", "),
            info["hex"].as_str().expect("hex")
        );
        check_eq(&mut results, &map, &format!("gzip.{name}"), &expected);
    }

    let zc_outcome = match map.get("zero_chunk_true.write") {
        Some(val) if val == "OK" => {
            let mut tmp = Vec::new();
            check_file_digest(
                &mut tmp,
                "zero_chunk_true",
                &scratch.join("zero_chunk_true.h5"),
                &oracle["zero_chunk_true"],
            );
            tmp.into_iter().next().expect("digest outcome").1
        }
        Some(val) => Err(format!("expected `OK`, got `{val}`")),
        None => Err("missing output line for `zero_chunk_true`".to_owned()),
    };
    results.push(("zero_chunk_true".to_owned(), zc_outcome));

    assert_oracle_results("hdf5::writing_gzip", KNOWN_WRITING_GZIP, &results);
}
