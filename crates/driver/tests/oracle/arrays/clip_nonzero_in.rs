//! Differential checks against `NumPy` 2.5.5 for one-bound and keyword `clip` (`#724`),
//! arbitrary-rank `nonzero` (`#725`), and `x in a` / `x not in a` (`#726`).

use super::run_suite_cases;
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches in [`clip_nonzero_and_membership_match_numpy`].
const KNOWN: &[KnownMismatch] = &[
    KnownMismatch {
        case: "clip_pos_one",
        roadmap: "1.9.952",
        summary: "one-bound clip(min) keeps element -0.0 instead of bound +0.0 on ties",
    },
    KnownMismatch {
        case: "clip_pos_lo_none",
        roadmap: "1.9.952",
        summary: "one-bound clip(min, None) keeps element -0.0 instead of bound +0.0 on ties",
    },
    KnownMismatch {
        case: "clip_kw_min_only",
        roadmap: "1.9.952",
        summary: "one-bound clip(min=...) keeps element -0.0 instead of bound +0.0 on ties",
    },
    KnownMismatch {
        case: "clip_kw_max_none",
        roadmap: "1.9.952",
        summary: "one-bound clip(min=..., max=None) keeps -0.0 instead of bound +0.0 on ties",
    },
    KnownMismatch {
        case: "clip_one_max_neg0",
        roadmap: "1.9.952",
        summary: "one-bound clip(None, -0.0) keeps +0.0 instead of bound -0.0 on ties",
    },
    KnownMismatch {
        case: "clip_one_max_pos0",
        roadmap: "1.9.952",
        summary: "one-bound clip(None, +0.0) keeps -0.0 instead of bound +0.0 on ties",
    },
    KnownMismatch {
        case: "clip_f32_min",
        roadmap: "1.9.952",
        summary: "one-bound f32 clip(min) keeps element -0.0 instead of bound +0.0 on ties",
    },
];

/// Baryon program exercising `clip`, `nonzero`, and `in` / `not in` across ranks, edge floats,
/// dtypes, views, and empty arrays, emitting exact `dtype`, `shape`, and `.tobytes()` records.
const PROGRAM: &str = r#"from math import inf, nan


def e_nz1(out: InOut[list[u8]], tag: str, nz: tuple[Array[i64, 1]]) -> None:
    emit(out, f"{tag}_d0", "i64", f"{nz[0].shape}", nz[0].tobytes())


def e_nz2(
    out: InOut[list[u8]], tag: str, nz: tuple[Array[i64, 1], Array[i64, 1]]
) -> None:
    emit(out, f"{tag}_d0", "i64", f"{nz[0].shape}", nz[0].tobytes())
    emit(out, f"{tag}_d1", "i64", f"{nz[1].shape}", nz[1].tobytes())


def e_nz3(
    out: InOut[list[u8]],
    tag: str,
    nz: tuple[Array[i64, 1], Array[i64, 1], Array[i64, 1]],
) -> None:
    emit(out, f"{tag}_d0", "i64", f"{nz[0].shape}", nz[0].tobytes())
    emit(out, f"{tag}_d1", "i64", f"{nz[1].shape}", nz[1].tobytes())
    emit(out, f"{tag}_d2", "i64", f"{nz[2].shape}", nz[2].tobytes())


def e_nz4(
    out: InOut[list[u8]],
    tag: str,
    nz: tuple[Array[i64, 1], Array[i64, 1], Array[i64, 1], Array[i64, 1]],
) -> None:
    emit(out, f"{tag}_d0", "i64", f"{nz[0].shape}", nz[0].tobytes())
    emit(out, f"{tag}_d1", "i64", f"{nz[1].shape}", nz[1].tobytes())
    emit(out, f"{tag}_d2", "i64", f"{nz[2].shape}", nz[2].tobytes())
    emit(out, f"{tag}_d3", "i64", f"{nz[3].shape}", nz[3].tobytes())


def eb(out: InOut[list[u8]], tag: str, flag: bool) -> None:
    emit(out, tag, "bool", "()", Array([flag]).tobytes())


def run_clip_f64(out: InOut[list[u8]]) -> None:
    a = Array([-inf, -3.5, -0.0, 0.0, 0.5, 2.5, inf, nan])
    c1 = a.clip(-1.0, 1.5)
    emit(out, "clip_pos_both", "f64", f"{c1.shape}", c1.tobytes())
    c2 = a.clip(0.0)
    emit(out, "clip_pos_one", "f64", f"{c2.shape}", c2.tobytes())
    c3 = a.clip(0.0, None)
    emit(out, "clip_pos_lo_none", "f64", f"{c3.shape}", c3.tobytes())
    c4 = a.clip(None, 1.0)
    emit(out, "clip_pos_none_hi", "f64", f"{c4.shape}", c4.tobytes())
    cp = a.clip()
    emit(out, "clip_copy", "f64", f"{cp.shape}", cp.tobytes())
    cp[0] = 42.0
    emit(out, "clip_copy_parent_unchanged", "f64", f"{a.shape}", a.tobytes())
    c5 = a.clip(min=-1.0, max=1.5)
    emit(out, "clip_kw_both", "f64", f"{c5.shape}", c5.tobytes())
    c6 = a.clip(max=1.5, min=-1.0)
    emit(out, "clip_kw_swapped", "f64", f"{c6.shape}", c6.tobytes())
    c7 = a.clip(min=0.0)
    emit(out, "clip_kw_min_only", "f64", f"{c7.shape}", c7.tobytes())
    c8 = a.clip(max=1.0)
    emit(out, "clip_kw_max_only", "f64", f"{c8.shape}", c8.tobytes())
    c9 = a.clip(-1.0, max=1.5)
    emit(out, "clip_mixed_pos_kw", "f64", f"{c9.shape}", c9.tobytes())
    c10 = a.clip(min=None, max=1.0)
    emit(out, "clip_kw_min_none", "f64", f"{c10.shape}", c10.tobytes())
    c11 = a.clip(min=0.0, max=None)
    emit(out, "clip_kw_max_none", "f64", f"{c11.shape}", c11.tobytes())
    c12 = a.clip(min=None, max=None)
    emit(out, "clip_kw_none_none", "f64", f"{c12.shape}", c12.tobytes())
    lo_hi = Array([-5.0, 0.5, 5.0, nan])
    emit(out, "clip_lo_gt_hi", "f64", f"{lo_hi.clip(2.0, -1.0).shape}",
         lo_hi.clip(2.0, -1.0).tobytes())
    lhk = Array([-5.0, 0.5, 5.0]).clip(min=2.0, max=-1.0)
    emit(out, "clip_lo_gt_hi_kw", "f64", f"{lhk.shape}", lhk.tobytes())
    sz = Array([-0.0, 0.0, -1.0, 1.0])
    emit(out, "clip_neg_zero_bounds", "f64", f"{sz.clip(-0.0, -0.0).shape}",
         sz.clip(-0.0, -0.0).tobytes())
    emit(out, "clip_pos_zero_bound", "f64", f"{sz.clip(0.0, 1.0).shape}",
         sz.clip(0.0, 1.0).tobytes())
    emit(out, "clip_one_max_neg0", "f64", f"{sz.clip(None, -0.0).shape}",
         sz.clip(None, -0.0).tobytes())
    emit(out, "clip_one_max_pos0", "f64", f"{sz.clip(max=0.0).shape}",
         sz.clip(max=0.0).tobytes())
    nf = Array([-inf, 0.0, 5.0])
    emit(out, "clip_nan_lo", "f64", f"{nf.clip(nan, 2.0).shape}", nf.clip(nan, 2.0).tobytes())
    emit(out, "clip_nan_hi", "f64", f"{nf.clip(0.0, nan).shape}", nf.clip(0.0, nan).tobytes())
    emit(out, "clip_nan_kw_min", "f64", f"{nf.clip(min=nan).shape}", nf.clip(min=nan).tobytes())
    emit(out, "clip_nan_kw_max", "f64", f"{nf.clip(max=nan).shape}", nf.clip(max=nan).tobytes())
    ib = Array([-inf, -1.0, 1.0, inf])
    emit(out, "clip_inf_bounds", "f64", f"{ib.clip(-inf, inf).shape}",
         ib.clip(-inf, inf).tobytes())
    emit(out, "clip_inf_crossed", "f64", f"{ib.clip(inf, -inf).shape}",
         ib.clip(inf, -inf).tobytes())


def run_clip_dtypes_and_ranks(out: InOut[list[u8]]) -> None:
    ni64 = Array([-10, 0, 5, 20])
    emit(out, "clip_i64_int", "i64", f"{ni64.clip(-2, 10).shape}", ni64.clip(-2, 10).tobytes())
    emit(out, "clip_i64_min", "i64", f"{ni64.clip(min=0).shape}", ni64.clip(min=0).tobytes())
    r_f1 = ni64.clip(None, 4.5)
    emit(out, "clip_i64_none_float", "f64", f"{r_f1.shape}", r_f1.tobytes())
    r_f2 = ni64.clip(min=2.5)
    emit(out, "clip_i64_min_float", "f64", f"{r_f2.shape}", r_f2.tobytes())
    ni32 = Array([-10, 0, 5, 20]).astype(i32)
    r32_a = ni32.clip(i32(-2), i32(10))
    emit(out, "clip_i32_bounds", "i32", f"{r32_a.shape}", r32_a.tobytes())
    r32_b = ni32.clip(max=i32(4))
    emit(out, "clip_i32_max", "i32", f"{r32_b.shape}", r32_b.tobytes())
    r32_c = ni32.clip(None, 4.5)
    emit(out, "clip_i32_float_promo", "f64", f"{r32_c.shape}", r32_c.tobytes())
    nu8 = Array([0, 5, 10, 250]).astype(u8)
    ru8_a = nu8.clip(u8(3), u8(200))
    emit(out, "clip_u8_bounds", "u8", f"{ru8_a.shape}", ru8_a.tobytes())
    ru8_b = nu8.clip(min=u8(8))
    emit(out, "clip_u8_min", "u8", f"{ru8_b.shape}", ru8_b.tobytes())
    ru8_c = nu8.clip(max=u8(10))
    emit(out, "clip_u8_max", "u8", f"{ru8_c.shape}", ru8_c.tobytes())
    nf32 = Array([-3.5, -0.0, 0.0, 1.5, inf, nan]).astype(f32)
    rf32_a = nf32.clip(f32(-1.0), f32(1.0))
    emit(out, "clip_f32_bounds", "f32", f"{rf32_a.shape}", rf32_a.tobytes())
    rf32_b = nf32.clip(min=f32(0.0))
    emit(out, "clip_f32_min", "f32", f"{rf32_b.shape}", rf32_b.tobytes())
    g2 = Array([[1.0, 5.0, -3.0], [0.5, -0.0, nan]])
    emit(out, "clip_2d", "f64", f"{g2.clip(0.0, 2.0).shape}", g2.clip(0.0, 2.0).tobytes())
    emit(out, "clip_2d_t", "f64", f"{g2.T.clip(0.0, 2.0).shape}", g2.T.clip(0.0, 2.0).tobytes())
    gs = g2[::-1, ::2].clip(min=0.0)
    emit(out, "clip_2d_strided", "f64", f"{gs.shape}", gs.tobytes())
    g3 = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])
    emit(out, "clip_3d_i64", "i64", f"{g3.clip(2, 6).shape}", g3.clip(2, 6).tobytes())
    e1 = Array.zeros(0).clip(0.0, 1.0)
    emit(out, "clip_empty_1d", "f64", f"{e1.shape}", e1.tobytes())
    e2 = Array.zeros((0, 3), i32).clip(min=i32(1))
    emit(out, "clip_empty_2d_i32", "i32", f"{e2.shape}", e2.tobytes())
    e3 = Array.zeros((2, 0)).clip()
    emit(out, "clip_empty_2d_copy", "f64", f"{e3.shape}", e3.tobytes())


def run_nonzero(out: InOut[list[u8]]) -> None:
    e_nz1(out, "nz_1d_f64", Array([0.0, -0.0, 3.0, nan, inf, -inf, 5e-324]).nonzero())
    e_nz1(out, "nz_1d_f32", Array([0.0, -0.0, 1.5, nan]).astype(f32).nonzero())
    e_nz1(out, "nz_1d_i64", Array([0, -5, 0, 7]).nonzero())
    e_nz1(out, "nz_1d_i32", Array([0, 1, 0, -2]).astype(i32).nonzero())
    e_nz1(out, "nz_1d_u8", Array([0, 1, 0, 255]).astype(u8).nonzero())
    e_nz1(out, "nz_1d_bool", Array([False, True, False, True]).nonzero())
    e_nz2(out, "nz_2d_f64", Array([[0.0, -0.0, 1.5], [nan, 0.0, -inf]]).nonzero())
    e_nz2(out, "nz_2d_all_zero", Array.zeros((2, 3), i32).nonzero())
    e_nz2(out, "nz_2d_all_nz", Array([[1, 2], [3, 4]]).nonzero())
    e_nz3(
        out, "nz_3d_bool",
        Array([[[False, True], [False, False]], [[True, False], [False, True]]]).nonzero(),
    )
    e_nz1(out, "nz_empty_1d", Array.zeros(0).nonzero())
    e_nz2(out, "nz_empty_2d", Array.zeros((0, 3), i64).nonzero())
    e_nz3(out, "nz_empty_3d", Array.zeros((2, 0, 3), bool).nonzero())
    s3 = Array.zeros((2, 2, 2), u8)
    s3[1, 0, 1] = u8(9)
    e_nz3(out, "nz_3d_single", s3.nonzero())
    d4 = Array.zeros((2, 2, 2, 2), i32)
    d4[0, 1, 0, 1] = i32(-3)
    d4[1, 0, 1, 0] = i32(7)
    e_nz4(out, "nz_4d_i32", d4.nonzero())
    nz_m = Array([[0.0, 1.0, 0.0], [-0.0, 2.0, 3.0], [4.0, 0.0, -0.0]])
    e_nz2(out, "nz_2d_t", nz_m.T.nonzero())
    e_nz2(out, "nz_2d_strided", nz_m[::-1, ::2].nonzero())
    nz_c = Array.arange(12).reshape(2, 2, 3).copy()
    e_nz3(out, "nz_3d_strided", nz_c[:, ::-1, ::2].nonzero())


def run_membership(out: InOut[list[u8]]) -> None:
    i64_max = 9223372036854775807
    i64_min = -i64_max - 1
    ai64 = Array([i64_min, 0, i64_max])
    eb(out, "in_i64_min", i64_min in ai64)
    eb(out, "in_i64_max", i64_max in ai64)
    eb(out, "in_i64_miss", 1 in ai64)
    eb(out, "notin_i64_miss", 1 not in ai64)
    ai32 = Array([-10, 5, 42]).astype(i32)
    eb(out, "in_i32_hit", i32(5) in ai32)
    eb(out, "notin_i32_miss", i32(99) not in ai32)
    eb(out, "in_i32_int_promo", 5 in ai32)
    au8 = Array([0, 12, 255]).astype(u8)
    neg = -1
    over = 300
    eb(out, "in_u8_255", u8(255) in au8)
    eb(out, "in_u8_neg", neg in au8)
    eb(out, "in_u8_over", over in au8)
    eb(out, "notin_u8_255", 255 not in au8)
    af64 = Array([0.0, 2.0, -inf, inf, nan])
    eb(out, "in_neg_zero_in_pos_zero", -0.0 in Array([0.0]))
    eb(out, "in_pos_zero_in_neg_zero", 0.0 in Array([-0.0]))
    eb(out, "in_nan_in_nan", nan in Array([nan, 1.0]))
    eb(out, "notin_nan_in_nan", nan not in Array([nan, 1.0]))
    eb(out, "in_inf", inf in af64)
    eb(out, "in_neg_inf", -inf in af64)
    eb(out, "in_int_in_f64", 2 in af64)
    eb(out, "in_float_in_i64", 2.0 in Array([1, 2]))
    eb(out, "in_frac_in_i64", 2.5 in Array([1, 2]))
    af32 = Array([0.1, 0.5]).astype(f32)
    eb(out, "in_f32_exact", f32(0.1) in af32)
    eb(out, "in_f32_f64_lit", 0.5 in af32)
    eb(out, "in_f32_nan", nan in Array([nan]).astype(f32))
    ab = Array([False, True])
    eb(out, "in_bool_true", True in ab)
    eb(out, "notin_bool_false", False not in Array([True, True]))
    eb(out, "in_zero_in_bool", 0 in ab)
    m2 = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    eb(out, "in_slice_miss", 4.0 in m2[0, :])
    eb(out, "in_slice_hit", 3.0 in m2[0, :])
    eb(out, "in_transpose", 5.0 in m2.T)
    eb(out, "in_reshape", 6.0 in m2.reshape(3, 2))
    eb(out, "in_strided_miss", 2.0 in m2[::-1, ::2])
    d3_in = Array.arange(8).reshape(2, 2, 2).copy()
    eb(out, "in_3d_hit", 7 in d3_in)
    eb(out, "notin_3d_miss", 8 not in d3_in)
    d4_in = Array.arange(16).astype(i32).reshape(2, 2, 2, 2).copy()
    eb(out, "in_4d_i32_hit", i32(15) in d4_in)
    eb(out, "notin_4d_i32_miss", i32(16) not in d4_in)
    e0_f = Array.zeros(0)
    eb(out, "in_empty_1d", 0.0 in e0_f)
    eb(out, "notin_empty_1d", 0.0 not in e0_f)
    eb(out, "notin_empty_nan", nan not in e0_f)
    eb(out, "in_empty_2d_i64", 0 in Array.zeros((0, 3), i64))
    eb(out, "in_empty_2d_bool", False in Array.zeros((2, 0), bool))


def main() -> Raises[None, OSError]:
    out: list[u8] = []
    run_clip_f64(out)
    run_clip_dtypes_and_ranks(out)
    run_nonzero(out)
    run_membership(out)
    Array(out).tofile("out.bin")
"#;

/// Runs all one-bound/keyword `clip`, arbitrary-rank `nonzero`, and `in` / `not in` oracle cases.
#[test]
fn clip_nonzero_and_membership_match_numpy() {
    let results = run_suite_cases("clip_nonzero_in", "oracle_arrays_clip_nz_in", PROGRAM)
        .expect("run clip_nonzero_in oracle program");
    assert_oracle_results("arrays::clip_nonzero_in", KNOWN, &results);
}
