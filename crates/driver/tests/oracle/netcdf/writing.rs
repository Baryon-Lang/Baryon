//! Differential oracle tests for `NetCDF` writing (`"w"`, `"a"`, `"r+"`, classic & 64-bit offset
//! formats, record padding, attributes, scaling, slice updates, and write errors) against Python
//! `netCDF4`.

use super::{
    BARYON_HEX_HELPERS, check_eq, check_err, check_var_map, fnv1a64, format_py_str_list,
    load_manifest, parse_cases, push_try_read_vars, run_baryon, sha256_hex, to_hex_utf8,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fmt::Write;
use std::fs;
use std::path::Path;

/// Known mismatches in `writing_matches_netcdf4`.
const KNOWN_WRITING: &[KnownMismatch] = &[KnownMismatch {
    case: "attrs_edge.bytes",
    roadmap: "1.9.651",
    summary: "empty string attribute '' encodes as nelems=0 (0 payload bytes) instead of netCDF4's NUL byte nelems=1 padded to 4 bytes",
}];

/// Baryon writing sequence matching `generate.py` for byte-for-byte comparison against `netCDF4`.
const WRITING_BODY: &str = r#"
def write_classic_case() -> Raises[None, OSError]:
    ds = Dataset("classic_written.nc", "w", format="NETCDF3_CLASSIC")
    ds.setncattr("n", 3)
    ds.setncattr("x", 2.5)
    ds.setncattr("s", "hi")
    ds.createDimension("t", None)
    ds.createDimension("x", 3)
    v = ds.createVariable("v", "i2", ("t", "x"))
    row: Array[i64, 2] = Array.zeros((1, 3))
    for i in range(3):
        row[0, i] = i + 1
    v[:] = row
    ds.createVariable("w", "f4", ("x",))
    ds.createVariable("z", "f8", ("t",))
    ds.close()


def write_cdf2_case() -> Raises[None, OSError | AttributeError]:
    with Dataset("cdf2_filled.nc", "w", format="NETCDF3_64BIT_OFFSET") as ds:
        ds.createDimension("t", None)
        ds.createDimension("x", 3)
        a = ds.createVariable("a", "i2", ("t", "x"))
        ds.createVariable("b", "int8", "t")
        ds.createVariable("c", "h", ("x",))
        d = ds.createVariable("d", "f8", ("t",))
        d[:] = Array([1.0, 2.0])
        a.setncattr("units", "m")
        u: str = a.getncattr("units")
        print(f"CASE\tcdf2.live_attr\t{u}")


def write_rows_case() -> Raises[None, OSError | IndexError | ValueError]:
    with Dataset("rows_slices.nc", "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("t", None)
        ds.createDimension("x", 3)
        a = ds.createVariable("a", "i2", ("t", "x"))
        ds.createVariable("b", "i1", ("t",))
        row = 2
        a[row] = Array([4, 5, 6])
        a[0, ::2] = Array([7, 8])


def write_append_case() -> Raises[None, OSError]:
    with Dataset("append_mode.nc", "w", format="NETCDF3_CLASSIC") as ds:
        ds.setncattr("origin", "first")
        ds.createDimension("x", 3)
        u = ds.createVariable("u", "i4", ("x",))
        u[:] = Array([10, 20, 30])
    with Dataset("append_mode.nc", "a") as more:
        more.createDimension("y", 2)
        v = more.createVariable("v", "f8", ("x", "y"))
        mat = Array.zeros((3, 2), dtype=f64)
        mat[0, 0] = 1.5
        mat[0, 1] = -2.5
        mat[1, 0] = 3.0
        mat[1, 1] = 4.5
        mat[2, 0] = -5.25
        mat[2, 1] = 0.0
        v[:] = mat
        v.setncattr("units", "m/s")


def write_rplus_case() -> Raises[None, OSError]:
    with Dataset("rplus_mode.nc", "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("x", 4)
        v = ds.createVariable("v", "f4", ("x",))
        v[:] = Array([1.0, 2.0, 3.0, 4.0])
    try:
        with Dataset("rplus_mode.nc", "r+") as edit:
            edit.setncattr("edited", 1)
            edit.variables["v"][1:3] = Array([20.5, 30.25])
        print("CASE\trplus.write\tOK")
    except OSError as e:
        print(f"CASE\trplus.write\tERR\tOSError\t{e.strerror}")
    except KeyError as e:
        print(f"CASE\trplus.write\tERR\tKeyError\t{e.message}")
    except IndexError as e:
        print(f"CASE\trplus.write\tERR\tIndexError\t{e.message}")
    except ValueError as e:
        print(f"CASE\trplus.write\tERR\tValueError\t{e.message}")


def write_attrs_edge_case() -> Raises[None, OSError]:
    try:
        with Dataset("attrs_edge.nc", "w", format="NETCDF3_CLASSIC") as ds:
            ds.setncattr("empty", "")
            ds.setncattr("unicode", "αβγ Δθλ")
            ds.setncattr("tab_nl", "row1\tcol2\nrow2")
            ds.setncattr("over", "first")
            ds.setncattr("over", "second")
            ds.createDimension("x", 2)
            v = ds.createVariable("v", "f8", ("x",))
            v[:] = Array([1.25, -2.5])
            v.setncattr("tag", "one")
            v.setncattr("tag", "two")
        print("CASE\tattrs_edge.write\tOK")
    except OSError as e:
        print(f"CASE\tattrs_edge.write\tERR\tOSError\t{e.strerror}")


def write_scaled_case() -> Raises[None, OSError]:
    with Dataset("scaled_write.nc", "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("x", 5)
        v = ds.createVariable("temp", "i2", ("x",))
        v.setncattr("scale_factor", 0.01)
        v.setncattr("add_offset", 273.15)
        v[:] = Array([268.15, 273.15, 275.65, 283.15, 263.15])


def write_slices_extra_case() -> Raises[None, OSError | IndexError | ValueError]:
    with Dataset("slices_extra.nc", "w", format="NETCDF3_CLASSIC") as ds:
        ds.createDimension("t", None)
        ds.createDimension("x", 4)
        fixed = ds.createVariable("fixed", "i4", ("x",))
        fixed[:] = Array([1, 2, 3, 4])
        fixed[::-2] = Array([40, 20])
        rec = ds.createVariable("rec", "i4", ("t", "x"))
        rec[1] = Array([10, 20, 30, 40])
        rec[2:] = Array([[50, 60, 70, 80], [90, 100, 110, 120]])
        rec[4] = Array([1, 2, 3, 4])
"#;

/// Appends read-back verification calls for all written files to `out`.
fn push_writing_readbacks(out: &mut String) {
    type ReadbackSpec<'a> = (&'a str, &'a str, &'a str, u8);
    type ReadbackGroup<'a> = (&'a str, &'a str, &'a [ReadbackSpec<'a>]);
    let groups: &[ReadbackGroup<'_>] = &[
        (
            "classic_written.nc",
            "classic_written",
            &[
                ("v", "v", "i16", 2),
                ("w", "w", "f32", 1),
                ("z", "z", "f64", 1),
            ],
        ),
        (
            "cdf2_filled.nc",
            "cdf2_filled",
            &[
                ("a", "a", "i16", 2),
                ("b", "b", "i8", 1),
                ("c", "c", "i16", 1),
                ("d", "d", "f64", 1),
            ],
        ),
        (
            "rows_slices.nc",
            "rows_slices",
            &[("a", "a", "i16", 2), ("b", "b", "i8", 1)],
        ),
        (
            "append_mode.nc",
            "append_mode",
            &[("u", "u", "i32", 1), ("v", "v", "f64", 2)],
        ),
        ("rplus_mode.nc", "rplus_mode", &[("v", "v", "f32", 1)]),
        (
            "scaled_write.nc",
            "scaled_write",
            &[("temp", "temp", "f64", 1)],
        ),
        (
            "slices_extra.nc",
            "slices_extra",
            &[("fixed", "fixed", "i32", 1), ("rec", "rec", "i32", 2)],
        ),
    ];
    for &(file_name, tag, specs) in groups {
        let _ = writeln!(out, "    with Dataset(\"{file_name}\") as back:");
        push_try_read_vars(out, "back", tag, specs);
    }
}

/// Builds the full Baryon writer, attribute edge-case, scaling, and write-error test program.
fn build_writing_program() -> String {
    let mut out = format!(
        "from netCDF4 import Dataset\n\n\
         {BARYON_HEX_HELPERS}\n{WRITING_BODY}\n\n\
         def main() -> Raises[None, OSError | KeyError | AttributeError | IndexError | ValueError]:\n\
         \x20   write_classic_case()\n\
         \x20   write_cdf2_case()\n\
         \x20   write_rows_case()\n\
         \x20   write_append_case()\n\
         \x20   write_rplus_case()\n\
         \x20   write_attrs_edge_case()\n\
         \x20   write_scaled_case()\n\
         \x20   write_slices_extra_case()\n"
    );
    push_writing_readbacks(&mut out);
    let _ = writeln!(
        out,
        "    try:\n\
         \x20       with Dataset(\"attrs_edge.nc\") as back:\n\
         \x20           print(f\"CASE\\tattrs_edge.ncattrs\\t{{back.ncattrs()}}\")\n\
         \x20           s_empty: str = back.getncattr(\"empty\")\n\
         \x20           s_uni: str = back.getncattr(\"unicode\")\n\
         \x20           s_tab: str = back.getncattr(\"tab_nl\")\n\
         \x20           s_over: str = back.getncattr(\"over\")\n\
         \x20           v_tag: str = back.variables[\"v\"].getncattr(\"tag\")\n\
         \x20           print(f\"CASE\\tattrs_edge.empty\\t{{hex_str(s_empty)}}\")\n\
         \x20           print(f\"CASE\\tattrs_edge.unicode\\t{{hex_str(s_uni)}}\")\n\
         \x20           print(f\"CASE\\tattrs_edge.tab_nl\\t{{hex_str(s_tab)}}\")\n\
         \x20           print(f\"CASE\\tattrs_edge.over\\t{{s_over}}\")\n\
         \x20           print(f\"CASE\\tattrs_edge.v_tag\\t{{v_tag}}\")\n\
         \x20   except OSError as e:\n\
         \x20       print(f\"CASE\\tattrs_edge.read\\tERR\\tOSError\\t{{e.strerror}}\")\n\
         \x20   with Dataset(\"classic_written.nc\", \"a\") as err_ds:\n\
         \x20       try:\n\
         \x20           err_ds.setncattr(\"too_big\", 3000000000)\n\
         \x20           print(\"CASE\\terr.i32_overflow\\tOK\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\terr.i32_overflow\\tERR\\tOSError\\t{{e.strerror}}\")\n\
         \x20       try:\n\
         \x20           err_ds.createDimension(\"x\", 3)\n\
         \x20           print(\"CASE\\terr.dup_dim\\tOK\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\terr.dup_dim\\tERR\\tOSError\\t{{e.strerror}}\")\n\
         \x20       try:\n\
         \x20           err_ds.createVariable(\"v\", \"f4\", \"x\")\n\
         \x20           print(\"CASE\\terr.dup_var\\tOK\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\terr.dup_var\\tERR\\tOSError\\t{{e.strerror}}\")\n\
         \x20       try:\n\
         \x20           err_ds.createDimension(\"t2\", None)\n\
         \x20           print(\"CASE\\terr.second_unlim\\tOK\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\terr.second_unlim\\tERR\\tOSError\\t{{e.strerror}}\")\n\
         \x20       try:\n\
         \x20           err_ds.createVariable(\"bad_order\", \"f4\", (\"x\", \"t\"))\n\
         \x20           print(\"CASE\\terr.unlim_not_first\\tOK\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\terr.unlim_not_first\\tERR\\tOSError\\t{{e.strerror}}\")\n\
         \x20   with Dataset(\"slices_extra.nc\", \"r+\") as sds:\n\
         \x20       try:\n\
         \x20           sds.variables[\"rec\"][::-1] = Array.zeros((5, 4), dtype=i32)\n\
         \x20           print(\"CASE\\terr.neg_step_unlim\\tOK\")\n\
         \x20       except OSError as e:\n\
         \x20           print(f\"CASE\\terr.neg_step_unlim\\tERR\\tOSError\\t{{e.strerror}}\")\n\
         \x20       except IndexError as e:\n\
         \x20           print(f\"CASE\\terr.neg_step_unlim\\tERR\\tIndexError\\t{{e.message}}\")\n\
         \x20       except ValueError as e:\n\
         \x20           print(f\"CASE\\terr.neg_step_unlim\\tERR\\tValueError\\t{{e.message}}\")"
    );
    out
}

/// Checks a written `.nc` file at `path` against `size`, `fnv1a64`, and `sha256` from `expected`.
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

/// Verifies variable readbacks, write errors, and compile-time `format="NETCDF4"` rejection.
fn check_writing_vars_and_errors(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &std::collections::BTreeMap<String, String>,
    oracle: &serde_json::Value,
) {
    let var_groups: &[(&str, &[(&str, &str)])] = &[
        ("classic_written", &[("v", "v"), ("w", "w"), ("z", "z")]),
        (
            "cdf2_filled",
            &[("a", "a"), ("b", "b"), ("c", "c"), ("d", "d")],
        ),
        ("rows_slices", &[("a", "a"), ("b", "b")]),
        ("append_mode", &[("u", "u"), ("v", "v")]),
        ("rplus_mode", &[("v", "v")]),
        ("scaled_write", &[("temp", "temp")]),
        ("slices_extra", &[("fixed", "fixed"), ("rec", "rec")]),
    ];
    for &(group, specs) in var_groups {
        check_var_map(results, map, group, &oracle[group]["variables"], specs);
    }
    for err_case in [
        "err.i32_overflow",
        "err.dup_dim",
        "err.dup_var",
        "err.second_unlim",
        "err.unlim_not_first",
        "err.neg_step_unlim",
    ] {
        check_err(results, map, err_case, "OSError");
    }
    let nc4_write_outcome = match crate::harness::package(
        "netcdf_write_nc4_rejected",
        &[(
            "main.byn",
            "from netCDF4 import Dataset\n\ndef main() -> Raises[None, OSError]:\n    Dataset(\"bad.nc\", \"w\", format=\"NETCDF4\")\n",
        )],
    ) {
        Ok(dir) => match crate::harness::baryon_build(&dir) {
            Ok((output, _)) if !output.status.success() => {
                let diag = crate::harness::stderr(&output);
                if diag.contains("not built yet") {
                    Ok(())
                } else {
                    Err(format!("unexpected diagnostic for NETCDF4 write: {diag}"))
                }
            }
            Ok((output, _)) => Err(format!(
                "expected compile rejection for NETCDF4 write, got {output:?}"
            )),
            Err(err) => Err(format!("invoke baryon_build: {err}")),
        },
        Err(err) => Err(format!("create scratch package: {err}")),
    };
    results.push(("err.write_nc4_compile_error".to_owned(), nc4_write_outcome));
}

/// Tests `"w"`, `"a"`, and `"r+"` `NetCDF` writing byte for byte against Python `netCDF4`, plus
/// attribute edge cases, scaling, slice updates, read-back verification, and write error checks.
#[test]
fn writing_matches_netcdf4() {
    let oracle = load_manifest("writing.json").expect("read writing.json");
    let program = build_writing_program();
    let (stdout, scratch) =
        run_baryon("netcdf_writing", &program, &[]).expect("run netcdf_writing");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    for name in [
        "classic_written",
        "cdf2_filled",
        "rows_slices",
        "append_mode",
        "rplus_mode",
        "attrs_edge",
        "scaled_write",
        "slices_extra",
    ] {
        check_file_digest(
            &mut results,
            &format!("{name}.bytes"),
            &scratch.join(format!("{name}.nc")),
            &oracle[name]["file"],
        );
    }

    check_eq(&mut results, &map, "cdf2.live_attr", "m");
    check_eq(&mut results, &map, "rplus.write", "OK");
    check_eq(&mut results, &map, "attrs_edge.write", "OK");
    check_eq(
        &mut results,
        &map,
        "attrs_edge.ncattrs",
        &format_py_str_list(&oracle["attrs_edge"]["ncattrs"]),
    );
    check_eq(&mut results, &map, "attrs_edge.empty", "");
    check_eq(
        &mut results,
        &map,
        "attrs_edge.unicode",
        &to_hex_utf8("αβγ Δθλ"),
    );
    check_eq(
        &mut results,
        &map,
        "attrs_edge.tab_nl",
        &to_hex_utf8("row1\tcol2\nrow2"),
    );
    check_eq(&mut results, &map, "attrs_edge.over", "second");
    check_eq(&mut results, &map, "attrs_edge.v_tag", "two");

    check_writing_vars_and_errors(&mut results, &map, &oracle);
    assert_oracle_results("netcdf::writing", KNOWN_WRITING, &results);
}
