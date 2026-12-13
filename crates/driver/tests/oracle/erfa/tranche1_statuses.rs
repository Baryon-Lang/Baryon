//! Differential oracle tests for all ERFA tranche 1 negative error statuses (`ErfaError`
//! messages matching `pyerfa.core.STATUS_CODES`) and silent positive warning statuses
//! (`docs/reference/erfa.md#errors-and-warnings`, roadmap `3.31.1`, `3.100.14`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche1_statuses`.
const KNOWN_STATUSES: &[KnownMismatch] = &[];

/// Baryon oracle test driver catching `ErfaError` around every status-bearing tranche 1 routine.
const STATUSES_PROGRAM: &str = r#"from erfa import (
    ErfaError, apco13, cal2jd, d2dtf, dat, dtf2d, eform, epv00, gc2gd, gc2gde, gd2gc,
    jd2cal, pmsafe, pvstar, starpm, starpv, taiutc, ut1utc, utctai, utcut1,
)
from helpers import (
    emit_astrom_f64, emit_err, emit_f64s, emit_pv, emit_vec3, hex_f64, hex_pv, load_f64_buf,
    load_i64_buf, pv_at, vec3_at,
)


def run_case(
    op: str, cid: str, scale: str, fv: Array[f64, 1], iv: Array[i64, 1], fi: int, ii: int
) -> None:
    try:
        if op == "cal2jd":
            d0, d1 = cal2jd(iv[ii], iv[ii + 1], iv[ii + 2])
            emit_f64s(cid, [d0, d1])
        elif op == "jd2cal":
            y, m, d, fd = jd2cal(fv[fi], fv[fi + 1])
            print(f"CASE\t{cid}\tOK\t{y}\t{m}\t{d}\t{hex_f64(fd)}")
        elif op == "dat":
            emit_f64s(cid, [dat(iv[ii], iv[ii + 1], iv[ii + 2], fv[fi])])
        elif op == "d2dtf":
            y, m, d, hmsf = d2dtf(scale, iv[ii], fv[fi], fv[fi + 1])
            print(
                f"CASE\t{cid}\tOK\t{y}\t{m}\t{d}\t{hmsf[0]}\t{hmsf[1]}\t{hmsf[2]}\t{hmsf[3]}"
            )
        elif op == "dtf2d":
            d1, d2 = dtf2d(scale, iv[ii], iv[ii + 1], iv[ii + 2], iv[ii + 3], iv[ii + 4], fv[fi])
            emit_f64s(cid, [d1, d2])
        elif op == "utctai":
            r1, r2 = utctai(fv[fi], fv[fi + 1])
            emit_f64s(cid, [r1, r2])
        elif op == "taiutc":
            r1, r2 = taiutc(fv[fi], fv[fi + 1])
            emit_f64s(cid, [r1, r2])
        elif op == "utcut1":
            r1, r2 = utcut1(fv[fi], fv[fi + 1], fv[fi + 2])
            emit_f64s(cid, [r1, r2])
        elif op == "ut1utc":
            r1, r2 = ut1utc(fv[fi], fv[fi + 1], fv[fi + 2])
            emit_f64s(cid, [r1, r2])
        elif op == "apco13":
            a, eo = apco13(
                fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
                fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
            )
            emit_astrom_f64(cid, a, eo)
        elif op == "epv00":
            pvh, pvb = epv00(fv[fi], fv[fi + 1])
            print(f"CASE\t{cid}\tOK\t{hex_pv(pvh)}{hex_pv(pvb)}")
        elif op == "starpv":
            emit_pv(
                cid, starpv(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5])
            )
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
    except ErfaError as error:
        emit_err(cid, error.message)


def main() -> Raises[None, OSError | ValueError]:
    fv = load_f64_buf("tranche1_inputs.bin")
    iv = load_i64_buf("tranche1_ints.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            scale = "" if len(parts) < 5 else parts[4].copy()
            run_case(
                parts[0].copy(), parts[1].copy(), scale, fv, iv, int(parts[2]), int(parts[3])
            )
"#;

/// Verifies every reachable negative ERFA status raises `ErfaError` with `pyerfa`'s exact
/// `STATUS_CODES` message and every positive warning status returns silently with exact values.
#[test]
fn errors_and_warnings_match_oracle() {
    verify_group(
        "erfa::tranche1_statuses",
        "erfa-t1-statuses",
        STATUSES_PROGRAM,
        "tranche1.json",
        &["tranche1_inputs.bin", "tranche1_ints.bin"],
        "statuses",
        KNOWN_STATUSES,
    );
}
