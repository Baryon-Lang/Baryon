//! Functions, built-ins and array methods of quantities, their SI, CGS and base forms, and units
//! and quantities as text (roadmap 3.35.1).
//!
//! The program and the output it must print are written by
//! `tests/fixtures/unit_functions/generate.py` from `AstroPy` 8.0.3, with the correctly rounded
//! functions Baryon has in place of the C library's, so every digit is compared on every platform.

use super::examples::prints;
use std::io;

/// Each of the fixture's 150 lines, an expression valid in both languages, prints what `AstroPy`
/// prints.
#[test]
fn functions_of_quantities_print_what_astropy_prints() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/main.byn");
    let expected = include_str!("../fixtures/unit_functions/expected.txt");
    prints("unit-functions", program, expected)
}

/// A unit's kind under each of its names, two units compared, and equivalencies given without their
/// name print what `AstroPy` prints. The call in `far().unit` runs, though its type alone
/// answers.
#[test]
fn questions_of_a_unit_print_what_astropy_prints() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/questions.byn");
    let expected = include_str!("../fixtures/unit_functions/questions.txt");
    prints("unit-questions", program, expected)
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_functions_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/quantity-functions.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("unit-functions-page", program, shown)
}

/// A call in the unit given to `to`, `to_value` or `Quantity` runs once, after the value before it
/// and before what follows, for one number, an array and a library's class, and may raise
/// (issue #3194).
#[test]
fn a_conversion_runs_the_calls_in_its_unit() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/target_calls.byn");
    let expected = include_str!("../fixtures/unit_functions/target_calls.txt");
    prints("unit-target-calls", program, expected)
}
