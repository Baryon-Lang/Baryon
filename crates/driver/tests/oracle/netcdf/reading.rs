//! Differential oracle tests for reading `NetCDF` classic (`NETCDF3_CLASSIC`,
//! `NETCDF3_64BIT_OFFSET`), `NETCDF4`, and `NETCDF4_CLASSIC` files against Python `netCDF4`.

use super::{
    BARYON_HEX_HELPERS, check_eq, check_err, check_var_map, load_manifest, parse_cases,
    push_try_read_vars, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fmt::Write;

/// Known mismatches in `formats_and_dtypes_match_netcdf4`.
const KNOWN_READING: &[KnownMismatch] = &[];

/// Known mismatches in `netcdf4_filters_and_errors_match_netcdf4`.
const KNOWN_NC4_AND_ERRORS: &[KnownMismatch] = &[KnownMismatch {
    case: "err.nc4_group",
    roadmap: "1.9.650",
    summary: "NetCDF-4 files with subgroups open silently instead of raising OSError naming groups",
}];

/// Builds a Baryon test program that dumps variables, dimensions, and scaling from classic,
/// 64-bit offset, and `NETCDF4_CLASSIC` fixtures.
fn build_reading_program() -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "from netCDF4 import Dataset\n\
         import math\n\n\
         {BARYON_HEX_HELPERS}"
    );

    let classic_specs: &[(&str, &str, &str, u8)] = &[
        ("v_i1", "v_i1", "i8", 1),
        ("v_i2", "v_i2", "i16", 1),
        ("v_i4", "v_i4", "i32", 1),
        ("v_f4", "v_f4", "f32", 1),
        ("v_f8", "v_f8", "f64", 1),
        ("v_special_f4", "v_special_f4", "f32", 1),
        ("v_special_f8", "v_special_f8", "f64", 1),
        ("grid_i2", "grid_i2", "i16", 2),
        ("cube_f4", "cube_f4", "f32", 3),
        ("grid_4d", "grid_4d", "i32", 4),
        ("rec_i1", "rec_i1", "i8", 2),
        ("rec_i2", "rec_i2", "i16", 2),
        ("rec_f8", "rec_f8", "f64", 1),
        ("fill_raw", "fill_raw", "i16", 1),
        ("scaled_both", "scaled_both", "f64", 1),
        ("scaled_gain_only", "scaled_gain_only", "f64", 1),
        ("scaled_offset_only", "scaled_offset_only", "f64", 1),
        ("scaled_f32_i2", "scaled_f32_i2", "f32", 1),
        ("scaled_f32_i2_as_f64", "scaled_f32_i2", "f64", 1),
        ("scaled_f32_f4", "scaled_f32_f4", "f32", 1),
        ("scaled_f32_f4_as_f64", "scaled_f32_f4", "f64", 1),
        ("v_i1_as_i64", "v_i1", "i64", 1),
        ("v_i2_as_i64", "v_i2", "i64", 1),
        ("v_i4_as_i64", "v_i4", "i64", 1),
        ("v_i2_as_f64", "v_i2", "f64", 1),
        ("v_f4_as_f64", "v_f4", "f64", 1),
    ];

    for (fn_name, tag) in [
        ("dump_classic", "classic"),
        ("dump_cdf2", "cdf2"),
        ("dump_nc4_classic", "nc4_classic"),
    ] {
        let _ = writeln!(
            out,
            "\ndef {fn_name}(path: str) -> Raises[None, OSError | KeyError]:\n\
             \x20   with Dataset(path) as ds:\n\
             \x20       for dname in [\"t\", \"x\", \"y\", \"z\", \"one\"]:\n\
             \x20           d = ds.dimensions[dname]\n\
             \x20           print(f\"CASE\\t{tag}.dim.{{dname}}\\t{{d.size}}|{{d.isunlimited()}}\")"
        );
        push_try_read_vars(&mut out, "ds", tag, classic_specs);
    }

    let _ = writeln!(
        out,
        "\ndef main() -> Raises[None, OSError | KeyError]:\n\
         \x20   dump_classic(\"classic.nc\")\n\
         \x20   dump_cdf2(\"cdf2.nc\")\n\
         \x20   dump_nc4_classic(\"nc4_classic.nc\")"
    );
    out
}

/// Checks all dimension entries and classic/widened/scaled variable reads for `file_key`
/// against `reading.json`.
fn check_file_entries(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &std::collections::BTreeMap<String, String>,
    manifest: &serde_json::Value,
    file_key: &str,
) {
    let entry = &manifest[file_key];
    for dname in ["t", "x", "y", "z", "one"] {
        let size = entry["dimensions"][dname]["size"].as_u64().unwrap_or(0);
        let unlim = entry["dimensions"][dname]["unlimited"]
            .as_bool()
            .unwrap_or(false);
        let py_bool = if unlim { "True" } else { "False" };
        check_eq(
            results,
            map,
            &format!("{file_key}.dim.{dname}"),
            &format!("{size}|{py_bool}"),
        );
    }

    let specs: &[(&str, &str)] = &[
        ("v_i1", "v_i1"),
        ("v_i2", "v_i2"),
        ("v_i4", "v_i4"),
        ("v_f4", "v_f4"),
        ("v_f8", "v_f8"),
        ("v_special_f4", "v_special_f4"),
        ("v_special_f8", "v_special_f8"),
        ("grid_i2", "grid_i2"),
        ("cube_f4", "cube_f4"),
        ("grid_4d", "grid_4d"),
        ("rec_i1", "rec_i1"),
        ("rec_i2", "rec_i2"),
        ("rec_f8", "rec_f8"),
        ("fill_raw", "fill_raw"),
        ("scaled_both", "scaled_both"),
        ("scaled_gain_only", "scaled_gain_only"),
        ("scaled_offset_only", "scaled_offset_only"),
        ("scaled_f32_i2", "scaled_f32_i2"),
        ("scaled_f32_i2_as_f64", "scaled_f32_i2_as_f64"),
        ("scaled_f32_f4", "scaled_f32_f4"),
        ("scaled_f32_f4_as_f64", "scaled_f32_f4_as_f64"),
        ("v_i1_as_i64", "v_i1_as_i64"),
        ("v_i2_as_i64", "v_i2_as_i64"),
        ("v_i4_as_i64", "v_i4_as_i64"),
        ("v_i2_as_f64", "v_i2_as_f64"),
        ("v_f4_as_f64", "v_f4_as_f64"),
    ];
    check_var_map(results, map, file_key, &entry["variables"], specs);
}

/// Tests `NETCDF3_CLASSIC`, `NETCDF3_64BIT_OFFSET`, and `NETCDF4_CLASSIC` across all classic
/// dtypes, 1D–4D shapes, unlimited record padding/gaps, `_FillValue`, `f32`/`f64`
/// `scale_factor`/`add_offset`, special floats, and widening conversions against Python `netCDF4`.
#[test]
fn formats_and_dtypes_match_netcdf4() {
    let manifest = load_manifest("reading.json").expect("read reading.json");
    let program = build_reading_program();
    let (stdout, _scratch) = run_baryon(
        "netcdf_reading",
        &program,
        &["classic.nc", "cdf2.nc", "nc4_classic.nc"],
    )
    .expect("run netcdf_reading");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    for key in ["classic", "cdf2", "nc4_classic"] {
        check_file_entries(&mut results, &map, &manifest, key);
    }
    assert_oracle_results("netcdf::reading", KNOWN_READING, &results);
}

/// Tests NetCDF-4 compression (`zlib`, `shuffle`, non-divisible edge chunks), zero-record
/// unlimited variables, documented unsupported feature diagnostics, and error paths against Python
/// `netCDF4`.
/// Builds the Baryon test program for NetCDF-4 filters, zero-record files, and error paths.
fn build_nc4_errors_program() -> String {
    let mut program = format!(
        "from netCDF4 import Dataset\n\n{BARYON_HEX_HELPERS}\n\n\
         def main() -> Raises[None, OSError | KeyError]:\n\
         \x20   with Dataset(\"nc4.nc\") as ds:\n"
    );
    let nc4_specs: &[(&str, &str, &str, u8)] = &[
        ("v_zlib", "v_zlib", "f64", 2),
        ("v_zlib_shuf", "v_zlib_shuf", "i32", 2),
        ("v_zlib_edge", "v_zlib_edge", "f64", 2),
        ("v_shuf_only", "v_shuf_only", "i16", 1),
        ("scaled_both", "scaled_both", "f64", 1),
        ("scaled_f32_i2", "scaled_f32_i2", "f32", 1),
        ("rec_i1", "rec_i1", "i8", 2),
        ("rec_i2", "rec_i2", "i16", 2),
        ("rec_f8", "rec_f8", "f64", 1),
    ];
    push_try_read_vars(&mut program, "ds", "nc4", nc4_specs);
    program.push_str(
        "    with Dataset(\"zero_rec.nc\") as zds:\n\
         \x20       dt = zds.dimensions[\"t\"]\n\
         \x20       print(f\"CASE\\tzero_rec.dim_t\\t{dt.size}|{dt.isunlimited()}\")\n\
         \x20       try:\n\
         \x20           zv: Array[i16, 2] = zds.variables[\"zr\"][:]\n\
         \x20           print(f\"CASE\\tzero_rec.zr\\tOK\\t{zds.variables['zr'].dimensions}\\t{zv.shape}\\t{hex_bytes(zv.tobytes())}\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\tzero_rec.zr\\tERR\\tOSError\\t{e.strerror}\")\n\
         \x20       except IndexError as e:\n\
         \x20           print(f\"CASE\\tzero_rec.zr\\tERR\\tIndexError\\t{e.message}\")\n\
         \x20   with Dataset(\"classic.nc\") as ds:\n\
         \x20       try:\n\
         \x20           missing = ds.variables[\"no_such_var\"]\n\
         \x20           print(f\"CASE\\terr.missing_var\\tOK\\t{missing.name}\")\n\
         \x20       except KeyError as e:\n\
         \x20           print(f\"CASE\\terr.missing_var\\tERR\\tKeyError\\t{e.message}\")\n\
         \x20       try:\n\
         \x20           missing_dim = ds.dimensions[\"no_such_dim\"]\n\
         \x20           print(f\"CASE\\terr.missing_dim\\tOK\\t{missing_dim.size}\")\n\
         \x20       except KeyError as e:\n\
         \x20           print(f\"CASE\\terr.missing_dim\\tERR\\tKeyError\\t{e.message}\")\n\
         \x20       try:\n\
         \x20           bad_rank: Array[i16, 2] = ds.variables[\"v_i2\"][:]\n\
         \x20           print(f\"CASE\\terr.wrong_rank\\tOK\\t{bad_rank.shape}\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\terr.wrong_rank\\tERR\\tOSError\\t{e.strerror}\")\n\
         \x20       try:\n\
         \x20           packed_int: Array[i16, 1] = ds.variables[\"scaled_both\"][:]\n\
         \x20           print(f\"CASE\\terr.packed_as_int\\tOK\\t{packed_int.shape}\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\terr.packed_as_int\\tERR\\tOSError\\t{e.strerror}\")\n\
         \x20   for bad_key, path in [\n\
         \x20       (\"err.bad_magic\", \"bad_magic.nc\"),\n\
         \x20       (\"err.bad_cdf_ver\", \"bad_cdf_ver.nc\"),\n\
         \x20       (\"err.no_file\", \"missing_file.nc\"),\n\
         \x20       (\"err.cdf5\", \"cdf5.nc\"),\n\
         \x20       (\"err.nc4_u1\", \"nc4_u1.nc\"),\n\
         \x20       (\"err.nc4_i8\", \"nc4_i8.nc\"),\n\
         \x20       (\"err.nc4_group\", \"nc4_group.nc\"),\n\
         \x20   ]:\n\
         \x20       try:\n\
         \x20           Dataset(path)\n\
         \x20           print(f\"CASE\\t{bad_key}\\tOK\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\t{bad_key}\\tERR\\tOSError\\t{e.strerror}\")\n\
         \x20   try:\n\
         \x20       with Dataset(\"classic_char.nc\") as cds:\n\
         \x20           cv: Array[i8, 1] = cds.variables[\"txt\"][:]\n\
         \x20           print(f\"CASE\\terr.classic_char\\tOK\\t{cv.shape}\")\n\
         \x20   except OSError as e:\n\
         \x20       print(f\"CASE\\terr.classic_char\\tERR\\tOSError\\t{e.strerror}\")\n\
         \x20   try:\n\
         \x20       with Dataset(\"nc4_short_rec.nc\") as sds:\n\
         \x20           sv: Array[i16, 1] = sds.variables[\"short_v\"][:]\n\
         \x20           print(f\"CASE\\terr.nc4_short_rec\\tOK\\t{sv.shape}\")\n\
         \x20   except OSError as e:\n\
         \x20       print(f\"CASE\\terr.nc4_short_rec\\tERR\\tOSError\\t{e.strerror}\")\n\
         \x20   try:\n\
         \x20       with Dataset(\"nc4_fletcher32.nc\") as fds:\n\
         \x20           fv: Array[f64, 1] = fds.variables[\"fletch\"][:]\n\
         \x20           print(f\"CASE\\tnc4.fletcher32\\tOK\\t{fv.shape}\\t{hex_bytes(fv.tobytes())}\")\n\
         \x20   except OSError as e:\n\
         \x20       print(f\"CASE\\tnc4.fletcher32\\tERR\\tOSError\\t{e.strerror}\")\n",
    );
    program
}

/// Checks `NetCDF-4` filtered reads, zero-record results, and unsupported-feature errors.
fn check_nc4_and_errors(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &std::collections::BTreeMap<String, String>,
    manifest: &serde_json::Value,
) {
    let nc4_check_specs: &[(&str, &str)] = &[
        ("v_zlib", "v_zlib"),
        ("v_zlib_shuf", "v_zlib_shuf"),
        ("v_zlib_edge", "v_zlib_edge"),
        ("v_shuf_only", "v_shuf_only"),
        ("scaled_both", "scaled_both"),
        ("scaled_f32_i2", "scaled_f32_i2"),
        ("rec_i1", "rec_i1"),
        ("rec_i2", "rec_i2"),
        ("rec_f8", "rec_f8"),
    ];
    check_var_map(
        results,
        map,
        "nc4",
        &manifest["nc4"]["variables"],
        nc4_check_specs,
    );
    check_eq(results, map, "zero_rec.dim_t", "0|True");
    check_eq(results, map, "zero_rec.zr", "OK\t['t', 'x']\t(0, 3)\t");
    check_eq(
        results,
        map,
        "nc4.fletcher32",
        "OK\t(4,)\t000000000000f03f000000000000004000000000000008400000000000001040",
    );
    for (case, exc) in [
        ("err.missing_var", "KeyError"),
        ("err.missing_dim", "KeyError"),
        ("err.wrong_rank", "OSError"),
        ("err.packed_as_int", "OSError"),
        ("err.bad_magic", "OSError"),
        ("err.bad_cdf_ver", "OSError"),
        ("err.no_file", "OSError"),
        ("err.cdf5", "OSError"),
        ("err.classic_char", "OSError"),
        ("err.nc4_short_rec", "OSError"),
        ("err.nc4_u1", "OSError"),
        ("err.nc4_i8", "OSError"),
        ("err.nc4_group", "OSError"),
    ] {
        check_err(results, map, case, exc);
    }
}

/// Tests `NetCDF-4` compression (`zlib`, `shuffle`, non-divisible edge chunks), zero-record
/// unlimited variables, documented unsupported feature diagnostics, and error paths against Python
/// `netCDF4`.
#[test]
fn netcdf4_filters_and_errors_match_netcdf4() {
    let manifest = load_manifest("reading.json").expect("read reading.json");
    let program = build_nc4_errors_program();
    let (stdout, _scratch) = run_baryon(
        "netcdf_nc4_errors",
        &program,
        &[
            "nc4.nc",
            "zero_rec.nc",
            "classic.nc",
            "bad_magic.nc",
            "bad_cdf_ver.nc",
            "cdf5.nc",
            "classic_char.nc",
            "nc4_short_rec.nc",
            "nc4_u1.nc",
            "nc4_i8.nc",
            "nc4_group.nc",
            "nc4_fletcher32.nc",
        ],
    )
    .expect("run netcdf_nc4_errors");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    check_nc4_and_errors(&mut results, &map, &manifest);
    assert_oracle_results("netcdf::nc4_and_errors", KNOWN_NC4_AND_ERRORS, &results);
}
