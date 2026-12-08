//! Differential oracle tests for `CubicSpline`, `PchipInterpolator`, `Akima1DInterpolator`,
//! and `PPoly` (`roadmap 3.21.2`) against `scipy.interpolate` (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HEX_HELPERS, check_array_bits, check_array_tol, check_eq, check_scalar_bits,
    check_scalar_tol, decode_f64, load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};

/// Known differential mismatches for `CubicSpline`, `PchipInterpolator`, `Akima1DInterpolator`,
/// and `PPoly`.
const KNOWN_CUBIC_PPOLY: &[KnownMismatch] = &[KnownMismatch {
    case: "ppoly_rep_bp",
    roadmap: "1.9.900",
    summary: "PPoly.antiderivative _fix_continuity skips zero-width repeated breakpoints",
}];

/// Baryon helpers shared across `CubicSpline`, Hermite, and `PPoly` oracle programs.
const CUBIC_HELPERS: &str = r#"from math import fabs, nan
from interpolate import Akima1DInterpolator, CubicSpline, PPoly, PchipInterpolator


def emit_arr(tag: str, arr: Array[f64, 1]):
    print(f"CASE\t{tag}\t{arr.size}\t{hex_arr(arr)}")


def emit_mat(tag: str, mat: Array[f64, 2]):
    print(f"CASE\t{tag}\t{mat.size}\t{hex_bytes(mat.tobytes())}")


def emit_val(tag: str, val: f64):
    print(f"CASE\t{tag}\t{hex_f64(val)}")


def eval_cs_all(cs: CubicSpline, qs: Array[f64, 1], nu: int) -> Array[f64, 1]:
    out: Array[f64, 1] = Array.zeros(len(qs))
    for i in range(len(qs)):
        out[i] = cs(qs[i], nu)
    return out
"#;

/// Baryon program exercising `CubicSpline` (`bc_type`, `n=2,3,4`, skewed knots, periodicity,
/// continuity, `derivative`/`antiderivative`, and `mpmath` exact polynomial check).
const CUBIC_PROGRAM: &str = r#"
def run_cs_n2(x2: Array[f64, 1], y2: Array[f64, 1], q2: Array[f64, 1], bc: str):
    cs = CubicSpline(x2, y2, bc_type=bc)
    emit_mat(f"cs_n2_{bc}_c", cs.c)
    emit_arr(f"cs_n2_{bc}_vals", eval_cs_all(cs, q2, 0))
    emit_val(f"cs_n2_{bc}_int", cs.integrate(-0.5, 3.5))


def run_cs_n3(x3: Array[f64, 1], y3: Array[f64, 1], q3: Array[f64, 1], bc: str):
    cs = CubicSpline(x3, y3, bc_type=bc)
    emit_mat(f"cs_n3_{bc}_c", cs.c)
    emit_arr(f"cs_n3_{bc}_vals", eval_cs_all(cs, q3, 0))
    emit_arr(f"cs_n3_{bc}_d1", eval_cs_all(cs, q3, 1))
    emit_val(f"cs_n3_{bc}_int_rev", cs.integrate(4.0, -0.5))


def run_cs_n4(x4: Array[f64, 1], y4: Array[f64, 1], q4: Array[f64, 1], bc: str):
    cs = CubicSpline(x4, y4, bc_type=bc)
    emit_mat(f"cs_n4_{bc}_c", cs.c)
    emit_arr(f"cs_n4_{bc}_vals", eval_cs_all(cs, q4, 0))
    emit_arr(f"cs_n4_{bc}_d2", eval_cs_all(cs, q4, 2))


def run_cs_skew(x_sk: Array[f64, 1], y_sk: Array[f64, 1], q_sk: Array[f64, 1], bc: str):
    cs = CubicSpline(x_sk, y_sk, bc_type=bc)
    emit_mat(f"cs_skew_{bc}_c", cs.c)
    emit_arr(f"cs_skew_{bc}_vals", eval_cs_all(cs, q_sk, 0))
    emit_arr(f"cs_skew_{bc}_d1", eval_cs_all(cs, q_sk, 1))
    emit_arr(f"cs_skew_{bc}_d2", eval_cs_all(cs, q_sk, 2))
    emit_val(f"cs_skew_{bc}_int_oob", cs.integrate(-10.0, 1100.0))
    emit_val(f"cs_skew_{bc}_int_rev", cs.integrate(1040.0, 0.5))


def run_cubic():
    x2 = Array([0.0, 2.5])
    y2g = Array([1.25, -3.75])
    y2p = Array([1.25, 1.25])
    q2 = Array([-0.5, 0.0, 1.25, 2.5, 4.0])
    for bc in ["not-a-knot", "clamped", "natural"]:
        run_cs_n2(x2, y2g, q2, bc)
    run_cs_n2(x2, y2p, q2, "periodic")

    x3 = Array([0.0, 0.7, 3.2])
    y3g = Array([2.0, -1.5, 0.5])
    y3p = Array([2.0, -1.5, 2.0])
    q3 = Array([-0.4, 0.0, 0.35, 0.7, 1.9, 3.2, 4.5])
    for bc in ["not-a-knot", "clamped", "natural"]:
        run_cs_n3(x3, y3g, q3, bc)
    run_cs_n3(x3, y3p, q3, "periodic")

    x4 = Array([-1.0, 0.2, 1.7, 3.0])
    y4g = Array([0.5, -2.0, 1.5, -0.25])
    y4p = Array([0.5, -2.0, 1.5, 0.5])
    q4 = Array([-2.0, -1.0, 0.2, 1.0, 1.7, 3.0, 4.5])
    for bc in ["not-a-knot", "clamped", "natural"]:
        run_cs_n4(x4, y4g, q4, bc)
    run_cs_n4(x4, y4p, q4, "periodic")

    x_sk = Array([0.0, 1.0, 2.0, 1002.0, 1003.0, 1003.01, 1050.0])
    y_skg = Array([1.0, -2.0, 3.0, -1.0, 2.5, 0.5, -3.0])
    y_skp = Array([1.0, -2.0, 3.0, -1.0, 2.5, 0.5, 1.0])
    q_sk = Array([-5.0, 0.0, 1.0, 2.0, 500.0, 1002.0, 1003.005, 1050.0, 1100.0])
    for bc in ["not-a-knot", "clamped", "natural"]:
        run_cs_skew(x_sk, y_skg, q_sk, bc)
    run_cs_skew(x_sk, y_skp, q_sk, "periodic")

    cs_cont = CubicSpline(x_sk, y_skg, bc_type="not-a-knot")
    c_mat = cs_cont.c.copy()
    cont_ok = True
    for j in range(len(x_sk)):
        # After a 0.01 interval (1e5:1 ratio), even SciPy's exact bits have 1.16e-10 residual.
        if fabs(cs_cont(x_sk[j]) - y_skg[j]) > 1e-9:
            cont_ok = False
    for j in range(1, len(x_sk) - 1):
        dx = x_sk[j] - x_sk[j - 1]
        c0 = c_mat[0, j - 1]
        c1 = c_mat[1, j - 1]
        c2 = c_mat[2, j - 1]
        v_left = ((c0 * dx + c1) * dx + c2) * dx + c_mat[3, j - 1]
        d1_left = (3.0 * c0 * dx + 2.0 * c1) * dx + c2
        d2_left = 6.0 * c0 * dx + 2.0 * c1
        # Across the 1000:0.01 (1e5:1) knot ratio, even SciPy's exact bit-identical
        # coefficients incur Horner dv ~ 7.5e-12 and dd2 ~ 1.6e-11 rounding.
        if fabs(v_left - cs_cont(x_sk[j])) > 1e-10:
            cont_ok = False
        if fabs(d1_left - cs_cont(x_sk[j], 1)) > 1e-10:
            cont_ok = False
        if fabs(d2_left - cs_cont(x_sk[j], 2)) > 1e-10:
            cont_ok = False
    print(f"CASE\tinv_cs_continuity\t{'true' if cont_ok else 'false'}")

    cs_per = CubicSpline(x4, y4p, bc_type="periodic")
    cs_per_f = CubicSpline(x4, y4p, bc_type="periodic", extrapolate=False)
    cs_per_t = CubicSpline(x4, y4p, bc_type="periodic", extrapolate=True)
    emit_arr(
        "cs_per_ext_modes",
        Array(
            [
                cs_per(-5.5),
                cs_per(10.25),
                cs_per(-5.5, 0, False),
                cs_per(-5.5, 0, True),
                cs_per_f(-1.5),
                cs_per_f(1.0),
                cs_per_f(3.5),
                cs_per_t(-1.5),
                cs_per_t(3.5),
            ]
        ),
    )
    emit_val("cs_per_int_neg_multi", cs_per.integrate(-9.5, 11.25))
    emit_val("cs_per_int_rev_multi", cs_per.integrate(11.25, -9.5))
    emit_val("cs_per_int_same", cs_per.integrate(2.5, 2.5))
    emit_val("cs_per_int_false_oob", cs_per.integrate(-2.0, 4.0, extrapolate=False))

    cs_main = CubicSpline(x4, y4g, bc_type="not-a-knot")
    d1 = cs_main.derivative(1)
    d4 = cs_main.derivative(4)
    a2 = cs_main.antiderivative(2)
    emit_arr(
        "cs_chain",
        Array(
            [
                cs_main.derivative(0)(0.8),
                cs_main.derivative(-1)(0.8),
                cs_main.antiderivative(0)(0.8),
                cs_main.antiderivative(-1)(0.8),
                d1(0.8),
                d4(0.8),
                a2(2.5),
                a2.derivative(2)(2.5),
                d1.integrate(0.5, 2.5),
            ]
        ),
    )

    xp = Array([-1.5, -0.2, 0.8, 1.9, 3.3])
    yp: Array[f64, 1] = Array.zeros(5)
    for j in range(5):
        v = xp[j]
        yp[j] = 2.0 * v**3 - 3.0 * v**2 + v - 5.0
    csp = CubicSpline(xp, yp, bc_type="not-a-knot")
    emit_val("cs_poly_exact_val", csp(1.25))
    emit_val("cs_poly_exact_int", csp.integrate(-1.5, 3.3))
"#;

/// Baryon program exercising `PchipInterpolator`, `Akima1DInterpolator`, and `PPoly`.
const HERMITE_PPOLY_PROGRAM: &str = r#"
def run_hermite_case(tag: str, xs: Array[f64, 1], ys: Array[f64, 1]):
    qs = Array([-0.5, xs[0], 0.5 * (xs[0] + xs[1]), xs[len(xs) - 1], xs[len(xs) - 1] + 0.7])
    pchip = PchipInterpolator(xs, ys)
    pchip_no = PchipInterpolator(xs, ys, extrapolate=False)
    ak = Akima1DInterpolator(xs, ys, method="akima")
    mak = Akima1DInterpolator(xs, ys, method="makima")
    ak_ext = Akima1DInterpolator(xs, ys, method="akima", extrapolate=True)
    pv: Array[f64, 1] = Array.zeros(10)
    pnv: Array[f64, 1] = Array.zeros(5)
    av: Array[f64, 1] = Array.zeros(10)
    mv: Array[f64, 1] = Array.zeros(10)
    aev: Array[f64, 1] = Array.zeros(5)
    for i in range(5):
        t = qs[i]
        pv[i] = pchip(t)
        pv[5 + i] = pchip(t, 1)
        pnv[i] = pchip_no(t)
        av[i] = ak(t)
        av[5 + i] = ak(t, 1)
        mv[i] = mak(t)
        mv[5 + i] = mak(t, 1)
        aev[i] = ak_ext(t)
    emit_arr(f"pchip_{tag}", pv)
    emit_arr(f"pchip_noext_{tag}", pnv)
    emit_arr(f"akima_{tag}", av)
    emit_arr(f"makima_{tag}", mv)
    emit_arr(f"akima_ext_{tag}", aev)
    emit_val(f"pchip_int_{tag}", pchip.integrate(xs[len(xs) - 1] + 0.2, xs[0] - 0.3))
    emit_val(f"akima_int_in_{tag}", ak.integrate(xs[0], xs[len(xs) - 1]))
    emit_val(f"akima_int_oob_{tag}", ak.integrate(xs[0] - 0.5, xs[len(xs) - 1]))


def run_ppoly_ord(k_ord: int):
    rx = Array([0.0, 1.2, 2.5])
    c: Array[f64, 2] = Array.zeros((k_ord, 2))
    for r in range(k_ord):
        for j in range(2):
            c[r, j] = f64(r + 1) * 0.5 - 0.3 * f64(j)
    p = PPoly(c, rx)
    p_no = PPoly(c, rx, extrapolate=False)
    qp = Array([-0.5, 0.0, 0.7, 1.2, 2.0, 2.5, 3.2, nan])
    vals: list[f64] = []
    for i in range(len(qp)):
        vals.append(p(qp[i]))
    for i in range(len(qp)):
        vals.append(p_no(qp[i]))
    for nu in range(k_ord + 2):
        vals.append(p(1.5, nu))
    emit_arr(f"ppoly_k{k_ord}_vals", Array(vals))
    emit_arr(
        f"ppoly_k{k_ord}_int",
        Array(
            [
                p.integrate(0.2, 2.3),
                p.integrate(2.3, 0.2),
                p.integrate(1.5, 1.5),
                p.integrate(-0.5, 3.0),
                p_no.integrate(-0.5, 3.0),
                p_no.integrate(5.0, 5.0),
                p.derivative(1)(1.5),
                p.antiderivative(1)(2.0),
                p.antiderivative(2).derivative(2)(2.0),
            ]
        ),
    )


def main():
    run_cubic()
    run_hermite_case("n2_v30_20", Array([0.0, 2.0]), Array([1.0, -3.0]))
    run_hermite_case("n3_v40_30", Array([0.0, 0.5, 3.0]), Array([1.0, 4.0, 2.0]))
    run_hermite_case("n4_v20_50", Array([0.0, 1.0, 2.0, 5.0]), Array([0.0, 2.0, 2.0, -1.0]))
    run_hermite_case(
        "n8_v0_60",
        Array([0.0, 0.3, 1.0, 1.5, 2.0, 2.1, 4.0, 6.0]),
        Array([0.0, 0.0, 0.0, 2.5, 2.5, 2.5, 0.5, 0.5]),
    )
    run_hermite_case(
        "n5_v30_40", Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([1.0, 3.0, 5.0, 7.0, 9.0])
    )
    run_hermite_case(
        "n5_v20_40", Array([0.0, 1.0, 2.0, 3.0, 4.0]), Array([2.0, 2.0, 2.0, 2.0, 2.0])
    )

    xm = Array([0.0, 0.5, 1.2, 2.0, 3.5])
    ym = Array([0.0, 1.0, 1.0, 3.5, 10.0])
    pm = PchipInterpolator(xm, ym)
    mono_ok = True
    prev = pm(0.0)
    for k in range(1, 71):
        cur = pm(0.05 * f64(k))
        if cur < prev - 1e-15:
            mono_ok = False
        prev = cur
    print(f"CASE\tinv_pchip_monotone\t{'true' if mono_ok else 'false'}")

    for ko in [1, 2, 3, 5]:
        run_ppoly_ord(ko)

    c_rep: Array[f64, 2] = Array.zeros((3, 3))
    r_vals = [1.0, 2.0, -1.5, 0.5, -1.0, 3.0, 2.0, 0.0, 1.0]
    for idx in range(9):
        c_rep[idx // 3, idx % 3] = r_vals[idx]
    p_rep = PPoly(c_rep, Array([0.0, 1.0, 1.0, 2.5]))
    emit_arr(
        "ppoly_rep_bp",
        Array(
            [
                p_rep(0.0),
                p_rep(0.5),
                p_rep(1.0),
                p_rep(1.5),
                p_rep(2.5),
                p_rep.integrate(0.0, 2.5),
                p_rep.antiderivative(1)(2.0),
                p_rep.derivative(1)(1.0),
            ]
        ),
    )
"#;

/// Verifies `CubicSpline`, `PchipInterpolator`, `Akima1DInterpolator`, and `PPoly` outputs,
/// coefficients, derivatives, antiderivatives, integrals, continuity, and `mpmath` precision.
#[test]
fn cubic_ppoly_match_scipy_and_mpmath() {
    let manifest = load_manifest("cubic_ppoly.json").expect("load cubic_ppoly.json");
    let program =
        format!("{BARYON_HEX_HELPERS}\n{CUBIC_HELPERS}\n{CUBIC_PROGRAM}\n{HERMITE_PPOLY_PROGRAM}");
    let stdout = run_baryon("interp_cubic_ppoly", &program).expect("run cubic_ppoly oracle");
    let map = parse_cases(&stdout).expect("parse cubic_ppoly output");
    let mut results = Vec::new();

    for key in manifest["arrays"]
        .as_object()
        .expect("arrays object")
        .keys()
    {
        if key.starts_with("cs_n3_not-a-knot_") {
            // Documented OpenBLAS vs Gaussian elimination (`docs/reference/interpolation.md`).
            check_array_tol(&mut results, &map, &manifest, key, 1e-14, 1e-14);
        } else {
            check_array_bits(&mut results, &map, &manifest, key);
        }
    }
    for key in manifest["scalars"]
        .as_object()
        .expect("scalars object")
        .keys()
    {
        if key == "cs_n3_not-a-knot_int_rev" {
            check_scalar_tol(&mut results, &map, &manifest, key, 1e-14, 1e-15);
        } else if key != "mp_poly_int" {
            check_scalar_bits(&mut results, &map, &manifest, key);
        }
    }

    let mp_hex = manifest["scalars"]["mp_poly_int"]["hex"]
        .as_str()
        .expect("mp_poly_int");
    let got_int = map
        .get("cs_poly_exact_int")
        .and_then(|h| decode_f64(h).ok())
        .unwrap_or(f64::NAN);
    let want_int = decode_f64(mp_hex).expect("decode mp_poly_int");
    let mp_outcome = super::compare_f64(
        "analytic.cs_poly_exact_int",
        got_int,
        want_int,
        false,
        1e-14,
        1e-14,
    );
    results.push(("analytic.cs_poly_exact_int".to_owned(), mp_outcome));

    check_eq(&mut results, &map, "inv_cs_continuity", "true");
    check_eq(&mut results, &map, "inv_pchip_monotone", "true");

    assert_oracle_results("interpolate::cubic_ppoly", KNOWN_CUBIC_PPOLY, &results);
}
