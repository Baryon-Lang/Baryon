//! `Array.meshgrid` of quantities (roadmap 3.35.22), against `AstroPy` 8.0.3, which wrote the
//! expected output with `tests/fixtures/units_grid/astropy_lines.py`, the same program.

use super::examples::prints;
use std::io;

/// Each of the two arrays keeps the unit of its own argument, a distance beside a speed and a plain
/// number beside a distance, with either `indexing` and by name; plain numbers stay plain.
#[test]
fn grids_of_quantities_match_astropy() -> io::Result<()> {
    prints(
        "units-grid",
        include_str!("../fixtures/units_grid/main.byn"),
        include_str!("../fixtures/units_grid/expected.txt"),
    )
}
