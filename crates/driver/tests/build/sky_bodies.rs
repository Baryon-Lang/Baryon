//! `AstroBaryon`'s `get_body` and `get_sun` (roadmap 4.2.4.2), built and run: the Sun, the Moon
//! and the planets at random times from 2000 to 2026, seen from the Earth's centre and from a
//! place, and the Sun by `get_sun`, each moved into ICRS, CIRS, `AltAz` with and without
//! refraction, a GCRS at another time and `ITRS`, each line the same, digit for digit, as
//! `AstroPy` 8.0.2 prints it with the Earth orientation table the release carries.
//!
//! The program and its expected output are written by `tests/fixtures/sky_bodies/generate.py`.
//! Off Linux each number is checked as `sky_coord.rs` checks its own (the chief designer,
//! 2026-12-13).

use super::sky_coord::close;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

#[test]
fn bodies_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_bodies/main.byn");
    let directory = package("sky-bodies", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_bodies/expected.txt");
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
