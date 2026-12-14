//! `AstroBaryon`'s `SkyCoord` in the `AltAz` frame (roadmap 4.2.4.2), built and run: positions at
//! four observatories and random times from 2000 to 2026, from ICRS with and without a distance and
//! refraction, from Galactic and FK5 coordinates, back to ICRS and on to Galactic, from one `AltAz`
//! frame to another and into its own, which changes nothing, with the airmass, and separations and
//! position angles in `AltAz`, each line the same, digit for digit, as `AstroPy` 8.0.2 prints it
//! with the Earth orientation table the release carries.
//!
//! The program and its expected output are written by `tests/fixtures/sky_altaz/generate.py`.
//! Off Linux each number is checked as `sky_coord.rs` checks its own (the chief designer,
//! 2026-12-13).

use super::sky_coord::close;
use super::{baryon_build, package, program_command, stderr};
use std::io;

#[test]
fn altaz_coordinates_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_altaz/main.byn");
    let directory = package("sky-altaz", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_altaz/expected.txt");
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
