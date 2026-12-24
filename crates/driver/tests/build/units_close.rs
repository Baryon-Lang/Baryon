//! `units.allclose` and `units.isclose` (roadmap 4.2.18.13), against `AstroPy` 8.0.3, which wrote
//! the expected output with `tests/fixtures/units_close/astropy_lines.py`, the same program.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;

/// Numbers, arrays, ratios and special values, at tolerances with and without a unit, are close
/// where `AstroPy` says they are.
#[test]
fn close_values_match_astropy() -> io::Result<()> {
    prints(
        "units-close",
        include_str!("../fixtures/units_close/main.byn"),
        include_str!("../fixtures/units_close/expected.txt"),
    )
}

/// A unit of another kind, a number beside a quantity and a value that is neither are each
/// reported once, at the argument.
#[test]
fn values_that_cannot_be_close_are_reported() -> io::Result<()> {
    let program = include_str!("../fixtures/units_close/refused.byn");
    let directory = package("units-close-refused", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output).trim_end(),
        include_str!("../fixtures/units_close/refused.expected").trim_end()
    );
    Ok(())
}
