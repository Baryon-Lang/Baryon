//! Values `AstroPy` refuses are refused here too: `Angle` text of `"nan"` or `"inf"` (roadmap
//! 1.9.1125, Neon's issue #1543), a `Time` from a NaN or infinite Julian date (roadmap 1.9.1124,
//! issue #1542), and a catalog's sexagesimal cell with minutes or seconds outside [0, 60]
//! (roadmap 1.9.1122, issue #1540). Each was accepted before, as a NaN or infinite angle or time,
//! or as minutes carried into the degrees.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Each refused value raises `ValueError` with `AstroPy`'s message, or the catalog's own; the
/// finite values beside them still read.
#[test]
fn non_finite_and_out_of_range_values_raise() {
    let directory = package(
        "astrobaryon-refused-values",
        &[("main.byn", PROGRAM), ("bad_sex.csv", CATALOG)],
    )
    .unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
}

/// The catalog [`PROGRAM`] reads: one row in range, one with 65 minutes and -5 minutes.
const CATALOG: &str = "name,ra,dec\nSexBad,10:65:00,-10:-5:00\nSexOk,10:30:00,-10:05:00\n";

/// The program of [`non_finite_and_out_of_range_values_raise`].
const PROGRAM: &str = r#"from math import inf, nan

from astrobaryon.coordinates import Angle, Catalog, Catalogs, NameResolveError, SkyCoord
from astrobaryon.time import Time


def angle(text: str) -> Raises[None, ValueError]:
    a = Angle(text, "deg")
    print(a.deg)


def time(value: f64, format: str) -> Raises[None, ValueError]:
    t = Time(value, format=format)
    print(t.jd)


def main() -> Raises[None, OSError | ValueError | NameResolveError]:
    for text in ["nan", "inf", "-inf", "10:30:00"]:
        try:
            angle(text)
        except ValueError as error:
            print(error.message)
    for value in [nan, inf, -inf, 2451545.0]:
        try:
            time(value, "jd")
        except ValueError as error:
            print(error.message)
    try:
        time(nan, "mjd")
    except ValueError as error:
        print(error.message)
    cats = Catalogs()
    cats.add(Catalog("bad_sex.csv", names=["name"], ra="ra", dec="dec"))
    ok = SkyCoord.from_name("SexOk", cats)
    print(ok.ra.degree, ok.dec.degree)
    try:
        c = SkyCoord.from_name("SexBad", cats)
        print(c.ra.degree, c.dec.degree)
    except ValueError as error:
        print(error.message)
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "\
Invalid character at col 0 parsing angle 'nan'
Invalid character at col 0 parsing angle 'inf'
Invalid character at col 1 parsing angle '-inf'
10.5
Input values did not match the format class jd:
TypeError: Input values for jd class must be finite doubles
Input values did not match the format class jd:
TypeError: Input values for jd class must be finite doubles
Input values did not match the format class jd:
TypeError: Input values for jd class must be finite doubles
2451545.0
Input values did not match the format class mjd:
TypeError: Input values for mjd class must be finite doubles
10.5 -10.083333333333334
bad_sex.csv, row 1: '10:65:00' is not an angle, as a right ascension must be
";
