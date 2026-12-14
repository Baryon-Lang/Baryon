//! Differential oracle tests for `erfa` fundamental arguments (`13`), precession/nutation
//! (`10`), and Earth rotation (`12`) routines against `pyerfa` `2.0.1.5` (roadmap `3.31.1`,
//! `3.100.14`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche1_models`.
const KNOWN_MODELS: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 35 fundamental-argument, precession/nutation, and
/// Earth-rotation routines of `erfa`.
const MODELS_PROGRAM: &str = r#"from erfa import (
    Mat3, bp06, bpn2xy, c2i06a, c2ixys, c2tcio, ecm06, eors, era00, fad03, fae03, faf03,
    faju03, fal03, falp03, fama03, fame03, faom03, fapa03, fasa03, faur03, fave03, fw2m,
    gmst06, gst06, gst06a, nut00a, nut06a, obl06, obl80, pfw06, pmat06, pnm06a, pom00, s06,
    sp00,
)
from helpers import emit_f64s, emit_mat3, hex_mat3, load_f64_buf, mat3_at


def emit_bp06(cid: str, rb: Mat3, rp: Mat3, rbp: Mat3) -> None:
    print(f"CASE\t{cid}\tOK\t{hex_mat3(rb)}{hex_mat3(rp)}{hex_mat3(rbp)}")


def run_case(op: str, cid: str, fv: Array[f64, 1], fi: int) -> None:
    if op == "fad03":
        emit_f64s(cid, [fad03(fv[fi])])
    elif op == "fae03":
        emit_f64s(cid, [fae03(fv[fi])])
    elif op == "faf03":
        emit_f64s(cid, [faf03(fv[fi])])
    elif op == "faju03":
        emit_f64s(cid, [faju03(fv[fi])])
    elif op == "fal03":
        emit_f64s(cid, [fal03(fv[fi])])
    elif op == "falp03":
        emit_f64s(cid, [falp03(fv[fi])])
    elif op == "fama03":
        emit_f64s(cid, [fama03(fv[fi])])
    elif op == "fame03":
        emit_f64s(cid, [fame03(fv[fi])])
    elif op == "faom03":
        emit_f64s(cid, [faom03(fv[fi])])
    elif op == "fapa03":
        emit_f64s(cid, [fapa03(fv[fi])])
    elif op == "fasa03":
        emit_f64s(cid, [fasa03(fv[fi])])
    elif op == "faur03":
        emit_f64s(cid, [faur03(fv[fi])])
    elif op == "fave03":
        emit_f64s(cid, [fave03(fv[fi])])
    elif op == "nut00a":
        dp, de = nut00a(fv[fi], fv[fi + 1])
        emit_f64s(cid, [dp, de])
    elif op == "nut06a":
        dp, de = nut06a(fv[fi], fv[fi + 1])
        emit_f64s(cid, [dp, de])
    elif op == "obl06":
        emit_f64s(cid, [obl06(fv[fi], fv[fi + 1])])
    elif op == "obl80":
        emit_f64s(cid, [obl80(fv[fi], fv[fi + 1])])
    elif op == "pfw06":
        g, p, s, e = pfw06(fv[fi], fv[fi + 1])
        emit_f64s(cid, [g, p, s, e])
    elif op == "fw2m":
        emit_mat3(cid, fw2m(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3]))
    elif op == "pmat06":
        emit_mat3(cid, pmat06(fv[fi], fv[fi + 1]))
    elif op == "bp06":
        rb, rp, rbp = bp06(fv[fi], fv[fi + 1])
        emit_bp06(cid, rb, rp, rbp)
    elif op == "pnm06a":
        emit_mat3(cid, pnm06a(fv[fi], fv[fi + 1]))
    elif op == "ecm06":
        emit_mat3(cid, ecm06(fv[fi], fv[fi + 1]))
    elif op == "era00":
        emit_f64s(cid, [era00(fv[fi], fv[fi + 1])])
    elif op == "gmst06":
        emit_f64s(cid, [gmst06(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "gst06":
        emit_f64s(
            cid, [gst06(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], mat3_at(fv, fi + 4))]
        )
    elif op == "gst06a":
        emit_f64s(cid, [gst06a(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "bpn2xy":
        x, y = bpn2xy(mat3_at(fv, fi))
        emit_f64s(cid, [x, y])
    elif op == "eors":
        emit_f64s(cid, [eors(mat3_at(fv, fi), fv[fi + 9])])
    elif op == "s06":
        emit_f64s(cid, [s06(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "c2ixys":
        emit_mat3(cid, c2ixys(fv[fi], fv[fi + 1], fv[fi + 2]))
    elif op == "c2i06a":
        emit_mat3(cid, c2i06a(fv[fi], fv[fi + 1]))
    elif op == "sp00":
        emit_f64s(cid, [sp00(fv[fi], fv[fi + 1])])
    elif op == "pom00":
        emit_mat3(cid, pom00(fv[fi], fv[fi + 1], fv[fi + 2]))
    elif op == "c2tcio":
        emit_mat3(cid, c2tcio(mat3_at(fv, fi), fv[fi + 9], mat3_at(fv, fi + 10)))


def main() -> Raises[None, OSError | ValueError]:
    fv = load_f64_buf("tranche1_inputs.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            run_case(parts[0].copy(), parts[1].copy(), fv, int(parts[2]))
"#;

/// Verifies all 35 fundamental-argument, precession/nutation, and Earth-rotation routines.
#[test]
fn arguments_precession_and_rotation_match_oracle() {
    verify_group(
        "erfa::tranche1_models",
        "erfa-t1-models",
        MODELS_PROGRAM,
        "tranche1.json",
        &["tranche1_inputs.bin"],
        "models",
        KNOWN_MODELS,
    );
}
