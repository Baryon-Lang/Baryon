//! ERFA, `Time` and the Earth orientation table at the edge of their inputs (Neon's issues
//! #1382, #1383, #1465, #1466, #1467 and #1470): a date or year ERFA cannot take raises
//! `ErfaError`, or `ValueError` from `Time`, and a time of NaN is outside the table, where each
//! panicked converting a float to an `int` or overflowed one.
use super::{baryon_build, package, panic_report, program_command, stderr};

/// `jd2cal` of NaN and of parts too large for an `int` raises `ErfaError` (roadmap 1.9.1010);
/// `cal2jd` and `dat` of a year past ERFA's `int` raise "bad year" (roadmap 1.9.1067);
/// `to_scale` raises `ValueError` where ERFA refuses the date (roadmap 1.9.1011); and the
/// table's UT1 − UTC at NaN raises `IERSRangeError` (roadmap 1.9.1070).
#[test]
fn erfa_and_time_raise_for_dates_they_cannot_take() {
    let program = r#"from math import nan
from erfa import ErfaError, cal2jd, dat, jd2cal
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def dates() -> None:
    for (first, second) in [(nan, 0.0), (1.0e20, -1.0e20)]:
        try:
            print(jd2cal(first, second))
        except ErfaError as error:
            print(error.message)
    try:
        print(cal2jd(10000000000000000, 1, 1))
    except ErfaError as error:
        print(error.message)
    try:
        print(dat(4611686018427389921, 1, 1, 0.0))
    except ErfaError as error:
        print(error.message)


def scales() -> Raises[None, OSError | ValueError]:
    table = IERS_A.open()
    try:
        print(table.ut1_utc(nan, 0.0))
    except IERSRangeError:
        print("outside the table")
    table.iers_degraded_accuracy = "ignore"
    try:
        print(Time(-1.0e12, format="mjd", scale="utc").to_scale("ut1", table).jd1)
    except ValueError as error:
        print(error.message)
    except IERSRangeError:
        print("outside the table")


def main() -> Raises[None, OSError | ValueError]:
    dates()
    scales()
"#;
    let directory = package("astronomy-dates", &[("main.byn", program)]).unwrap();
    let (built, executable) = baryon_build(&directory).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = program_command(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
ERFA function \"jd2cal\" yielded 1 of \"unacceptable date (Note 1)\"
ERFA function \"jd2cal\" yielded 1 of \"unacceptable date (Note 1)\"
ERFA function \"cal2jd\" yielded 1 of \"bad year   (Note 3: JD not computed)\"
ERFA function \"dat\" yielded 1 of \"bad year\"
outside the table
ERFA function \"utcut1\" yielded 1 of \"unacceptable date\"
"
    );
}

/// `d2tf`, and `a2af` and `a2tf` through it, panic with a message for a precision whose scale
/// no `int` holds and for an interval that is not finite or holds more hours than an `int`
/// (roadmap 1.9.1065, 1.9.1066): the first overflowed in a debug build and wrapped in a
/// release one, the second panicked converting a float to an `int`.
#[test]
fn sexagesimal_fields_past_any_int_panic_with_a_message() {
    for (name, call, first) in [
        (
            "d2tf-ndp",
            "d2tf(19, 0.5)",
            "panic: assertion failed: -18 <= ndp and ndp <= 18, \"ndp must be between -18 and 18\"",
        ),
        (
            "a2af-huge",
            "a2af(0, 1.0e20)",
            "panic: assertion failed: fabs(days) < 3.8e17, \
             \"days must be finite and below 3.8e17 in size\"",
        ),
    ] {
        let program = format!("from erfa import a2af, d2tf\n\n\ndef main():\n    print({call})\n");
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        let (built, executable) = baryon_build(&directory).unwrap();
        assert!(built.status.success(), "{name}: {}", stderr(&built));
        let ran = program_command(&executable).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}: {}", stderr(&ran));
        assert_eq!(panic_report(&ran).lines().next(), Some(first), "{name}");
    }
}
