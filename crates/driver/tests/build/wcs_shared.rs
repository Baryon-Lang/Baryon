//! The names of `AstroPy`'s shared interface of world coordinates (roadmap 3.32.6), against what
//! `AstroPy` 8.0.3 prints, and the reference page's example.

use super::examples::prints;
use std::io;

/// One position and three, turned to a system's numbers and back, and a wrapped system, print what
/// `AstroPy` prints, for an ICRS system, an FK5 one whose latitude comes first and a Galactic one.
#[test]
fn values_and_positions_turn_into_each_other_as_in_astropy() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-shared",
        include_str!("../fixtures/wcs/shared.byn"),
        include_str!("../fixtures/wcs/shared.txt"),
    )
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_the_shared_interface_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page
        .split("\nA program written against AstroPy's shared interface")
        .nth(1);
    let section = section.unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "astrobaryon-wcs-shared-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}
