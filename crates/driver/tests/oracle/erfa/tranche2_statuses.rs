//! Differential oracle tests for all ERFA Tranche 2 negative error statuses (`ErfaError`
//! messages matching `pyerfa.core.STATUS_CODES`) and silent positive warning statuses
//! (`docs/reference/erfa-further-routines.md`, roadmap `3.31.2`, `3.100.15`).

use super::verify_group;
use crate::known::KnownMismatch;

/// Known differential mismatches for `erfa::tranche2_statuses`.
const KNOWN_STATUSES: &[KnownMismatch] = &[];

/// Baryon oracle test driver catching `ErfaError` around every status-bearing Tranche 2 routine.
const STATUSES_PROGRAM: &str = r#"from erfa import (
    ErfaError, af2a, apio13, atco13, atio13, atoc13, atoi13, jdcalf, plan94, tf2a, tf2d,
    tpxes, tpxev,
)
from helpers import (
    emit_astrom, emit_err, emit_f64s, emit_pv, load_f64_buf, load_i64_buf, vec3_at,
)


def decode_str(tok: str) -> str:
    if tok == "(empty)":
        return ""
    if tok == "(space)":
        return " "
    return tok.copy()


def run_case(
    op: str, cid: str, str_tok: str, fv: Array[f64, 1], iv: Array[i64, 1], fi: int, ii: int
) -> None:
    try:
        if op == "jdcalf":
            y, m, d, frac = jdcalf(iv[ii], fv[fi], fv[fi + 1])
            print(f"CASE\t{cid}\tOK\t{y}\t{m}\t{d}\t{frac}")
        elif op == "plan94":
            emit_pv(cid, plan94(fv[fi], fv[fi + 1], iv[ii]))
        elif op == "apio13":
            emit_astrom(
                cid,
                apio13(
                    fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
                    fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
                ),
            )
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
                str_tok, fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
                fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
                fv[fi + 12], fv[fi + 13],
            )
            emit_f64s(cid, [rc, dc])
        elif op == "atoi13":
            ri, di = atoi13(
                str_tok, fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3], fv[fi + 4], fv[fi + 5],
                fv[fi + 6], fv[fi + 7], fv[fi + 8], fv[fi + 9], fv[fi + 10], fv[fi + 11],
                fv[fi + 12], fv[fi + 13],
            )
            emit_f64s(cid, [ri, di])
        elif op == "tpxes":
            xi, eta = tpxes(fv[fi], fv[fi + 1], fv[fi + 2], fv[fi + 3])
            emit_f64s(cid, [xi, eta])
        elif op == "tpxev":
            xi, eta = tpxev(vec3_at(fv, fi), vec3_at(fv, fi + 3))
            emit_f64s(cid, [xi, eta])
        elif op == "af2a":
            emit_f64s(cid, [af2a(decode_str(str_tok), iv[ii], iv[ii + 1], fv[fi])])
        elif op == "tf2a":
            emit_f64s(cid, [tf2a(decode_str(str_tok), iv[ii], iv[ii + 1], fv[fi])])
        elif op == "tf2d":
            emit_f64s(cid, [tf2d(decode_str(str_tok), iv[ii], iv[ii + 1], fv[fi])])
    except ErfaError as error:
        emit_err(cid, error.message)


def main() -> Raises[None, OSError | ValueError]:
    fv = load_f64_buf("tranche2_inputs.bin")
    iv = load_i64_buf("tranche2_ints.bin")
    with open("ops.txt") as ops:
        for line in ops:
            parts = line.split()
            if len(parts) < 4:
                continue
            str_tok = "" if len(parts) < 5 else parts[4].copy()
            run_case(
                parts[0].copy(), parts[1].copy(), str_tok, fv, iv, int(parts[2]), int(parts[3])
            )
"#;

/// Verifies every reachable negative Tranche 2 ERFA status raises `ErfaError` with `pyerfa`'s
/// exact `STATUS_CODES` message and every positive warning status returns silently with exact
/// ERFA outputs.
#[test]
fn tranche2_errors_and_warnings_match_oracle() {
    verify_group(
        "erfa::tranche2_statuses",
        "erfa-t2-statuses",
        STATUSES_PROGRAM,
        "tranche2.json",
        &["tranche2_inputs.bin", "tranche2_ints.bin"],
        "statuses",
        KNOWN_STATUSES,
    );
}
