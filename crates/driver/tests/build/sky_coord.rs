//! `AstroBaryon`'s public `SkyCoord` (roadmap 4.2.4.2), built and run: positions made from
//! quantities, angles and sexagesimal text in ICRS, FK5 at three equinoxes, Galactic and the
//! barycentric mean ecliptic at two, each transformed to every frame with and without a
//! distance, separations and position angles within and across frames, space motion with and
//! without a distance and a radial velocity, and the errors, each line the same, digit for
//! digit, as `AstroPy` 8.0.2 prints it.
//!
//! The program and its expected output are written by `tests/fixtures/sky_coord/generate.py`.
//! The values agree to the bit on Linux. Elsewhere the platform's maths library rounds some
//! sines, cosines and arctangents differently in the last bit, as `sky_engine.rs` explains, so
//! there an angle may differ by one microarcsecond and a distance by 1e-13 of itself, the
//! engine's bounds (the chief designer, 2026-12-13).

use super::{baryon_build, package, program_command, stderr};
use std::io;

/// One microarcsecond, in degrees: how far an angle may stray off Linux.
const ANGLE_ELSEWHERE: f64 = 1.0 / 3_600_000_000.0;

/// How far a distance or an airmass may stray off Linux, relative to itself.
const DISTANCE_ELSEWHERE: f64 = 1e-13;

#[test]
fn sky_coordinates_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_coord/main.byn");
    let directory = package("sky-coord", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_coord/expected.txt");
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

/// Checks a printed line against the recorded one off Linux: the same words, and each number
/// within [`ANGLE_ELSEWHERE`], an angle in degrees, or, when the word after it is `pc` or the
/// word before it is `secz`, within [`DISTANCE_ELSEWHERE`] of itself or of 1, whichever is
/// larger, as the engine's other values are. `sky_altaz.rs` checks its lines with it too.
///
/// # Panics
///
/// When the lines differ in a word or a number is further off.
pub(super) fn close(got: &str, want: &str) {
    let got: Vec<&str> = got.split(' ').collect();
    let want: Vec<&str> = want.split(' ').collect();
    assert_eq!(got.len(), want.len(), "{got:?} {want:?}");
    for at in 0..want.len() {
        match (got[at].parse::<f64>(), want[at].parse::<f64>()) {
            (Ok(value), Ok(recorded)) => {
                let relative = want.get(at + 1) == Some(&"pc")
                    || (at > 0 && want.get(at - 1) == Some(&"secz"));
                let bound = if relative {
                    DISTANCE_ELSEWHERE * recorded.abs().max(1.0)
                } else {
                    ANGLE_ELSEWHERE
                };
                assert!((value - recorded).abs() <= bound, "{got:?} {want:?}");
            }
            _ => assert_eq!(got[at], want[at]),
        }
    }
}
