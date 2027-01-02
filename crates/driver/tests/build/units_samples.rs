//! `stats.median` and the other functions of samples with a unit (roadmap 3.35.23), against
//! `AstroPy` 8.0.3 and `NumPy` 2.5.5, which wrote the expected output with
//! `tests/fixtures/units_samples/astropy_lines.py`, the same program.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;

/// Each function gives its result in the unit of the samples, in the numbers and the text
/// `AstroPy` prints, and still a plain number for plain numbers.
#[test]
fn statistics_of_quantities_match_astropy() -> io::Result<()> {
    prints(
        "units-samples",
        include_str!("../fixtures/units_samples/main.byn"),
        include_str!("../fixtures/units_samples/expected.txt"),
    )
}

/// The result keeps its unit, so another kind is an error; weights with a unit and a total of
/// magnitudes are reported too.
#[test]
fn statistics_of_the_wrong_kind_are_reported() -> io::Result<()> {
    let program = include_str!("../fixtures/units_samples/refused.byn");
    let directory = package("units-samples-refused", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output).trim_end(),
        include_str!("../fixtures/units_samples/refused.expected").trim_end()
    );
    Ok(())
}
