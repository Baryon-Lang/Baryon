//! Differential oracle tests for bracketing root finders (`brentq`, `brenth`, `ridder`,
//! `bisect`, roadmap `3.20.1`) against `SciPy` (`1.18.1`) and `mpmath` (`1.4.1`).

use super::{
    BARYON_HELPERS, Tol, check_root_result, check_scalar, check_text_eq, compare_f64, decode_f64,
    load_manifest, parse_cases, run_baryon,
};
use crate::known::{KnownMismatch, assert_oracle_results};
use serde_json::Value;
use std::collections::BTreeMap;

/// Known differential mismatches for `brentq`, `brenth`, `ridder`, and `bisect`.
const KNOWN_BRACKETS: &[KnownMismatch] = &[];

/// Baryon program exercising reversed brackets, exact endpoints, extreme scales,
/// hard pure-arithmetic roots, limits, variadic `args`, transcendental roots, and errors.
const BRACKETS_PROGRAM: &str = r#"from math import cos, exp, inf, log, nan, sin
from optimize import RootResults, bisect, brenth, brentq, ridder


def cubic(x: f64) -> f64:
    return x * x * x - 2.0 * x - 5.0


def lin_shifted(x: f64, root: f64) -> f64:
    return x - root


def quintuple(x: f64) -> f64:
    d = x - 0.7
    return d * d * d * d * d


def wilk5(x: f64) -> f64:
    return (x - 1.0) * (x - 2.0) * (x - 3.0) * (x - 4.0) * (x - 5.0)


def steep_rat(x: f64) -> f64:
    return 1.0 / (x - 1.0001) - 100.0


def step_sign(x: f64) -> f64:
    return -1.0 if x < 1.25 else 1.0


def poly3(x: f64, a: f64, b: f64, c: f64) -> f64:
    return (a * x + b) * x - c


def kepler(x: f64, e: f64, m: f64) -> f64:
    return x - e * sin(x) - m


def cos_x(x: f64) -> f64:
    return cos(x) - x


def exp_root(x: f64) -> f64:
    return exp(x) - 3.0


def log_root(x: f64) -> f64:
    return log(x) - 0.5


def nan_at_b(x: f64) -> f64:
    return nan if x > 1.5 else x - 1.0


def nan_interior(x: f64) -> f64:
    return nan if x > 0.9 and x < 1.1 else x - 1.0


def emit_root(tag: str, root: f64, info: RootResults):
    fields = f"{hex_f64(root)}\t{info.iterations}\t{info.function_calls}"
    print(f"CASE\t{tag}\t{fields}\t{info.converged}\t{info.flag}\t{info.method}")


def run4[*Ts](
    prefix: str,
    f: Callable[[f64, *Ts], f64],
    a: f64,
    b: f64,
    args: tuple[*Ts],
    xtol: f64 = 2e-12,
    rtol: f64 = 8.881784197001252e-16,
    maxiter: int = 100,
) -> Raises[None, ValueError | RuntimeError]:
    x1, r1 = brentq(f, a, b, args, xtol, rtol, maxiter, full_output=True, disp=False)
    emit_root(f"{prefix}.brentq", x1, r1)
    x2, r2 = brenth(f, a, b, args, xtol, rtol, maxiter, full_output=True, disp=False)
    emit_root(f"{prefix}.brenth", x2, r2)
    x3, r3 = ridder(f, a, b, args, xtol, rtol, maxiter, full_output=True, disp=False)
    emit_root(f"{prefix}.ridder", x3, r3)
    x4, r4 = bisect(f, a, b, args, xtol, rtol, maxiter, full_output=True, disp=False)
    emit_root(f"{prefix}.bisect", x4, r4)


def main() -> Raises[None, ValueError | RuntimeError]:
    run4("rev_cubic", cubic, 3.0, 2.0, ())
    run4("rev_wide", cubic, 7.5, -4.0, ())
    run4("rev_lin", lin_shifted, 5.0, -2.0, (0.25,))

    run4("end_fa_zero", lin_shifted, 1.0, 3.0, (1.0,))
    run4("end_fb_zero", lin_shifted, -1.0, 2.0, (2.0,))
    run4("end_neg_zero", lin_shifted, -0.0, 2.0, (0.0,))
    run4("end_equal_zero", lin_shifted, 2.5, 2.5, (2.5,))

    run4("scale_tiny_1e_12", lin_shifted, 0.0, 2e-12, (1e-12,))
    run4("scale_tiny_1e_30", lin_shifted, -1e-29, 1e-29, (1e-30,), xtol=1e-32)
    run4("scale_huge_1e12", lin_shifted, 0.5e12, 2.0e12, (1e12,))
    run4("scale_neg_mid", lin_shifted, -20.0, 0.0, (-10.5,))
    run4("scale_neg_1e6", lin_shifted, -2.0e6, 0.0, (-1.0e6,))

    run4("quintuple_root", quintuple, 0.0, 2.0, ())
    run4("wilkinson5_r3", wilk5, 2.4, 3.7, ())
    run4("steep_rational", steep_rat, 1.005, 1.05, ())
    run4("step_jump", step_sign, 0.0, 3.0, ())
    run4("inf_endpoints", step_sign, -inf, inf, (), maxiter=10)

    run4("maxiter_zero", cubic, 0.0, 3.0, (), maxiter=0)
    run4("maxiter_one_hit", lin_shifted, 0.0, 2.0, (1.0,), maxiter=1)
    run4("args3_poly", poly3, 0.0, 3.0, (1.0, -1.0, 2.0))

    print(f"CASE\tbare.brentq_cubic\t{hex_f64(brentq(cubic, 2.0, 3.0))}")
    print(f"CASE\tbare.brenth_rev\t{hex_f64(brenth(cubic, 3.0, 2.0))}")
    r_val = ridder(poly3, 0.0, 3.0, args=(1.0, -1.0, 2.0))
    print(f"CASE\tbare.ridder_args3\t{hex_f64(r_val)}")
    b_val = bisect(lin_shifted, 0.0, 2e-12, args=(1e-12,))
    print(f"CASE\tbare.bisect_tiny\t{hex_f64(b_val)}")

    run4("trans_kepler", kepler, 0.0, 3.0, (0.8, 1.2))
    run4("trans_cos_x", cos_x, 0.0, 1.0, ())
    run4("trans_exp", exp_root, 0.0, 2.0, ())
    run4("trans_log", log_root, 0.5, 4.0, ())

    try:
        brentq(cubic, 3.0, 4.0)
    except ValueError as err:
        print(f"CASE\terr.same_sign_pos\tValueError:{esc(err.message)}")
    try:
        brenth(cubic, -3.0, 0.0)
    except ValueError as err:
        print(f"CASE\terr.same_sign_neg\tValueError:{esc(err.message)}")
    try:
        bisect(nan_at_b, 0.0, 2.0)
    except ValueError as err:
        print(f"CASE\terr.nan_at_b\tValueError:{esc(err.message)}")
    try:
        ridder(nan_interior, 0.0, 2.0)
    except ValueError as err:
        print(f"CASE\terr.nan_interior\tValueError:{esc(err.message)}")
    try:
        brentq(cubic, 0.0, 3.0, maxiter=0, disp=True)
    except RuntimeError as err:
        print(f"CASE\terr.maxiter_zero_disp\tRuntimeError:{esc(err.message)}")
"#;

/// Checks one `mpmath` 50-digit root against the emitted solver root.
fn check_mpmath_root(
    results: &mut Vec<(String, Result<(), String>)>,
    map: &BTreeMap<String, String>,
    manifest: &Value,
    group: &str,
    method: &str,
) {
    let case_id = format!("{group}.{method}");
    let mp_id = format!("mpmath.{case_id}");
    let outcome = (|| -> Result<(), String> {
        let payload = map
            .get(&case_id)
            .ok_or_else(|| format!("missing output line for `{case_id}`"))?;
        let hex = payload
            .split('\t')
            .next()
            .ok_or_else(|| format!("malformed payload for `{case_id}`"))?;
        let want_hex = manifest["mpmath_roots"][group]["hex"]
            .as_str()
            .ok_or_else(|| format!("missing mpmath hex for `{group}`"))?;
        compare_f64(
            &mp_id,
            decode_f64(hex)?,
            decode_f64(want_hex)?,
            Tol::approx(1e-11, 1e-11),
        )
    })();
    results.push((mp_id, outcome));
}

/// Verifies `brentq`, `brenth`, `ridder`, and `bisect` against `SciPy` (`brackets.json`) and
/// `mpmath` (`1.4.1`).
#[test]
fn optimize_brackets_match_scipy_and_mpmath() {
    let manifest = load_manifest("brackets.json").unwrap();
    let program = format!("{BARYON_HELPERS}\n{BRACKETS_PROGRAM}");
    let stdout = run_baryon("optimize-brackets", &program).unwrap();
    let map = parse_cases(&stdout).unwrap();

    let mut results = Vec::new();
    let methods = ["brentq", "brenth", "ridder", "bisect"];

    let exact_groups = [
        ("rev_cubic", false),
        ("rev_wide", false),
        ("rev_lin", false),
        ("end_fa_zero", true),
        ("end_fb_zero", true),
        ("end_neg_zero", true),
        ("end_equal_zero", true),
        ("scale_tiny_1e_12", false),
        ("scale_tiny_1e_30", false),
        ("scale_huge_1e12", false),
        ("scale_neg_mid", false),
        ("scale_neg_1e6", false),
        ("quintuple_root", false),
        ("wilkinson5_r3", false),
        ("steep_rational", false),
        ("step_jump", false),
        ("inf_endpoints", false),
        ("maxiter_zero", false),
        ("maxiter_one_hit", false),
        ("args3_poly", false),
    ];
    for (group, doc_iter_zero) in exact_groups {
        for method in methods {
            let case = format!("{group}.{method}");
            check_root_result(
                &mut results,
                &map,
                &manifest["full"][&case],
                &case,
                Tol::EXACT,
                doc_iter_zero,
            );
        }
    }

    for bare_key in [
        "bare.brentq_cubic",
        "bare.brenth_rev",
        "bare.ridder_args3",
        "bare.bisect_tiny",
    ] {
        check_scalar(
            &mut results,
            &map,
            &manifest["bare"][bare_key],
            bare_key,
            Tol::EXACT,
        );
    }

    for group in ["trans_kepler", "trans_cos_x", "trans_exp", "trans_log"] {
        for method in methods {
            let case = format!("{group}.{method}");
            check_root_result(
                &mut results,
                &map,
                &manifest["full"][&case],
                &case,
                Tol::approx(1e-12, 1e-12),
                false,
            );
            check_mpmath_root(&mut results, &map, &manifest, group, method);
        }
    }

    for err_key in [
        "same_sign_pos",
        "same_sign_neg",
        "nan_at_b",
        "nan_interior",
        "maxiter_zero_disp",
    ] {
        let node = &manifest["errors"][err_key];
        let want = format!(
            "{}:{}",
            node["type"].as_str().unwrap(),
            node["message"].as_str().unwrap()
        );
        check_text_eq(&mut results, &map, &format!("err.{err_key}"), &want);
    }

    assert_oracle_results("optimize::brackets", KNOWN_BRACKETS, &results);
}
