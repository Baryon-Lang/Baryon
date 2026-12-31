//! `<<` beside a unit (roadmap 3.35.19), against `AstroPy` 8.0.3, which wrote the expected output
//! with `tests/fixtures/units_shifted/astropy_lines.py` from the same program.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;

/// A quantity goes to another unit, numbers, lists and arrays get one, and whole numbers still
/// shift.
#[test]
fn a_shift_by_a_unit_prints_what_astropy_prints() -> io::Result<()> {
    prints(
        "units-shifted",
        include_str!("../fixtures/units_shifted/main.byn"),
        include_str!("../fixtures/units_shifted/expected.txt"),
    )
}

/// A unit of another kind, `<<=`, a number after `<<` and text are errors, and a tuple written
/// beside a unit is told to be a list.
#[test]
fn what_a_unit_does_not_take_is_reported() -> io::Result<()> {
    let program = include_str!("../fixtures/units_shifted/refused.byn");
    let directory = package("units-shifted-refused", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output).trim_end(),
        include_str!("../fixtures/units_shifted/refused.expected").trim_end()
    );
    Ok(())
}
