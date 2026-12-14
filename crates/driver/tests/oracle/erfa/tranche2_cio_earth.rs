//! Differential oracle tests for `erfa` Tranche 2 CIO/CIP (`14`), sidereal/equinox (`8`),
//! and terrestrial matrix (`6`) routines (`28` total) against `pyerfa` `2.0.1.5` (roadmap
//! `3.31.2`, `3.100.15`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche2_cio_earth`.
const KNOWN_CIO_EARTH: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 28 Tranche 2 CIO/CIP, sidereal, and terrestrial
/// Earth-rotation routines of `erfa`.
const CIO_EARTH_PROGRAM: &str = r#"from erfa import (
    c2i00a, c2i00b, c2ibpn, c2ixy, c2t00a, c2t00b, c2t06a, c2teqx, c2tpe, c2txy,
    ee00, ee00a, ee00b, ee06a, eect00, eo06a, fane03, gmst00, gst00a, gst00b,
    s00, s00a, s00b, s06a, xy06, xys00a, xys00b, xys06a,
)
from helpers import emit_f64s, emit_mat3, load_f64_buf, mat3_at


def run_case(op: str, cid: str, fv: Array[f64, 1], fi: int) -> None:
    if op == "fane03":
        emit_f64s(cid, [fane03(fv[fi])])
    elif op == "s00":
        emit_f64s(cid, [s00(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "s00a":
        emit_f64s(cid, [s00a(fv[fi], fv[fi + 1])])
    elif op == "s00b":
        emit_f64s(cid, [s00b(fv[fi], fv[fi + 1])])
    elif op == "s06a":
        emit_f64s(cid, [s06a(fv[fi], fv[fi + 1])])
    elif op == "xys00a":
        x, y, s = xys00a(fv[fi], fv[fi + 1])
        emit_f64s(cid, [x, y, s])
    elif op == "xys00b":
        x, y, s = xys00b(fv[fi], fv[fi + 1])
        emit_f64s(cid, [x, y, s])
    elif op == "xys06a":
        x, y, s = xys06a(fv[fi], fv[fi + 1])
        emit_f64s(cid, [x, y, s])
    elif op == "xy06":
        x, y = xy06(fv[fi], fv[fi + 1])
        emit_f64s(cid, [x, y])
    elif op == "c2ixy":
        emit_mat3(cid, c2ixy(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3]))
    elif op == "c2ibpn":
        emit_mat3(cid, c2ibpn(fv[fi], fv[fi + 1], mat3_at(fv, fi + 2)))
    elif op == "c2i00a":
        emit_mat3(cid, c2i00a(fv[fi], fv[fi + 1]))
    elif op == "c2i00b":
        emit_mat3(cid, c2i00b(fv[fi], fv[fi + 1]))
    elif op == "eo06a":
        emit_f64s(cid, [eo06a(fv[fi], fv[fi + 1])])
    elif op == "eect00":
        emit_f64s(cid, [eect00(fv[fi], fv[fi + 1])])
    elif op == "ee00":
        emit_f64s(cid, [ee00(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "ee00a":
        emit_f64s(cid, [ee00a(fv[fi], fv[fi + 1])])
    elif op == "ee00b":
        emit_f64s(cid, [ee00b(fv[fi], fv[fi + 1])])
    elif op == "ee06a":
        emit_f64s(cid, [ee06a(fv[fi], fv[fi + 1])])
    elif op == "gmst00":
        emit_f64s(cid, [gmst00(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "gst00a":
        emit_f64s(cid, [gst00a(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])])
    elif op == "gst00b":
        emit_f64s(cid, [gst00b(fv[fi], fv[fi + 1])])
    elif op == "c2t00a":
        emit_mat3(
            cid, c2t00a(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5])
        )
    elif op == "c2t00b":
        emit_mat3(
            cid, c2t00b(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5])
        )
    elif op == "c2t06a":
        emit_mat3(
            cid, c2t06a(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5])
        )
    elif op == "c2txy":
        emit_mat3(
            cid,
            c2txy(
                fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3],
                fv[fi + 4], fv[fi + 5], fv[fi + 6], fv[fi + 7],
            ),
        )
    elif op == "c2teqx":
        emit_mat3(cid, c2teqx(mat3_at(fv, fi), fv[fi + 9], mat3_at(fv, fi + 10)))
    elif op == "c2tpe":
        emit_mat3(
            cid,
            c2tpe(
                fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3],
                fv[fi + 4], fv[fi + 5], fv[fi + 6], fv[fi + 7],
            ),
        )


def main() -> Raises[None, OSError | ValueError]:
    fv = load_f64_buf("tranche2_inputs.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            run_case(parts[0].copy(), parts[1].copy(), fv, int(parts[2]))
"#;

/// Verifies all 28 Tranche 2 CIO/CIP, sidereal, and terrestrial Earth-rotation routines.
#[test]
fn cio_sidereal_and_terrestrial_match_oracle() {
    verify_group(
        "erfa::tranche2_cio_earth",
        "erfa-t2-cio-earth",
        CIO_EARTH_PROGRAM,
        "tranche2.json",
        &["tranche2_inputs.bin"],
        "cio_earth",
        KNOWN_CIO_EARTH,
    );
}
