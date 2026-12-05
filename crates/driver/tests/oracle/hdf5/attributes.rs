//! Differential tests for `h5by` attribute decoding edge cases against `h5py` (`3.16.0` /
//! `HDF5 2.0.0`).

use super::{
    BARYON_HEX_HELPERS, check_eq, check_err, format_py_str_list, load_manifest, parse_cases,
    run_baryon, to_hex_utf8,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known mismatches in `attributes_match_h5py`.
const KNOWN_ATTRIBUTES: &[KnownMismatch] = &[
    KnownMismatch {
        case: "u64_big_int",
        roadmap: "1.9.604",
        summary: "u64 scalar attribute > i64::MAX silently returns 0 because h5by_lines.whole catches int() overflow instead of erroring or preserving unsigned",
    },
    KnownMismatch {
        case: "s_fixed_spacepad",
        roadmap: "1.9.605",
        summary: "STR_SPACEPAD fixed-length string attribute keeps trailing ASCII spaces instead of stripping them like h5py",
    },
];

/// Baryon test body for [`attributes_match_h5py`].
const ATTRS_BODY: &str = r#"
def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with h5by.File("edges.h5", "r") as f:
        try:
            u64_val: int = f.attrs["u64_big"]
            print(f"CASE\tu64_big_int\tOK\t{u64_val}")
        except KeyError as e:
            print(f"CASE\tu64_big_int\tERR\tKeyError\t{e.message}")
        except ValueError as e:
            print(f"CASE\tu64_big_int\tERR\tValueError\t{e.message}")

        i64_val: int = f.attrs["i64_min"]
        print(f"CASE\ti64_min\t{i64_val}")

        for name in [
            "s_vlen_empty",
            "s_vlen_unicode",
            "s_vlen_tab_nl",
            "s_fixed_nullpad",
            "s_fixed_empty",
            "s_fixed_nullterm",
            "s_fixed_spacepad",
        ]:
            sv: str = f.attrs[name]
            print(f"CASE\t{name}\t{hex_str(sv)}")

        fnan: float = f.attrs["f_nan"]
        fpinf: float = f.attrs["f_pos_inf"]
        fninf: float = f.attrs["f_neg_inf"]
        fnz: float = f.attrs["f_neg_zero"]
        f32nz: float = f.attrs["f32_neg_zero"]
        print(f"CASE\tf_nan\t{math.isnan(fnan)}")
        print(f"CASE\tf_pos_inf\t{fpinf == math.inf}")
        print(f"CASE\tf_neg_inf\t{fninf == -math.inf}")
        print(f"CASE\tf_neg_zero\t{hex_bytes(Array([fnz]).tobytes())}")
        print(f"CASE\tf32_neg_zero\t{hex_bytes(Array([f32nz]).tobytes())}")

        bi4: int = f.attrs["be_i4"]
        bu4: int = f.attrs["be_u4"]
        bf8: float = f.attrs["be_f8"]
        bf4: float = f.attrs["be_f4"]
        print(f"CASE\tbe_i4\t{bi4}")
        print(f"CASE\tbe_u4\t{bu4}")
        print(f"CASE\tbe_f8\t{bf8}")
        print(f"CASE\tbe_f4\t{bf4}")

        a2d: Array[f64, 1] = f.attrs["arr_2d_f64"]
        a2i: Array[f64, 1] = f.attrs["arr_2d_i32"]
        abe: Array[f64, 1] = f.attrs["arr_be_f8"]
        print(f"CASE\tarr_2d_f64\t{hex_bytes(a2d.tobytes())}")
        print(f"CASE\tarr_2d_i32\t{hex_bytes(a2i.tobytes())}")
        print(f"CASE\tarr_be_f8\t{hex_bytes(abe.tobytes())}")

        print(f"CASE\troot_keys\t{f.attrs.keys()}")
        deep: h5by.Group = f["deep/b/c/d"]
        leaf = deep["leaf"]
        print(f"CASE\tdeep_keys\t{deep.attrs.keys()}")
        print(f"CASE\tleaf_keys\t{leaf.attrs.keys()}")
        ga11: str = deep.attrs["ga_11"]
        da11: int = leaf.attrs["da_11"]
        print(f"CASE\tga_11\t{ga11}")
        print(f"CASE\tda_11\t{da11}")

        for bad in ["attr_bool", "attr_compound", "attr_str_arr"]:
            print(f"CASE\t{bad}_in\t{bad in f.attrs}")
            try:
                got: int = f.attrs[bad]
                print(f"CASE\t{bad}_read\tOK\t{got}")
            except KeyError as e:
                print(f"CASE\t{bad}_read\tERR\tKeyError\t{e.message}")
"#;

/// Tests `u64 > i64::MAX`, `i64::MIN`, fixed-length (`nullpad`, `nullterm`, `spacepad`),
/// variable-length UTF-8 (empty, Unicode/emoji, embedded `\t` and `\n`), `NaN`/`±inf`/`-0.0`,
/// big-endian numeric, 2D numeric array, >8 dense, and unsupported attribute types.
#[test]
fn attributes_match_h5py() {
    let oracle = load_manifest("edges.json").expect("read edges.json");
    let attrs = &oracle["attributes"];
    let program = format!("import h5by\nimport math\n\n{BARYON_HEX_HELPERS}\n{ATTRS_BODY}");
    let (stdout, _scratch) =
        run_baryon("hdf5_attrs", &program, &["edges.h5"]).expect("run hdf5_attrs");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    check_eq(
        &mut results,
        &map,
        "u64_big_int",
        &format!("OK\t{}", attrs["u64_big"].as_u64().expect("u64")),
    );
    check_eq(
        &mut results,
        &map,
        "i64_min",
        &attrs["i64_min"].as_i64().expect("i64").to_string(),
    );
    for key in [
        "s_vlen_empty",
        "s_vlen_unicode",
        "s_vlen_tab_nl",
        "s_fixed_nullpad",
        "s_fixed_empty",
        "s_fixed_nullterm",
        "s_fixed_spacepad",
    ] {
        let expected_hex = to_hex_utf8(attrs[key].as_str().expect("str attr"));
        check_eq(&mut results, &map, key, &expected_hex);
    }
    check_eq(&mut results, &map, "f_nan", "True");
    check_eq(&mut results, &map, "f_pos_inf", "True");
    check_eq(&mut results, &map, "f_neg_inf", "True");
    check_eq(
        &mut results,
        &map,
        "f_neg_zero",
        attrs["f_neg_zero_hex"].as_str().expect("hex"),
    );
    check_eq(
        &mut results,
        &map,
        "f32_neg_zero",
        attrs["f32_neg_zero_hex"].as_str().expect("hex"),
    );
    check_eq(
        &mut results,
        &map,
        "be_i4",
        &attrs["be_i4"].as_i64().expect("be_i4").to_string(),
    );
    check_eq(
        &mut results,
        &map,
        "be_u4",
        &attrs["be_u4"].as_u64().expect("be_u4").to_string(),
    );
    check_eq(&mut results, &map, "be_f8", "12.345");
    check_eq(&mut results, &map, "be_f4", "-3.5");
    for (case, field) in [
        ("arr_2d_f64", "arr_2d_f64_hex"),
        ("arr_2d_i32", "arr_2d_i32_hex"),
        ("arr_be_f8", "arr_be_f8_hex"),
    ] {
        check_eq(
            &mut results,
            &map,
            case,
            attrs[field].as_str().expect("array hex"),
        );
    }
    for (case, field) in [
        ("root_keys", "root_keys"),
        ("deep_keys", "deep_keys"),
        ("leaf_keys", "leaf_keys"),
    ] {
        check_eq(&mut results, &map, case, &format_py_str_list(&attrs[field]));
    }
    check_eq(&mut results, &map, "ga_11", "val_11");
    check_eq(&mut results, &map, "da_11", "45");
    for bad in ["attr_bool", "attr_compound", "attr_str_arr"] {
        check_eq(&mut results, &map, &format!("{bad}_in"), "True");
        check_err(&mut results, &map, &format!("{bad}_read"), "KeyError");
    }
    assert_oracle_results("hdf5::attributes", KNOWN_ATTRIBUTES, &results);
}
