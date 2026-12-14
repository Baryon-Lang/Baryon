//! `AstroBaryon`'s `SkyCoord` in the `GCRS` and `CIRS` frames (roadmap 4.2.4.2), built and run:
//! positions at random times from 2000 to 2026, with and without a distance, from ICRS into each
//! and back, between the two at one time and at another, between each and `AltAz`, from Galactic
//! coordinates into each, into an `AltAz` frame that leaves the air out and so takes the air of
//! the frame the position came through, and separations and position angles in `CIRS`, each line
//! the same, digit for digit, as `AstroPy` 8.0.2 prints it with the Earth orientation table the
//! release carries.
//!
//! The program and its expected output are written by `tests/fixtures/sky_dated/generate.py`.
//! Off Linux each number is checked as `sky_coord.rs` checks its own (the chief designer,
//! 2026-12-13).

use super::sky_coord::close;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

#[test]
fn gcrs_and_cirs_coordinates_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_dated/main.byn");
    let directory = package("sky-dated", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_dated/expected.txt");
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
