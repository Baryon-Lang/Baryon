//! Differential oracle tests for `erfa` calendar (`9` routines) and time-scale (`19` routines,
//! including `fairhead` and `dtdb_with`) implementations against `pyerfa` `2.0.1.5`
//! (roadmap `3.31.1`, `3.100.14`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche1_time`.
const KNOWN_TIME: &[KnownMismatch] = &[];

/// Baryon oracle test driver exercising all 9 calendar and 19 time-scale routines of `erfa`.
const TIME_PROGRAM: &str = r#"from erfa import (
    ErfaError, cal2jd, d2dtf, dat, dtdb, dtdb_with, dtf2d, epb, epb2jd, epj, epj2jd,
    fairhead, jd2cal, taitt, taiut1, taiutc, tcbtdb, tcgtt, tdbtcb, tdbtt, tttai, tttcg,
    tttdb, ttut1, ut1tai, ut1tt, ut1utc, utctai, utcut1,
)
from helpers import emit_f64s, hex_f64, load_f64_buf, load_i64_buf


def run_case(
    op: str, cid: str, scale: str, fv: Array[f64, 1], iv: Array[i64, 1], fi: int, ii: int,
    table: Array[f64, 1],
) -> Raises[None, ErfaError]:
    if op == "cal2jd":
        d0, d1 = cal2jd(iv[ii], iv[ii + 1], iv[ii + 2])
        emit_f64s(cid, [d0, d1])
    elif op == "jd2cal":
        y, m, d, fd = jd2cal(fv[fi], fv[fi + 1])
        print(f"CASE\t{cid}\tOK\t{y}\t{m}\t{d}\t{hex_f64(fd)}")
    elif op == "epb":
        emit_f64s(cid, [epb(fv[fi], fv[fi + 1])])
    elif op == "epj":
        emit_f64s(cid, [epj(fv[fi], fv[fi + 1])])
    elif op == "epb2jd":
        d0, d1 = epb2jd(fv[fi])
        emit_f64s(cid, [d0, d1])
    elif op == "epj2jd":
        d0, d1 = epj2jd(fv[fi])
        emit_f64s(cid, [d0, d1])
    elif op == "dat":
        emit_f64s(cid, [dat(iv[ii], iv[ii + 1], iv[ii + 2], fv[fi])])
    elif op == "d2dtf":
        y, m, d, hmsf = d2dtf(scale, iv[ii], fv[fi], fv[fi + 1])
        print(f"CASE\t{cid}\tOK\t{y}\t{m}\t{d}\t{hmsf[0]}\t{hmsf[1]}\t{hmsf[2]}\t{hmsf[3]}")
    elif op == "dtf2d":
        d1, d2 = dtf2d(scale, iv[ii], iv[ii + 1], iv[ii + 2], iv[ii + 3], iv[ii + 4], fv[fi])
        emit_f64s(cid, [d1, d2])
    elif op == "taitt":
        r1, r2 = taitt(fv[fi], fv[fi + 1])
        emit_f64s(cid, [r1, r2])
    elif op == "tttai":
        r1, r2 = tttai(fv[fi], fv[fi + 1])
        emit_f64s(cid, [r1, r2])
    elif op == "tttcg":
        r1, r2 = tttcg(fv[fi], fv[fi + 1])
        emit_f64s(cid, [r1, r2])
    elif op == "tcgtt":
        r1, r2 = tcgtt(fv[fi], fv[fi + 1])
        emit_f64s(cid, [r1, r2])
    elif op == "tdbtcb":
        r1, r2 = tdbtcb(fv[fi], fv[fi + 1])
        emit_f64s(cid, [r1, r2])
    elif op == "tcbtdb":
        r1, r2 = tcbtdb(fv[fi], fv[fi + 1])
        emit_f64s(cid, [r1, r2])
    elif op == "taiut1":
        r1, r2 = taiut1(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [r1, r2])
    elif op == "ut1tai":
        r1, r2 = ut1tai(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [r1, r2])
    elif op == "ttut1":
        r1, r2 = ttut1(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [r1, r2])
    elif op == "ut1tt":
        r1, r2 = ut1tt(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [r1, r2])
    elif op == "tttdb":
        r1, r2 = tttdb(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [r1, r2])
    elif op == "tdbtt":
        r1, r2 = tdbtt(fv[fi], fv[fi + 1], fv[fi + 2])
        emit_f64s(cid, [r1, r2])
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
    elif op == "fairhead":
        print(f"CASE\t{cid}\tOK\t{len(table)}")
    elif op == "dtdb":
        val = dtdb(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5])
        emit_f64s(cid, [val])
    elif op == "dtdb_with":
        val = dtdb_with(
            table, fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5]
        )
        emit_f64s(cid, [val])


def main() -> Raises[None, OSError | ErfaError | ValueError]:
    fv = load_f64_buf("tranche1_inputs.bin")
    iv = load_i64_buf("tranche1_ints.bin")
    table = fairhead()
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            scale = "" if len(parts) < 5 else parts[4].copy()
            run_case(
                parts[0].copy(), parts[1].copy(), scale, fv, iv, int(parts[2]), int(parts[3]),
                table,
            )
"#;

/// Verifies all 9 calendar and 19 time-scale routines of `erfa` against `pyerfa` `2.0.1.5`.
#[test]
fn calendar_and_time_match_oracle() {
    verify_group(
        "erfa::tranche1_time",
        "erfa-t1-time",
        TIME_PROGRAM,
        "tranche1.json",
        &["tranche1_inputs.bin", "tranche1_ints.bin"],
        "time",
        KNOWN_TIME,
    );
}
