//! Space motion and airmass for `SkyCoord` arrays, and the barycentric light travel time of `Time`
//! (roadmap 4.2.14.2, which needed them for its pipelines), checked against `AstroPy` 8.0.3: every
//! moved position, airmass, interval and barycentric date, and the two error messages, to the bit.
//! The program and its expected output are written by `tests/fixtures/sky_light_time/generate.py`,
//! through the public modules, as a user's program reaches them.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Positions moved to a new epoch, their airmass, and light travel times from one time, many
/// from one time and one per time print what `AstroPy` prints for the same calls.
#[test]
fn space_motion_airmass_and_light_time_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_light_time/main.byn");
    let directory = package("sky_light_time", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_light_time/expected.txt");
    assert_eq!(printed, expected);
    Ok(())
}
