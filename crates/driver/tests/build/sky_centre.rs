//! `AstroPy`'s `Galactocentric` frame, which roadmap 4.2.4.9 adds to `SkyCoord`, against the
//! values `AstroPy` 8.0.3 printed for the same calls: positions from six frames into four
//! Galactocentric frames and back out to twelve, by class, by name and by property, between
//! Galactocentric frames, the frame's attributes, and arrays.
//!
//! On Linux every digit must match. Elsewhere the platform's maths library can differ from
//! glibc's in the last bit, so each angle must be within the bound `sky_coord.rs` sets, one
//! microarcsecond, and each distance and component within its relative bound.

use super::examples::prints;
use super::sky_coord::close;
use super::{baryon_build, package, panic_report, program_command, stderr};
use std::io;
use std::process::Command;

/// 384 printed lines, each a position's x, y and z in parsecs, or its longitude, latitude and
/// distance, or a frame's attributes, match `AstroPy`'s.
#[test]
fn galactocentric_frame_matches_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_centre/main.byn");
    let directory = package("sky-centre", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_centre/expected.txt");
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

/// Runs `program`, which must build, print `printed` and then stop with an assertion whose
/// report starts with `report`.
fn stops(name: &str, program: &str, printed: &str, report: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(String::from_utf8_lossy(&ran.stdout), printed);
    let got = panic_report(&ran);
    assert!(got.starts_with(report), "{got}");
    Ok(())
}

/// A direction sent to Galactocentric, which needs a place to move from the Sun to the
/// Galactic centre, stops the program with a message that names the fix, where `AstroPy`
/// raises `ConvertError`.
#[test]
fn a_direction_stops_at_the_galactic_centre() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord


def main() -> Raises[None, ValueError]:
    near = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, distance=1.0 * u.pc)
    print(near.galactocentric.x.value < 0.0)
    here = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg)
    print(here.galactocentric.x.value)
";
    stops(
        "sky-centre-direction",
        program,
        "True\n",
        "panic: assertion failed: known, \"a direction cannot move to or from the Galactic \
         centre: give it a distance\"",
    )
}

/// A coordinate made in Galactocentric by name stops the program: the constructors take
/// angles, and a Galactocentric position is x, y and z.
#[test]
fn a_position_cannot_be_made_in_galactocentric() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord


def main() -> Raises[None, ValueError]:
    print(\"made\")
    here = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, frame=\"galactocentric\")
    print(here.frame_name)
";
    stops(
        "sky-centre-made",
        program,
        "made\n",
        "panic: assertion failed: not made_in_centre, \"a position cannot be made in \
         Galactocentric yet: transform one\"",
    )
}

/// The example of the reference page's section on the Galactocentric frame, read from the page
/// itself, prints what the page shows.
#[test]
fn the_reference_s_galactocentric_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-frames.md");
    let block = page.split("```python\n").nth(3).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(3).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("sky-centre-page", program, shown)
}
