//! The parts of a system's keywords that `AstroPy` names on their own, `Auxprm`, `Celprm` and
//! `Prjprm` (roadmap 3.32.4), against what `AstroPy` 8.0.3 prints, and the reference page's example.

use super::examples::prints;
use std::io;

/// Twenty-one projections by themselves, one with its own origin and sphere, three that are
/// refused, how six systems lie on the sky, and an observer's place read, written and cut out print
/// what `AstroPy` prints.
#[test]
fn the_parts_of_a_system_match_astropy() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-parts",
        include_str!("../fixtures/wcs/parts.byn"),
        include_str!("../fixtures/wcs/parts.txt"),
    )
}

/// The page's example of an image of the Sun runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_an_observer_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page.split("\n## The observer and the projection\n").nth(1);
    let section = section.unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "astrobaryon-wcs-parts-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}
