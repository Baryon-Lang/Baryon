//! Quantities compared inside lists, tuples and values that may be `None` (issue #4107, roadmap
//! 1.9.2287), against `AstroPy` 8.0.3, which wrote the expected output with
//! `tests/fixtures/units_in_lists/astropy_lines.py`, the same program.

use super::examples::prints;
use super::{baryon_build, package, panic_report, program_command, stderr};
use std::io;

/// Units of one kind are converted, and a length equals no time and no plain number, in `==`,
/// `!=`, `<`, `in`, `index`, `count` and `remove`.
#[test]
fn quantities_in_lists_and_tuples_compare_as_astropys() -> io::Result<()> {
    prints(
        "units-in-lists",
        include_str!("../fixtures/units_in_lists/main.byn"),
        include_str!("../fixtures/units_in_lists/expected.txt"),
    )
}

/// The reference's example prints what its comments say.
#[test]
fn the_reference_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/units.md");
    let program = page
        .split("```python\n")
        .filter_map(|part| part.split("```").next())
        .find(|program| program.contains("lengths.index("))
        .unwrap_or_default();
    prints(
        "units-in-lists-reference",
        program,
        "True\n1\nFalse\nFalse\nTrue\n",
    )
}

/// The report of the panic that a program ends in, without the backtrace, when it prints
/// `expression` of a list and a tuple of lengths.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn panics(name: &str, expression: &str) -> io::Result<String> {
    let text = format!(
        "from astrobaryon import units as u\n\n\ndef main():\n    \
         lengths = [1.0 * u.m, 2.0 * u.m]\n    pair = (1.0 * u.m, 2)\n    print({expression})\n"
    );
    let directory = package(name, &[("main.byn", &text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).output()?;
    assert_ne!(ran.status.code(), Some(0));
    Ok(panic_report(&ran))
}

/// A length in another unit, a time and a plain number are not in a list of lengths, and a length
/// has no order with a time or a plain number, where `AstroPy` raises.
#[test]
fn what_has_no_place_among_lengths_stops_the_program() -> io::Result<()> {
    let found = [
        ("kilometre", "lengths.index(1.0 * u.km)"),
        ("number", "lengths.index(1.0)"),
        ("time", "pair < (2.0 * u.s, 2)"),
        ("plain", "pair >= (2.0, 2)"),
    ]
    .map(|(name, expression)| panics(&format!("units-in-lists-{name}"), expression));
    let found: io::Result<Vec<String>> = found.into_iter().collect();
    let order = "have no order: they are different kinds of unit; compare the other parts, or the \
                 numbers, `.value`";
    let expected = [
        ("1.0 is not in the list".to_owned(), 11),
        ("1.0 is not in the list".to_owned(), 11),
        (
            format!("`Quantity[f64, m]` and `Quantity[f64, s]` {order}"),
            15,
        ),
        (format!("`Quantity[f64, m]` and `f64` {order}"), 15),
    ]
    .map(|(message, column)| format!("panic: {message}\n  --> main.byn:7:{column}\n"));
    assert_eq!(found?, expected);
    Ok(())
}
