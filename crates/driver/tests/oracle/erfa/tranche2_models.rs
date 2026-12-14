//! Differential oracle tests for `erfa` Tranche 2 IAU 1976/1980 (`9`), IAU 2000 (`12`), and
//! IAU 2006 (`6`) precession/nutation routines (`27` total) against `pyerfa` `2.0.1.5`
//! (roadmap `3.31.2`, `3.100.15`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche2_models`.
const KNOWN_MODELS: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 27 IAU 1976/1980, IAU 2000, and IAU 2006
/// precession/nutation routines in Tranche 2.
const MODELS_PROGRAM: &str = r#"from erfa import (
    Mat3, bi00, bp00, eqeq94, fw2xy, gmst82, gst94, num00a, num00b, num06a, numat,
    nut00b, nut80, nutm80, p06e, pb06, pmat00, pmat76, pn00, pn00a, pn00b, pn06, pn06a,
    pnm00a, pnm00b, pnm80, pr00, prec76,
)
from helpers import emit_f64s, emit_mat3, hex_f64, hex_mat3, load_f64_buf


def emit_mats3(cid: str, a: Mat3, b: Mat3, c: Mat3) -> None:
    print(f"CASE\t{cid}\tOK\t{hex_mat3(a)}{hex_mat3(b)}{hex_mat3(c)}")


def emit_pn6(
    cid: str, epsa: f64, rb: Mat3, rp: Mat3, rbp: Mat3, rn: Mat3, rbpn: Mat3
) -> None:
    print(
        f"CASE\t{cid}\tOK\t{hex_f64(epsa)}{hex_mat3(rb)}{hex_mat3(rp)}"
        f"{hex_mat3(rbp)}{hex_mat3(rn)}{hex_mat3(rbpn)}"
    )


def emit_pn8(
    cid: str, dp: f64, de: f64, epsa: f64, rb: Mat3, rp: Mat3, rbp: Mat3, rn: Mat3, rbpn: Mat3
) -> None:
    print(
        f"CASE\t{cid}\tOK\t{hex_f64(dp)}{hex_f64(de)}{hex_f64(epsa)}{hex_mat3(rb)}"
        f"{hex_mat3(rp)}{hex_mat3(rbp)}{hex_mat3(rn)}{hex_mat3(rbpn)}"
    )


def run_case(op: str, cid: str, fv: Array[f64, 1], fi: int) -> None:
    if op == "prec76":
        zeta, z, theta = prec76(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [zeta, z, theta])
    elif op == "pmat76":
        emit_mat3(cid, pmat76(fv[fi], fv[fi + 1]))
    elif op == "nut80":
        dp, de = nut80(fv[fi], fv[fi + 1])
        emit_f64s(cid, [dp, de])
    elif op == "numat":
        emit_mat3(cid, numat(fv[fi], fv[fi + 1], fv[fi + 2]))
    elif op == "nutm80":
        emit_mat3(cid, nutm80(fv[fi], fv[fi + 1]))
    elif op == "pnm80":
        emit_mat3(cid, pnm80(fv[fi], fv[fi + 1]))
    elif op == "eqeq94":
        emit_f64s(cid, [eqeq94(fv[fi], fv[fi + 1])])
    elif op == "gmst82":
        emit_f64s(cid, [gmst82(fv[fi], fv[fi + 1])])
    elif op == "gst94":
        emit_f64s(cid, [gst94(fv[fi], fv[fi + 1])])
    elif op == "bi00":
        dp, de, dr = bi00()
        emit_f64s(cid, [dp, de, dr])
    elif op == "pr00":
        dp, de = pr00(fv[fi], fv[fi + 1])
        emit_f64s(cid, [dp, de])
    elif op == "bp00":
        rb, rp, rbp = bp00(fv[fi], fv[fi + 1])
        emit_mats3(cid, rb, rp, rbp)
    elif op == "pmat00":
        emit_mat3(cid, pmat00(fv[fi], fv[fi + 1]))
    elif op == "nut00b":
        dp, de = nut00b(fv[fi], fv[fi + 1])
        emit_f64s(cid, [dp, de])
    elif op == "pn00":
        epsa, rb, rp, rbp, rn, rbpn = pn00(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_pn6(cid, epsa, rb, rp, rbp, rn, rbpn)
    elif op == "pn00a":
        dp, de, epsa, rb, rp, rbp, rn, rbpn = pn00a(fv[fi], fv[fi + 1])
        emit_pn8(cid, dp, de, epsa, rb, rp, rbp, rn, rbpn)
    elif op == "pn00b":
        dp, de, epsa, rb, rp, rbp, rn, rbpn = pn00b(fv[fi], fv[fi + 1])
        emit_pn8(cid, dp, de, epsa, rb, rp, rbp, rn, rbpn)
    elif op == "pnm00a":
        emit_mat3(cid, pnm00a(fv[fi], fv[fi + 1]))
    elif op == "pnm00b":
        emit_mat3(cid, pnm00b(fv[fi], fv[fi + 1]))
    elif op == "num00a":
        emit_mat3(cid, num00a(fv[fi], fv[fi + 1]))
    elif op == "num00b":
        emit_mat3(cid, num00b(fv[fi], fv[fi + 1]))
    elif op == "pn06":
        epsa, rb, rp, rbp, rn, rbpn = pn06(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_pn6(cid, epsa, rb, rp, rbp, rn, rbpn)
    elif op == "pn06a":
        dp, de, epsa, rb, rp, rbp, rn, rbpn = pn06a(fv[fi], fv[fi + 1])
        emit_pn8(cid, dp, de, epsa, rb, rp, rbp, rn, rbpn)
    elif op == "num06a":
        emit_mat3(cid, num06a(fv[fi], fv[fi + 1]))
    elif op == "fw2xy":
        x, y = fw2xy(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [x, y])
    elif op == "p06e":
        a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15 = p06e(
            fv[fi], fv[fi + 1]
        )
        emit_f64s(
            cid, [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]
        )
    elif op == "pb06":
        bz, bzz, bt = pb06(fv[fi], fv[fi + 1])
        emit_f64s(cid, [bz, bzz, bt])


def main() -> Raises[None, OSError | ValueError]:
    fv = load_f64_buf("tranche2_inputs.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            run_case(parts[0].copy(), parts[1].copy(), fv, int(parts[2]))
"#;

/// Verifies all 27 IAU 1976/1980, IAU 2000, and IAU 2006 Tranche 2 model routines.
#[test]
fn iau_1976_2000_2006_models_match_oracle() {
    verify_group(
        "erfa::tranche2_models",
        "erfa-t2-models",
        MODELS_PROGRAM,
        "tranche2.json",
        &["tranche2_inputs.bin"],
        "models",
        KNOWN_MODELS,
    );
}
