//! The ERFA routines of tranche 2 (roadmap 3.31.2), built and run against ERFA's own test
//! program, `t_erfa_c.c` of ERFA 2.0.1: each fixture program in `tests/fixtures/erfa` named
//! below holds the tests of one family, translated from C by `generate_tranche_two.py` with
//! their inputs, expected values and tolerances, and prints a line for each check that fails,
//! then `done`. The checks are tranche 1's, in [`super::erfa`].
//!
//! The last test goes past ERFA's own: the answers of `tpors` and `tporv` that ERFA marks as
//! not useful are NaN here, where ERFA leaves numbers that mean nothing.

use super::erfa::passes;
use super::examples::prints;

/// The gnomonic projections `tpxes`, `tpsts`, `tpors`, `tpxev`, `tpstv` and `tporv`.
#[test]
fn gnomonic_projections_pass_erfa_tests() {
    passes(
        "erfa-projections",
        include_str!("../fixtures/erfa/projections.byn"),
    )
    .unwrap();
}

/// `hd2ae` and `hd2pa`, from hour angle and declination to azimuth, elevation and parallactic
/// angle.
#[test]
fn horizon_routines_pass_erfa_tests() {
    passes("erfa-horizon", include_str!("../fixtures/erfa/horizon.byn")).unwrap();
}

/// The long-term precession poles, matrices and conversions: `ltpecl`, `ltpequ`, `ltp`,
/// `ltpb`, `ltecm`, `lteceq` and `lteqec`.
#[test]
fn long_term_precession_passes_erfa_tests() {
    passes(
        "erfa-long-term",
        include_str!("../fixtures/erfa/longterm.byn"),
    )
    .unwrap();
}

/// The catalogue frames: Galactic coordinates, FK4 and FK5, and FK5 against Hipparcos.
#[test]
fn catalogue_frames_pass_erfa_tests() {
    passes(
        "erfa-catalogues",
        include_str!("../fixtures/erfa/catalogs.byn"),
    )
    .unwrap();
}

/// The IAU 1976 precession, the IAU 1980 nutation and the sidereal time of 1982 and 1994.
#[test]
fn iau_1980_models_pass_erfa_tests() {
    passes(
        "erfa-iau-1980",
        include_str!("../fixtures/erfa/iau1980.byn"),
    )
    .unwrap();
}

/// The pv-vector, spherical, position-angle and rotation-vector helpers that tranche 1 leaves
/// out.
#[test]
fn vector_helpers_pass_erfa_tests() {
    passes(
        "erfa-vector-helpers",
        include_str!("../fixtures/erfa/pv_helpers.byn"),
    )
    .unwrap();
}

/// `tpors` and `tporv` give NaN for an answer ERFA says is not useful: the second solution in
/// the usual case, and both when there is none. The arguments are ones where ERFA counts 1
/// solution and 0.
#[test]
fn tangent_points_that_are_not_useful_are_nan() {
    let program = "\
from erfa import s2c, tpors, tporv
from math import isnan


def main():
    one1, one2, one3, one4 = tpors(0.01, 0.02, 1.0, 0.5)
    print(isnan(one1), isnan(one2), isnan(one3), isnan(one4))
    none1, none2, none3, none4 = tpors(0.5, 0.0, 1.0, 1.5)
    print(isnan(none1), isnan(none2), isnan(none3), isnan(none4))
    first, second = tporv(0.01, 0.02, s2c(1.0, 0.5))
    print(isnan(first[0]), isnan(second[0]), isnan(second[1]), isnan(second[2]))
    neither, nor = tporv(0.5, 0.0, s2c(1.0, 1.5))
    print(isnan(neither[0]), isnan(neither[2]), isnan(nor[0]))
";
    prints(
        "erfa-tangent-points-not-useful",
        program,
        "False False True True\nTrue True True True\nFalse True True True\nTrue True True\n",
    )
    .unwrap();
}
