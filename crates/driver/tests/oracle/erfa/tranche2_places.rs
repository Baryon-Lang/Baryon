//! Differential oracle tests for `erfa` Tranche 2 star places (`14`), multi-body light
//! deflection (`3` + `LdBody`), and `plan94` (`1`) routines (`18` total) against `pyerfa`
//! `2.0.1.5` (roadmap `3.31.2`, `3.100.15`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche2_places`.
const KNOWN_PLACES: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 14 star-place routines, 3 multi-body deflection
/// routines (`LdBody`), and `plan94`.
const PLACES_PROGRAM: &str = r#"from erfa import (
    ErfaError, LdBody, apcg13, apcs13, aper, aper13, apio13, atcc13, atccq, atci13,
    atciq, atciqn, atco13, atic13, aticqn, atio13, atoc13, atoi13, ldn, plan94,
)
from helpers import (
    astrom_at, emit_astrom, emit_f64s, emit_pv, emit_vec3, load_f64_buf, load_i64_buf,
    pv_at, vec3_at,
)


def bodies_at(fv: Array[f64, 1], count: int, start: int) -> list[LdBody]:
    out: list[LdBody] = []
    for k in range(count):
        at = start + k * 8
        out.append(LdBody(fv[at], fv[at + 1], pv_at(fv, at + 2)))
    return out


def run_case(
    op: str, cid: str, typ: str, fv: Array[f64, 1], iv: Array[i64, 1], fi: int, ii: int
) -> Raises[None, ErfaError]:
    if op == "apcg13":
        emit_astrom(cid, apcg13(fv[fi], fv[fi + 1]))
    elif op == "apcs13":
        emit_astrom(cid, apcs13(fv[fi], fv[fi + 1], pv_at(fv, fi + 2)))
    elif op == "aper":
        emit_astrom(cid, aper(fv[fi], astrom_at(fv, fi + 1)))
    elif op == "aper13":
        emit_astrom(cid, aper13(fv[fi], fv[fi + 1], astrom_at(fv, fi + 2)))
    elif op == "apio13":
        emit_astrom(
            cid,
            apio13(
                fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
                fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
            ),
        )
    elif op == "atciq":
        ri, di = atciq(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            astrom_at(fv, fi + 6),
        )
        emit_f64s(cid, [ri, di])
    elif op == "atccq":
        ra, da = atccq(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            astrom_at(fv, fi + 6),
        )
        emit_f64s(cid, [ra, da])
    elif op == "atci13":
        ri, di, eo = atci13(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            fv[fi + 6], fv[fi + 7],
        )
        emit_f64s(cid, [ri, di, eo])
    elif op == "atic13":
        rc, dc, eo = atic13(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [rc, dc, eo])
    elif op == "atcc13":
        ra, da = atcc13(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            fv[fi + 6], fv[fi + 7],
        )
        emit_f64s(cid, [ra, da])
    elif op == "atco13":
        aob, zob, hob, dob, rob, eo = atco13(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
            fv[fi + 12], fv[fi + 13], fv[fi + 14], fv[fi + 15], fv[fi + 16], fv[fi + 17],
        )
        emit_f64s(cid, [aob, zob, hob, dob, rob, eo])
    elif op == "atio13":
        aob, zob, hob, dob, rob = atio13(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
            fv[fi + 12], fv[fi + 13],
        )
        emit_f64s(cid, [aob, zob, hob, dob, rob])
    elif op == "atoc13":
        rc, dc = atoc13(
            typ, fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
            fv[fi + 12], fv[fi + 13],
        )
        emit_f64s(cid, [rc, dc])
    elif op == "atoi13":
        ri, di = atoi13(
            typ, fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
            fv[fi + 12], fv[fi + 13],
        )
        emit_f64s(cid, [ri, di])
    elif op == "ldn":
        b = bodies_at(fv, iv[ii], fi + 6)
        emit_vec3(cid, ldn(b, vec3_at(fv, fi), vec3_at(fv, fi + 3)))
    elif op == "atciqn":
        b = bodies_at(fv, iv[ii], fi + 37)
        ri, di = atciqn(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            astrom_at(fv, fi + 6), b,
        )
        emit_f64s(cid, [ri, di])
    elif op == "aticqn":
        b = bodies_at(fv, iv[ii], fi + 33)
        rc, dc = aticqn(fv[fi], fv[fi + 1], astrom_at(fv, fi + 2), b)
        emit_f64s(cid, [rc, dc])
    elif op == "plan94":
        emit_pv(cid, plan94(fv[fi], fv[fi + 1], iv[ii]))


def main() -> Raises[None, OSError | ErfaError | ValueError]:
    fv = load_f64_buf("tranche2_inputs.bin")
    iv = load_i64_buf("tranche2_ints.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            typ = "" if len(parts) < 5 else parts[4].copy()
            run_case(
                parts[0].copy(), parts[1].copy(), typ, fv, iv, int(parts[2]), int(parts[3])
            )
"#;

/// Verifies all 14 star-place routines, 3 multi-body deflection routines, and `plan94`.
#[test]
fn star_places_deflection_and_plan94_match_oracle() {
    verify_group(
        "erfa::tranche2_places",
        "erfa-t2-places",
        PLACES_PROGRAM,
        "tranche2.json",
        &["tranche2_inputs.bin", "tranche2_ints.bin"],
        "places",
        KNOWN_PLACES,
    );
}
