//! Differential oracle tests for `erfa` Tranche 2 geometry, projections (`6`), horizon (`2`),
//! ecliptic (`2`), rounded calendar (`1`), sexagesimal (`5`), and vector/PV helper (`17`)
//! routines (`33` total) against `pyerfa` `2.0.1.5` (roadmap `3.31.2`, `3.100.15`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche2_geom`.
const KNOWN_GEOM: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 33 Tranche 2 geometry, projection, horizon,
/// ecliptic, rounded-calendar, sexagesimal, and vector/PV routines of `erfa`.
const GEOM_PROGRAM: &str = r#"from erfa import (
    ErfaError, a2af, a2tf, af2a, cpv, eceq06, eqec06, hd2ae, hd2pa, jdcalf, p2pv, p2s,
    pap, pas, pv2p, pvdpv, pvm, pvup, pvxpv, rm2v, rv2m, s2p, s2xpv, sxpv, tf2a, tf2d,
    tpors, tporv, tpsts, tpstv, tpxes, tpxev, zpv, zr,
)
from helpers import (
    emit_f64s, emit_mat3, emit_pv, emit_vec3, hex_vec3, load_f64_buf, load_i64_buf,
    mat3_at, pv_at, vec3_at,
)


def decode_str(tok: str) -> str:
    if tok == "(empty)":
        return ""
    if tok == "(space)":
        return " "
    return tok.copy()


def run_case(
    op: str, cid: str, sign_tok: str, fv: Array[f64, 1], iv: Array[i64, 1], fi: int, ii: int
) -> Raises[None, ErfaError]:
    if op == "tpxes":
        xi, eta = tpxes(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [xi, eta])
    elif op == "tpxev":
        xi, eta = tpxev(vec3_at(fv, fi), vec3_at(fv, fi + 3))
        emit_f64s(cid, [xi, eta])
    elif op == "tpsts":
        a, b = tpsts(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [a, b])
    elif op == "tpstv":
        emit_vec3(cid, tpstv(fv[fi], fv[fi + 1], vec3_at(fv, fi + 2)))
    elif op == "tpors":
        a1, b1, a2, b2 = tpors(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [a1, b1, a2, b2])
    elif op == "tporv":
        v1, v2 = tporv(fv[fi], fv[fi + 1], vec3_at(fv, fi + 2))
        print(f"CASE\t{cid}\tOK\t{hex_vec3(v1)}{hex_vec3(v2)}")
    elif op == "hd2ae":
        az, el = hd2ae(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [az, el])
    elif op == "hd2pa":
        emit_f64s(cid, [hd2pa(fv[fi], fv[fi + 1], fv[fi + 2])])
    elif op == "eqec06":
        dl, db = eqec06(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [dl, db])
    elif op == "eceq06":
        dr, dd = eceq06(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [dr, dd])
    elif op == "jdcalf":
        y, m, d, frac = jdcalf(iv[ii], fv[fi], fv[fi + 1])
        print(f"CASE\t{cid}\tOK\t{y}\t{m}\t{d}\t{frac}")
    elif op == "a2af":
        sign, dmsf = a2af(iv[ii], fv[fi])
        print(f"CASE\t{cid}\tOK\t{sign}\t{dmsf[0]}\t{dmsf[1]}\t{dmsf[2]}\t{dmsf[3]}")
    elif op == "a2tf":
        sign, hmsf = a2tf(iv[ii], fv[fi])
        print(f"CASE\t{cid}\tOK\t{sign}\t{hmsf[0]}\t{hmsf[1]}\t{hmsf[2]}\t{hmsf[3]}")
    elif op == "af2a":
        emit_f64s(cid, [af2a(decode_str(sign_tok), iv[ii], iv[ii + 1], fv[fi])])
    elif op == "tf2a":
        emit_f64s(cid, [tf2a(decode_str(sign_tok), iv[ii], iv[ii + 1], fv[fi])])
    elif op == "tf2d":
        emit_f64s(cid, [tf2d(decode_str(sign_tok), iv[ii], iv[ii + 1], fv[fi])])
    elif op == "zpv":
        emit_pv(cid, zpv())
    elif op == "zr":
        emit_mat3(cid, zr())
    elif op == "cpv":
        emit_pv(cid, cpv(pv_at(fv, fi)))
    elif op == "p2pv":
        emit_pv(cid, p2pv(vec3_at(fv, fi)))
    elif op == "pv2p":
        emit_vec3(cid, pv2p(pv_at(fv, fi)))
    elif op == "p2s":
        th, ph, r = p2s(vec3_at(fv, fi))
        emit_f64s(cid, [th, ph, r])
    elif op == "s2p":
        emit_vec3(cid, s2p(fv[fi], fv[fi + 1], fv[fi + 2]))
    elif op == "pap":
        emit_f64s(cid, [pap(vec3_at(fv, fi), vec3_at(fv, fi + 3))])
    elif op == "pas":
        emit_f64s(cid, [pas(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "pvdpv":
        dpv = pvdpv(pv_at(fv, fi), pv_at(fv, fi + 6))
        emit_f64s(cid, [dpv[0], dpv[1]])
    elif op == "pvxpv":
        emit_pv(cid, pvxpv(pv_at(fv, fi), pv_at(fv, fi + 6)))
    elif op == "pvm":
        rm, sm = pvm(pv_at(fv, fi))
        emit_f64s(cid, [rm, sm])
    elif op == "pvup":
        emit_vec3(cid, pvup(fv[fi], pv_at(fv, fi + 1)))
    elif op == "sxpv":
        emit_pv(cid, sxpv(fv[fi], pv_at(fv, fi + 1)))
    elif op == "s2xpv":
        emit_pv(cid, s2xpv(fv[fi], fv[fi + 1], pv_at(fv, fi + 2)))
    elif op == "rv2m":
        emit_mat3(cid, rv2m(vec3_at(fv, fi)))
    elif op == "rm2v":
        emit_vec3(cid, rm2v(mat3_at(fv, fi)))


def main() -> Raises[None, OSError | ErfaError | ValueError]:
    fv = load_f64_buf("tranche2_inputs.bin")
    iv = load_i64_buf("tranche2_ints.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            sign_tok = "" if len(parts) < 5 else parts[4].copy()
            run_case(
                parts[0].copy(), parts[1].copy(), sign_tok, fv, iv, int(parts[2]), int(parts[3])
            )
"#;

/// Verifies all 33 Tranche 2 projection, horizon, ecliptic, rounded-calendar, sexagesimal, and
/// vector/PV routines of `erfa` against `pyerfa` `2.0.1.5`.
#[test]
fn projections_horizon_sexagesimal_and_pv_match_oracle() {
    verify_group(
        "erfa::tranche2_geom",
        "erfa-t2-geom",
        GEOM_PROGRAM,
        "tranche2.json",
        &["tranche2_inputs.bin", "tranche2_ints.bin"],
        "geom",
        KNOWN_GEOM,
    );
}
