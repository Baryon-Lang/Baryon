//! `AstroBaryon`'s table of units, `astrobaryon.units` (roadmap 4.2.3.1), against `AstroPy`
//! 8.0.2: every unit by every name it has, printed and converted to `AstroPy`'s irreducible
//! units, and conversions between random pairs of units of one kind. The program and the text
//! `AstroPy` prints for it were written by `tests/fixtures/astrobaryon_units/record.py`, which
//! also writes the table. Units are scales multiplied together, with no maths library, so every
//! number is `AstroPy`'s to the last bit on every platform.

use super::examples::prints;

/// The 4,290 names of the table and 1,000 conversions between units of one kind print what
/// `AstroPy` prints.
#[test]
fn every_unit_prints_and_converts_as_astropy() {
    prints(
        "astrobaryon-units-table",
        include_str!("../fixtures/astrobaryon_units/table.byn"),
        include_str!("../fixtures/astrobaryon_units/table.expected"),
    )
    .unwrap();
}
