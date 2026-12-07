//! Differential oracle tests for `NetCDF` global and variable attributes (`ncattrs`, `getncattr`)
//! across `NETCDF3_CLASSIC`, `NETCDF3_64BIT_OFFSET`, `NETCDF4`, and `NETCDF4_CLASSIC` against
//! Python `netCDF4`.

use super::{
    BARYON_HEX_HELPERS, check_eq, check_err, format_py_str_list, load_manifest, parse_cases,
    run_baryon, to_hex_utf8,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;

/// Known mismatches in `attributes_match_netcdf4`.
const KNOWN_ATTRIBUTES: &[KnownMismatch] = &[];

/// Baryon program inspecting global and variable attributes across formats and error cases.
const ATTRS_BODY: &str = r#"
def check_standard(path: str, tag: str) -> Raises[None, OSError | KeyError | AttributeError]:
    with Dataset(path) as ds:
        print(f"CASE\t{tag}.ncattrs\t{ds.ncattrs()}")
        v2 = ds.variables["v_i2"]
        print(f"CASE\t{tag}.v_i2_ncattrs\t{v2.ncattrs()}")

        t: str = ds.getncattr("title")
        e: str = ds.getncattr("empty_str")
        u: str = ds.getncattr("unicode_str")
        tn: str = ds.getncattr("tab_nl")
        c: int = ds.getncattr("count")
        si8: int = ds.getncattr("small_i8")
        si16: int = ds.getncattr("small_i16")
        nmin: int = ds.getncattr("neg_i32")
        nmax: int = ds.getncattr("max_i32")
        sc: float = ds.getncattr("scale_attr")
        f32a: float = ds.getncattr("f32_attr")
        nz: float = ds.getncattr("neg_zero_attr")
        nana: float = ds.getncattr("nan_attr")
        infa: float = ds.getncattr("inf_attr")
        ninfa: float = ds.getncattr("ninf_attr")
        sc_from_int: float = ds.getncattr("count")
        print(f"CASE\t{tag}.title\t{hex_str(t)}")
        print(f"CASE\t{tag}.empty_str\t{hex_str(e)}")
        print(f"CASE\t{tag}.unicode_str\t{hex_str(u)}")
        print(f"CASE\t{tag}.tab_nl\t{hex_str(tn)}")
        print(f"CASE\t{tag}.count\t{c}")
        print(f"CASE\t{tag}.small_i8\t{si8}")
        print(f"CASE\t{tag}.small_i16\t{si16}")
        print(f"CASE\t{tag}.neg_i32\t{nmin}")
        print(f"CASE\t{tag}.max_i32\t{nmax}")
        print(f"CASE\t{tag}.scale_attr\t{sc}")
        print(f"CASE\t{tag}.f32_attr\t{f32a}")
        print(f"CASE\t{tag}.neg_zero_attr\t{hex_bytes(Array([nz]).tobytes())}")
        print(f"CASE\t{tag}.nan_attr\t{math.isnan(nana)}")
        print(f"CASE\t{tag}.inf_attr\t{infa == math.inf}")
        print(f"CASE\t{tag}.ninf_attr\t{ninfa == -math.inf}")
        print(f"CASE\t{tag}.count_as_float\t{sc_from_int}")

        vu: str = v2.getncattr("units")
        vo: int = v2.getncattr("offset_i32")
        vg: float = v2.getncattr("gain_f64")
        print(f"CASE\t{tag}.v_i2_units\t{hex_str(vu)}")
        print(f"CASE\t{tag}.v_i2_offset\t{vo}")
        print(f"CASE\t{tag}.v_i2_gain\t{vg}")


def main() -> Raises[None, OSError | KeyError | AttributeError]:
    check_standard("classic.nc", "classic")
    check_standard("cdf2.nc", "cdf2")
    check_standard("nc4.nc", "nc4")
    check_standard("nc4_classic.nc", "nc4_classic")

    with Dataset("edges.nc") as eds:
        print(f"CASE\tedges.ncattrs\t{eds.ncattrs()}")
        xf32: float = eds.getncattr("x_f32")
        print(f"CASE\tedges.x_f32\t{xf32}")
        try:
            miss: str = eds.getncattr("missing_attr")
            print(f"CASE\tedges.missing_str\tOK\t{miss}")
        except AttributeError as err:
            print(f"CASE\tedges.missing_str\tERR\tAttributeError\t{err.message}")
        try:
            wrong_str: int = eds.getncattr("title")
            print(f"CASE\tedges.title_as_int\tOK\t{wrong_str}")
        except AttributeError as err:
            print(f"CASE\tedges.title_as_int\tERR\tAttributeError\t{err.message}")
        try:
            wrong_num: str = eds.getncattr("n_i32")
            print(f"CASE\tedges.i32_as_str\tOK\t{wrong_num}")
        except AttributeError as err:
            print(f"CASE\tedges.i32_as_str\tERR\tAttributeError\t{err.message}")
        try:
            wrong_int: int = eds.getncattr("x_f64")
            print(f"CASE\tedges.f64_as_int\tOK\t{wrong_int}")
        except AttributeError as err:
            print(f"CASE\tedges.f64_as_int\tERR\tAttributeError\t{err.message}")
        try:
            vec_scalar: float = eds.getncattr("vec_f")
            print(f"CASE\tedges.vec_as_float\tOK\t{vec_scalar}")
        except AttributeError as err:
            print(f"CASE\tedges.vec_as_float\tERR\tAttributeError\t{err.message}")
"#;

/// Sorts a JSON array of attribute names alphabetically (the documented NetCDF-4 `ncattrs()` order
/// in `docs/reference/data-files.md`).
fn sorted_str_list(array: &Value) -> Value {
    let mut items: Vec<String> = array
        .as_array()
        .map(|vals| {
            vals.iter()
                .filter_map(|val| val.as_str().map(ToOwned::to_owned))
                .collect()
        })
        .unwrap_or_default();
    items.sort();
    Value::Array(items.into_iter().map(Value::String).collect())
}

/// Checks global and variable attributes for one standard fixture (`classic`, `cdf2`, `nc4`, or
/// `nc4_classic`).
fn check_standard_attrs(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &std::collections::BTreeMap<String, String>,
    reading: &Value,
    tag: &str,
) {
    let entry = &reading[tag];
    let is_hdf5 = matches!(tag, "nc4" | "nc4_classic");
    let expected_global = if is_hdf5 {
        sorted_str_list(&entry["ncattrs"])
    } else {
        entry["ncattrs"].clone()
    };
    let expected_var = if is_hdf5 {
        sorted_str_list(&entry["v_i2_ncattrs"])
    } else {
        entry["v_i2_ncattrs"].clone()
    };
    check_eq(
        results,
        map,
        &format!("{tag}.ncattrs"),
        &format_py_str_list(&expected_global),
    );
    check_eq(
        results,
        map,
        &format!("{tag}.v_i2_ncattrs"),
        &format_py_str_list(&expected_var),
    );
    check_eq(
        results,
        map,
        &format!("{tag}.title"),
        &to_hex_utf8("Baryon NetCDF oracle"),
    );
    check_eq(results, map, &format!("{tag}.empty_str"), "");
    check_eq(
        results,
        map,
        &format!("{tag}.unicode_str"),
        &to_hex_utf8("αβγ Δθλ"),
    );
    check_eq(
        results,
        map,
        &format!("{tag}.tab_nl"),
        &to_hex_utf8("row1\tcol2\nrow2"),
    );
    for (suffix, expected) in [
        ("count", "42"),
        ("small_i8", "-42"),
        ("small_i16", "1234"),
        ("neg_i32", "-2147483648"),
        ("max_i32", "2147483647"),
        ("scale_attr", "-1.25"),
        ("f32_attr", "-0.5"),
        ("neg_zero_attr", "0000000000000080"),
        ("nan_attr", "True"),
        ("inf_attr", "True"),
        ("ninf_attr", "True"),
        ("count_as_float", "42.0"),
        ("v_i2_offset", "10"),
        ("v_i2_gain", "0.5"),
    ] {
        check_eq(results, map, &format!("{tag}.{suffix}"), expected);
    }
    check_eq(
        results,
        map,
        &format!("{tag}.v_i2_units"),
        &to_hex_utf8("K"),
    );
}

/// Verifies scalar string/int/float attributes, negative zero and special floats, Unicode and
/// tab/newline strings, `ncattrs()`, variable attributes, and `AttributeError` behavior against
/// Python `netCDF4`.
#[test]
fn attributes_match_netcdf4() {
    let reading = load_manifest("reading.json").expect("read reading.json");
    let edges = load_manifest("edges.json").expect("read edges.json");
    let program =
        format!("from netCDF4 import Dataset\nimport math\n\n{BARYON_HEX_HELPERS}\n{ATTRS_BODY}");
    let (stdout, _scratch) = run_baryon(
        "netcdf_attributes",
        &program,
        &[
            "classic.nc",
            "cdf2.nc",
            "nc4.nc",
            "nc4_classic.nc",
            "edges.nc",
        ],
    )
    .expect("run netcdf_attributes");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    for tag in ["classic", "cdf2", "nc4", "nc4_classic"] {
        check_standard_attrs(&mut results, &map, &reading, tag);
    }

    check_eq(
        &mut results,
        &map,
        "edges.ncattrs",
        &format_py_str_list(&edges["ncattrs"]),
    );
    check_eq(&mut results, &map, "edges.x_f32", "-0.5");
    check_err(&mut results, &map, "edges.missing_str", "AttributeError");
    check_err(&mut results, &map, "edges.title_as_int", "AttributeError");
    check_err(&mut results, &map, "edges.i32_as_str", "AttributeError");
    check_err(&mut results, &map, "edges.f64_as_int", "AttributeError");
    check_err(&mut results, &map, "edges.vec_as_float", "AttributeError");

    assert_oracle_results("netcdf::attributes", KNOWN_ATTRIBUTES, &results);
}
