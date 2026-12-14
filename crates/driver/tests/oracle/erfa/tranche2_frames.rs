//! Differential oracle tests for `erfa` Tranche 2 catalogue frames (`11`) and long-term
//! precession (`7`) routines (`18` total) against `pyerfa` `2.0.1.5` (roadmap `3.31.2`,
//! `3.100.15`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche2_frames`.
const KNOWN_FRAMES: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 11 catalogue-frame and 7 long-term precession
/// routines of `erfa`.
const FRAMES_PROGRAM: &str = r#"from erfa import (
    fk425, fk45z, fk524, fk52h, fk54z, fk5hip, fk5hz, g2icrs, h2fk5, hfk5z, icrs2g,
    lteceq, ltecm, lteqec, ltp, ltpb, ltpecl, ltpequ,
)
from helpers import emit_f64s, emit_mat3, emit_vec3, hex_mat3, hex_vec3, load_f64_buf


def run_case(op: str, cid: str, fv: Array[f64, 1], fi: int) -> None:
    if op == "fk5hip":
        r5h, s5h = fk5hip()
        print(f"CASE\t{cid}\tOK\t{hex_mat3(r5h)}{hex_vec3(s5h)}")
    elif op == "icrs2g":
        dl, db = icrs2g(fv[fi], fv[fi + 1])
        emit_f64s(cid, [dl, db])
    elif op == "g2icrs":
        dr, dd = g2icrs(fv[fi], fv[fi + 1])
        emit_f64s(cid, [dr, dd])
    elif op == "fk425":
        r, d, dr, dd, px, rv = fk425(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5]
        )
        emit_f64s(cid, [r, d, dr, dd, px, rv])
    elif op == "fk524":
        r, d, dr, dd, px, rv = fk524(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5]
        )
        emit_f64s(cid, [r, d, dr, dd, px, rv])
    elif op == "fk45z":
        r, d = fk45z(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [r, d])
    elif op == "fk54z":
        r, d, dr, dd = fk54z(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [r, d, dr, dd])
    elif op == "fk52h":
        rh, dh, drh, ddh, pxh, rvh = fk52h(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5]
        )
        emit_f64s(cid, [rh, dh, drh, ddh, pxh, rvh])
    elif op == "h2fk5":
        r5, d5, dr5, dd5, px5, rv5 = h2fk5(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5]
        )
        emit_f64s(cid, [r5, d5, dr5, dd5, px5, rv5])
    elif op == "fk5hz":
        rh, dh = fk5hz(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [rh, dh])
    elif op == "hfk5z":
        r5, d5, dr5, dd5 = hfk5z(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [r5, d5, dr5, dd5])
    elif op == "ltpecl":
        emit_vec3(cid, ltpecl(fv[fi]))
    elif op == "ltpequ":
        emit_vec3(cid, ltpequ(fv[fi]))
    elif op == "ltp":
        emit_mat3(cid, ltp(fv[fi]))
    elif op == "ltpb":
        emit_mat3(cid, ltpb(fv[fi]))
    elif op == "ltecm":
        emit_mat3(cid, ltecm(fv[fi]))
    elif op == "lteqec":
        dl, db = lteqec(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [dl, db])
    elif op == "lteceq":
        dr, dd = lteceq(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [dr, dd])


def main() -> Raises[None, OSError | ValueError]:
    fv = load_f64_buf("tranche2_inputs.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            run_case(parts[0].copy(), parts[1].copy(), fv, int(parts[2]))
"#;

/// Verifies all 11 catalogue-frame and 7 long-term precession routines against `pyerfa`.
#[test]
fn catalogue_frames_and_longterm_match_oracle() {
    verify_group(
        "erfa::tranche2_frames",
        "erfa-t2-frames",
        FRAMES_PROGRAM,
        "tranche2.json",
        &["tranche2_inputs.bin"],
        "frames",
        KNOWN_FRAMES,
    );
}
