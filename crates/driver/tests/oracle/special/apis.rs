//! Untested public APIs and keyword-argument differential checks for `special`.
//!
//! Covers `kelvin`, `comb` (`exact`, `repetition`), `perm` (`exact`), `factorial` (`exact`),
//! `logsumexp`, `softmax`, `lambertw` (`k`, `tol`, branch cuts), `mathieu_even_coef`,
//! `mathieu_odd_coef`, `pro_cv_seq`, `obl_cv_seq` (full lengths, coefficients, and `ValueError`
//! validation), and Gauss quadrature `roots_*` exactness moments and invalid-parameter panics.

use super::{check_f64, fixtures_dir, parse_f64};
use crate::harness::{baryon_build, package, run_program, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fs;
use std::process::Command;

/// Known differential mismatches discovered in `special::apis`.
const KNOWN: &[KnownMismatch] = &[
    KnownMismatch {
        case: "comb(0.0,0.0,exact=False,repetition=True)",
        roadmap: "1.9.500",
        summary: "comb(0, 0, repetition=True) returns 0.0 instead of 1.0",
    },
    KnownMismatch {
        case: "comb(0.0,0.0,exact=True,repetition=True)",
        roadmap: "1.9.500",
        summary: "comb(0, 0, exact=True, repetition=True) returns 0.0 instead of 1.0",
    },
    KnownMismatch {
        case: "comb(5.8,2.9,exact=True,repetition=True)",
        roadmap: "1.9.501",
        summary: "comb(n, k, exact=True, repetition=True) floors n+k-1 instead of flooring n and k first",
    },
    KnownMismatch {
        case: "comb(66.0,33.0,exact=True,repetition=False)",
        roadmap: "1.9.502",
        summary: "comb(66, 33, exact=True) panics on intermediate i64 overflow despite fitting in i64",
    },
    KnownMismatch {
        case: "lambertw(bp_below_m0_k0)",
        roadmap: "1.9.503",
        summary: "lambertw ignores -0.0 sign on (-inf, -1/e) branch cut in _sqrt/_branch_point_series",
    },
    KnownMismatch {
        case: "lambertw(bp_below_m0_k-1)",
        roadmap: "1.9.503",
        summary: "lambertw uses real branch-point series for k=-1 at (-0.368, -0.0) below -1/e",
    },
    KnownMismatch {
        case: "lambertw(neg_cut_0.5_m0_k0)",
        roadmap: "1.9.503",
        summary: "lambertw ignores -0.0 sign on (-inf, -1/e) branch cut in _sqrt",
    },
];

/// Baryon program exercising all `apis.txt` cases and `ValueError` argument checks.
const APIS_PROGRAM: &str = r#"from math import inf, nan
from special import comb, factorial, kelvin, lambertw, logsumexp, mathieu_even_coef
from special import mathieu_odd_coef, obl_cv_seq, perm, pro_cv_seq, roots_chebyt, roots_chebyu
from special import roots_gegenbauer, roots_genlaguerre, roots_hermite, roots_hermitenorm
from special import roots_jacobi, roots_laguerre, roots_legendre, softmax


def run_comb(n: f64, k: f64, exact: bool, rep: bool) -> f64:
    if exact and rep:
        return comb(n, k, exact=True, repetition=True)
    if exact:
        return comb(n, k, exact=True, repetition=False)
    if rep:
        return comb(n, k, exact=False, repetition=True)
    return comb(n, k, exact=False, repetition=False)


def run_roots(family: str, n: int, alpha: f64, beta: f64) -> tuple[Array[f64, 1], Array[f64, 1]]:
    if family == "legendre":
        return roots_legendre(n)
    if family == "chebyt":
        return roots_chebyt(n)
    if family == "chebyu":
        return roots_chebyu(n)
    if family == "hermite":
        return roots_hermite(n)
    if family == "hermitenorm":
        return roots_hermitenorm(n)
    if family == "laguerre":
        return roots_laguerre(n)
    if family == "genlaguerre":
        return roots_genlaguerre(n, alpha)
    if family == "jacobi":
        return roots_jacobi(n, alpha, beta)
    return roots_gegenbauer(n, alpha)


def print_arr(arr: Array[f64, 1]):
    out = f"{len(arr)}"
    for i in range(len(arr)):
        out = out + " " + f"{arr[i]}"
    print(out)


def check_value_errors():
    try:
        _ = mathieu_even_coef(-1.0, 1.0)
        print("err_even_neg_m FAIL")
    except ValueError as err:
        print("err_even_neg_m OK", err.message)
    try:
        _ = mathieu_even_coef(0.5, 1.0)
        print("err_even_half_m FAIL")
    except ValueError as err:
        print("err_even_half_m OK", err.message)
    try:
        _ = mathieu_even_coef(0.0, -1.0)
        print("err_even_neg_q FAIL")
    except ValueError as err:
        print("err_even_neg_q OK", err.message)
    try:
        _ = mathieu_even_coef(0.0, inf)
        print("err_even_inf_q FAIL")
    except ValueError as err:
        print("err_even_inf_q OK", err.message)
    try:
        _ = mathieu_odd_coef(0.0, 1.0)
        print("err_odd_zero_m FAIL")
    except ValueError as err:
        print("err_odd_zero_m OK", err.message)
    try:
        _ = mathieu_odd_coef(1.5, 1.0)
        print("err_odd_half_m FAIL")
    except ValueError as err:
        print("err_odd_half_m OK", err.message)
    try:
        _ = mathieu_odd_coef(1.0, -0.5)
        print("err_odd_neg_q FAIL")
    except ValueError as err:
        print("err_odd_neg_q OK", err.message)
    try:
        _ = pro_cv_seq(-1.0, 2.0, 1.0)
        print("err_pro_neg_m FAIL")
    except ValueError as err:
        print("err_pro_neg_m OK", err.message)
    try:
        _ = pro_cv_seq(0.5, 2.0, 1.0)
        print("err_pro_half_m FAIL")
    except ValueError as err:
        print("err_pro_half_m OK", err.message)
    try:
        _ = pro_cv_seq(0.0, 200.0, 1.0)
        print("err_pro_span FAIL")
    except ValueError as err:
        print("err_pro_span OK", err.message)
    try:
        _ = pro_cv_seq(0.0, 2.0, nan)
        print("err_pro_nan_c FAIL")
    except ValueError as err:
        print("err_pro_nan_c OK", err.message)
    try:
        _ = obl_cv_seq(0.0, 2.0, -inf)
        print("err_obl_inf_c FAIL")
    except ValueError as err:
        print("err_obl_inf_c OK", err.message)


def main() -> Raises[None, OSError | ValueError]:
    with open("apis.txt") as cases:
        for line in cases:
            fields = line.split()
            kind = fields[0].copy()
            if kind == "kelvin":
                be, ke, bep, kep = kelvin(float(fields[2]))
                print(be.real, be.imag, ke.real, ke.imag, bep.real, bep.imag, kep.real, kep.imag)
            elif kind == "comb":
                print(run_comb(float(fields[2]), float(fields[3]), fields[4] == "1", fields[5] == "1"))
            elif kind == "perm":
                if fields[4] == "1":
                    print(perm(float(fields[2]), float(fields[3]), exact=True))
                else:
                    print(perm(float(fields[2]), float(fields[3]), exact=False))
            elif kind == "factorial":
                if fields[3] == "1":
                    print(factorial(float(fields[2]), exact=True))
                else:
                    print(factorial(float(fields[2]), exact=False))
            elif kind == "logsumexp":
                n = int(fields[2])
                arr = Array.zeros(n, f64)
                for i in range(n):
                    arr[i] = float(fields[3 + i])
                print(logsumexp(arr))
            elif kind == "softmax":
                n = int(fields[2])
                arr = Array.zeros(n, f64)
                for i in range(n):
                    arr[i] = float(fields[3 + i])
                print_arr(softmax(arr))
            elif kind == "lambertw":
                w = lambertw(complex(float(fields[2]), float(fields[3])), int(fields[4]), tol=float(fields[5]))
                print(w.real, w.imag)
            elif kind == "mathieu_even_coef":
                print_arr(mathieu_even_coef(float(fields[2]), float(fields[3])))
            elif kind == "mathieu_odd_coef":
                print_arr(mathieu_odd_coef(float(fields[2]), float(fields[3])))
            elif kind == "pro_cv_seq":
                print_arr(pro_cv_seq(float(fields[2]), float(fields[3]), float(fields[4])))
            elif kind == "obl_cv_seq":
                print_arr(obl_cv_seq(float(fields[2]), float(fields[3]), float(fields[4])))
            elif kind == "roots_moment":
                n = int(fields[3])
                k = int(fields[6])
                xs, ws = run_roots(fields[2], n, float(fields[4]), float(fields[5]))
                total = 0.0
                for i in range(n):
                    power = 1.0
                    for _ in range(k):
                        power *= xs[i]
                    total += ws[i] * power
                print(total)
    check_value_errors()
"#;

/// Baryon program exercising `roots_*` invalid parameter panics and integer exact overflows.
const PANIC_PROGRAM: &str = r#"import sys
from special import comb, factorial, roots_gegenbauer, roots_genlaguerre, roots_jacobi
from special import roots_legendre


def main():
    case_name = sys.argv[1].copy()
    if case_name == "roots_legendre_n0":
        _, _ = roots_legendre(0)
    elif case_name == "roots_genlaguerre_alpha":
        _, _ = roots_genlaguerre(3, -1.5)
    elif case_name == "roots_jacobi_alpha":
        _, _ = roots_jacobi(3, -1.0, 0.5)
    elif case_name == "roots_gegenbauer_alpha":
        _, _ = roots_gegenbauer(3, -0.6)
    elif case_name == "comb_overflow":
        print(comb(67.0, 33.0, exact=True))
    elif case_name == "comb_66_33_exact":
        print(comb(66.0, 33.0, exact=True))
    elif case_name == "factorial_overflow":
        print(factorial(21.0, exact=True))
"#;

/// Evaluates one line of `apis.txt` against the corresponding line of Baryon stdout.
fn eval_api_line(
    fixture_line: &str,
    got_line: &str,
) -> Result<(String, Result<(), String>), String> {
    let fields: Vec<&str> = fixture_line.split_whitespace().collect();
    let got: Vec<&str> = got_line.split_whitespace().collect();
    let kind = fields[0];
    let case_id = fields[1].to_owned();
    let outcome = match kind {
        "kelvin" => verify_kelvin(&fields, &got),
        "comb" => verify_scalar(&got, fields[6], 8.0),
        "perm" => verify_scalar(&got, fields[5], 8.0),
        "factorial" => verify_scalar(&got, fields[4], 8.0),
        "logsumexp" => {
            let n: usize = fields[2].parse().map_err(|e| format!("bad len: {e}"))?;
            verify_scalar(&got, fields[3 + n], 8.0)
        }
        "softmax" => {
            let n: usize = fields[2].parse().map_err(|e| format!("bad len: {e}"))?;
            verify_array(&fields[3 + n..], &got, 8.0, 1.0)
        }
        "lambertw" => verify_lambertw(&fields, &got),
        "mathieu_even_coef" | "mathieu_odd_coef" => {
            let len: usize = fields[4].parse().map_err(|e| format!("bad len: {e}"))?;
            if got.len() == len + 1 {
                verify_array(&fields[5..5 + len], &got, 16.0, 1.0)
            } else {
                Err(format!(
                    "expected {len} elements, got {}",
                    got.len().saturating_sub(1)
                ))
            }
        }
        "pro_cv_seq" | "obl_cv_seq" => {
            let len: usize = fields[5].parse().map_err(|e| format!("bad len: {e}"))?;
            if got.len() == len + 1 {
                verify_array(&fields[6..6 + len], &got, 64.0, 0.0)
            } else {
                Err(format!(
                    "expected {len} elements, got {}",
                    got.len().saturating_sub(1)
                ))
            }
        }
        "roots_moment" => {
            let want = parse_f64(fields[7])?;
            let scale = parse_f64(fields[8])?;
            if got.len() == 1 {
                check_f64(parse_f64(got[0])?, want, scale, 128.0, false)
            } else {
                Err(format!("expected 1 float, got {got:?}"))
            }
        }
        other => return Err(format!("unknown fixture kind `{other}`")),
    };
    Ok((case_id, outcome))
}

/// Checks all 8 float components returned by `kelvin(x)`.
fn verify_kelvin(fields: &[&str], got: &[&str]) -> Result<(), String> {
    if got.len() != 8 {
        return Err(format!("expected 8 floats for kelvin, got {got:?}"));
    }
    for part in 0..4 {
        let scale = parse_f64(fields[11 + part])?;
        for sub in 0..2 {
            let idx = 2 * part + sub;
            let want = parse_f64(fields[3 + idx])?;
            let val = parse_f64(got[idx])?;
            check_f64(val, want, scale, 32.0, false)
                .map_err(|msg| format!("component {part}.{sub}: {msg}"))?;
        }
    }
    Ok(())
}

/// Checks a single scalar float output line.
fn verify_scalar(got: &[&str], want_str: &str, tol: f64) -> Result<(), String> {
    if got.len() != 1 {
        return Err(format!("expected 1 float, got {got:?}"));
    }
    let want = parse_f64(want_str)?;
    let val = parse_f64(got[0])?;
    check_f64(val, want, want.abs(), tol, false)
}

/// Checks an array printed as `<len> <elem0> ...`.
fn verify_array(want_strs: &[&str], got: &[&str], tol: f64, min_scale: f64) -> Result<(), String> {
    if got.is_empty() {
        return Err("missing array output".to_owned());
    }
    let got_len: usize = got[0]
        .parse()
        .map_err(|e| format!("bad array length `{}`: {e}", got[0]))?;
    if got_len != want_strs.len() || got.len() != got_len + 1 {
        return Err(format!(
            "length mismatch: expected {}, got {got_len} ({} tokens)",
            want_strs.len(),
            got.len() - 1
        ));
    }
    for (idx, (want_s, got_s)) in want_strs.iter().zip(&got[1..]).enumerate() {
        let want = parse_f64(want_s)?;
        let val = parse_f64(got_s)?;
        let scale = if min_scale > 0.0 {
            want.abs().max(min_scale)
        } else {
            want.abs()
        };
        check_f64(val, want, scale, tol, false).map_err(|msg| format!("index {idx}: {msg}"))?;
    }
    Ok(())
}

/// Checks `lambertw(z, k, tol=...)` real and imaginary parts against relative error bound.
fn verify_lambertw(fields: &[&str], got: &[&str]) -> Result<(), String> {
    if got.len() != 2 {
        return Err(format!("expected 2 floats for lambertw, got {got:?}"));
    }
    let want_re = parse_f64(fields[6])?;
    let want_im = parse_f64(fields[7])?;
    let scale = parse_f64(fields[8])?;
    let rel_tol = parse_f64(fields[9])?;
    let got_re = parse_f64(got[0])?;
    let got_im = parse_f64(got[1])?;
    let tol_ulp = (rel_tol / f64::EPSILON).max(16.0);
    let check_zero = fields[1].contains("m0") || fields[1].contains("p0");
    check_f64(got_re, want_re, scale, tol_ulp, check_zero).map_err(|msg| format!("real: {msg}"))?;
    check_f64(got_im, want_im, scale, tol_ulp, check_zero).map_err(|msg| format!("imag: {msg}"))?;
    Ok(())
}

/// Runs the untested-APIs and keyword-argument differential oracle suite.
#[test]
fn special_untested_apis_and_kwargs_match_oracle() {
    let fixture_dir = fixtures_dir();
    let fixture_text =
        fs::read_to_string(fixture_dir.join("apis.txt")).expect("read apis.txt fixture");
    let (output, _scratch) = run_program(
        "oracle-special-apis",
        APIS_PROGRAM,
        fixture_dir,
        &["apis.txt"],
    )
    .expect("compile and run special apis oracle program");
    assert!(
        output.status.success(),
        "special apis program failed:\n{}",
        stderr(&output)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let out_lines: Vec<&str> = stdout.lines().collect();
    let fix_lines: Vec<&str> = fixture_text.lines().collect();
    assert_eq!(
        out_lines.len(),
        fix_lines.len() + 12,
        "unexpected line count in special apis output"
    );

    let mut results: Vec<(String, Result<(), String>)> = Vec::new();
    for (fix, got) in fix_lines.iter().zip(out_lines.iter()) {
        results.push(eval_api_line(fix, got).expect("parse apis line"));
    }

    for got in &out_lines[fix_lines.len()..] {
        let mut parts = got.splitn(3, ' ');
        let id = parts.next().unwrap_or_default().to_owned();
        let status = parts.next().unwrap_or_default();
        let outcome = if status == "OK" {
            Ok(())
        } else {
            Err(format!("expected ValueError, got `{got}`"))
        };
        results.push((id, outcome));
    }

    let panic_dir =
        package("oracle-special-panics", &[("main.byn", PANIC_PROGRAM)]).expect("panic package");
    let (built, exe) = baryon_build(&panic_dir).expect("build panic program");
    assert!(built.status.success(), "{}", stderr(&built));

    let panic_cases = [
        ("roots_legendre_n0", "n must be a positive integer."),
        ("roots_genlaguerre_alpha", "alpha must be greater than -1."),
        (
            "roots_jacobi_alpha",
            "alpha and beta must be greater than -1.",
        ),
        ("roots_gegenbauer_alpha", "alpha must be greater than -0.5."),
        ("comb_overflow", "overflow"),
        ("factorial_overflow", "overflow"),
    ];
    for (arg, expected_msg) in panic_cases {
        let ran = Command::new(&exe)
            .arg(arg)
            .output()
            .expect("run panic case");
        let err = stderr(&ran);
        let outcome = if ran.status.code() == Some(101) && err.contains(expected_msg) {
            Ok(())
        } else {
            Err(format!(
                "expected exit 101 containing `{expected_msg}`, got {:?}: {err}",
                ran.status.code()
            ))
        };
        results.push((format!("panic/{arg}"), outcome));
    }

    let exact66 = Command::new(&exe)
        .arg("comb_66_33_exact")
        .output()
        .expect("run comb_66_33_exact");
    let exact66_outcome = if exact66.status.success() {
        let got = String::from_utf8_lossy(&exact66.stdout);
        let tokens: Vec<&str> = got.split_whitespace().collect();
        verify_scalar(&tokens, "7.219428434016266e+18", 8.0)
    } else {
        Err(format!(
            "exit {:?}: {}",
            exact66.status.code(),
            stderr(&exact66).trim()
        ))
    };
    results.push((
        "comb(66.0,33.0,exact=True,repetition=False)".to_owned(),
        exact66_outcome,
    ));

    assert_oracle_results("special::apis", KNOWN, &results);
}
