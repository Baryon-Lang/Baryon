//! The library's own stops that end the program with the message of an error they caught: an
//! attribute such as `Time.utc` cannot raise (decision 0083), so it stops with the reason, which
//! the report prints (roadmap 1.7.44). Every such line that a program can reach is here; the
//! others hold values the library made itself, and say in their documentation that the error
//! cannot happen.

use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;
use std::{fs, io};

/// A program that reaches the stop its argument names.
const STOPS: &str = r#"import sys

from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.time import Time, TimeDelta


def main() -> Raises[None, ValueError]:
    which = sys.argv[1].copy()
    if which == "late":
        print(Time("2100-01-01", scale="ut1").utc.jd1)
    if which == "late-many":
        print(Time(["2020-01-01", "2100-01-01"], scale="ut1").utc.jd1)
    if which == "table":
        print(Time("2020-01-01", scale="ut1").utc.jd1)
    if which == "table-many":
        print(Time(["2020-01-01", "2020-01-02"], scale="ut1").utc.jd1)
    if which == "early":
        print(Time(-1e6, format="jd", scale="utc").tai.jd1)
    if which == "early-many":
        print(Time(Array([-1e6, 2451545.0]), format="jd", scale="utc").tai.jd1)
    if which == "difference":
        print(TimeDelta(1.0, format="jd", scale="tt").tdb.jd1)
    if which == "frame":
        print(SkyCoord(10.0 * u.deg, 20.0 * u.deg).l)
    if which == "year":
        print(Time(-1e6, format="jd", scale="tt").decimalyear)
"#;

/// Each stop prints the reason it caught, for one time and for many: a UT1 date past the Earth
/// orientation table, a table that cannot be read, a date ERFA refuses, a difference between
/// scales with no fixed rate, and an attribute the frame does not have.
#[test]
fn library_stops_print_the_reason_they_caught() -> io::Result<()> {
    let directory = package("library-stops", &[("main.byn", STOPS)])?;
    let settings = directory.join("gone.cfg");
    fs::write(&settings, "[utils.iers.iers]\niers_file = gone.all\n")?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let late = "the time MJD 88069.0 is outside the Earth orientation table, which covers ";
    let gone = "gone.all: No such file or directory\n";
    let refused = "ERFA function \"utctai\" yielded 1 of \"unacceptable date\"\n";
    for (case, reason) in [
        ("late", late),
        ("late-many", late),
        ("table", gone),
        ("table-many", gone),
        ("early", refused),
        ("early-many", refused),
        (
            "difference",
            "Cannot convert TimeDelta with scale 'tt' to scale 'tdb'\n",
        ),
        ("frame", "'SkyCoord' object has no attribute 'l'\n"),
        (
            "year",
            "ERFA function \"d2dtf\" yielded 1 of \"unacceptable date (Note 6)\"\n",
        ),
    ] {
        let mut command = Command::new(&program);
        command.arg(case).env_remove("BARYON_ASTROBARYON_CONFIG");
        if case.starts_with("table") {
            command.env("BARYON_ASTROBARYON_CONFIG", &settings);
        }
        let ran = command.output()?;
        assert_eq!(ran.status.code(), Some(101), "{case}");
        let report = panic_report(&ran);
        let expected = format!("panic: assertion failed: {reason}");
        assert!(report.contains(&expected), "{case}: {report}");
    }
    Ok(())
}
