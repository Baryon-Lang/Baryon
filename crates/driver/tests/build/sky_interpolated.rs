//! `SkyCoord.transform_to(frame, erfa_astrom=...)` (roadmap 4.2.4.6), built and run beside
//! `AstroPy` 8.0.3's `ErfaAstromInterpolator`: 1,165 lines, each the same, digit for digit, on
//! Linux and, elsewhere, within the bounds `sky_coord.rs` sets. The program and its expected
//! output are written by `tests/fixtures/sky_interpolated/generate.py`.

use super::sky_coord::close;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds and runs `program` as the package `name` and returns what it prints.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Into and out of every frame, at a time each and at one time, for many positions, for one
/// and for the Moon seen from a site.
#[test]
fn interpolated_transforms_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_interpolated/main.byn");
    let expected = include_str!("../fixtures/sky_interpolated/expected.txt");
    let got = printed("sky-interpolated", program)?;
    if cfg!(target_os = "linux") {
        assert_eq!(got, expected);
    } else {
        assert_eq!(got.lines().count(), expected.lines().count());
        for (got, want) in got.lines().zip(expected.lines()) {
            close(got, want);
        }
    }
    Ok(())
}

/// A bad resolution, a path the interpolator has no frame for and counts that differ raise
/// `ValueError`; a transform that interpolates nothing is exact.
#[test]
fn what_cannot_be_interpolated_is_refused() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_interpolated/refused.byn");
    let expected = include_str!("../fixtures/sky_interpolated/refused.txt");
    assert_eq!(printed("sky-interpolated-refused", program)?, expected);
    Ok(())
}

/// The example of `docs/reference/sky-interpolation.md` prints what the page says, which is what
/// `AstroPy` 8.0.3 prints for the same calls.
#[test]
fn the_reference_s_interpolation_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-interpolation.md");
    let program = block(page, "```python\n");
    let expected = block(page, "```text\n");
    let got = printed("sky-interpolated-example", program)?;
    if cfg!(target_os = "linux") {
        assert_eq!(got, expected);
    } else {
        for (got, want) in got.lines().zip(expected.lines()) {
            close(got, want);
        }
    }
    Ok(())
}

/// The text of the first fenced block of `page` that opens with `fence`.
fn block<'a>(page: &'a str, fence: &str) -> &'a str {
    let rest = page.split_once(fence).map_or("", |(_, rest)| rest);
    rest.split_once("```").map_or("", |(text, _)| text)
}
