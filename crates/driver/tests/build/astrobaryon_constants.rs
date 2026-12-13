//! `AstroBaryon`'s constants, `astrobaryon.constants` (roadmap 4.2.3.1), against `AstroPy`
//! 8.0.2: every constant printed, its value and unit, the same quantity in CGS units, and
//! quantities worked out from several constants. The program and the text `AstroPy` prints for
//! it were written by `tests/fixtures/astrobaryon_constants/record.py`, which also writes the
//! module. Constants are numbers and unit scales multiplied together, with no maths library, so
//! every number is `AstroPy`'s to the last bit on every platform.

use super::examples::prints;

/// The 37 constants and the quantities worked out from them print what `AstroPy` prints.
#[test]
fn every_constant_prints_and_converts_as_astropy() {
    prints(
        "astrobaryon-constants-table",
        include_str!("../fixtures/astrobaryon_constants/table.byn"),
        include_str!("../fixtures/astrobaryon_constants/table.expected"),
    )
    .unwrap();
}
