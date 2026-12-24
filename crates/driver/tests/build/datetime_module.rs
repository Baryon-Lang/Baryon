//! The `datetime` module built and run (roadmap 1.7.118), against what Python 3.14 prints for the
//! same programs. All run on the clock of New York, by a rule in `TZ` that needs no zone files.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// New York's clock: five hours behind UTC, and four in summer.
const NEW_YORK: &str = "EST5EDT,M3.2.0,M11.1.0";

/// Builds the program `text` and checks that it prints `expected` in New York.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn prints_in_new_york(name: &str, text: &str, expected: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).env("TZ", NEW_YORK).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}

/// Every class and most methods, printed, compared, added and formatted.
#[test]
fn dates_and_moments_have_pythons_names() -> io::Result<()> {
    prints_in_new_york(
        "datetime-names",
        include_str!("../fixtures/datetime_module/names.byn"),
        include_str!("../fixtures/datetime_module/names.txt"),
    )
}

/// The message of each `ValueError`: days and times that do not exist, and texts in another form.
#[test]
fn wrong_dates_raise_with_pythons_messages() -> io::Result<()> {
    prints_in_new_york(
        "datetime-errors",
        include_str!("../fixtures/datetime_module/errors.byn"),
        include_str!("../fixtures/datetime_module/errors.txt"),
    )
}

/// Spans added, scaled, divided and rounded, and aware moments moved between clocks, from a fixed
/// sequence of numbers.
#[test]
fn spans_round_as_pythons() -> io::Result<()> {
    prints_in_new_york(
        "datetime-spans",
        include_str!("../fixtures/datetime_module/spans.byn"),
        include_str!("../fixtures/datetime_module/spans.txt"),
    )
}

/// Moments written in forms from a fixed sequence and read back, and texts with one character
/// changed, read or refused as Python does.
#[test]
fn texts_are_written_and_read_as_pythons() -> io::Result<()> {
    prints_in_new_york(
        "datetime-texts",
        include_str!("../fixtures/datetime_module/texts.byn"),
        include_str!("../fixtures/datetime_module/texts.txt"),
    )
}

/// Naive moments on the computer's own clock, with the hour that summer time skips and the one it
/// repeats.
#[test]
fn naive_moments_follow_the_computers_clock() -> io::Result<()> {
    prints_in_new_york(
        "datetime-local-clock",
        include_str!("../fixtures/datetime_module/local_clock.byn"),
        include_str!("../fixtures/datetime_module/local_clock.txt"),
    )
}
