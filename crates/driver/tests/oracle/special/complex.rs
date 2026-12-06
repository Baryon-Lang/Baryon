//! Differential oracle checks for complex Bessel/Hankel functions and complex `loggamma`.
//!
//! Exercises all 12 complex Bessel/Hankel overloads and functions (`jv`, `yv`, `iv`, `kv`, `jve`,
//! `yve`, `ive`, `kve`, `hankel1`, `hankel2`, `hankel1e`, `hankel2e`) plus `loggamma(complex)`
//! across `z = 0±0j`, negative real axis cuts, invalid arguments, scaled overflow boundaries, and
//! algorithmic seam regimes against both `mpmath` (60 dps) and `SciPy` 1.18.1.

use super::{check_f64, fixtures_dir, parse_f64};
use crate::harness::{run_program, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fs;

/// Known differential mismatches discovered in `special::complex`.
const KNOWN: &[KnownMismatch] = &[];

/// Baryon program evaluating every case in `complex.txt`.
const COMPLEX_PROGRAM: &str = r#"from special import hankel1, hankel1e, hankel2, hankel2e, iv, ive, jv, jve, kv, kve
from special import loggamma, yv, yve


def eval_bessel(name: str, v: f64, z: complex128) -> complex128:
    if name == "jv":
        return jv(v, z)
    if name == "yv":
        return yv(v, z)
    if name == "iv":
        return iv(v, z)
    if name == "kv":
        return kv(v, z)
    if name == "jve":
        return jve(v, z)
    if name == "yve":
        return yve(v, z)
    if name == "ive":
        return ive(v, z)
    if name == "kve":
        return kve(v, z)
    if name == "hankel1":
        return hankel1(v, z)
    if name == "hankel2":
        return hankel2(v, z)
    if name == "hankel1e":
        return hankel1e(v, z)
    return hankel2e(v, z)


def main() -> Raises[None, OSError | ValueError]:
    with open("complex.txt") as cases:
        for line in cases:
            fields = line.split()
            kind = fields[0].copy()
            if kind == "loggamma":
                w = loggamma(complex(float(fields[2]), float(fields[3])))
                print(w.real, w.imag)
            elif kind == "cbessel":
                w = eval_bessel(
                    fields[2].copy(),
                    float(fields[3]),
                    complex(float(fields[4]), float(fields[5])),
                )
                print(w.real, w.imag)
            else:
                w = eval_bessel(
                    fields[2].copy(),
                    float(fields[3]),
                    complex(float(fields[4]), float(fields[5])),
                )
                print(w.real, w.imag)
"#;

/// Verifies one line of `complex.txt` against Baryon's printed `(real, imag)` pair.
fn eval_complex_line(
    fixture_line: &str,
    got_line: &str,
) -> Result<(String, Result<(), String>), String> {
    let fields: Vec<&str> = fixture_line.split_whitespace().collect();
    let got: Vec<&str> = got_line.split_whitespace().collect();
    let kind = fields[0];
    let case_id = fields[1].to_owned();
    if got.len() != 2 {
        return Ok((case_id, Err(format!("expected 2 floats, got {got:?}"))));
    }
    let got_re = parse_f64(got[0])?;
    let got_im = parse_f64(got[1])?;

    let outcome = match kind {
        "cbessel_ovf" => {
            if !got_re.is_finite() || !got_im.is_finite() {
                Ok(())
            } else {
                Err(format!(
                    "expected overflow (non-finite) component, got ({got_re}, {got_im})"
                ))
            }
        }
        "cbessel" => verify_pair(&fields[6..], got_re, got_im),
        "loggamma" => verify_pair(&fields[4..], got_re, got_im),
        other => return Err(format!("unknown complex kind `{other}`")),
    };
    Ok((case_id, outcome))
}

/// Verifies `(got_re, got_im)` against `mpmath` `(mp_re, mp_im, scale)` and optionally `SciPy`.
fn verify_pair(tail: &[&str], got_re: f64, got_im: f64) -> Result<(), String> {
    let mp_re = parse_f64(tail[0])?;
    let mp_im = parse_f64(tail[1])?;
    let scale = parse_f64(tail[2])?;
    let sp_re = parse_f64(tail[3])?;
    let sp_im = parse_f64(tail[4])?;
    let tol = parse_f64(tail[5])?;
    let check_sp = tail[6] == "1";

    check_f64(got_re, mp_re, scale, tol, false).map_err(|msg| format!("vs mpmath real: {msg}"))?;
    check_f64(got_im, mp_im, scale, tol, false).map_err(|msg| format!("vs mpmath imag: {msg}"))?;
    if check_sp {
        check_f64(got_re, sp_re, scale.max(1.0), tol.max(256.0), false)
            .map_err(|msg| format!("vs SciPy real: {msg}"))?;
        check_f64(got_im, sp_im, scale.max(1.0), tol.max(256.0), false)
            .map_err(|msg| format!("vs SciPy imag: {msg}"))?;
    }
    Ok(())
}

/// Runs the complex Bessel, Hankel, and `loggamma` oracle suite.
#[test]
fn special_complex_bessel_and_loggamma_match_oracle() {
    let fixture_dir = fixtures_dir();
    let fixture_text =
        fs::read_to_string(fixture_dir.join("complex.txt")).expect("read complex.txt fixture");
    let (output, _scratch) = run_program(
        "oracle-special-complex",
        COMPLEX_PROGRAM,
        fixture_dir,
        &["complex.txt"],
    )
    .expect("compile and run special complex oracle program");
    assert!(
        output.status.success(),
        "special complex program failed:\n{}",
        stderr(&output)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let out_lines: Vec<&str> = stdout.lines().collect();
    let fix_lines: Vec<&str> = fixture_text.lines().collect();
    assert_eq!(out_lines.len(), fix_lines.len());

    let mut results = Vec::with_capacity(fix_lines.len());
    for (fix, got) in fix_lines.iter().zip(out_lines.iter()) {
        results.push(eval_complex_line(fix, got).expect("parse complex line"));
    }
    assert_oracle_results("special::complex", KNOWN, &results);
}
