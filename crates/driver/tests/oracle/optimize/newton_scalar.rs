//! Differential oracle tests for `optimize.newton` and `optimize.root_scalar` (roadmap
//! `3.20.1`) against `SciPy` (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HELPERS, Tol, check_root_result, check_scalar, check_text_eq, compare_f64, decode_f64,
    load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches for `newton` and `root_scalar`.
const KNOWN_NEWTON_SCALAR: &[KnownMismatch] = &[
    KnownMismatch {
        case: "neg_rtol",
        roadmap: "1.9.950",
        summary: "_close omits p == p0 check when rtol < 0, failing to converge at fixed point",
    },
    KnownMismatch {
        case: "exact_halley",
        roadmap: "1.9.951",
        summary: "Halley at exact root sets method='halley' where SciPy leaves method='newton'",
    },
];

/// Baryon program exercising `newton` (secant, Newton, Halley) and all 7 `root_scalar` methods.
const NEWTON_SCALAR_PROGRAM: &str = r#"from math import cos, exp, nan, sin
from optimize import RootResults, newton, root_scalar


def cubic(x: f64, c: f64) -> f64:
    return x * x * x - 2.0 * x - c


def cubic1(x: f64, c: f64) -> f64:
    return 3.0 * x * x - 2.0


def cubic2(x: f64, c: f64) -> f64:
    return 6.0 * x


def poly3(x: f64, a: f64, b: f64, c: f64) -> f64:
    return (a * x + b) * x - c


def poly3_d1(x: f64, a: f64, b: f64, c: f64) -> f64:
    return 2.0 * a * x + b


def poly3_d2(x: f64, a: f64, b: f64, c: f64) -> f64:
    return 2.0 * a


def dbl_root(x: f64) -> f64:
    d = x - 1.5
    return d * d


def dbl_root1(x: f64) -> f64:
    return 2.0 * (x - 1.5)


def dbl_root2(x: f64) -> f64:
    return 2.0


def trp_root(x: f64) -> f64:
    d = x + 2.0
    return d * d * d


def trp_root1(x: f64) -> f64:
    d = x + 2.0
    return 3.0 * d * d


def trp_root2(x: f64) -> f64:
    return 6.0 * (x + 2.0)


def flat(x: f64) -> f64:
    return x * x + 1.0


def flat1(x: f64) -> f64:
    return 2.0 * x


def shift_parabola(x: f64) -> f64:
    return (x - 1.0) * (x - 1.0) + 1.0


def shift_parabola1(x: f64) -> f64:
    return 2.0 * (x - 1.0)


def const_fn(x: f64) -> f64:
    return 1.0


def exact_lin(x: f64) -> f64:
    return x - 2.0


def exact_lin1(x: f64) -> f64:
    return 1.0


def exact_lin2(x: f64) -> f64:
    return 0.0


def large_lin(x: f64) -> f64:
    return x - 1.0e8


def kepler(x: f64, e: f64, m: f64) -> f64:
    return x - e * sin(x) - m


def kepler1(x: f64, e: f64, m: f64) -> f64:
    return 1.0 - e * cos(x)


def kepler2(x: f64, e: f64, m: f64) -> f64:
    return e * sin(x)


def exp_fn(x: f64) -> f64:
    return exp(x) - 3.0


def exp_fn1(x: f64) -> f64:
    return exp(x)


def nan_at_zero(x: f64) -> f64:
    return nan if x == 0.0 else x - 1.0


def emit_res(tag: str, root: f64, info: RootResults):
    fields = f"{hex_f64(root)}\t{info.iterations}\t{info.function_calls}"
    print(f"CASE\t{tag}\t{fields}\t{info.converged}\t{info.flag}\t{info.method}")


def emit_rs(tag: str, info: RootResults):
    emit_res(tag, info.root, info)


def run_newton_part1() -> Raises[None, RuntimeError]:
    x, r = newton(exact_lin, 2.0, full_output=True, disp=False)
    emit_res("exact_secant", x, r)
    x, r = newton(exact_lin, 2.0, x1=3.0, full_output=True, disp=False)
    emit_res("exact_secant_x1", x, r)
    x, r = newton(exact_lin, 2.0, fprime=exact_lin1, full_output=True, disp=False)
    emit_res("exact_newton", x, r)
    x, r = newton(
        exact_lin, 2.0, fprime=exact_lin1, fprime2=exact_lin2, full_output=True, disp=False
    )
    emit_res("exact_halley", x, r)
    x, r = newton(cubic, 0.0, args=(5.0,), full_output=True, disp=False)
    emit_res("x0_zero_secant", x, r)
    x, r = newton(cubic, -1e-6, args=(5.0,), full_output=True, disp=False)
    emit_res("x0_neg_tiny_secant", x, r)
    x, r = newton(cubic, -100.0, args=(5.0,), fprime=cubic1, full_output=True, disp=False)
    emit_res("x0_neg_large_newton", x, r)
    x, r = newton(cubic, 3.0, args=(5.0,), x1=2.1, full_output=True, disp=False)
    emit_res("secant_swap_better", x, r)
    x, r = newton(cubic, 2.1, args=(5.0,), x1=3.0, full_output=True, disp=False)
    emit_res("secant_noswap", x, r)
    x, r = newton(
        cubic, 0.5, args=(5.0,), fprime=cubic1, fprime2=cubic2, full_output=True, disp=False
    )
    emit_res("halley_damped_fallback", x, r)
    x, r = newton(
        cubic, 2.0, args=(5.0,), fprime=cubic1, fprime2=cubic2, full_output=True, disp=False
    )
    emit_res("halley_undamped", x, r)
    x, r = newton(dbl_root, 3.0, maxiter=100, full_output=True, disp=False)
    emit_res("double_root_secant", x, r)
    x, r = newton(dbl_root, 3.0, maxiter=100, fprime=dbl_root1, full_output=True, disp=False)
    emit_res("double_root_newton", x, r)
    x, r = newton(
        dbl_root, 3.0, maxiter=100, fprime=dbl_root1, fprime2=dbl_root2,
        full_output=True, disp=False,
    )
    emit_res("double_root_halley", x, r)


def run_newton_part2() -> Raises[None, RuntimeError]:
    x, r = newton(trp_root, 1.0, maxiter=100, fprime=trp_root1, full_output=True, disp=False)
    emit_res("triple_root_newton", x, r)
    x, r = newton(
        trp_root, 1.0, maxiter=100, fprime=trp_root1, fprime2=trp_root2,
        full_output=True, disp=False,
    )
    emit_res("triple_root_halley", x, r)
    x, r = newton(
        large_lin, 0.5e8, x1=1.5e8, tol=1e-12, rtol=1e-8, full_output=True, disp=False
    )
    emit_res("large_rtol", x, r)
    x, r = newton(cubic, 2.5, args=(5.0,), tol=1e-15, fprime=cubic1, full_output=True, disp=False)
    emit_res("tight_tol_1e15", x, r)
    x, r = newton(
        cubic, 2.0, args=(5.0,), x1=2.5, tol=1e-8, rtol=-1.0, full_output=True, disp=False
    )
    emit_res("neg_rtol", x, r)
    x, r = newton(poly3, 1.0, args=(1.0, -1.0, 2.0), full_output=True, disp=False)
    emit_res("args3_secant", x, r)
    x, r = newton(
        poly3, 1.0, args=(1.0, -1.0, 2.0), fprime=poly3_d1, full_output=True, disp=False
    )
    emit_res("args3_newton", x, r)
    x, r = newton(
        poly3, 1.0, args=(1.0, -1.0, 2.0), fprime=poly3_d1, fprime2=poly3_d2,
        full_output=True, disp=False,
    )
    emit_res("args3_halley", x, r)
    x, r = newton(flat, 0.0, fprime=flat1, full_output=True, disp=False)
    emit_res("zero_deriv_iter0_dispF", x, r)
    x, r = newton(shift_parabola, 0.0, fprime=shift_parabola1, full_output=True, disp=False)
    emit_res("zero_deriv_iter1_dispF", x, r)
    x, r = newton(const_fn, 1.0, full_output=True, disp=False)
    emit_res("secant_const_dispF", x, r)
    x, r = newton(kepler, 1.5, args=(0.8, 1.2), full_output=True, disp=False)
    emit_res("trans_kepler_secant", x, r)
    x, r = newton(kepler, 1.5, args=(0.8, 1.2), fprime=kepler1, full_output=True, disp=False)
    emit_res("trans_kepler_newton", x, r)
    x, r = newton(
        kepler, 1.5, args=(0.8, 1.2), fprime=kepler1, fprime2=kepler2, full_output=True, disp=False
    )
    emit_res("trans_kepler_halley", x, r)
    x, r = newton(exp_fn, 1.0, fprime=exp_fn1, full_output=True, disp=False)
    emit_res("trans_exp_newton", x, r)

    b_sec = newton(cubic, 2.0, args=(5.0,), x1=2.5)
    print(f"CASE\tnewton_bare_secant\t{hex_f64(b_sec)}")
    b_newt = newton(cubic, 2.0, args=(5.0,), fprime=cubic1)
    print(f"CASE\tnewton_bare_newton\t{hex_f64(b_newt)}")
    b_hal = newton(cubic, 2.0, args=(5.0,), fprime=cubic1, fprime2=cubic2)
    print(f"CASE\tnewton_bare_halley\t{hex_f64(b_hal)}")


def run_root_scalar_all() -> Raises[None, ValueError]:
    emit_rs("rs.bisect", root_scalar(cubic, args=(5.0,), method="bisect", bracket=(0.0, 3.0)))
    emit_rs("rs.brentq", root_scalar(cubic, args=(5.0,), method="brentq", bracket=(3.0, 0.0)))
    emit_rs("rs.brenth", root_scalar(cubic, args=(5.0,), method="brenth", bracket=(0.0, 3.0)))
    emit_rs("rs.ridder", root_scalar(cubic, args=(5.0,), method="ridder", bracket=(0.0, 3.0)))
    emit_rs("rs.secant", root_scalar(cubic, args=(5.0,), method="secant", x0=2.0, x1=2.6))
    emit_rs(
        "rs.newton_fp",
        root_scalar(cubic, args=(5.0,), method="newton", x0=0.5, fprime=cubic1),
    )
    emit_rs("rs.newton_fd_pos", root_scalar(cubic, args=(5.0,), method="newton", x0=2.0))
    emit_rs("rs.newton_fd_zero", root_scalar(cubic, args=(5.0,), method="newton", x0=0.0))
    emit_rs("rs.newton_fd_neg", root_scalar(cubic, args=(5.0,), method="newton", x0=-10.0))
    emit_rs("rs.newton_fd_exact", root_scalar(exact_lin, method="newton", x0=2.0))
    emit_rs("rs.newton_fd_const", root_scalar(const_fn, method="newton", x0=1.0))
    emit_rs("rs.newton_fd_zero_slope", root_scalar(flat, method="newton", x0=-1e-9))
    emit_rs(
        "rs.halley",
        root_scalar(
            cubic, args=(5.0,), method="halley", x0=0.5, fprime=cubic1, fprime2=cubic2
        ),
    )
    emit_rs(
        "rs.trans_kepler_brentq",
        root_scalar(kepler, args=(0.8, 1.2), method="brentq", bracket=(0.0, 3.0)),
    )
    emit_rs(
        "rs.trans_kepler_newton_fd",
        root_scalar(kepler, args=(0.8, 1.2), method="newton", x0=1.5),
    )
    emit_rs(
        "rs.trans_exp_halley",
        root_scalar(exp_fn, method="halley", x0=1.0, fprime=exp_fn1, fprime2=exp_fn1),
    )


def main() -> Raises[None, ValueError | RuntimeError]:
    run_newton_part1()
    run_newton_part2()
    run_root_scalar_all()

    try:
        newton(flat, 0.0, fprime=flat1, disp=True)
    except RuntimeError as err:
        print(f"CASE\terr.zero_deriv_iter0\tRuntimeError:{esc(err.message)}")
    try:
        newton(shift_parabola, 0.0, fprime=shift_parabola1, disp=True)
    except RuntimeError as err:
        print(f"CASE\terr.zero_deriv_iter1\tRuntimeError:{esc(err.message)}")
    try:
        newton(const_fn, 1.0, disp=True)
    except RuntimeError as err:
        print(f"CASE\terr.secant_q1_eq_q0\tRuntimeError:{esc(err.message)}")
    try:
        newton(flat, 1.0, maxiter=3, disp=True)
    except RuntimeError as err:
        print(f"CASE\terr.maxiter_exceeded\tRuntimeError:{esc(err.message)}")
    try:
        root_scalar(cubic, args=(5.0,), method="brentq", bracket=(3.0, 4.0))
    except ValueError as err:
        print(f"CASE\terr.rs_same_sign\tValueError:{esc(err.message)}")
    try:
        root_scalar(nan_at_zero, method="brentq", bracket=(0.0, 2.0))
    except ValueError as err:
        print(f"CASE\terr.rs_bracket_nan\tValueError:{esc(err.message)}")
"#;

/// Checks one `mpmath` 50-digit reference root against the emitted root case.
fn check_mpmath_newton(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    case: &str,
    mp_key: &str,
    tol: Tol,
) {
    let label = format!("mpmath.{case}");
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(case)
            .ok_or_else(|| format!("missing output line for `{case}`"))?;
        let hex = payload
            .split('\t')
            .next()
            .ok_or_else(|| format!("malformed payload for `{case}`"))?;
        let want_hex = manifest["mpmath_roots"][mp_key]["hex"]
            .as_str()
            .ok_or_else(|| format!("missing mpmath hex for `{mp_key}`"))?;
        compare_f64(&label, decode_f64(hex)?, decode_f64(want_hex)?, tol)
    })();
    results.push((label, outcome));
}

/// Verifies `root_scalar` cases and `newton`/`root_scalar` exception messages.
fn check_root_scalar_and_errors(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
) {
    let rs_exact = concat!(
        "rs.bisect rs.brentq rs.brenth rs.ridder rs.secant rs.newton_fp ",
        "rs.newton_fd_pos rs.newton_fd_zero rs.newton_fd_neg rs.newton_fd_exact ",
        "rs.newton_fd_const rs.newton_fd_zero_slope rs.halley",
    );
    for case in rs_exact.split_whitespace() {
        check_root_result(
            results,
            map,
            &manifest["root_scalar"][case],
            case,
            Tol::EXACT,
            false,
        );
    }

    for (case, mp_key, mp_tol) in [
        (
            "rs.trans_kepler_brentq",
            "kepler",
            Tol::approx(1e-11, 1e-11),
        ),
        (
            "rs.trans_kepler_newton_fd",
            "kepler",
            Tol::approx(1e-8, 1e-8),
        ),
        ("rs.trans_exp_halley", "exp", Tol::approx(1e-11, 1e-11)),
    ] {
        let approx = Tol::approx(1e-12, 1e-12);
        check_root_result(
            results,
            map,
            &manifest["root_scalar"][case],
            case,
            approx,
            false,
        );
        check_mpmath_newton(results, map, manifest, case, mp_key, mp_tol);
    }

    let err_keys = [
        "zero_deriv_iter0",
        "zero_deriv_iter1",
        "secant_q1_eq_q0",
        "maxiter_exceeded",
        "rs_same_sign",
    ];
    for err_key in err_keys {
        let node = &manifest["errors"][err_key];
        let want = match (node["type"].as_str(), node["message"].as_str()) {
            (Some(kind), Some(msg)) => format!("{kind}:{msg}"),
            _ => String::new(),
        };
        check_text_eq(results, map, &format!("err.{err_key}"), &want);
    }
    check_text_eq(
        results,
        map,
        "err.rs_bracket_nan",
        "ValueError:The function value at x=0.0 is NaN; solver cannot continue.",
    );
}

/// Verifies `newton` and `root_scalar` against `SciPy` (`newton_scalar.json`) and `mpmath`.
#[test]
fn optimize_newton_and_root_scalar_match_scipy() {
    let manifest = load_manifest("newton_scalar.json").unwrap();
    let program = format!("{BARYON_HELPERS}\n{NEWTON_SCALAR_PROGRAM}");
    let stdout = run_baryon("optimize-newton-scalar", &program).unwrap();
    let map = parse_cases(&stdout).unwrap();
    let mut results = Vec::new();

    let exact_cases = concat!(
        "exact_secant exact_secant_x1 exact_newton exact_halley x0_zero_secant ",
        "x0_neg_tiny_secant x0_neg_large_newton secant_swap_better secant_noswap ",
        "halley_damped_fallback halley_undamped double_root_secant double_root_newton ",
        "double_root_halley triple_root_newton triple_root_halley large_rtol ",
        "tight_tol_1e15 neg_rtol args3_secant args3_newton args3_halley ",
        "zero_deriv_iter0_dispF zero_deriv_iter1_dispF secant_const_dispF",
    );
    for case in exact_cases.split_whitespace() {
        check_root_result(
            &mut results,
            &map,
            &manifest["newton"][case],
            case,
            Tol::EXACT,
            false,
        );
    }

    for (case, mp_key) in [
        ("trans_kepler_secant", "kepler"),
        ("trans_kepler_newton", "kepler"),
        ("trans_kepler_halley", "kepler"),
        ("trans_exp_newton", "exp"),
    ] {
        let approx = Tol::approx(1e-12, 1e-12);
        check_root_result(
            &mut results,
            &map,
            &manifest["newton"][case],
            case,
            approx,
            false,
        );
        check_mpmath_newton(
            &mut results,
            &map,
            &manifest,
            case,
            mp_key,
            Tol::approx(1e-8, 1e-8),
        );
    }

    for bare_key in [
        "newton_bare_secant",
        "newton_bare_newton",
        "newton_bare_halley",
    ] {
        check_scalar(
            &mut results,
            &map,
            &manifest["bare"][bare_key],
            bare_key,
            Tol::EXACT,
        );
    }

    check_root_scalar_and_errors(&mut results, &map, &manifest);
    assert_oracle_results("optimize::newton_scalar", KNOWN_NEWTON_SCALAR, &results);
}
