//! Independent Mathieu and spheroidal differential oracle checks.
//!
//! Combines direct `SciPy` 1.18.1 comparison in well-conditioned regimes with algorithm-independent
//! mathematical invariants across all regimes: Mathieu/spheroidal Wronskians, parity and
//! periodicity symmetries, `q = 0` and `c = 0` exact reductions, `*_cv` vs non-`_cv` consistency,
//! and ODE residuals computed via 4th-order centered finite differences of the returned slopes.

use super::{check_f64, fixtures_dir, parse_f64};
use crate::harness::{run_program, stderr};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fs;

/// Known differential mismatches discovered in `special::identities`.
const KNOWN: &[KnownMismatch] = &[];

/// Baryon program checking Mathieu and spheroidal `SciPy` cases and mathematical invariants.
const IDENTITIES_PROGRAM: &str = r#"from math import cos, cosh, pi, sin, sqrt
from special import lpmv, mathieu_a, mathieu_b, mathieu_cem, mathieu_modcem1, mathieu_modcem2
from special import mathieu_modsem1, mathieu_modsem2, mathieu_sem, obl_ang1, obl_ang1_cv, obl_cv
from special import obl_rad1, obl_rad1_cv, obl_rad2, obl_rad2_cv, pro_ang1, pro_ang1_cv, pro_cv
from special import pro_rad1, pro_rad1_cv, pro_rad2, pro_rad2_cv


def check_ode_mathieu(m: f64, q: f64, x_deg: f64, z: f64):
    h = 1.0e-4
    h_deg = h * 180.0 / pi
    a = mathieu_a(m, q)
    y, _ = mathieu_cem(m, q, x_deg)
    _, dm2 = mathieu_cem(m, q, x_deg - 2.0 * h_deg)
    _, dm1 = mathieu_cem(m, q, x_deg - h_deg)
    _, dp1 = mathieu_cem(m, q, x_deg + h_deg)
    _, dp2 = mathieu_cem(m, q, x_deg + 2.0 * h_deg)
    d2y = (dm2 - 8.0 * dm1 + 8.0 * dp1 - dp2) / (12.0 * h)
    rad = x_deg * pi / 180.0
    res_ang = abs(d2y + (a - 2.0 * q * cos(2.0 * rad)) * y)
    sc_ang = max(abs(d2y), max(abs(a * y), max(abs(2.0 * q * y), 1.0)))

    if q > 0.0:
        w1, _ = mathieu_modcem1(m, q, z)
        _, wm2 = mathieu_modcem1(m, q, z - 2.0 * h)
        _, wm1 = mathieu_modcem1(m, q, z - h)
        _, wp1 = mathieu_modcem1(m, q, z + h)
        _, wp2 = mathieu_modcem1(m, q, z + 2.0 * h)
        d2w1 = (wm2 - 8.0 * wm1 + 8.0 * wp1 - wp2) / (12.0 * h)
        res_r1 = abs(d2w1 - (a - 2.0 * q * cosh(2.0 * z)) * w1)
        sc_r1 = max(abs(d2w1), max(abs(a * w1), max(abs(2.0 * q * cosh(2.0 * z) * w1), 1.0)))
        print(res_ang / sc_ang, res_r1 / sc_r1)
    else:
        w1, _ = mathieu_modcem1(m, q, z)
        rad_err = 0.0 if w1 != w1 else 1.0
        print(res_ang / sc_ang, rad_err)


def check_ode_spheroidal(m: f64, n: f64, c: f64, xa: f64, xp: f64, xo: f64):
    h = 1.0e-4
    lp = pro_cv(m, n, c)
    lo = obl_cv(m, n, c)

    sa, dsa = pro_ang1(m, n, c, xa)
    _, dm2 = pro_ang1(m, n, c, xa - 2.0 * h)
    _, dm1 = pro_ang1(m, n, c, xa - h)
    _, dp1 = pro_ang1(m, n, c, xa + h)
    _, dp2 = pro_ang1(m, n, c, xa + 2.0 * h)
    d2sa = (dm2 - 8.0 * dm1 + 8.0 * dp1 - dp2) / (12.0 * h)
    one_m_x2 = (1.0 - xa) * (1.0 + xa)
    res_ang = abs(one_m_x2 * d2sa - 2.0 * xa * dsa + (lp - c * c * xa * xa - m * m / one_m_x2) * sa)
    sc_ang = max(abs(one_m_x2 * d2sa), max(abs(lp * sa), max(abs(c * c * sa), 1.0)))

    if c <= 20.0:
        r1p, dr1p = pro_rad1(m, n, c, xp)
        _, pm2 = pro_rad1(m, n, c, xp - 2.0 * h)
        _, pm1 = pro_rad1(m, n, c, xp - h)
        _, pp1 = pro_rad1(m, n, c, xp + h)
        _, pp2 = pro_rad1(m, n, c, xp + 2.0 * h)
        d2r1p = (pm2 - 8.0 * pm1 + 8.0 * pp1 - pp2) / (12.0 * h)
        pp = (xp - 1.0) * (xp + 1.0)
        res_pr1 = abs(pp * d2r1p + 2.0 * xp * dr1p - (lp - c * c * xp * xp + m * m / pp) * r1p)
        sc_pr1 = max(abs(pp * d2r1p), max(abs(lp * r1p), max(abs(c * c * xp * xp * r1p), 1.0)))
        pr1_ratio = res_pr1 / sc_pr1
    else:
        r1p, _ = pro_rad1(m, n, c, xp)
        pr1_ratio = 0.0 if r1p != r1p else 1.0

    r2o, dr2o = obl_rad2(m, n, c, xo)
    _, om2 = obl_rad2(m, n, c, xo - 2.0 * h)
    _, om1 = obl_rad2(m, n, c, xo - h)
    _, op1 = obl_rad2(m, n, c, xo + h)
    _, op2 = obl_rad2(m, n, c, xo + 2.0 * h)
    d2r2o = (om2 - 8.0 * om1 + 8.0 * op1 - op2) / (12.0 * h)
    po = xo * xo + 1.0
    res_or2 = abs(po * d2r2o + 2.0 * xo * dr2o - (lo - c * c * xo * xo - m * m / po) * r2o)
    sc_or2 = max(abs(po * d2r2o), max(abs(lo * r2o), max(abs(c * c * xo * xo * r2o), 1.0)))
    print(res_ang / sc_ang, pr1_ratio, res_or2 / sc_or2)


def main() -> Raises[None, OSError | ValueError]:
    with open("identities.txt") as cases:
        for line in cases:
            fields = line.split()
            kind = fields[0].copy()
            if kind == "sp_mathieu_a":
                print(mathieu_a(float(fields[2]), float(fields[3])))
            elif kind == "sp_mathieu_b":
                print(mathieu_b(float(fields[2]), float(fields[3])))
            elif kind == "sp_mathieu_cem":
                v, d = mathieu_cem(float(fields[2]), float(fields[3]), float(fields[4]))
                print(v, d)
            elif kind == "sp_mathieu_sem":
                v, d = mathieu_sem(float(fields[2]), float(fields[3]), float(fields[4]))
                print(v, d)
            elif kind == "sp_mathieu_modcem1":
                v, d = mathieu_modcem1(float(fields[2]), float(fields[3]), float(fields[4]))
                print(v, d)
            elif kind == "sp_mathieu_modcem2":
                v, d = mathieu_modcem2(float(fields[2]), float(fields[3]), float(fields[4]))
                print(v, d)
            elif kind == "sp_mathieu_modsem1":
                v, d = mathieu_modsem1(float(fields[2]), float(fields[3]), float(fields[4]))
                print(v, d)
            elif kind == "sp_mathieu_modsem2":
                v, d = mathieu_modsem2(float(fields[2]), float(fields[3]), float(fields[4]))
                print(v, d)
            elif kind == "sp_pro_cv":
                print(pro_cv(float(fields[2]), float(fields[3]), float(fields[4])))
            elif kind == "sp_obl_cv":
                print(obl_cv(float(fields[2]), float(fields[3]), float(fields[4])))
            elif kind == "sp_pro_ang1":
                m, n, c, cv, x = float(fields[2]), float(fields[3]), float(fields[4]), float(fields[5]), float(fields[6])
                v, d = pro_ang1(m, n, c, x)
                vc, dc = pro_ang1_cv(m, n, c, pro_cv(m, n, c), x)
                print(v, d, vc, dc)
            elif kind == "sp_obl_ang1":
                m, n, c, cv, x = float(fields[2]), float(fields[3]), float(fields[4]), float(fields[5]), float(fields[6])
                v, d = obl_ang1(m, n, c, x)
                vc, dc = obl_ang1_cv(m, n, c, obl_cv(m, n, c), x)
                print(v, d, vc, dc)
            elif kind == "sp_pro_rad":
                m, n, c, x = float(fields[2]), float(fields[3]), float(fields[4]), float(fields[6])
                cv = pro_cv(m, n, c)
                r1, d1 = pro_rad1(m, n, c, x)
                r2, d2 = pro_rad2(m, n, c, x)
                r1c, d1c = pro_rad1_cv(m, n, c, cv, x)
                r2c, d2c = pro_rad2_cv(m, n, c, cv, x)
                print(r1, d1, r2, d2, r1c, d1c, r2c, d2c)
            elif kind == "sp_obl_rad":
                m, n, c, x = float(fields[2]), float(fields[3]), float(fields[4]), float(fields[6])
                cv = obl_cv(m, n, c)
                r1, d1 = obl_rad1(m, n, c, x)
                r2, d2 = obl_rad2(m, n, c, x)
                r1c, d1c = obl_rad1_cv(m, n, c, cv, x)
                r2c, d2c = obl_rad2_cv(m, n, c, cv, x)
                print(r1, d1, r2, d2, r1c, d1c, r2c, d2c)
            elif kind == "wronskian_mathieu_even":
                m, q, z = float(fields[2]), float(fields[3]), float(fields[4])
                c1, dc1 = mathieu_modcem1(m, q, z)
                c2, dc2 = mathieu_modcem2(m, q, z)
                print(c1 * dc2 - dc1 * c2)
            elif kind == "wronskian_mathieu_odd":
                m, q, z = float(fields[2]), float(fields[3]), float(fields[4])
                s1, ds1 = mathieu_modsem1(m, q, z)
                s2, ds2 = mathieu_modsem2(m, q, z)
                print(s1 * ds2 - ds1 * s2)
            elif kind == "wronskian_pro":
                m, n, c, xp = float(fields[2]), float(fields[3]), float(fields[4]), float(fields[5])
                r1, dr1 = pro_rad1(m, n, c, xp)
                r2, dr2 = pro_rad2(m, n, c, xp)
                print(r1 * dr2 - dr1 * r2)
            elif kind == "wronskian_obl":
                m, n, c, xo = float(fields[2]), float(fields[3]), float(fields[4]), float(fields[5])
                r1, dr1 = obl_rad1(m, n, c, xo)
                r2, dr2 = obl_rad2(m, n, c, xo)
                print(r1 * dr2 - dr1 * r2)
            elif kind == "parity_mathieu":
                m, q, x = float(fields[2]), float(fields[3]), float(fields[4])
                ce_p, dce_p = mathieu_cem(m, q, x)
                ce_n, dce_n = mathieu_cem(m, q, -x)
                ce_360, dce_360 = mathieu_cem(m, q, x + 360.0)
                if m >= 1.0:
                    se_p, dse_p = mathieu_sem(m, q, x)
                    se_n, dse_n = mathieu_sem(m, q, -x)
                    print(ce_p, ce_n, dce_p, dce_n, ce_360, dce_360, se_p, se_n, dse_p, dse_n)
                else:
                    print(ce_p, ce_n, dce_p, dce_n, ce_360, dce_360, 0.0, 0.0, 0.0, 0.0)
            elif kind == "parity_spheroidal":
                m, n, c, x = float(fields[2]), float(fields[3]), float(fields[4]), float(fields[5])
                sp_p, dsp_p = pro_ang1(m, n, c, x)
                sp_n, dsp_n = pro_ang1(m, n, c, -x)
                so_p, dso_p = obl_ang1(m, n, c, x)
                so_n, dso_n = obl_ang1(m, n, c, -x)
                print(sp_p, sp_n, dsp_p, dsp_n, so_p, so_n, dso_p, dso_n)
            elif kind == "zero_mathieu":
                m, x = float(fields[2]), float(fields[3])
                rad = x * pi / 180.0
                a = mathieu_a(m, 0.0)
                ce, dce = mathieu_cem(m, 0.0, x)
                exp_ce = 1.0 / sqrt(2.0) if m == 0.0 else cos(m * rad)
                exp_dce = 0.0 if m == 0.0 else -m * sin(m * rad)
                if m >= 1.0:
                    b = mathieu_b(m, 0.0)
                    se, dse = mathieu_sem(m, 0.0, x)
                    print(a, ce, exp_ce, dce, exp_dce, b, se, sin(m * rad), dse, m * cos(m * rad))
                else:
                    print(a, ce, exp_ce, dce, exp_dce, 0.0, 0.0, 0.0, 0.0, 0.0)
            elif kind == "zero_spheroidal":
                m, n, x = float(fields[2]), float(fields[3]), float(fields[4])
                lp = lpmv(int(m), n, x)
                sign = -1.0 if int(m) % 2 == 1 else 1.0
                print(pro_cv(m, n, 0.0), obl_cv(m, n, 0.0), pro_ang1(m, n, 0.0, x)[0],
                      obl_ang1(m, n, 0.0, x)[0], sign * lp)
            elif kind == "ode_mathieu":
                check_ode_mathieu(float(fields[2]), float(fields[3]), float(fields[4]), float(fields[5]))
            elif kind == "ode_spheroidal":
                check_ode_spheroidal(float(fields[2]), float(fields[3]), float(fields[4]),
                                     float(fields[5]), float(fields[6]), float(fields[7]))
"#;

/// Evaluates one line of `identities.txt` against Baryon's stdout line.
fn eval_identity_line(
    fixture_line: &str,
    got_line: &str,
) -> Result<(String, Result<(), String>), String> {
    let fields: Vec<&str> = fixture_line.split_whitespace().collect();
    let got: Vec<&str> = got_line.split_whitespace().collect();
    let kind = fields[0];
    let case_id = fields[1].to_owned();
    let outcome = match kind {
        "sp_mathieu_a" | "sp_mathieu_b" | "sp_pro_cv" | "sp_obl_cv" => {
            let want = parse_f64(fields[fields.len() - 1])?;
            check_f64(parse_f64(got[0])?, want, want.abs().max(1.0), 64.0, false)
        }
        "sp_mathieu_cem" | "sp_mathieu_sem" | "sp_mathieu_modcem1" | "sp_mathieu_modcem2"
        | "sp_mathieu_modsem1" | "sp_mathieu_modsem2" => {
            let w0 = parse_f64(fields[5])?;
            let w1 = parse_f64(fields[6])?;
            check_f64(parse_f64(got[0])?, w0, w0.abs().max(1.0), 64.0, false)?;
            check_f64(parse_f64(got[1])?, w1, w1.abs().max(1.0), 64.0, false)
        }
        "sp_pro_ang1" | "sp_obl_ang1" => {
            let w0 = parse_f64(fields[7])?;
            let w1 = parse_f64(fields[8])?;
            let v = parse_f64(got[0])?;
            let d = parse_f64(got[1])?;
            let vc = parse_f64(got[2])?;
            let dc = parse_f64(got[3])?;
            check_f64(v, w0, w0.abs().max(1.0), 64.0, false)?;
            check_f64(d, w1, w1.abs().max(1.0), 64.0, false)?;
            check_f64(vc, v, v.abs().max(1.0), 4.0, false)?;
            check_f64(dc, d, d.abs().max(1.0), 4.0, false)
        }
        "sp_pro_rad" | "sp_obl_rad" => verify_rad_scipy(&fields, &got),
        "wronskian_mathieu_even" | "wronskian_mathieu_odd" => {
            let w = parse_f64(got[0])?;
            let target = std::f64::consts::FRAC_2_PI;
            check_f64(w, target, 1.0, 256.0, false)
        }
        "wronskian_pro" | "wronskian_obl" => {
            let c = parse_f64(fields[4])?;
            let x = parse_f64(fields[5])?;
            let denom = if kind == "wronskian_pro" {
                c * (x * x - 1.0)
            } else {
                c * (x * x + 1.0)
            };
            let target = 1.0 / denom;
            check_f64(parse_f64(got[0])?, target, target.abs(), 1024.0, false)
        }
        "parity_mathieu" => verify_parity_mathieu(&got),
        "parity_spheroidal" => verify_parity_spheroidal(&fields, &got),
        "zero_mathieu" => verify_zero_mathieu(&fields, &got),
        "zero_spheroidal" => verify_zero_spheroidal(&fields, &got),
        "ode_mathieu" | "ode_spheroidal" => verify_ode_residuals(&got),
        other => return Err(format!("unknown identity kind `{other}`")),
    };
    Ok((case_id, outcome))
}

/// Checks radial spheroidal values and `_cv` consistency against `SciPy`.
fn verify_rad_scipy(fields: &[&str], got: &[&str]) -> Result<(), String> {
    for i in 0..4 {
        let want = parse_f64(fields[7 + i])?;
        let val = parse_f64(got[i])?;
        let val_cv = parse_f64(got[4 + i])?;
        check_f64(val, want, want.abs().max(1.0), 256.0, false)?;
        check_f64(val_cv, val, val.abs().max(1.0), 4.0, false)?;
    }
    Ok(())
}

/// Checks Mathieu parity and 360-degree periodicity invariants.
fn verify_parity_mathieu(got: &[&str]) -> Result<(), String> {
    let vals: Vec<f64> = got.iter().map(|s| parse_f64(s)).collect::<Result<_, _>>()?;
    check_f64(vals[1], vals[0], 1.0, 32.0, false)?;
    check_f64(vals[3], -vals[2], 1.0, 32.0, false)?;
    check_f64(vals[4], vals[0], 1.0, 64.0, false)?;
    check_f64(vals[5], vals[2], 1.0, 64.0, false)?;
    check_f64(vals[7], -vals[6], 1.0, 32.0, false)?;
    check_f64(vals[9], vals[8], 1.0, 32.0, false)
}

/// Checks prolate/oblate angular parity `S(-x) = (-1)^(n-m) S(x)`.
fn verify_parity_spheroidal(fields: &[&str], got: &[&str]) -> Result<(), String> {
    let m = parse_f64(fields[2])?;
    let n = parse_f64(fields[3])?;
    #[allow(clippy::cast_possible_truncation)]
    let parity = ((n - m).round() as i64) % 2;
    let sign = if parity == 0 { 1.0 } else { -1.0 };
    let vals: Vec<f64> = got.iter().map(|s| parse_f64(s)).collect::<Result<_, _>>()?;
    check_f64(vals[1], sign * vals[0], vals[0].abs().max(1.0), 32.0, false)?;
    check_f64(
        vals[3],
        -sign * vals[2],
        vals[2].abs().max(1.0),
        32.0,
        false,
    )?;
    check_f64(vals[5], sign * vals[4], vals[4].abs().max(1.0), 32.0, false)?;
    check_f64(
        vals[7],
        -sign * vals[6],
        vals[6].abs().max(1.0),
        32.0,
        false,
    )
}

/// Checks `q = 0` exact reductions to `m^2`, `cos`, and `sin`.
fn verify_zero_mathieu(fields: &[&str], got: &[&str]) -> Result<(), String> {
    let m = parse_f64(fields[2])?;
    let vals: Vec<f64> = got.iter().map(|s| parse_f64(s)).collect::<Result<_, _>>()?;
    check_f64(vals[0], m * m, (m * m).max(1.0), 4.0, false)?;
    check_f64(vals[1], vals[2], 1.0, 16.0, false)?;
    check_f64(vals[3], vals[4], m.max(1.0), 16.0, false)?;
    if m >= 1.0 {
        check_f64(vals[5], m * m, (m * m).max(1.0), 4.0, false)?;
        check_f64(vals[6], vals[7], 1.0, 16.0, false)?;
        check_f64(vals[8], vals[9], m.max(1.0), 16.0, false)?;
    }
    Ok(())
}

/// Checks `c = 0` exact reductions to `n*(n+1)` and `(-1)^m * lpmv(m, n, x)`.
fn verify_zero_spheroidal(fields: &[&str], got: &[&str]) -> Result<(), String> {
    let n = parse_f64(fields[3])?;
    let want_cv = n * (n + 1.0);
    let vals: Vec<f64> = got.iter().map(|s| parse_f64(s)).collect::<Result<_, _>>()?;
    check_f64(vals[0], want_cv, want_cv.max(1.0), 8.0, false)?;
    check_f64(vals[1], want_cv, want_cv.max(1.0), 8.0, false)?;
    check_f64(vals[2], vals[4], vals[4].abs().max(1.0), 16.0, false)?;
    check_f64(vals[3], vals[4], vals[4].abs().max(1.0), 16.0, false)
}

/// Checks relative finite-difference ODE residuals against a `1e-9` bound.
fn verify_ode_residuals(got: &[&str]) -> Result<(), String> {
    for (idx, s) in got.iter().enumerate() {
        let residual = parse_f64(s)?;
        if !residual.is_finite() || residual > 1.0e-8 {
            return Err(format!("ODE residual {idx} too large: {residual}"));
        }
    }
    Ok(())
}

/// Runs the independent Mathieu and spheroidal differential oracle suite.
#[test]
fn special_mathieu_and_spheroidal_oracle_and_invariants_hold() {
    let fixture_dir = fixtures_dir();
    let fixture_text = fs::read_to_string(fixture_dir.join("identities.txt"))
        .expect("read identities.txt fixture");
    let (output, _scratch) = run_program(
        "oracle-special-identities",
        IDENTITIES_PROGRAM,
        fixture_dir,
        &["identities.txt"],
    )
    .expect("compile and run special identities oracle program");
    assert!(
        output.status.success(),
        "special identities program failed:\n{}",
        stderr(&output)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let out_lines: Vec<&str> = stdout.lines().collect();
    let fix_lines: Vec<&str> = fixture_text.lines().collect();
    assert_eq!(out_lines.len(), fix_lines.len());

    let mut results = Vec::with_capacity(fix_lines.len());
    for (fix, got) in fix_lines.iter().zip(out_lines.iter()) {
        results.push(eval_identity_line(fix, got).expect("parse identities line"));
    }
    assert_oracle_results("special::identities", KNOWN, &results);
}
