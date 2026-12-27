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

/// Intervals from 32 texts, twelve of them refused, and from `timedelta`s, written back in both forms;
/// `timedelta`s added to one time and to many; and the calendar of a time as numbers, a leap second
/// among them (roadmap 4.2.18.67).
#[test]
fn intervals_from_text_and_timedelta_match_astropy() -> io::Result<()> {
    let ran = printed(
        "time-tools-spans",
        include_str!("../fixtures/time_tools/spans.byn"),
    )?;
    assert_eq!(ran, include_str!("../fixtures/time_tools/spans.txt"));
    Ok(())
}

/// An interval too long to count is refused as text, and one of more days than an `f64` counts one by
/// one is written in days, where `AstroPy` makes NaN or fails to print.
#[test]
fn intervals_past_counting_are_refused_or_written_in_days() -> io::Result<()> {
    let ran = printed(
        "time-tools-long-intervals",
        r#"
from astrobaryon.time import TimeDelta


def main() -> Raises[None, ValueError]:
    print(TimeDelta(1e200).quantity_str, TimeDelta("2e15d"))
    try:
        print(TimeDelta("1e755yr"))
    except ValueError as error:
        print("refused")
"#,
    )?;
    assert_eq!(ran, "1e+200d 2000000000000000.0d\nrefused\n");
    Ok(())
}

/// The reference's program of intervals prints the output the page shows.
#[test]
fn the_reference_intervals_print_what_the_page_shows() -> io::Result<()> {
    let section = PAGE.split("\n## Intervals\n").nth(1).unwrap_or_default();
    let block = |language: &str| {
        section
            .split(language)
            .nth(1)
            .and_then(|rest| rest.split("```").next())
            .unwrap_or_default()
    };
    let ran = printed("time-tools-intervals-page", block("```python\n"))?;
    assert_eq!(ran, block("```text\n"));
    Ok(())
}
