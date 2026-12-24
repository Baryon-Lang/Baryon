//! `integrate.trapezoid` of quantities (roadmap 4.2.19.24), against `AstroPy` 8.0.3 and `NumPy`
//! 2.5.5, which wrote the expected output with `tests/fixtures/units_integral/astropy_lines.py`,
//! the same program.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;

/// Samples with a unit over points with one, or over points a distance apart, integrate to a
/// quantity in the product of the units, in the numbers and the text `AstroPy` prints, an image
/// along either axis too; plain numbers still give a plain number.
#[test]
fn integrals_of_quantities_match_astropy() -> io::Result<()> {
    prints(
        "units-integral",
        include_str!("../fixtures/units_integral/main.byn"),
        include_str!("../fixtures/units_integral/expected.txt"),
    )
}

/// The integral keeps its unit, so naming it as another kind is an error; a unit alone and the
/// rules that take no units are reported too.
#[test]
fn integrals_of_the_wrong_kind_are_reported() -> io::Result<()> {
    let program = include_str!("../fixtures/units_integral/refused.byn");
    let directory = package("units-integral-refused", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output).trim_end(),
        include_str!("../fixtures/units_integral/refused.expected").trim_end()
    );
    Ok(())
}
