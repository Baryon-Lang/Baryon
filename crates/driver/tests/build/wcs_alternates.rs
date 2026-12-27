//! The other world coordinate systems of a FITS header, a Stokes axis and what each axis is
//! (roadmap 4.2.18.66), against what `AstroPy` 8.0.3 prints, and the reference page's example.

use super::examples::prints;
use std::io;

/// Two headers with seven systems between them, read with `key=` and `find_all_wcs`, written back
/// with their letters, with a new axis at each position, and three keys that are refused, print
/// what `AstroPy` prints.
#[test]
fn the_other_systems_of_a_header_match_astropy() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-alternates",
        include_str!("../fixtures/wcs/alternates.byn"),
        include_str!("../fixtures/wcs/alternates.txt"),
    )
}

/// The page's example of a header with two systems runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_other_systems_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page.split("\n## The other systems of a header\n").nth(1);
    let section = section.unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "astrobaryon-wcs-alternates-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}
