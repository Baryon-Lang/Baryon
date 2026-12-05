//! Differential oracle tests for `NetCDF` `Variable` subscripting, slicing, partial indexing,
//! negative steps, and error cases against Python `netCDF4`.

use super::{
    BARYON_HEX_HELPERS, check_eq, check_err, check_err_exact, format_py_shape, load_manifest,
    parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known mismatches in `subscripts_match_netcdf4`.
const KNOWN_SUBSCRIPTS: &[KnownMismatch] = &[];

/// Baryon program exercising slicing, partial indexing, negative steps, unlimited records, and
/// bounds/step errors on `edges.nc` and `zero_rec.nc`.
const SUBSCRIPTS_BODY: &str = r#"
def emit_sub(tag: str, shape_str: str, raw: Array[u8, 1]) -> None:
    print(f"CASE\t{tag}\tOK\t{shape_str}\t{hex_bytes(raw)}")


def main() -> Raises[None, OSError | KeyError | IndexError | ValueError]:
    with Dataset("edges.nc") as ds:
        v1 = ds.variables["s1d"]
        a0: Array[i32, 1] = v1[:]
        emit_sub("s1d_all", f"{a0.shape}", a0.tobytes())
        a1: Array[i32, 1] = v1[-4:-1]
        emit_sub("s1d_neg_slice", f"{a1.shape}", a1.tobytes())
        a2: Array[i32, 1] = v1[-100:100]
        emit_sub("s1d_wide_slice", f"{a2.shape}", a2.tobytes())
        a3: Array[i32, 1] = v1[::50]
        emit_sub("s1d_big_step", f"{a3.shape}", a3.tobytes())
        a4: Array[i32, 1] = v1[2:2]
        emit_sub("s1d_empty_eq", f"{a4.shape}", a4.tobytes())
        a5: Array[i32, 1] = v1[4:1]
        emit_sub("s1d_empty_rev", f"{a5.shape}", a5.tobytes())
        a6: Array[i32, 1] = v1[-1:-3]
        emit_sub("s1d_empty_neg", f"{a6.shape}", a6.tobytes())
        a7: Array[i32, 1] = v1[1::2]
        emit_sub("s1d_step2", f"{a7.shape}", a7.tobytes())
        a8: Array[i32, 1] = v1[::-1]
        emit_sub("s1d_neg_step", f"{a8.shape}", a8.tobytes())
        a9: Array[i32, 1] = v1[::-2]
        emit_sub("s1d_neg_step2", f"{a9.shape}", a9.tobytes())
        a10: Array[i32, 1] = v1[3:0:-1]
        emit_sub("s1d_rev_slice", f"{a10.shape}", a10.tobytes())
        a11: Array[i32, 1] = v1[1:4:-1]
        emit_sub("s1d_empty_negstep", f"{a11.shape}", a11.tobytes())

        v2 = ds.variables["s2d"]
        b0: Array[f64, 1] = v2[-1]
        emit_sub("s2d_neg_row", f"{b0.shape}", b0.tobytes())
        b1: Array[f64, 1] = v2[-1, -3:-1]
        emit_sub("s2d_neg_slice", f"{b1.shape}", b1.tobytes())
        b2: Array[f64, 1] = v2[:, 2]
        emit_sub("s2d_col", f"{b2.shape}", b2.tobytes())
        b3: Array[f64, 2] = v2[1:-1, 1::2]
        emit_sub("s2d_sub", f"{b3.shape}", b3.tobytes())
        b4: Array[f64, 2] = v2[::-1, ::-2]
        emit_sub("s2d_neg_step", f"{b4.shape}", b4.tobytes())

        v3 = ds.variables["s3d"]
        c0: Array[i16, 2] = v3[1]
        emit_sub("s3d_partial_1", f"{c0.shape}", c0.tobytes())
        c1: Array[i16, 1] = v3[1, 2]
        emit_sub("s3d_partial_2", f"{c1.shape}", c1.tobytes())
        c2: Array[i16, 3] = v3[1:3]
        emit_sub("s3d_partial_slice", f"{c2.shape}", c2.tobytes())
        c3: Array[i16, 1] = v3[-2, -1]
        emit_sub("s3d_neg", f"{c3.shape}", c3.tobytes())

        vr = ds.variables["rec"]
        r0: Array[i32, 1] = vr[-1]
        emit_sub("rec_last", f"{r0.shape}", r0.tobytes())
        r1: Array[i32, 2] = vr[0:3:2, 1:]
        emit_sub("rec_stride", f"{r1.shape}", r1.tobytes())
        r2: Array[i32, 2] = vr[::-1]
        emit_sub("rec_neg_step", f"{r2.shape}", r2.tobytes())

        er: Array[f64, 1] = ds.variables["empty_rec"][0:]
        emit_sub("empty_rec_all", f"{er.shape}", er.tobytes())

        try:
            e0: Array[i32, 1] = v1[10:11]
            emit_sub("slice_past_end", f"{e0.shape}", e0.tobytes())
        except IndexError as e:
            print(f"CASE\tslice_past_end\tERR\tIndexError\t{e.message}")
        try:
            e1: Array[f64, 1] = v2[10]
            print(f"CASE\toob_pos_2d\tOK\t{len(e1)}")
        except IndexError as e:
            print(f"CASE\toob_pos_2d\tERR\tIndexError\t{e.message}")
        try:
            e2: Array[f64, 1] = v2[-11]
            print(f"CASE\toob_neg_2d\tOK\t{len(e2)}")
        except IndexError as e:
            print(f"CASE\toob_neg_2d\tERR\tIndexError\t{e.message}")
        try:
            e3: Array[i32, 1] = vr[3]
            print(f"CASE\toob_rec\tOK\t{len(e3)}")
        except IndexError as e:
            print(f"CASE\toob_rec\tERR\tIndexError\t{e.message}")
        try:
            e4: Array[i32, 1] = v1[::0]
            print(f"CASE\tstep_zero\tOK\t{len(e4)}")
        except ValueError as e:
            print(f"CASE\tstep_zero\tERR\tValueError\t{e.message}")

    with Dataset("zero_rec.nc") as zds:
        zv: Array[i16, 2] = zds.variables["zr"][0:]
        emit_sub("zero_rec_slice", f"{zv.shape}", zv.tobytes())
        try:
            zi: Array[i16, 1] = zds.variables["zr"][0]
            print(f"CASE\tzero_rec_index\tOK\t{zi.shape}")
        except IndexError as e:
            print(f"CASE\tzero_rec_index\tERR\tIndexError\t{e.message}")
        except OSError as e:
            print(f"CASE\tzero_rec_index\tERR\tOSError\t{e.strerror}")
"#;

/// Verifies positive/negative subscripts, negative steps, clamping, multi-axis partial slices,
/// unlimited record slicing, zero-record slicing, and bounds/step errors against Python `netCDF4`.
#[test]
fn subscripts_match_netcdf4() {
    let manifest = load_manifest("edges.json").expect("read edges.json");
    let program = format!("from netCDF4 import Dataset\n\n{BARYON_HEX_HELPERS}\n{SUBSCRIPTS_BODY}");
    let (stdout, _scratch) =
        run_baryon("netcdf_subscripts", &program, &["edges.nc", "zero_rec.nc"])
            .expect("run netcdf_subscripts");
    let map = parse_cases(&stdout);
    let mut results = Vec::new();

    if let Some(subs) = manifest["subscripts"].as_object() {
        for (case, info) in subs {
            let (Some(shape_items), Some(hex)) = (info["shape"].as_array(), info["hex"].as_str())
            else {
                results.push((case.clone(), Err(format!("malformed subscript `{case}`"))));
                continue;
            };
            let expected = format!("OK\t{}\t{hex}", format_py_shape(shape_items));
            check_eq(&mut results, &map, case, &expected);
        }
    }

    check_eq(&mut results, &map, "slice_past_end", "OK\t(0,)\t");
    check_err(&mut results, &map, "oob_pos_2d", "IndexError");
    check_err(&mut results, &map, "oob_neg_2d", "IndexError");
    check_err_exact(
        &mut results,
        &map,
        "oob_rec",
        "IndexError",
        "index 3 is out of bounds for the dimension t of length 3",
    );
    check_err(&mut results, &map, "zero_rec_index", "IndexError");
    check_err_exact(
        &mut results,
        &map,
        "step_zero",
        "ValueError",
        "slice step cannot be zero",
    );

    assert_oracle_results("netcdf::subscripts", KNOWN_SUBSCRIPTS, &results);
}
