//! Differential oracle tests for `erfa` star motion (`5`), ephemeris (`2`), and geodetic
//! (`5`) routines against `pyerfa` `2.0.1.5` (roadmap `3.31.1`, `3.100.14`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche1_stars_geo`.
const KNOWN_STARS_GEO: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising star motion, ephemeris, and geodetic routines of `erfa`.
const STARS_GEO_PROGRAM: &str = r#"from erfa import (
    ErfaError, eform, epv00, gc2gd, gc2gde, gd2gc, gd2gce, moon98, pmpx, pmsafe, pvstar,
    starpm, starpv,
)
from helpers import (
    emit_f64s, emit_pv, emit_vec3, hex_pv, load_f64_buf, load_i64_buf, pv_at, vec3_at,
)


def run_case(
    op: str, cid: str, fv: Array[f64, 1], iv: Array[i64, 1], fi: int, ii: int
) -> Raises[None, ErfaError]:
    if op == "starpv":
        pv = starpv(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5])
        emit_pv(cid, pv)
    elif op == "pvstar":
        ra, dec, pmr, pmd, px, rv = pvstar(pv_at(fv, fi))
        emit_f64s(cid, [ra, dec, pmr, pmd, px, rv])
    elif op == "starpm":
        ra, dec, pmr, pmd, px, rv = starpm(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4],
            fv[fi + 5], fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9],
        )
        emit_f64s(cid, [ra, dec, pmr, pmd, px, rv])
    elif op == "pmsafe":
        ra, dec, pmr, pmd, px, rv = pmsafe(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4],
            fv[fi + 5], fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9],
        )
        emit_f64s(cid, [ra, dec, pmr, pmd, px, rv])
    elif op == "pmpx":
        pco = pmpx(
            fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4],
            fv[fi + 5], fv[fi + 6], vec3_at(fv, fi + 7),
        )
        emit_vec3(cid, pco)
    elif op == "epv00":
        pvh, pvb = epv00(fv[fi], fv[fi + 1])
        print(f"CASE\t{cid}\tOK\t{hex_pv(pvh)}{hex_pv(pvb)}")
    elif op == "moon98":
        emit_pv(cid, moon98(fv[fi], fv[fi + 1]))
    elif op == "eform":
        axis_a, flat_f = eform(iv[ii])
        emit_f64s(cid, [axis_a, flat_f])
    elif op == "gc2gd":
        el, ph, ht = gc2gd(iv[ii], vec3_at(fv, fi))
        emit_f64s(cid, [el, ph, ht])
    elif op == "gc2gde":
        el, ph, ht = gc2gde(fv[fi], fv[fi + 1], vec3_at(fv, fi + 2))
        emit_f64s(cid, [el, ph, ht])
    elif op == "gd2gc":
        emit_vec3(cid, gd2gc(iv[ii], fv[fi], fv[fi + 1], fv[fi + 2]))
    elif op == "gd2gce":
        emit_vec3(cid, gd2gce(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4]))


def main() -> Raises[None, OSError | ErfaError | ValueError]:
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

/// Verifies all 12 star-motion, ephemeris, and geodetic routines of `erfa` against `pyerfa`.
#[test]
fn stars_ephemerides_and_geodetic_match_oracle() {
    verify_group(
        "erfa::tranche1_stars_geo",
        "erfa-t1-stars-geo",
        STARS_GEO_PROGRAM,
        "tranche1.json",
        &["tranche1_inputs.bin", "tranche1_ints.bin"],
        "stars_geo",
        KNOWN_STARS_GEO,
    );
}
