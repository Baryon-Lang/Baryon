//! `AstroBaryon`'s `SkyCoord` in the `ITRS` frame (roadmap 4.2.4.2), built and run: positions at
//! random times from 2000 to 2026, with and without a distance, from ICRS, GCRS and CIRS into
//! `ITRS` as x, y and z and back, from one `ITRS` time to another, from `ITRS` into `AltAz` with
//! and without refraction and back, and from `AltAz` into the `ITRS` at its place, each line the
//! same, digit for digit, as `AstroPy` 8.0.2 prints it with the Earth orientation table the
//! release carries.
//!
//! The program and its expected output are written by `tests/fixtures/sky_itrs/generate.py`.
//! Off Linux each number is checked as `sky_coord.rs` checks its own (the chief designer,
//! 2026-12-13).

use super::sky_coord::close;
use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

#[test]
fn itrs_coordinates_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_itrs/main.byn");
    let directory = package("sky-itrs", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_itrs/expected.txt");
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
    } else {
        assert_eq!(printed.lines().count(), expected.lines().count());
        for (got, want) in printed.lines().zip(expected.lines()) {
            close(got, want);
        }
    }
    Ok(())
}

/// Reading `x` of an `ITRS` coordinate without a distance stops the program with a message that
/// names `unit_vector`, which gives the direction's components as plain numbers (card 178).
#[test]
fn a_direction_has_no_x_y_or_z_in_parsecs() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import ITRS, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    itrs = ITRS(obstime=Time(\"2015-03-14 04:25:48.625\"), table=IERS_A.open())
    there = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg).transform_to(itrs)
    ux, uy, uz = there.unit_vector
    print(ux * ux + uy * uy + uz * uz < 1.0000000000000004)
    print(there.x)
";
    let directory = package("sky-itrs-direction", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "True\n");
    let report = panic_report(&ran);
    assert!(
        report.starts_with(
            "panic: assertion failed: not direction, \"a direction has no x, y or z in parsecs: \
             read its unit_vector\"\n  --> <std>/coordinates_sky_parts.byn:"
        ),
        "{report}"
    );
    Ok(())
}
