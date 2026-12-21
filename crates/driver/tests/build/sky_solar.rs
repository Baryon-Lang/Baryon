//! The frames centred on the Sun or the Earth that roadmap 4.2.4.9 adds to `SkyCoord`, HCRS,
//! the heliocentric and geocentric mean and true ecliptics and `PrecessedGeocentric`, against
//! the values `AstroPy` 8.0.3 printed for the same calls: every frame to every other, by class
//! and by name, with and without a distance, through the frame properties and chains that
//! carry the equinox and the time of observation, the Sun held in au, and arrays.
//!
//! On Linux every digit must match. Elsewhere the platform's maths library can differ from
//! glibc's in the last bit, so each angle must be within the bound `sky_coord.rs` sets, one
//! microarcsecond, and each distance within its relative bound.

use super::examples::prints;
use super::sky_coord::close;
use super::{baryon_build, package, panic_report, program_command, stderr};
use std::io;
use std::process::Command;

/// 541 printed lines, each a transform's longitude and latitude in degrees and its distance
/// when it has one, match `AstroPy`'s.
#[test]
fn solar_frames_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_solar/main.byn");
    let directory = package("sky-solar", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_solar/expected.txt");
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

/// A direction sent to HCRS, which moves the origin to the Sun's centre, stops the program
/// with a message that names the fix, where `AstroPy` raises `UnitsError`; the same direction
/// reaches HCRS from the GCRS, as `AstroPy`'s direct step allows.
#[test]
fn a_direction_stops_at_a_move_of_origin() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import GCRS, SkyCoord
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    here = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg)
    seen = here.transform_to(GCRS(obstime=Time(\"2025-03-01 03:00:00\")))
    print(seen.hcrs.ra.degree > 0.0)
    print(here.hcrs.ra.degree)
";
    let directory = package("sky-solar-direction", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "True\n");
    let report = panic_report(&ran);
    assert!(
        report.starts_with(
            "panic: assertion failed: has_distance, \"a direction cannot move to or from the \
             Sun's centre: give it a distance\""
        ),
        "{report}"
    );
    Ok(())
}

/// The example of the reference page's section on these frames, read from the page itself,
/// prints what the page shows.
#[test]
fn the_reference_s_solar_frames_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-frames.md");
    let block = page.split("```python\n").nth(2).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(2).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("sky-solar-page", program, shown)
}
