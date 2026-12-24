//! Sidereal time, the Earth rotation angle, `strftime`, `strptime` and `isclose` of a `Time`
//! (roadmap 4.2.18.26), against the text `AstroPy` 8.0.3 printed for the same programs.
//! `tests/fixtures/time_tools/generate.py` runs them as Python and records it.

use super::sky_shown::{assert_as_astropy, printed};
use std::io;

/// The reference page of `astrobaryon.time`.
const PAGE: &str = include_str!("../../../../docs/reference/astrobaryon-time.md");

/// Every model of sidereal time and the Earth rotation angle at seven places, for times in each of
/// the seven scales and for many times at once; a place given in every way; the refusals; and
/// `isclose` and `abs`, for one time and many.
#[test]
fn sidereal_times_match_astropy() -> io::Result<()> {
    let ran = printed(
        "time-tools-sidereal",
        include_str!("../fixtures/time_tools/sidereal.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/time_tools/sidereal.txt"));
    Ok(())
}

/// Dates about the ends of years and months written in every directive, and texts read, among them
/// those that need a shorter reading of a number and those that are refused.
#[test]
fn patterns_match_astropy() -> io::Result<()> {
    let ran = printed(
        "time-tools-patterns",
        include_str!("../fixtures/time_tools/patterns.byn"),
    )?;
    assert_eq!(ran, include_str!("../fixtures/time_tools/patterns.txt"));
    Ok(())
}

/// The reference's program prints what its comments say.
#[test]
fn the_reference_example_prints_its_comments() -> io::Result<()> {
    let after = PAGE
        .split("## Sidereal time and patterns")
        .nth(1)
        .unwrap_or_default();
    let program = after
        .split("```python\n")
        .nth(1)
        .and_then(|rest| rest.split("```").next())
        .unwrap_or_default();
    let expected: Vec<&str> = program
        .lines()
        .filter_map(|line| line.split("  # ").nth(1))
        .collect();
    let ran = printed("time-tools-reference", program)?;
    assert_eq!(ran.lines().collect::<Vec<_>>(), expected);
    Ok(())
}
