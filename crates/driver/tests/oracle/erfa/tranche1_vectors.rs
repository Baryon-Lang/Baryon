//! Differential oracle tests for `erfa` vector/matrix routines (`33` functions) and ERFA
//! constants (`30` constants) against `pyerfa` `2.0.1.5` (roadmap `3.31.1`, `3.100.14`).

use super::check::{check_f64_erfa, decode_f64_vec};
use super::{load_manifest, parse_cases, run_erfa_program, verify_group};
use crate::known::{KnownMismatch, assert_oracle_results};
use std::fmt::Write as _;

/// Known differential mismatches for `erfa::tranche1_vectors`.
const KNOWN_VECTORS: &[KnownMismatch] = &[];

/// Known differential mismatches for `erfa::tranche1_constants`.
const KNOWN_CONSTANTS: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 33 vector and matrix routines of `erfa`.
const VECTORS_PROGRAM: &str = r#"from erfa import (
    anp, anpm, c2s, cp, cr, d2tf, ir, pdp, pm, pmp, pn, ppp, ppsp,
    pv2s, pvmpv, pvppv, pvu, pxp, rx, rxp, rxpv, rxr, ry, rz, s2c, s2pv, sepp, seps,
    sxp, tr, trxp, trxpv, zp,
)
from helpers import (
    emit_f64s, emit_mat3, emit_pv, emit_vec3, load_f64_buf, load_i64_buf, mat3_at, pv_at,
    vec3_at,
)


def run_case(
    op: str, cid: str, fv: Array[f64, 1], iv: Array[i64, 1], fi: int, ii: int
) -> None:
    if op == "zp":
        emit_vec3(cid, zp())
    elif op == "ir":
        emit_mat3(cid, ir())
    elif op == "anp":
        emit_f64s(cid, [anp(fv[fi])])
    elif op == "anpm":
        emit_f64s(cid, [anpm(fv[fi])])
    elif op == "s2c":
        emit_vec3(cid, s2c(fv[fi], fv[fi + 1]))
    elif op == "cp":
        emit_vec3(cid, cp(vec3_at(fv, fi)))
    elif op == "c2s":
        t, p = c2s(vec3_at(fv, fi))
        emit_f64s(cid, [t, p])
    elif op == "pm":
        emit_f64s(cid, [pm(vec3_at(fv, fi))])
    elif op == "pn":
        r_mod, u = pn(vec3_at(fv, fi))
        emit_f64s(cid, [r_mod, u[0], u[1], u[2]])
    elif op == "pdp":
        emit_f64s(cid, [pdp(vec3_at(fv, fi), vec3_at(fv, fi + 3))])
    elif op == "pxp":
        emit_vec3(cid, pxp(vec3_at(fv, fi), vec3_at(fv, fi + 3)))
    elif op == "ppp":
        emit_vec3(cid, ppp(vec3_at(fv, fi), vec3_at(fv, fi + 3)))
    elif op == "pmp":
        emit_vec3(cid, pmp(vec3_at(fv, fi), vec3_at(fv, fi + 3)))
    elif op == "sepp":
        emit_f64s(cid, [sepp(vec3_at(fv, fi), vec3_at(fv, fi + 3))])
    elif op == "sxp":
        emit_vec3(cid, sxp(fv[fi], vec3_at(fv, fi + 1)))
    elif op == "ppsp":
        emit_vec3(cid, ppsp(vec3_at(fv, fi + 1), fv[fi], vec3_at(fv, fi + 4)))
    elif op == "seps":
        emit_f64s(cid, [seps(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "d2tf":
        sign, hmsf = d2tf(iv[ii], fv[fi])
        print(f"CASE\t{cid}\tOK\t{sign}\t{hmsf[0]}\t{hmsf[1]}\t{hmsf[2]}\t{hmsf[3]}")
    elif op == "cr":
        emit_mat3(cid, cr(mat3_at(fv, fi)))
    elif op == "tr":
        emit_mat3(cid, tr(mat3_at(fv, fi)))
    elif op == "rxp":
        emit_vec3(cid, rxp(mat3_at(fv, fi), vec3_at(fv, fi + 9)))
    elif op == "trxp":
        emit_vec3(cid, trxp(mat3_at(fv, fi), vec3_at(fv, fi + 9)))
    elif op == "rxr":
        emit_mat3(cid, rxr(mat3_at(fv, fi), mat3_at(fv, fi + 9)))
    elif op == "rx":
        emit_mat3(cid, rx(fv[fi], mat3_at(fv, fi + 1)))
    elif op == "ry":
        emit_mat3(cid, ry(fv[fi], mat3_at(fv, fi + 1)))
    elif op == "rz":
        emit_mat3(cid, rz(fv[fi], mat3_at(fv, fi + 1)))
    elif op == "rxpv":
        emit_pv(cid, rxpv(mat3_at(fv, fi), pv_at(fv, fi + 9)))
    elif op == "trxpv":
        emit_pv(cid, trxpv(mat3_at(fv, fi), pv_at(fv, fi + 9)))
    elif op == "pvppv":
        emit_pv(cid, pvppv(pv_at(fv, fi), pv_at(fv, fi + 6)))
    elif op == "pvmpv":
        emit_pv(cid, pvmpv(pv_at(fv, fi), pv_at(fv, fi + 6)))
    elif op == "pvu":
        emit_pv(cid, pvu(fv[fi], pv_at(fv, fi + 1)))
    elif op == "pv2s":
        t, p, r, td, pd, rd = pv2s(pv_at(fv, fi))
        emit_f64s(cid, [t, p, r, td, pd, rd])
    elif op == "s2pv":
        emit_pv(cid, s2pv(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5]))


def main() -> Raises[None, OSError | ValueError]:
    fv = load_f64_buf("tranche1_inputs.bin")
    iv = load_i64_buf("tranche1_ints.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            run_case(
                parts[0].copy(), parts[1].copy(), fv, iv, int(parts[2]), int(parts[3])
            )
"#;

/// Verifies all 33 vector and matrix routines of `erfa` against `pyerfa` `2.0.1.5`.
#[test]
fn vectors_and_matrices_match_oracle() {
    verify_group(
        "erfa::tranche1_vectors",
        "erfa-t1-vectors",
        VECTORS_PROGRAM,
        "tranche1.json",
        &["tranche1_inputs.bin", "tranche1_ints.bin"],
        "vectors",
        KNOWN_VECTORS,
    );
}

/// Verifies all 30 exported `erfa` constants against `pyerfa` `2.0.1.5`.
#[test]
fn constants_match_oracle() {
    let manifest = load_manifest("tranche1.json").expect("load tranche1.json");
    let constants = manifest["constants"]
        .as_array()
        .expect("tranche1.json constants array");

    let mut names = Vec::with_capacity(constants.len());
    let mut prints = String::new();
    for entry in constants {
        let name = entry["name"].as_str().expect("constant name");
        let kind = entry["kind"].as_str().expect("constant kind");
        names.push(name);
        if kind == "f64" {
            let _ = writeln!(
                prints,
                "    print(f\"CASE\\tconst/{name}\\t{{hex_f64({name})}}\")"
            );
        } else {
            let _ = writeln!(prints, "    print(f\"CASE\\tconst/{name}\\t{{{name}}}\")");
        }
    }
    let imports = names.join(", ");
    let program = format!(
        "from erfa import {imports}\n\
         from helpers import hex_f64\n\n\n\
         def main() -> None:\n\
         {prints}"
    );
    let stdout = run_erfa_program("erfa-t1-constants", &program, "", &[])
        .expect("run erfa constants program");
    let map = parse_cases(&stdout).expect("parse constant outputs");

    let mut results = Vec::with_capacity(constants.len());
    for entry in constants {
        let name = entry["name"].as_str().expect("constant name");
        let kind = entry["kind"].as_str().expect("constant kind");
        let case_id = format!("const/{name}");
        let outcome = match map.get(&case_id) {
            None => Err(format!("missing output for `{case_id}`")),
            Some(payload) if kind == "f64" => (|| -> Result<(), String> {
                let got_vals = decode_f64_vec(payload)?;
                let want_hex = entry["hex"].as_str().expect("constant hex");
                let want_vals = decode_f64_vec(want_hex)?;
                if got_vals.len() != 1 || want_vals.len() != 1 {
                    return Err(format!("{case_id}: expected 1 float"));
                }
                check_f64_erfa(&case_id, got_vals[0], want_vals[0])
            })(),
            Some(payload) => (|| -> Result<(), String> {
                let want = entry["value"].as_i64().expect("constant int value");
                let got: i64 = payload
                    .parse()
                    .map_err(|err| format!("{case_id}: bad int `{payload}`: {err}"))?;
                if got == want {
                    Ok(())
                } else {
                    Err(format!("{case_id}: got {got}, want {want}"))
                }
            })(),
        };
        results.push((case_id, outcome));
    }
    assert_oracle_results("erfa::tranche1_constants", KNOWN_CONSTANTS, &results);
}
