//! Space motion and airmass for `SkyCoord` arrays, and the barycentric light travel time of
//! `Time` (roadmap 4.2.14.2, which needed them for its pipelines), checked against `AstroPy`
//! 8.0.3: every moved position, airmass, interval and barycentric date, and the two error
//! messages, to the bit on Linux. The program and its expected output are written by
//! `tests/fixtures/sky_light_time/generate.py`, through the public modules, as a user's program
//! reaches them.
//!
//! Off Linux the angles and airmasses are checked as `sky_coord.rs` checks its own (card 169),
//! and every interval and date within one part in 10^13 of itself or of 1: the platform's maths
//! library rounds some sines and cosines differently.

use super::sky_coord::close;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// The bound off Linux for an interval in days or seconds and a Julian date, relative to the
/// value or to 1, whichever is larger: the same bound `sky_coord.rs` gives distances.
const TIME_ELSEWHERE: f64 = 1e-13;

/// Checks one printed line of intervals and dates against the recorded one off Linux;
/// `sky_barycentric.rs` checks its places and velocities with it too.
///
/// # Panics
///
/// When the lines differ in a word or a number is further off than [`TIME_ELSEWHERE`].
pub(super) fn close_times(got: &str, want: &str) {
    let got: Vec<&str> = got.split(' ').collect();
    let want: Vec<&str> = want.split(' ').collect();
    assert_eq!(got.len(), want.len(), "{got:?} {want:?}");
    for (value, recorded) in got.iter().zip(&want) {
        match (value.parse::<f64>(), recorded.parse::<f64>()) {
            (Ok(value), Ok(recorded)) => {
                let bound = TIME_ELSEWHERE * recorded.abs().max(1.0);
                assert!((value - recorded).abs() <= bound, "{got:?} {want:?}");
            }
            _ => assert_eq!(value, recorded),
        }
    }
}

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
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
    } else {
        assert_eq!(printed.lines().count(), expected.lines().count());
        for (got, want) in printed.lines().zip(expected.lines()) {
            let times = ["one ", "many ", "rows "]
                .iter()
                .any(|word| want.starts_with(word));
            if times {
                close_times(got, want);
            } else {
                close(got, want);
            }
        }
    }
    Ok(())
}
