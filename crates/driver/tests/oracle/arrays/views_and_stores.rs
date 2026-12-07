//! Differential checks against `NumPy` 2.5.5 for `.T` and `reshape` views (`#722`) and masked
//! list stores and `**=` (`#723`).

use super::{check_panic_cases, run_suite_cases};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches in [`views_and_masked_stores_match_numpy`].
const KNOWN: &[KnownMismatch] = &[];

/// Baryon program exercising `.T`, `reshape`, chained views, aliasing, and masked list/`**=`
/// stores across ranks and dtypes, emitting exact `dtype`, `shape`, and `.tobytes()` records.
const PROGRAM: &str = r#"from math import inf, nan


Mat23 = Fixed[f64, (2, 3)]


def set_00(a: InOut[Array[f64, 2]], value: f64) -> None:
    a[0, 0] = value


def run_views(out: InOut[list[u8]]) -> None:
    v1 = Array([1.0, -0.0, 3.5, inf, -inf, nan])
    emit(
        out, "reshape_1d_to_2d_pos", "f64",
        f"{v1.reshape(2, 3).shape}", v1.reshape(2, 3).tobytes(),
    )
    emit(
        out, "reshape_1d_to_2d_tup", "f64",
        f"{v1.reshape((3, 2)).shape}", v1.reshape((3, 2)).tobytes(),
    )
    v24 = Array.arange(24).astype(f64)
    emit(
        out, "reshape_1d_to_3d", "f64",
        f"{v24.reshape(2, 3, 4).shape}", v24.reshape(2, 3, 4).tobytes(),
    )
    emit(
        out, "reshape_1d_to_4d", "f64",
        f"{v24.reshape(2, 3, 2, 2).shape}", v24.reshape(2, 3, 2, 2).tobytes(),
    )
    rows = 4
    emit(
        out, "reshape_1d_to_2d_inferred", "f64",
        f"{v24.reshape(rows, v24.size // rows).shape}",
        v24.reshape(rows, v24.size // rows).tobytes(),
    )
    m23 = Array([[10, 20, 30], [40, 50, 60]])
    emit(out, "reshape_2d_to_1d", "i64", f"{m23.reshape(6).shape}", m23.reshape(6).tobytes())
    emit(
        out, "reshape_2d_to_2d", "i64",
        f"{m23.reshape(3, 2).shape}", m23.reshape(3, 2).tobytes(),
    )
    emit(out, "transpose_2d_i64", "i64", f"{m23.T.shape}", m23.T.tobytes())
    c3 = Array.arange(24).reshape(2, 3, 4).copy()
    emit(
        out, "reshape_3d_to_2d", "i64",
        f"{c3.reshape(4, 6).shape}", c3.reshape(4, 6).tobytes(),
    )
    emit(
        out, "reshape_3d_to_4d", "i64",
        f"{c3.reshape(2, 2, 3, 2).shape}", c3.reshape(2, 2, 3, 2).tobytes(),
    )
    d4 = Array.arange(24).astype(i32).reshape(2, 3, 2, 2).copy()
    emit(
        out, "reshape_4d_to_1d_i32", "i32",
        f"{d4.reshape(24).shape}", d4.reshape(24).tobytes(),
    )
    emit(
        out, "reshape_4d_to_3d_i32", "i32",
        f"{d4.reshape(4, 3, 2).shape}", d4.reshape(4, 3, 2).tobytes(),
    )
    vf = Array([1.5, -2.5, 3.0, 0.25]).astype(f32)
    emit(
        out, "view_f32_t", "f32",
        f"{vf.reshape(2, 2).T.shape}", vf.reshape(2, 2).T.tobytes(),
    )
    vu = Array([1, 2, 3, 4, 5, 6]).astype(u8)
    emit(
        out, "view_u8_t", "u8",
        f"{vu.reshape(3, 2).T.shape}", vu.reshape(3, 2).T.tobytes(),
    )
    vb = Array([True, False, False, True])
    emit(
        out, "view_bool_t", "bool",
        f"{vb.reshape(2, 2).T.shape}", vb.reshape(2, 2).T.tobytes(),
    )
    fm = Mat23((1.0, 2.0, 3.0), (4.0, 5.0, 6.0))
    emit(out, "fixed_t", "f64", f"{fm.T.shape}", fm.T.tobytes())
    emit(
        out, "fixed_reshape_2d", "f64",
        f"{fm.reshape(3, 2).shape}", fm.reshape(3, 2).tobytes(),
    )
    emit(out, "fixed_reshape_1d", "f64", f"{fm.reshape(6).shape}", fm.reshape(6).tobytes())
    z03 = Array.zeros((0, 3))
    emit(out, "zero_03_to_0", "f64", f"{z03.reshape(0).shape}", z03.reshape(0).tobytes())
    emit(out, "zero_03_to_05", "f64", f"{z03.reshape(0, 5).shape}", z03.reshape(0, 5).tobytes())
    emit(out, "zero_03_t", "f64", f"{z03.T.shape}", z03.T.tobytes())
    z20 = Array.zeros((2, 0), i64)
    emit(out, "zero_20_to_0", "i64", f"{z20.reshape(0).shape}", z20.reshape(0).tobytes())
    emit(
        out, "zero_20_to_020", "i64",
        f"{z20.reshape(0, 2, 0).shape}", z20.reshape(0, 2, 0).tobytes(),
    )
    emit(out, "zero_20_t", "i64", f"{z20.T.shape}", z20.T.tobytes())
    z0 = Array.zeros(0, i32)
    emit(out, "zero_0_to_03", "i32", f"{z0.reshape(0, 3).shape}", z0.reshape(0, 3).tobytes())
    emit(
        out, "zero_0_to_203", "i32",
        f"{z0.reshape(2, 0, 3).shape}", z0.reshape(2, 0, 3).tobytes(),
    )


def run_view_chains_and_mutations(out: InOut[list[u8]]) -> None:
    v24 = Array.arange(24).astype(f64)
    m23 = Array([[10, 20, 30], [40, 50, 60]])
    emit(
        out, "chain_reshape_t", "f64",
        f"{v24.reshape(6, 4).T.shape}", v24.reshape(6, 4).T.tobytes(),
    )
    emit(
        out, "chain_t_copy_reshape_1d", "i64",
        f"{m23.T.copy().reshape(6).shape}", m23.T.copy().reshape(6).tobytes(),
    )
    emit(
        out, "chain_t_copy_reshape_2d", "i64",
        f"{m23.T.copy().reshape(2, 3).shape}", m23.T.copy().reshape(2, 3).tobytes(),
    )
    g45 = Array.arange(20).astype(f64).reshape(4, 5).copy()
    emit(
        out, "slice_rev_stride_t", "f64",
        f"{g45[::-1, ::2].T.shape}", g45[::-1, ::2].T.tobytes(),
    )
    emit(
        out, "slice_sub_stride_t", "f64",
        f"{g45[1:4, 1::2].T.shape}", g45[1:4, 1::2].T.tobytes(),
    )
    emit(
        out, "slice_rev_stride_t_copy_reshape", "f64",
        f"{g45[::-1, ::2].T.copy().reshape(2, 6).shape}",
        g45[::-1, ::2].T.copy().reshape(2, 6).tobytes(),
    )
    emit(
        out, "expr_reshape_t", "f64",
        f"{(g45 + 1.5).reshape(5, 4).T.shape}", (g45 + 1.5).reshape(5, 4).T.tobytes(),
    )
    p = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    p.T[0, 1] = 50.0
    emit(out, "mut_t_elem_parent", "f64", f"{p.shape}", p.tobytes())
    emit(out, "mut_t_elem_view", "f64", f"{p.T.shape}", p.T.tobytes())
    p[0, 2] = 99.0
    emit(out, "mut_parent_in_t", "f64", f"{p.T.shape}", p.T.tobytes())
    p.T[1, :] += 10.0
    emit(out, "mut_t_slice_add_parent", "f64", f"{p.shape}", p.tobytes())
    cp = p.T.copy()
    cp[0, 0] = -999.0
    emit(out, "copy_t_parent_unchanged", "f64", f"{p.shape}", p.tobytes())
    emit(out, "copy_t_copy_changed", "f64", f"{cp.shape}", cp.tobytes())
    flat = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    flat.reshape(2, 3)[1, :] = -1.0
    emit(out, "mut_reshape_row_parent", "f64", f"{flat.shape}", flat.tobytes())
    flat[2] = 42.0
    emit(
        out, "mut_parent_in_reshape", "f64",
        f"{flat.reshape(2, 3).shape}", flat.reshape(2, 3).tobytes(),
    )
    set_00(flat.reshape(3, 2).T, 77.0)
    emit(out, "mut_inout_reshape_t_parent", "f64", f"{flat.shape}", flat.tobytes())
    flat_cp = flat.reshape(2, 3).copy()
    flat_cp[0, 0] = -555.0
    emit(out, "copy_reshape_parent_unchanged", "f64", f"{flat.shape}", flat.tobytes())
    emit(out, "copy_reshape_copy_changed", "f64", f"{flat_cp.shape}", flat_cp.tobytes())


def run_masked_stores(out: InOut[list[u8]]) -> None:
    s1 = Array([1.0, -2.0, 3.0, -4.0, 5.0])
    s1[s1 < 0.0] = [20.0, 40.0]
    emit(out, "store_1d_list_lit", "f64", f"{s1.shape}", s1.tobytes())
    vals = [7.0, 8.0]
    s1[Array([True, False, False, True, False])] = vals
    emit(out, "store_1d_list_var", "f64", f"{s1.shape}", s1.tobytes())
    s1[s1 > 10.0] = [0.5]
    emit(out, "store_1d_list_single_bcast", "f64", f"{s1.shape}", s1.tobytes())
    empty_l: list[f64] = []
    s1[s1 > 100.0] = empty_l
    emit(out, "store_1d_all_false_empty", "f64", f"{s1.shape}", s1.tobytes())
    s1[Array([True, True, True, True, True])] = [1.0, 2.0, 3.0, 4.0, 5.0]
    emit(out, "store_1d_all_true", "f64", f"{s1.shape}", s1.tobytes())
    si = Array([10, 20, 30, 40])
    si[si >= 20] = [1, 2, 3]
    emit(out, "store_1d_i64_list", "i64", f"{si.shape}", si.tobytes())
    su = Array([1, 2, 3, 4]).astype(u8)
    su[su > u8(2)] = [u8(9), u8(8)]
    emit(out, "store_1d_u8_list", "u8", f"{su.shape}", su.tobytes())
    sb = Array([True, False, True, False])
    sb[~sb] = [True, True]
    emit(out, "store_1d_bool_list", "bool", f"{sb.shape}", sb.tobytes())
    s2 = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    s2[s2 % 2.0 == 0.0] = [10.0, 20.0, 30.0]
    emit(out, "store_2d_elem_list", "f64", f"{s2.shape}", s2.tobytes())
    s2[Array([True, False])] = [[9.0, 8.0, 7.0]]
    emit(out, "store_2d_row_nested_lit", "f64", f"{s2.shape}", s2.tobytes())
    r2 = [[-1.0, -2.0, -3.0], [-4.0, -5.0, -6.0]]
    s2[Array([True, True])] = r2
    emit(out, "store_2d_row_nested_var", "f64", f"{s2.shape}", s2.tobytes())
    s2[Array([True, False])] = [100.0, 200.0, 300.0]
    emit(out, "store_2d_row_bcast_1d", "f64", f"{s2.shape}", s2.tobytes())
    s3 = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])
    s3[s3 > 4] = [50, 60, 70, 80]
    emit(out, "store_3d_elem_list", "i64", f"{s3.shape}", s3.tobytes())
    s3[Array([False, True])] = [[[11, 12], [13, 14]]]
    emit(out, "store_3d_row_nested_list", "i64", f"{s3.shape}", s3.tobytes())
    sv = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    sv[::2][Array([True, False, True])] = [10.0, 30.0]
    emit(out, "store_slice_mask_list", "f64", f"{sv.shape}", sv.tobytes())
    sm = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    sm.T[Array([True, False, True])] = [[11.0, 14.0], [13.0, 16.0]]
    emit(out, "store_transpose_row_mask_list", "f64", f"{sm.shape}", sm.tobytes())
    sm2 = Array([[1.0, 2.0], [3.0, 4.0]])
    sm2.T[sm2.T > 2.0] = [30.0, 40.0]
    emit(out, "store_transpose_elem_mask_list", "f64", f"{sm2.shape}", sm2.tobytes())


def run_masked_powers(out: InOut[list[u8]]) -> None:
    p1 = Array([2.0, -2.0, 0.0, 4.0, 9.0, nan])
    p1[Array([True, False, False, False, False, False])] **= 3.0
    p1[Array([False, True, False, False, False, False])] **= 0.0
    p1[Array([False, False, True, False, False, False])] **= 0.0
    p1[Array([False, False, False, True, False, False])] **= -1.0
    p1[Array([False, False, False, False, True, False])] **= 0.5
    p1[Array([False, False, False, False, False, True])] **= 0.0
    emit(out, "pow_1d_f64_edges", "f64", f"{p1.shape}", p1.tobytes())
    pf = Array([-4.0, 4.0])
    pf[pf < 0.0] **= 0.5
    emit(out, "pow_1d_neg_frac", "f64", f"{pf.shape}", pf.tobytes())
    pa = Array([2.0, 3.0, 4.0, 5.0])
    pa[Array([True, False, True, False])] **= Array([3.0, 0.5])
    emit(out, "pow_1d_array_rhs", "f64", f"{pa.shape}", pa.tobytes())
    pf32 = Array([2.0, 4.0, 9.0]).astype(f32)
    pf32[pf32 > f32(2.0)] **= f32(0.5)
    emit(out, "pow_1d_f32", "f32", f"{pf32.shape}", pf32.tobytes())
    pi64 = Array([0, -2, 3, 5])
    pi64[Array([True, True, False, True])] **= Array([0, 3, 2])
    emit(out, "pow_1d_i64_arr", "i64", f"{pi64.shape}", pi64.tobytes())
    pi32 = Array([2, -3, 4]).astype(i32)
    pi32[pi32 != i32(0)] **= i32(2)
    emit(out, "pow_1d_i32", "i32", f"{pi32.shape}", pi32.tobytes())
    pu8 = Array([2, 3, 4]).astype(u8)
    pu8[pu8 > u8(2)] **= u8(3)
    emit(out, "pow_1d_u8", "u8", f"{pu8.shape}", pu8.tobytes())
    p2 = Array([[1.0, 2.0], [3.0, 4.0]])
    p2[p2 > 1.5] **= 2.0
    p2[Array([True, False])] **= Array([[3.0, 2.0]])
    emit(out, "pow_2d_elem_and_row", "f64", f"{p2.shape}", p2.tobytes())
    p3 = Array([[[2, 3], [4, 5]], [[6, 7], [8, 9]]])
    p3[p3 % 2 == 0] **= 2
    emit(out, "pow_3d_i64", "i64", f"{p3.shape}", p3.tobytes())
    p1_af = Array([1.0, 2.0])
    p1_af[p1_af > 10.0] **= 2.0
    emit(out, "pow_all_false", "f64", f"{p1_af.shape}", p1_af.tobytes())
    pv = Array([2.0, 3.0, 4.0, 5.0])
    pv[::2][Array([True, True])] **= 3.0
    emit(out, "pow_slice_view", "f64", f"{pv.shape}", pv.tobytes())
    pm = Array([[2.0, 3.0], [4.0, 5.0]])
    pm.T[pm.T > 2.0] **= 2.0
    emit(out, "pow_transpose_view", "f64", f"{pm.shape}", pm.tobytes())


def main() -> Raises[None, OSError]:
    out: list[u8] = []
    run_views(out)
    run_view_chains_and_mutations(out)
    run_masked_stores(out)
    run_masked_powers(out)
    Array(out).tofile("out.bin")
"#;

/// Baryon program exercising `ReshapeSize` and masked-store length-mismatch runtime panics.
const PANIC_PROGRAM: &str = r#"import sys


def main() -> None:
    case = sys.argv[1].copy()
    a = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    if case == "reshape_mismatch_larger":
        print(a.reshape(4, 2))
    elif case == "reshape_mismatch_zero":
        print(Array([1.0, 2.0]).reshape(0, 2))
    elif case == "reshape_empty_nonzero":
        print(Array.zeros(0).reshape(2, 3))
    elif case == "reshape_negative_pair":
        print(a.reshape(-2, -3))
    elif case == "reshape_negative_var":
        k = -1
        print(Array([1.0, 2.0, 3.0]).reshape(3, k))
    elif case == "store_1d_len_short":
        x = Array([1.0, 2.0, 3.0])
        x[Array([True, True, True])] = [1.0, 2.0]
    elif case == "store_1d_len_long":
        x = Array([1.0, 2.0, 3.0])
        x[Array([True, False, True])] = [1.0, 2.0, 3.0]
    elif case == "store_2d_row_cols":
        m = Array([[1, 2, 3], [4, 5, 6]])
        m[Array([True, False])] = [[1, 2]]
    elif case == "store_mask_len":
        x = Array([1.0, 2.0, 3.0])
        x[Array([True, False])] = [1.0]
    else:
        x = Array([1.0, 2.0, 3.0])
        x[Array([True, True, True])] **= Array([2.0, 3.0])
"#;

/// Runs all `.T`, `reshape`, masked list store, masked `**=`, and panic oracle cases.
#[test]
fn views_and_masked_stores_match_numpy() {
    let mut results = run_suite_cases("views_and_stores", "oracle_arrays_views", PROGRAM)
        .expect("run views_and_stores oracle program");
    let panic_cases = [
        (
            "reshape_mismatch_larger",
            "cannot reshape an array of size 6 into a shape of 8 elements",
        ),
        (
            "reshape_mismatch_zero",
            "cannot reshape an array of size 2 into a shape of 0 elements",
        ),
        (
            "reshape_empty_nonzero",
            "cannot reshape an array of size 0 into a shape of 6 elements",
        ),
        (
            "reshape_negative_pair",
            "cannot reshape an array of size 6: a length of the new shape is negative, or the lengths' product does not fit in an int",
        ),
        (
            "reshape_negative_var",
            "cannot reshape an array of size 3: a length of the new shape is negative, or the lengths' product does not fit in an int",
        ),
        (
            "store_1d_len_short",
            "array lengths differ in dimension 0: 3 and 2",
        ),
        (
            "store_1d_len_long",
            "array lengths differ in dimension 0: 2 and 3",
        ),
        (
            "store_2d_row_cols",
            "array lengths differ in dimension 1: 3 and 2",
        ),
        (
            "store_mask_len",
            "array lengths differ in dimension 0: 3 and 2",
        ),
        (
            "pow_store_len_mismatch",
            "array lengths differ in dimension 0: 3 and 2",
        ),
    ];
    let panics = check_panic_cases("oracle_arrays_views_panics", PANIC_PROGRAM, &panic_cases)
        .expect("run views_and_stores panic cases");
    results.extend(panics);
    assert_oracle_results("arrays::views_and_stores", KNOWN, &results);
}
