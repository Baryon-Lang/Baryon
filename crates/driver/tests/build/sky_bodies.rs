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

/// The night-sky example prints what `AstroPy` 8.0.2 prints for the same calls: the Sun's
/// altitude, the Moon and four planets in azimuth, altitude and au from Cerro Pachón with
/// refraction, and the Moon's declination from there and from the Earth's centre. Off Linux
/// each number is checked as above.
#[test]
fn night_sky_example_matches_astropy() -> io::Result<()> {
    let program = include_str!("../../../../docs/examples/night_sky.byn");
    let directory = package("example-night-sky", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = "sun altitude: -16.257925228825904\n\
        moon 274.46570400989157 -2.2684002655988293 0.002421176817946328 AU\n\
        venus 279.3904521977325 -4.860328812146332 0.337223628240022 AU\n\
        mars 13.222932937470535 32.7284436055261 0.8704430207532232 AU\n\
        jupiter 331.380682113006 32.258733008982695 4.993687875303008 AU\n\
        saturn 257.8807132231579 -9.55385834932736 10.58888363436444 AU\n\
        moon's declination here and from the Earth's centre: 4.924240497816083 \
        4.4199113633279055\n";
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
