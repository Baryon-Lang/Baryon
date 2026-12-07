//! Differential tests for `h5by` dataset subscripting edge cases against `h5py` (`3.16.0` /
//! `HDF5 2.0.0`).

use super::{
    BARYON_HEX_HELPERS, check_eq, check_err_exact, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;

/// Known mismatches in `subscripts_match_h5py`.
const KNOWN_SUBSCRIPTS: &[KnownMismatch] = &[
    KnownMismatch {
        case: "s3d_ellipsis_mid",
        roadmap: "1.9.602",
        summary: "multi-axis ellipsis f['s3d'][1, ..., 0] fails lowering; only bare dset[...] is lowered",
    },
    KnownMismatch {
        case: "s3d_ellipsis_trail",
        roadmap: "1.9.602",
        summary: "trailing multi-axis ellipsis f['s3d'][0, ...] fails lowering; only bare dset[...] is lowered",
    },
    KnownMismatch {
        case: "s3d_ellipsis_lead",
        roadmap: "1.9.602",
        summary: "leading multi-axis ellipsis f['s3d'][..., -1] fails lowering; only bare dset[...] is lowered",
    },
    KnownMismatch {
        case: "empty_0",
        roadmap: "1.9.603",
        summary: "empty-axis index formats bounds as `(0--1)` instead of `for empty dimension`",
    },
];

/// Baryon test body for [`subscripts_match_h5py`].
const SUBSCRIPTS_BODY: &str = r#"
def emit_sub(tag: str, shape_str: str, raw: Array[u8, 1]) -> None:
    print(f"CASE\t{tag}\tOK\t{shape_str}\t{hex_bytes(raw)}")


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with h5by.File("edges.h5", "r") as f:
        a0: Array[i32, 1] = f["s1d"][-5:-1]
        emit_sub("s1d_neg_slice", f"{a0.shape}", a0.tobytes())
        a1: Array[i32, 1] = f["s1d"][-100:100]
        emit_sub("s1d_wide_slice", f"{a1.shape}", a1.tobytes())
        a2: Array[i32, 1] = f["s1d"][::50]
        emit_sub("s1d_big_step", f"{a2.shape}", a2.tobytes())
        a3: Array[i32, 1] = f["s1d"][2:2]
        emit_sub("s1d_empty_eq", f"{a3.shape}", a3.tobytes())
        a4: Array[i32, 1] = f["s1d"][4:1]
        emit_sub("s1d_empty_rev", f"{a4.shape}", a4.tobytes())
        a5: Array[i32, 1] = f["s1d"][-1:-3]
        emit_sub("s1d_empty_neg", f"{a5.shape}", a5.tobytes())
        a6: Array[i64, 1] = f["s1d_chunks"][::7]
        emit_sub("s1d_skip_chunks", f"{a6.shape}", a6.tobytes())
        b0: Array[f64, 1] = f["s2d"][-1]
        emit_sub("s2d_neg_row", f"{b0.shape}", b0.tobytes())
        b1: Array[f64, 1] = f["s2d"][-1, -2:-1]
        emit_sub("s2d_neg_el", f"{b1.shape}", b1.tobytes())
        b2: Array[f64, 2] = f["s2d"][1:-1, -3:]
        emit_sub("s2d_slices", f"{b2.shape}", b2.tobytes())
        b3: Array[f64, 2] = f["s2d"][1::50, ::50]
        emit_sub("s2d_big_step", f"{b3.shape}", b3.tobytes())
        c0: Array[i32, 2] = f["s3d"][1]
        emit_sub("s3d_partial_1", f"{c0.shape}", c0.tobytes())
        c1: Array[i32, 1] = f["s3d"][1, 2]
        emit_sub("s3d_partial_2", f"{c1.shape}", c1.tobytes())
        c2: Array[i32, 3] = f["s3d"][1:3]
        emit_sub("s3d_partial_slice", f"{c2.shape}", c2.tobytes())
        c3: Array[i32, 1] = f["s3d"][-4, -1]
        emit_sub("s3d_neg_row", f"{c3.shape}", c3.tobytes())

        try:
            e0: Array[i32, 1] = f["s1d"][10:11]
            print(f"CASE\toob_pos\tOK\t{len(e0)}")
        except IndexError as e:
            print(f"CASE\toob_pos\tERR\tIndexError\t{e.message}")
        try:
            e1: Array[f64, 1] = f["s2d"][10]
            print(f"CASE\toob_pos_2d\tOK\t{len(e1)}")
        except IndexError as e:
            print(f"CASE\toob_pos_2d\tERR\tIndexError\t{e.message}")
        try:
            e2: Array[f64, 1] = f["s2d"][-11]
            print(f"CASE\toob_neg_2d\tOK\t{len(e2)}")
        except IndexError as e:
            print(f"CASE\toob_neg_2d\tERR\tIndexError\t{e.message}")
        try:
            e3: Array[f64, 1] = f["empty1d"][0:]
            e3_idx: Array[f64, 1] = f["empty1d"][0:1]
            print(f"CASE\tempty_slice\tOK\t{len(e3)}+{len(e3_idx)}")
        except IndexError as e:
            print(f"CASE\tempty_slice\tERR\tIndexError\t{e.message}")
        try:
            e4: Array[i32, 1] = f["s1d"][::0]
            print(f"CASE\tstep_zero\tOK\t{len(e4)}")
        except ValueError as e:
            print(f"CASE\tstep_zero\tERR\tValueError\t{e.message}")
        try:
            e5: Array[i32, 1] = f["s1d"][::-1]
            print(f"CASE\tstep_neg\tOK\t{len(e5)}")
        except ValueError as e:
            print(f"CASE\tstep_neg\tERR\tValueError\t{e.message}")
        try:
            e6: Array[i32, 1] = f["s3d"][0, 0, 0, 0:]
            print(f"CASE\ttoo_many\tOK\t{len(e6)}")
        except ValueError as e:
            print(f"CASE\ttoo_many\tERR\tValueError\t{e.message}")
"#;

/// Formats a JSON integer array `[d0, d1, ...]` as Baryon prints `arr.shape`.
fn format_shape_tuple(shape: &Value) -> String {
    let Some(items) = shape.as_array() else {
        return format!("<invalid shape: {shape}>");
    };
    let dims: Vec<String> = items
        .iter()
        .map(|dim| {
            dim.as_u64()
                .map_or_else(|| format!("<{dim}>"), |val| val.to_string())
        })
        .collect();
    if dims.len() == 1 {
        format!("({},)", dims[0])
    } else {
        format!("({})", dims.join(", "))
    }
}

/// Runs a standalone Baryon snippet probing one subscript expression `expr` (used for forms
/// that may fail compilation, such as multi-axis ellipsis) and checks its `shape` and `hex`
/// bytes against `oracle["subscripts"][case]`.
fn check_isolated_subscript(
    results: &mut Vec<(String, Result<(), String>)>,
    oracle: &Value,
    case: &str,
    rank: usize,
    elem_ty: &str,
    expr: &str,
) {
    let program = format!(
        r#"import h5by

{BARYON_HEX_HELPERS}

def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with h5by.File("edges.h5", "r") as f:
        arr: Array[{elem_ty}, {rank}] = {expr}
        print(f"CASE\t{case}\tOK\t{{arr.shape}}\t{{hex_bytes(arr.tobytes())}}")
"#
    );
    let outcome = match run_baryon(&format!("hdf5_sub_{case}"), &program, &["edges.h5"]) {
        Ok((stdout, _)) => {
            let map = parse_cases(&stdout);
            let info = &oracle["subscripts"][case];
            if let Some(hex) = info["hex"].as_str() {
                let expected = format!("OK\t{}\t{hex}", format_shape_tuple(&info["shape"]));
                match map.get(case) {
                    Some(actual) if actual == &expected => Ok(()),
                    Some(actual) => Err(format!("expected `{expected}`, got `{actual}`")),
                    None => Err(format!("missing output line for `{case}`")),
                }
            } else {
                Err(format!("missing manifest hex for `{case}`"))
            }
        }
        Err(err) => Err(err),
    };
    results.push((case.to_owned(), outcome));
}

/// Tests negative indices, negative slice bounds, oversized steps, chunk-skipping strides,
/// partial trailing axes, empty slices, multi-axis ellipsis, and `IndexError` / `ValueError`
/// error messages against `h5py`.
#[test]
fn subscripts_match_h5py() {
    let oracle = load_manifest("edges.json").expect("read edges.json");
    let program = format!("import h5by\n\n{BARYON_HEX_HELPERS}\n{SUBSCRIPTS_BODY}");
    let (stdout, _scratch) =
        run_baryon("hdf5_subscripts", &program, &["edges.h5"]).expect("run hdf5_subscripts");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();
    for case in [
        "s1d_neg_slice",
        "s1d_wide_slice",
        "s1d_big_step",
        "s1d_empty_eq",
        "s1d_empty_rev",
        "s1d_empty_neg",
        "s1d_skip_chunks",
        "s2d_neg_row",
        "s2d_neg_el",
        "s2d_slices",
        "s2d_big_step",
        "s3d_partial_1",
        "s3d_partial_2",
        "s3d_partial_slice",
        "s3d_neg_row",
    ] {
        let info = &oracle["subscripts"][case];
        let expected = format!(
            "OK\t{}\t{}",
            format_shape_tuple(&info["shape"]),
            info["hex"].as_str().expect("hex")
        );
        check_eq(&mut results, &map, case, &expected);
    }
    check_eq(&mut results, &map, "oob_pos", "OK\t0");
    check_eq(&mut results, &map, "empty_slice", "OK\t0+0");
    check_err_exact(
        &mut results,
        &map,
        "oob_pos_2d",
        "IndexError",
        "Index (10) out of range for (0-5)",
    );
    check_err_exact(
        &mut results,
        &map,
        "oob_neg_2d",
        "IndexError",
        "Index (-5) out of range for (0-5)",
    );
    for (case, key) in [
        ("step_zero", "step_zero"),
        ("step_neg", "step_neg"),
        ("too_many", "too_many"),
    ] {
        let msg = oracle["subscript_errors"][key]["message"]
            .as_str()
            .expect("msg");
        check_err_exact(&mut results, &map, case, "ValueError", msg);
    }
    for (case, rank, elem_ty, expr) in [
        ("s3d_ellipsis_mid", 1, "i32", "f[\"s3d\"][1, ..., 0]"),
        ("s3d_ellipsis_trail", 2, "i32", "f[\"s3d\"][0, ...]"),
        ("s3d_ellipsis_lead", 2, "i32", "f[\"s3d\"][..., -1]"),
    ] {
        check_isolated_subscript(&mut results, &oracle, case, rank, elem_ty, expr);
    }
    let empty_idx_prog = r#"import h5by

def main() -> Raises[None, OSError | KeyError | ValueError]:
    with h5by.File("edges.h5", "r") as f:
        try:
            v: Array[f64, 1] = f["empty1d"][0]
            print(f"CASE\tempty_0\tOK\t{len(v)}")
        except IndexError as e:
            print(f"CASE\tempty_0\tERR\tIndexError\t{e.message}")
"#;
    let (empty_out, _) =
        run_baryon("hdf5_empty_idx", empty_idx_prog, &["edges.h5"]).expect("empty_idx");
    let empty_map = parse_cases(&empty_out);
    check_err_exact(
        &mut results,
        &empty_map,
        "empty_0",
        "IndexError",
        oracle["subscript_errors"]["empty_0"]["message"]
            .as_str()
            .expect("msg"),
    );
    assert_oracle_results("hdf5::subscripts", KNOWN_SUBSCRIPTS, &results);
}
