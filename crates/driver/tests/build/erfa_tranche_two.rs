//! The ERFA routines of tranche 2 (roadmap 3.31.2), built and run against ERFA's own test
//! program, `t_erfa_c.c` of ERFA 2.0.1: each fixture program in `tests/fixtures/erfa` named
//! below holds the tests of one family, translated from C by `generate_tranche_two.py` with
//! their inputs, expected values and tolerances, and prints a line for each check that fails,
//! then `done`. The checks are tranche 1's, in [`super::erfa`].
//!
//! The last test goes past ERFA's own: the answers of `tpors` and `tporv` that ERFA marks as
//! not useful are NaN here, where ERFA leaves numbers that mean nothing.

use super::erfa::{passes, prints_and_warns};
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

/// The IAU 2000 frame bias, precession and nutation matrices, and the abridged nutation 2000B.
#[test]
fn iau_2000_models_pass_erfa_tests() {
    passes(
        "erfa-iau-2000",
        include_str!("../fixtures/erfa/iau2000.byn"),
    )
    .unwrap();
}

/// The IAU 2006 matrices, angles and CIP coordinates that tranche 1 does not need.
#[test]
fn iau_2006_models_pass_erfa_tests() {
    passes(
        "erfa-iau-2006",
        include_str!("../fixtures/erfa/iau2006.byn"),
    )
    .unwrap();
}

/// The CIO locator, the CIP coordinates with s and from the series (`xy06`), and the
/// celestial-to-intermediate matrices.
#[test]
fn cio_based_routines_pass_erfa_tests() {
    passes("erfa-cio", include_str!("../fixtures/erfa/cio.byn")).unwrap();
}

/// The equation of the equinoxes and the sidereal times of IAU 2000 and 2006.
#[test]
fn sidereal_times_pass_erfa_tests() {
    passes(
        "erfa-sidereal",
        include_str!("../fixtures/erfa/sidereal.byn"),
    )
    .unwrap();
}

/// The celestial-to-terrestrial matrices, CIO-based and equinox-based.
#[test]
fn terrestrial_matrices_pass_erfa_tests() {
    passes(
        "erfa-terrestrial",
        include_str!("../fixtures/erfa/terrestrial.byn"),
    )
    .unwrap();
}

/// Star places in one call: the `*13` context builders and transformations, `atciq` and `atccq`.
#[test]
fn star_places_pass_erfa_tests() {
    passes("erfa-places", include_str!("../fixtures/erfa/places.byn")).unwrap();
}

/// Light deflection by several bodies, and the quick transformations that use it.
#[test]
fn deflection_by_several_bodies_passes_erfa_tests() {
    passes(
        "erfa-deflection",
        include_str!("../fixtures/erfa/deflection.byn"),
    )
    .unwrap();
}

/// Julian dates as calendar dates with the fraction of the day rounded.
#[test]
fn rounded_calendar_dates_pass_erfa_tests() {
    passes("erfa-dates", include_str!("../fixtures/erfa/dates.byn")).unwrap();
}

/// The IAU 2006 ecliptic coordinates of a date, from and to the ICRS.
#[test]
fn ecliptic_coordinates_pass_erfa_tests() {
    passes(
        "erfa-ecliptic",
        include_str!("../fixtures/erfa/ecliptic.byn"),
    )
    .unwrap();
}

/// Angles as degrees, arcminutes and arcseconds or hours, minutes and seconds, and back.
#[test]
fn sexagesimal_angles_pass_erfa_tests() {
    passes(
        "erfa-sexagesimal",
        include_str!("../fixtures/erfa/sexagesimal.byn"),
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

/// `plan94`, the approximate heliocentric planets of Simon et al. (1994).
#[test]
fn approximate_planets_pass_erfa_tests() {
    passes("erfa-plan94", include_str!("../fixtures/erfa/plan94.byn")).unwrap();
}

/// A planet number outside 1 to 8 raises `ErfaError` with `pyerfa`'s message; a date far from
/// J2000 returns its result with an `ErfaWarning`, as `pyerfa` does.
#[test]
fn approximate_planets_refuse_unknown_planets() {
    let program = "\
from erfa import ErfaError, plan94


def main():
    for np in [0, 9]:
        try:
            plan94(2400000.5, 1e6, np)
        except ErfaError as error:
            print(error.message)
    try:
        pv = plan94(2400000.5, -320000.0, 3)
        print(f\"{pv[0, 0]:.6f}\")
    except ErfaError as error:
        print(error.message)
";
    prints_and_warns(
        "erfa-plan94-errors",
        program,
        "ERFA function \"plan94\" yielded 1 of \"illegal NP (outside 1-8)\"\n\
         ERFA function \"plan94\" yielded 1 of \"illegal NP (outside 1-8)\"\n\
         0.930804\n",
        &[("plan94", "warning: year outside 1000-3000")],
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

/// Sexagesimal parts take their sign from the sign alone, give the angle they add up to when
/// out of range (ERFA's warning statuses, cards 135 and 138), and round as `pyerfa` does.
#[test]
fn sexagesimal_signs_ranges_and_rounding_match_pyerfa() {
    let program = "\
from erfa import a2af, a2tf, af2a, tf2d


def main():
    print(f\"{af2a('-', -45, -13, -27.2):.12f}\")
    print(f\"{af2a('+', 400, 70, 61.0):.12f}\")
    print(f\"{tf2d('x', 25, 0, 0.0):.12f}\")
    print(a2af(-2, 0.1))
    print(a2tf(0, 6.283185307179586))
";
    prints_and_warns(
        "erfa-sexagesimal-edges",
        program,
        "-0.789311579431\n7.001974918929\n1.041666666667\n\
('+', (5, 44, 0, 0))\n('+', (24, 0, 0, 0))\n",
        &[
            ("af2a", "ideg outside range 0-359"),
            ("tf2d", "ihour outside range 0-23"),
        ],
    )
    .unwrap();
}

/// A fraction that rounds up to a whole day moves the date, a bad `ndp` counts as 0, and a
/// date out of range raises `ErfaError` with `pyerfa`'s message.
#[test]
fn rounded_calendar_dates_carry_and_fail_as_pyerfa() {
    let program = "\
from erfa import ErfaError, jdcalf


def main() -> Raises[None, ErfaError]:
    print(jdcalf(3, 2400000.5, 50123.9999))
    print(jdcalf(-1, 2400000.5, 50123.9999))
    try:
        jdcalf(4, -1e10, 0.0)
    except ErfaError as error:
        print(error.message)
";
    prints_and_warns(
        "erfa-dates-edges",
        program,
        "(1996, 2, 11, 0)\n(1996, 2, 11, 0)\n\
         ERFA function \"jdcalf\" yielded 1 of \"date out of range\"\n",
        &[("jdcalf", "ndp not 0-9 (interpreted as 0)")],
    )
    .unwrap();
}

/// A UTC date before the leap-second table raises `ErfaError` with `pyerfa`'s message, named
/// for the routine called, not the one inside it that failed.
#[test]
fn star_places_name_themselves_in_errors() {
    let program = "\
from erfa import ErfaError, atco13, atio13


def main():
    try:
        atco13(2.71, 0.174, 0.0, 0.0, 0.0, 0.0, -1e10, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 1000.0,
               10.0, 0.5, 0.55)
    except ErfaError as error:
        print(error.message)
    try:
        atio13(2.71, 0.174, -1e10, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 1000.0, 10.0, 0.5, 0.55)
    except ErfaError as error:
        print(error.message)
";
    prints(
        "erfa-places-errors",
        program,
        "ERFA function \"atco13\" yielded 1 of \"unacceptable date\"\n\
         ERFA function \"atio13\" yielded 1 of \"unacceptable date\"\n",
    )
    .unwrap();
}
