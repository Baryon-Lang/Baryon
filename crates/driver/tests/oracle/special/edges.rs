//! Direct `SciPy` differential edge, signed-zero, subnormal, and seam sweep across all real
//! families of `special`.
//!
//! Checks `NaN`, `±inf`, `+0.0` vs `-0.0` (including zero sign), subnormals (`5e-324`, `1e-315`,
//! `2.225e-308`), exact integer/half-integer poles and zeros, `jvp`/`yvp`/`ivp`/`kvp` across
//! derivative orders `0..=4` (plus negative `n` panics), and piecewise cutoff boundaries.

use super::{KNOWN_EDGES as KNOWN, check_f64, fixtures_dir, parse_f64};
use crate::harness::{baryon_build, package, run_program, stderr};
use crate::known::assert_oracle_results;
use std::fs;
use std::process::Command;

/// Baryon program evaluating all `edges.txt` real-function cases.
const EDGES_PROGRAM: &str = r#"from special import beta, betainc, betaincc, betaln, binom, dawsn, digamma, ellipe
from special import ellipeinc, ellipk, ellipkinc, ellipkm1, elliprc, elliprd, elliprf, elliprg
from special import entr, erf, erfc, erfcinv, erfcx, erfinv, eval_chebyt, eval_chebyu
from special import eval_gegenbauer, eval_genlaguerre, eval_hermite, eval_hermitenorm
from special import eval_laguerre, eval_legendre, exp1, expi, expit, expn, gamma, gammainc
from special import gammaincc, gammainccinv, gammaincinv, gammaln, gammasgn, hyp0f1, hyp1f1
from special import hyp2f1, hyperu, i0, i0e, i1, i1e, iv, ive, ivp, j0, j1, jn, jv, jve, jvp
from special import k0, k0e, k1, k1e, kl_div, kn, kolmogi, kolmogorov, kv, kve, kvp, log_expit
from special import log_ndtr, loggamma, logit, lpmv, ndtr, ndtri, owens_t, poch, polygamma, psi
from special import rel_entr, rgamma, spherical_in, spherical_jn, spherical_kn, spherical_yn
from special import spence, xlog1py, xlogy, y0, y1, yn, yv, yve, yvp, zeta, zetac


def run1(name: str, x: f64) -> f64:
    if name == "gamma":
        return gamma(x)
    if name == "rgamma":
        return rgamma(x)
    if name == "gammaln":
        return gammaln(x)
    if name == "loggamma":
        return loggamma(x)
    if name == "gammasgn":
        return gammasgn(x)
    if name == "psi":
        return psi(x)
    if name == "digamma":
        return digamma(x)
    if name == "erf":
        return erf(x)
    if name == "erfc":
        return erfc(x)
    if name == "erfcx":
        return erfcx(x)
    if name == "erfinv":
        return erfinv(x)
    if name == "erfcinv":
        return erfcinv(x)
    if name == "ndtr":
        return ndtr(x)
    if name == "ndtri":
        return ndtri(x)
    if name == "log_ndtr":
        return log_ndtr(x)
    if name == "dawsn":
        return dawsn(x)
    if name == "j0":
        return j0(x)
    if name == "j1":
        return j1(x)
    if name == "y0":
        return y0(x)
    if name == "y1":
        return y1(x)
    if name == "i0":
        return i0(x)
    if name == "i1":
        return i1(x)
    if name == "i0e":
        return i0e(x)
    if name == "i1e":
        return i1e(x)
    if name == "k0":
        return k0(x)
    if name == "k1":
        return k1(x)
    if name == "k0e":
        return k0e(x)
    if name == "k1e":
        return k1e(x)
    if name == "expit":
        return expit(x)
    if name == "log_expit":
        return log_expit(x)
    if name == "logit":
        return logit(x)
    if name == "entr":
        return entr(x)
    if name == "exp1":
        return exp1(x)
    if name == "expi":
        return expi(x)
    if name == "zeta":
        return zeta(x)
    if name == "zetac":
        return zetac(x)
    if name == "spence":
        return spence(x)
    if name == "ellipk":
        return ellipk(x)
    if name == "ellipkm1":
        return ellipkm1(x)
    if name == "ellipe":
        return ellipe(x)
    if name == "kolmogorov":
        return kolmogorov(x)
    return kolmogi(x)


def run2(name: str, a: f64, b: f64) -> f64:
    if name == "beta":
        return beta(a, b)
    if name == "betaln":
        return betaln(a, b)
    if name == "poch":
        return poch(a, b)
    if name == "jv":
        return jv(a, b)
    if name == "yv":
        return yv(a, b)
    if name == "iv":
        return iv(a, b)
    if name == "kv":
        return kv(a, b)
    if name == "jve":
        return jve(a, b)
    if name == "yve":
        return yve(a, b)
    if name == "ive":
        return ive(a, b)
    if name == "kve":
        return kve(a, b)
    if name == "xlogy":
        return xlogy(a, b)
    if name == "xlog1py":
        return xlog1py(a, b)
    if name == "rel_entr":
        return rel_entr(a, b)
    if name == "kl_div":
        return kl_div(a, b)
    if name == "binom":
        return binom(a, b)
    if name == "zeta":
        return zeta(a, b)
    if name == "ellipkinc":
        return ellipkinc(a, b)
    if name == "ellipeinc":
        return ellipeinc(a, b)
    if name == "elliprc":
        return elliprc(a, b)
    if name == "hyp0f1":
        return hyp0f1(a, b)
    if name == "gammainc":
        return gammainc(a, b)
    if name == "gammaincc":
        return gammaincc(a, b)
    if name == "gammaincinv":
        return gammaincinv(a, b)
    if name == "gammainccinv":
        return gammainccinv(a, b)
    return owens_t(a, b)


def run2i(name: str, a: int, b: f64) -> f64:
    if name == "polygamma":
        return polygamma(a, b)
    if name == "jn":
        return jn(a, b)
    if name == "yn":
        return yn(a, b)
    if name == "kn":
        return kn(a, b)
    if name == "expn":
        return expn(a, b)
    if name == "eval_legendre":
        return eval_legendre(a, b)
    if name == "eval_chebyt":
        return eval_chebyt(a, b)
    if name == "eval_chebyu":
        return eval_chebyu(a, b)
    if name == "eval_hermite":
        return eval_hermite(a, b)
    if name == "eval_hermitenorm":
        return eval_hermitenorm(a, b)
    return eval_laguerre(a, b)


def main() -> Raises[None, OSError | ValueError]:
    with open("edges.txt") as cases:
        for line in cases:
            fields = line.split()
            kind = fields[0].copy()
            name = fields[2].copy()
            if kind == "real1":
                print(run1(name, float(fields[3])))
            elif kind == "real2":
                print(run2(name, float(fields[3]), float(fields[4])))
            elif kind == "real2i":
                print(run2i(name, int(float(fields[3])), float(fields[4])))
            elif kind == "real3":
                a, b, c = float(fields[3]), float(fields[4]), float(fields[5])
                if name == "elliprf":
                    print(elliprf(a, b, c))
                elif name == "elliprd":
                    print(elliprd(a, b, c))
                elif name == "elliprg":
                    print(elliprg(a, b, c))
                elif name == "hyp1f1":
                    print(hyp1f1(a, b, c))
                elif name == "hyperu":
                    print(hyperu(a, b, c))
                elif name == "betainc":
                    print(betainc(a, b, c))
                else:
                    print(betaincc(a, b, c))
            elif kind == "real3i":
                n_idx, p1, p2 = int(float(fields[3])), float(fields[4]), float(fields[5])
                if name == "eval_genlaguerre":
                    print(eval_genlaguerre(n_idx, p1, p2))
                elif name == "eval_gegenbauer":
                    print(eval_gegenbauer(n_idx, p1, p2))
                else:
                    print(lpmv(n_idx, p1, p2))
            elif kind == "besselp":
                v, x, n = float(fields[3]), float(fields[4]), int(fields[5])
                if name == "jvp":
                    print(jvp(v, x, n))
                elif name == "yvp":
                    print(yvp(v, x, n))
                elif name == "ivp":
                    print(ivp(v, x, n))
                else:
                    print(kvp(v, x, n))
            elif kind == "spherical":
                n, x, deriv = int(fields[3]), float(fields[4]), fields[5] == "1"
                if name == "spherical_jn":
                    print(spherical_jn(n, x, deriv))
                elif name == "spherical_yn":
                    print(spherical_yn(n, x, deriv))
                elif name == "spherical_in":
                    print(spherical_in(n, x, deriv))
                else:
                    print(spherical_kn(n, x, deriv))
            elif kind == "hyp2f1":
                print(hyp2f1(float(fields[2]), float(fields[3]), float(fields[4]), float(fields[5])))
"#;

/// Baryon program checking negative derivative order panics for `jvp`, `yvp`, `ivp`, `kvp`.
const NEG_DERIV_PROGRAM: &str = r#"import sys
from special import ivp, jvp, kvp, yvp


def main():
    fn = sys.argv[1].copy()
    if fn == "jvp":
        print(jvp(1.0, 2.0, -1))
    elif fn == "yvp":
        print(yvp(1.0, 2.0, -1))
    elif fn == "ivp":
        print(ivp(1.0, 2.0, -1))
    else:
        print(kvp(1.0, 2.0, -1))
"#;

/// Evaluates one line of `edges.txt` against Baryon's printed scalar output.
fn eval_edge_line(
    fixture_line: &str,
    got_line: &str,
) -> Result<(String, Result<(), String>), String> {
    let fields: Vec<&str> = fixture_line.split_whitespace().collect();
    let kind = fields[0];
    let case_id = fields[1].to_owned();
    let got = parse_f64(got_line.trim())?;
    let outcome = match kind {
        "real1" => {
            let want = parse_f64(fields[4])?;
            let zsign = fields[5] == "1";
            let tol = parse_f64(fields[6])?;
            check_f64(got, want, want.abs(), tol, zsign)
        }
        "real2" | "real2i" => {
            let want = parse_f64(fields[5])?;
            let zsign = fields[6] == "1";
            let tol = parse_f64(fields[7])?;
            check_f64(got, want, want.abs(), tol, zsign)
        }
        "real3" | "real3i" => {
            let want = parse_f64(fields[6])?;
            let zsign = fields[7] == "1";
            let tol = parse_f64(fields[8])?;
            check_f64(got, want, want.abs(), tol, zsign)
        }
        "besselp" => {
            let want = parse_f64(fields[6])?;
            check_f64(got, want, want.abs().max(1.0), 512.0, false)
        }
        "spherical" => {
            let want = parse_f64(fields[6])?;
            check_f64(got, want, want.abs(), 256.0, false)
        }
        "hyp2f1" => {
            let want = parse_f64(fields[6])?;
            check_f64(got, want, want.abs().max(1.0), 128.0, false)
        }
        other => return Err(format!("unknown edge kind `{other}`")),
    };
    Ok((case_id, outcome))
}

/// Runs the direct `SciPy` edge, signed-zero, subnormal, and piecewise seam sweep.
#[test]
fn special_real_edges_subnormals_and_seams_match_scipy() {
    let fixture_dir = fixtures_dir();
    let fixture_text =
        fs::read_to_string(fixture_dir.join("edges.txt")).expect("read edges.txt fixture");
    let (output, _scratch) = run_program(
        "oracle-special-edges",
        EDGES_PROGRAM,
        fixture_dir,
        &["edges.txt"],
    )
    .expect("compile and run special edges oracle program");
    assert!(
        output.status.success(),
        "special edges program failed:\n{}",
        stderr(&output)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let out_lines: Vec<&str> = stdout.lines().collect();
    let fix_lines: Vec<&str> = fixture_text.lines().collect();
    assert_eq!(out_lines.len(), fix_lines.len());

    let mut results = Vec::with_capacity(fix_lines.len() + 4);
    for (fix, got) in fix_lines.iter().zip(out_lines.iter()) {
        results.push(eval_edge_line(fix, got).expect("parse edges line"));
    }

    let panic_dir = package(
        "oracle-special-besselp-neg",
        &[("main.byn", NEG_DERIV_PROGRAM)],
    )
    .expect("panic package");
    let (built, exe) = baryon_build(&panic_dir).expect("build neg deriv program");
    assert!(built.status.success(), "{}", stderr(&built));
    for fn_name in ["jvp", "yvp", "ivp", "kvp"] {
        let ran = Command::new(&exe)
            .arg(fn_name)
            .output()
            .expect("run neg deriv");
        let err = stderr(&ran);
        let outcome = if ran.status.code() == Some(101)
            && err.contains("n must be a non-negative integer")
        {
            Ok(())
        } else {
            Err(format!(
                "expected exit 101 containing `n must be a non-negative integer`, got {:?}: {err}",
                ran.status.code()
            ))
        };
        results.push((format!("{fn_name}_neg_n_panic"), outcome));
    }

    assert_oracle_results("special::edges", KNOWN, &results);
}
