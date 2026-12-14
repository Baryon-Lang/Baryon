//! Differential oracle tests for all `17` `erfa` astrometry and observed-place routines
//! against `pyerfa` `2.0.1.5` (roadmap `3.31.1`, `3.100.14`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche1_astrometry`.
const KNOWN_ASTROMETRY: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 17 astrometry and observed-place routines of `erfa`.
const ASTROMETRY_PROGRAM: &str = r#"from erfa import (
    ErfaError, ab, ae2hd, apcg, apci, apci13, apco, apco13, apcs,
    apio, atciqz, aticq, atioq, atoiq, ld, ldsun, pvtob, refco,
)
from helpers import (
    astrom_at, emit_astrom, emit_astrom_f64, emit_f64s, emit_pv, emit_vec3, load_f64_buf,
    pv_at, vec3_at,
)


def run_case(
    op: str, cid: str, typ: str, fv: Array[f64, 1], fi: int
) -> Raises[None, ErfaError]:
    if op == "ab":
        emit_vec3(cid, ab(vec3_at(fv, fi), vec3_at(fv, fi + 3), fv[fi + 6], fv[fi + 7]))
    elif op == "ld":
        emit_vec3(
            cid,
            ld(
                fv[fi], vec3_at(fv, fi + 1), vec3_at(fv, fi + 4), vec3_at(fv, fi + 7),
                fv[fi + 10], fv[fi + 11],
            ),
        )
    elif op == "ldsun":
        emit_vec3(cid, ldsun(vec3_at(fv, fi), vec3_at(fv, fi + 3), fv[fi + 6]))
    elif op == "refco":
        ra, rb = refco(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
        emit_f64s(cid, [ra, rb])
    elif op == "pvtob":
        emit_pv(
            cid,
            pvtob(
                fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5], fv[fi + 6]
            ),
        )
    elif op == "ae2hd":
        ha, dec = ae2hd(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [ha, dec])
    elif op == "apcs":
        a = apcs(fv[fi], fv[fi + 1], pv_at(fv, fi + 2), pv_at(fv, fi + 8), vec3_at(fv, fi + 14))
        emit_astrom(cid, a)
    elif op == "apcg":
        a = apcg(fv[fi], fv[fi + 1], pv_at(fv, fi + 2), vec3_at(fv, fi + 8))
        emit_astrom(cid, a)
    elif op == "apci":
        a = apci(
            fv[fi], fv[fi + 1], pv_at(fv, fi + 2), vec3_at(fv, fi + 8),
            fv[fi + 11], fv[fi + 12], fv[fi + 13],
        )
        emit_astrom(cid, a)
    elif op == "apci13":
        a, eo = apci13(fv[fi], fv[fi + 1])
        emit_astrom_f64(cid, a, eo)
    elif op == "apco":
        a = apco(
            fv[fi], fv[fi + 1], pv_at(fv, fi + 2), vec3_at(fv, fi + 8),
            fv[fi + 11], fv[fi + 12], fv[fi + 13], fv[fi + 14], fv[fi + 15], fv[fi + 16],
            fv[fi + 17], fv[fi + 18], fv[fi + 19], fv[fi + 20], fv[fi + 21], fv[fi + 22],
        )
        emit_astrom(cid, a)
    elif op == "apio":
        a = apio(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5], fv[fi + 6],
            fv[fi + 7], fv[fi + 8],
        )
        emit_astrom(cid, a)
    elif op == "apco13":
        a, eo = apco13(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
            fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
        )
        emit_astrom_f64(cid, a, eo)
    elif op == "atciqz":
        ri, di = atciqz(fv[fi], fv[fi + 1], astrom_at(fv, fi + 2))
        emit_f64s(cid, [ri, di])
    elif op == "aticq":
        rc, dc = aticq(fv[fi], fv[fi + 1], astrom_at(fv, fi + 2))
        emit_f64s(cid, [rc, dc])
    elif op == "atioq":
        aob, zob, hob, dob, rob = atioq(fv[fi], fv[fi + 1], astrom_at(fv, fi + 2))
        emit_f64s(cid, [aob, zob, hob, dob, rob])
    elif op == "atoiq":
        ri, di = atoiq(typ, fv[fi], fv[fi + 1], astrom_at(fv, fi + 2))
        emit_f64s(cid, [ri, di])


def main() -> Raises[None, OSError | ErfaError | ValueError]:
    fv = load_f64_buf("tranche1_inputs.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            typ = "" if len(parts) < 5 else parts[4].copy()
            run_case(parts[0].copy(), parts[1].copy(), typ, fv, int(parts[2]))
"#;

/// Verifies all 17 astrometry and observed-place routines of `erfa` against `pyerfa` `2.0.1.5`.
#[test]
fn astrometry_and_observed_match_oracle() {
    verify_group(
        "erfa::tranche1_astrometry",
        "erfa-t1-astrometry",
        ASTROMETRY_PROGRAM,
        "tranche1.json",
        &["tranche1_inputs.bin"],
        "astrometry",
        KNOWN_ASTROMETRY,
    );
}
