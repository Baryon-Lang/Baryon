//! Differential checks against `NumPy` 2.5.5 for `prod`, `keepdims`, and tuple-axis reductions
//! (`#707`, `#714`, `#715`), alongside `sum`, `min`, `max`, `mean`, `any`, and `all`.

use super::{check_panic_cases, run_suite_cases};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches in [`reductions_prod_keepdims_and_tuple_axes_match_numpy`].
const KNOWN: &[KnownMismatch] = &[];

/// Baryon program exercising `prod`, `sum`, `min`, `max`, `mean`, `any`, and `all` across ranks
/// `1..=4`, single and tuple axes, `keepdims=True`/`False`, views, empty zero-length axes,
/// multiple dtypes, and special IEEE float values.
const PROGRAM: &str = r#"from math import inf, nan


Cube = Fixed[f64, (2, 2, 3)]


def eb(out: InOut[list[u8]], tag: str, v: bool) -> None:
    emit(out, tag, "bool", "()", Array([v]).tobytes())


def ei(out: InOut[list[u8]], tag: str, v: int) -> None:
    emit(out, tag, "i64", "()", Array([v]).tobytes())


def ef(out: InOut[list[u8]], tag: str, v: f64) -> None:
    emit(out, tag, "f64", "()", Array([v]).tobytes())


def ef32(out: InOut[list[u8]], tag: str, v: f32) -> None:
    emit(out, tag, "f32", "()", Array([v]).tobytes())


def build_2d() -> Array[f64, 2]:
    a2 = Array.zeros((3, 12))
    for i in range(3):
        for j in range(12):
            adj = 0.05 if (i + j) % 3 == 0 else 0.0
            a2[i, j] = 0.85 + 0.03 * i + 0.02 * j - adj
    return a2


def build_3d() -> Array[f64, 3]:
    a3 = Array.zeros((3, 4, 5))
    for i in range(3):
        for j in range(4):
            for k in range(5):
                a3[i, j, k] = 0.7 + 0.05 * i - 0.03 * j + 0.04 * k
    return a3


def build_4d() -> Array[f64, 4]:
    a4 = Array.zeros((2, 3, 2, 4))
    for i in range(2):
        for j in range(3):
            for k in range(2):
                for m in range(4):
                    a4[i, j, k, m] = 0.8 + 0.04 * i + 0.02 * j - 0.03 * k + 0.015 * m
    return a4


def run_1d_and_2d(out: InOut[list[u8]], a2: Array[f64, 2]) -> None:
    v1 = Array([1.5, -2.0, 0.25, -0.0, 3.0, 0.5, 1.25, 0.75, 2.0, 0.125])
    ef(out, "r1_prod", v1.prod())
    ef(out, "r1_sum", v1.sum())
    ef(out, "r1_min", v1.min())
    ef(out, "r1_max", v1.max())
    ef(out, "r1_mean", v1.mean())
    r = v1.prod(keepdims=True)
    emit(out, "r1_prod_kd", "f64", f"{r.shape}", r.tobytes())
    r = v1.sum(keepdims=True)
    emit(out, "r1_sum_kd", "f64", f"{r.shape}", r.tobytes())
    r = v1.min(keepdims=True)
    emit(out, "r1_min_kd", "f64", f"{r.shape}", r.tobytes())
    r = v1.max(keepdims=True)
    emit(out, "r1_max_kd", "f64", f"{r.shape}", r.tobytes())
    r = v1.mean(keepdims=True)
    emit(out, "r1_mean_kd", "f64", f"{r.shape}", r.tobytes())
    ef(out, "r1_prod_ax0", v1.prod(axis=0))
    r = v1.prod(axis=-1, keepdims=True)
    emit(out, "r1_prod_neg1_kd", "f64", f"{r.shape}", r.tobytes())
    r = v1.sum(axis=(0,), keepdims=True)
    emit(out, "r1_sum_tup0_kd", "f64", f"{r.shape}", r.tobytes())
    vi = Array([2, -3, 4, 5])
    ei(out, "r1_i64_prod", vi.prod())
    ei(out, "r1_i64_sum", vi.sum())
    ei(out, "r1_i64_min", vi.min())
    ei(out, "r1_i64_max", vi.max())
    ef(out, "r1_i64_mean", vi.mean())
    vb = Array([True, False, True])
    ei(out, "r1_bool_prod", vb.prod())
    ei(out, "r1_bool_sum", vb.sum())
    eb(out, "r1_bool_min", vb.min())
    eb(out, "r1_bool_max", vb.max())
    eb(out, "r1_bool_any", vb.any())
    eb(out, "r1_bool_all", vb.all())
    ei(out, "r1_bool_tt_prod", Array([True, True]).prod())
    eb(out, "r1_bool_tt_all", Array([True, True]).all())
    eb(out, "r1_bool_ff_any", Array([False, False]).any())
    ef(out, "r2_prod", a2.prod())
    r1 = a2.prod(axis=0)
    emit(out, "r2_prod_ax0", "f64", f"{r1.shape}", r1.tobytes())
    r1 = a2.prod(axis=1)
    emit(out, "r2_prod_ax1", "f64", f"{r1.shape}", r1.tobytes())
    r1 = a2.prod(axis=1, keepdims=False)
    emit(out, "r2_prod_ax1_kf", "f64", f"{r1.shape}", r1.tobytes())
    r1 = a2.prod(axis=-1)
    emit(out, "r2_prod_ax_neg1", "f64", f"{r1.shape}", r1.tobytes())
    r2 = a2.prod(axis=0, keepdims=True)
    emit(out, "r2_prod_ax0_kd", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a2.prod(axis=1, keepdims=True)
    emit(out, "r2_prod_ax1_kd", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a2.prod(keepdims=True)
    emit(out, "r2_prod_kd", "f64", f"{r2.shape}", r2.tobytes())
    r1 = a2.sum(axis=0)
    emit(out, "r2_sum_ax0", "f64", f"{r1.shape}", r1.tobytes())
    r1 = a2.sum(axis=1)
    emit(out, "r2_sum_ax1", "f64", f"{r1.shape}", r1.tobytes())
    ef(out, "r2_sum_tup01", a2.sum(axis=(0, 1)))
    r2 = a2.sum(axis=1, keepdims=True)
    emit(out, "r2_sum_ax1_kd", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a2.min(axis=0, keepdims=True)
    emit(out, "r2_min_ax0_kd", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a2.max(axis=-1, keepdims=True)
    emit(out, "r2_max_neg1_kd", "f64", f"{r2.shape}", r2.tobytes())
    r1 = a2.mean(axis=0)
    emit(out, "r2_mean_ax0", "f64", f"{r1.shape}", r1.tobytes())
    r2 = a2.mean(axis=1, keepdims=True)
    emit(out, "r2_mean_ax1_kd", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a2.mean(axis=(0, 1), keepdims=True)
    emit(out, "r2_mean_tup01_kd", "f64", f"{r2.shape}", r2.tobytes())
    mask2 = a2 > 0.9
    eb(out, "r2_bool_any", mask2.any())
    eb(out, "r2_bool_all", mask2.all())
    ri1 = mask2.prod(axis=0)
    emit(out, "r2_bool_prod_ax0", "i64", f"{ri1.shape}", ri1.tobytes())
    ri2 = mask2.sum(axis=1, keepdims=True)
    emit(out, "r2_bool_sum_ax1_kd", "i64", f"{ri2.shape}", ri2.tobytes())


def run_3d_and_4d(out: InOut[list[u8]], a3: Array[f64, 3], a4: Array[f64, 4]) -> None:
    r2 = a3.prod(axis=0)
    emit(out, "r3_prod_ax0", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a3.prod(axis=1)
    emit(out, "r3_prod_ax1", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a3.prod(axis=-1)
    emit(out, "r3_prod_ax_neg1", "f64", f"{r2.shape}", r2.tobytes())
    r3 = a3.sum(axis=1, keepdims=True)
    emit(out, "r3_sum_ax1_kd", "f64", f"{r3.shape}", r3.tobytes())
    r2 = a3.min(axis=0)
    emit(out, "r3_min_ax0", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a3.max(axis=-2)
    emit(out, "r3_max_ax_neg2", "f64", f"{r2.shape}", r2.tobytes())
    r2 = a3.mean(axis=2)
    emit(out, "r3_mean_ax2", "f64", f"{r2.shape}", r2.tobytes())
    r1 = a3.prod(axis=(0, 2))
    emit(out, "r3_prod_tup02", "f64", f"{r1.shape}", r1.tobytes())
    r1 = a3.prod(axis=(2, 0))
    emit(out, "r3_prod_tup20", "f64", f"{r1.shape}", r1.tobytes())
    r3 = a3.sum(axis=(-1, 0), keepdims=True)
    emit(out, "r3_sum_tup_neg1_0_kd", "f64", f"{r3.shape}", r3.tobytes())
    r1 = a3.min(axis=(0, 1))
    emit(out, "r3_min_tup01", "f64", f"{r1.shape}", r1.tobytes())
    r3 = a3.max(axis=(1, 2), keepdims=True)
    emit(out, "r3_max_tup12_kd", "f64", f"{r3.shape}", r3.tobytes())
    r1 = a3.mean(axis=(0, 1))
    emit(out, "r3_mean_tup01", "f64", f"{r1.shape}", r1.tobytes())
    ef(out, "r3_prod_tup012", a3.prod(axis=(0, 1, 2)))
    r3 = a3.prod(axis=(0, 1, 2), keepdims=True)
    emit(out, "r3_prod_tup012_kd", "f64", f"{r3.shape}", r3.tobytes())
    r1 = a3.sum(axis=(0, 2), keepdims=False)
    emit(out, "r3_sum_tup02_kf", "f64", f"{r1.shape}", r1.tobytes())
    fx = Cube(
        ((1.5, -2.0, 0.5), (0.25, 4.0, -1.0)),
        ((2.0, 0.5, -0.5), (1.0, -1.5, 3.0)),
    )
    ef(out, "rfx_prod", fx.prod())
    fx0 = fx.prod(axis=0)
    emit(out, "rfx_prod_ax0", "f64", f"{fx0.shape}", fx0.reshape(2, 3).tobytes())
    fx2 = fx.sum(axis=(0, 2))
    emit(out, "rfx_sum_tup02", "f64", f"{fx2.shape}", fx2.reshape(2).tobytes())
    ef(out, "r4_prod", a4.prod())
    r2 = a4.prod(axis=(0, 2))
    emit(out, "r4_prod_tup02", "f64", f"{r2.shape}", r2.tobytes())
    r4 = a4.prod(axis=(1, 3), keepdims=True)
    emit(out, "r4_prod_tup13_kd", "f64", f"{r4.shape}", r4.tobytes())
    ef(out, "r4_prod_all", a4.prod(axis=(0, 1, 2, 3)))
    r2 = a4.sum(axis=(0, 3))
    emit(out, "r4_sum_tup03", "f64", f"{r2.shape}", r2.tobytes())
    r4 = a4.sum(axis=(1, 2, 3), keepdims=True)
    emit(out, "r4_sum_tup123_kd", "f64", f"{r4.shape}", r4.tobytes())
    r2 = a4.sum(axis=(-1, 0))
    emit(out, "r4_sum_tup_neg1_0", "f64", f"{r2.shape}", r2.tobytes())
    r4 = a4.min(axis=(0, 2), keepdims=True)
    emit(out, "r4_min_tup02_kd", "f64", f"{r4.shape}", r4.tobytes())
    r2 = a4.max(axis=(1, -1))
    emit(out, "r4_max_tup1_neg1", "f64", f"{r2.shape}", r2.tobytes())
    r1 = a4.mean(axis=(0, 1, 3))
    emit(out, "r4_mean_tup013", "f64", f"{r1.shape}", r1.tobytes())
    a4_i32 = (Array.arange(24).astype(i32) % i32(5) + i32(1)).reshape(2, 2, 2, 3).copy()
    ri32 = a4_i32.prod(axis=(0, 2))
    emit(out, "r4_i32_prod_tup02", "i64", f"{ri32.shape}", ri32.tobytes())
    ri32 = a4_i32.sum(axis=(1, 3))
    emit(out, "r4_i32_sum_tup13", "i64", f"{ri32.shape}", ri32.tobytes())
    a4_u8 = (Array.arange(24) % 3 + 1).astype(u8).reshape(2, 2, 2, 3).copy()
    ru8 = a4_u8.prod(axis=(0, 1))
    emit(out, "r4_u8_prod_tup01", "u64", f"{ru8.shape}", ru8.tobytes())
    ru8 = a4_u8.sum(axis=(2, 3))
    emit(out, "r4_u8_sum_tup23", "u64", f"{ru8.shape}", ru8.tobytes())
    a4_b = (Array.arange(24) % 3 != 0).reshape(2, 2, 2, 3).copy()
    rb = a4_b.prod(axis=(0, 2))
    emit(out, "r4_bool_prod_tup02", "i64", f"{rb.shape}", rb.tobytes())
    rb = a4_b.sum(axis=(1, 3))
    emit(out, "r4_bool_sum_tup13", "i64", f"{rb.shape}", rb.tobytes())
    eb(out, "r4_bool_any", a4_b.any())
    eb(out, "r4_bool_all", a4_b.all())


def run_views_empty_and_edges(
    out: InOut[list[u8]], a2: Array[f64, 2], a3: Array[f64, 3]
) -> None:
    r1 = a2.T.prod(axis=0)
    emit(out, "rv_t_prod_ax0", "f64", f"{r1.shape}", r1.tobytes())
    r2 = a2.T.sum(axis=1, keepdims=True)
    emit(out, "rv_t_sum_ax1_kd", "f64", f"{r2.shape}", r2.tobytes())
    r1 = a2.T.mean(axis=0)
    emit(out, "rv_t_mean_ax0", "f64", f"{r1.shape}", r1.tobytes())
    r1 = a2[::-1, ::2].prod(axis=1)
    emit(out, "rv_slice2_prod_ax1", "f64", f"{r1.shape}", r1.tobytes())
    r2 = a2[::-1, ::2].sum(axis=0, keepdims=True)
    emit(out, "rv_slice2_sum_ax0_kd", "f64", f"{r2.shape}", r2.tobytes())
    r1 = a3[:, ::-1, ::2].sum(axis=(0, 2))
    emit(out, "rv_slice3_sum_tup02", "f64", f"{r1.shape}", r1.tobytes())
    r3 = a3[:, ::-1, ::2].prod(axis=(1, 2), keepdims=True)
    emit(out, "rv_slice3_prod_tup12_kd", "f64", f"{r3.shape}", r3.tobytes())
    flat12 = Array.arange(1, 13).astype(f64) * 0.25
    r1 = flat12.reshape(3, 4).prod(axis=1)
    emit(out, "rv_reshape2_prod_ax1", "f64", f"{r1.shape}", r1.tobytes())
    r3 = flat12.reshape(2, 2, 3).sum(axis=(0, 2), keepdims=True)
    emit(out, "rv_reshape3_sum_tup02_kd", "f64", f"{r3.shape}", r3.tobytes())
    e0 = Array.zeros(0)
    ef(out, "re_0_prod", e0.prod())
    ef(out, "re_0_sum", e0.sum())
    r1 = e0.prod(keepdims=True)
    emit(out, "re_0_prod_kd", "f64", f"{r1.shape}", r1.tobytes())
    r1 = e0.sum(keepdims=True)
    emit(out, "re_0_sum_kd", "f64", f"{r1.shape}", r1.tobytes())
    e0b = Array.zeros(0, bool)
    ei(out, "re_0b_prod", e0b.prod())
    ei(out, "re_0b_sum", e0b.sum())
    eb(out, "re_0b_any", e0b.any())
    eb(out, "re_0b_all", e0b.all())
    e03 = Array.zeros((0, 3))
    r1 = e03.prod(axis=0)
    emit(out, "re_03_prod_ax0", "f64", f"{r1.shape}", r1.tobytes())
    r1 = e03.prod(axis=1)
    emit(out, "re_03_prod_ax1", "f64", f"{r1.shape}", r1.tobytes())
    r2 = e03.sum(axis=0, keepdims=True)
    emit(out, "re_03_sum_ax0_kd", "f64", f"{r2.shape}", r2.tobytes())
    r1 = e03.sum(axis=1)
    emit(out, "re_03_sum_ax1", "f64", f"{r1.shape}", r1.tobytes())
    e203 = Array.zeros((2, 0, 3))
    r2 = e203.prod(axis=1)
    emit(out, "re_203_prod_ax1", "f64", f"{r2.shape}", r2.tobytes())
    r1 = e203.prod(axis=(0, 1))
    emit(out, "re_203_prod_tup01", "f64", f"{r1.shape}", r1.tobytes())
    r1 = e203.prod(axis=(1, 2))
    emit(out, "re_203_prod_tup12", "f64", f"{r1.shape}", r1.tobytes())
    r1 = e203.prod(axis=(0, 2))
    emit(out, "re_203_prod_tup02", "f64", f"{r1.shape}", r1.tobytes())
    r3 = e203.prod(axis=1, keepdims=True)
    emit(out, "re_203_prod_ax1_kd", "f64", f"{r3.shape}", r3.tobytes())
    r1 = e203.sum(axis=(0, 1))
    emit(out, "re_203_sum_tup01", "f64", f"{r1.shape}", r1.tobytes())
    r1 = e203.sum(axis=(1, 2))
    emit(out, "re_203_sum_tup12", "f64", f"{r1.shape}", r1.tobytes())
    r2 = e203.min(axis=2)
    emit(out, "re_203_min_ax2", "f64", f"{r2.shape}", r2.tobytes())
    e20b = Array.zeros((2, 0), bool)
    ri1 = e20b.prod(axis=1)
    emit(out, "re_20b_prod_ax1", "i64", f"{ri1.shape}", ri1.tobytes())
    ri1 = e20b.sum(axis=0)
    emit(out, "re_20b_sum_ax0", "i64", f"{ri1.shape}", ri1.tobytes())
    eb(out, "re_20b_any", e20b.any())
    eb(out, "re_20b_all", e20b.all())
    f32a = Array([[1.25, -0.5, 2.0], [0.5, 4.0, -1.5]]).astype(f32)
    ef32(out, "rf32_prod", f32a.prod())
    rf1 = f32a.prod(axis=1)
    emit(out, "rf32_prod_ax1", "f32", f"{rf1.shape}", rf1.tobytes())
    rf2 = f32a.sum(axis=0, keepdims=True)
    emit(out, "rf32_sum_ax0_kd", "f32", f"{rf2.shape}", rf2.tobytes())
    rf1 = f32a.mean(axis=1)
    emit(out, "rf32_mean_ax1", "f32", f"{rf1.shape}", rf1.tobytes())
    rf1 = f32a.min(axis=0)
    emit(out, "rf32_min_ax0", "f32", f"{rf1.shape}", rf1.tobytes())
    rf1 = f32a.max(axis=1)
    emit(out, "rf32_max_ax1", "f32", f"{rf1.shape}", rf1.tobytes())
    nz_prod = Array([[-0.0, 2.0], [3.0, -0.0]])
    r1 = nz_prod.prod(axis=1)
    emit(out, "rz_prod_ax1", "f64", f"{r1.shape}", r1.tobytes())
    ef(out, "rz_sum_neg0", Array([-0.0, -0.0]).sum())
    all_neg0 = Array.fill((2, 3), -0.0)
    r1 = all_neg0.min(axis=1)
    emit(out, "rz_min_all_neg0", "f64", f"{r1.shape}", r1.tobytes())
    ef(out, "rz_sum_all_neg0", all_neg0.sum(axis=(0, 1)))
    edge = Array([[1.0, nan, 2.0], [inf, -inf, 0.0]])
    r1 = edge.prod(axis=1)
    emit(out, "redge_prod_ax1", "f64", f"{r1.shape}", r1.tobytes())
    r1 = edge.sum(axis=1)
    emit(out, "redge_sum_ax1", "f64", f"{r1.shape}", r1.tobytes())
    r1 = edge.min(axis=1)
    emit(out, "redge_min_ax1", "f64", f"{r1.shape}", r1.tobytes())
    r1 = edge.max(axis=1)
    emit(out, "redge_max_ax1", "f64", f"{r1.shape}", r1.tobytes())
    r1 = edge.mean(axis=1)
    emit(out, "redge_mean_ax1", "f64", f"{r1.shape}", r1.tobytes())
    ef(out, "redge_prod_pos_inf", Array([1.0, inf, 2.0]).prod())
    ef(out, "redge_prod_neg_inf", Array([-2.0, inf]).prod())


def main() -> Raises[None, OSError]:
    out: list[u8] = []
    a2 = build_2d()
    a3 = build_3d()
    a4 = build_4d()
    run_1d_and_2d(out, a2)
    run_3d_and_4d(out, a3, a4)
    run_views_empty_and_edges(out, a2, a3)
    Array(out).tofile("out.bin")
"#;

/// Baryon program checking runtime panics for empty-axis `min` and integer `prod` overflow.
const PANIC_PROGRAM: &str = r#"import sys


def main() -> None:
    case = sys.argv[1].copy()
    if case == "empty_min_axis_panic":
        e = Array.zeros((2, 0, 3))
        print(e.min(axis=(0, 1)))
    else:
        n = Array([4294967296, 4294967296, 3])
        print(n.prod())
"#;

/// Runs all `prod`, `keepdims`, tuple-axis, and reduction oracle cases.
#[test]
fn reductions_prod_keepdims_and_tuple_axes_match_numpy() {
    let mut results = run_suite_cases("reductions", "oracle_arrays_reductions", PROGRAM)
        .expect("run reductions oracle program");
    let panic_cases = [
        ("empty_min_axis_panic", "of an empty array"),
        ("int_prod_overflow_panic", "integer overflow in `*`"),
    ];
    let panics = check_panic_cases(
        "oracle_arrays_reductions_panics",
        PANIC_PROGRAM,
        &panic_cases,
    )
    .expect("run reductions panic cases");
    results.extend(panics);
    assert_oracle_results("arrays::reductions", KNOWN, &results);
}
