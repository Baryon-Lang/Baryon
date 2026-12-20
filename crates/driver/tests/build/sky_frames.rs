//! The frames roadmap 4.2.4.9 adds to `SkyCoord`, `FK4` and `FK4NoETerms` at their equinoxes
//! and times of observation, `Supergalactic` and the barycentric true ecliptic, against the values
//! `AstroPy` 8.0.3 printed for the same calls: every frame to every other, by class and by
//! name, with and without a distance and a proper motion, through the frame properties and
//! chains of transforms, and for arrays at one time of observation and at one per position.
//!
//! On Linux every digit must match. Elsewhere the platform's maths library can differ from
//! glibc's in the last bit, so each angle must be within the bound `sky_coord.rs` sets, one
//! microarcsecond, and each distance within its relative bound.

use super::examples::prints;
use super::sky_coord::close;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// 599 printed lines, each a transform's longitude and latitude in degrees, its distance when it
/// has one, or an error's message, match `AstroPy`'s.
#[test]
fn new_frames_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_frames/main.byn");
    let directory = package("sky-frames", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_frames/expected.txt");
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

/// The example of the page's section on these frames, read from the page itself, prints what
/// the page shows.
#[test]
fn the_reference_s_frames_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-coordinates.md");
    let section = page
        .split("## FK4, supergalactic and the true ecliptic")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("sky-frames-page", program, shown)
}
