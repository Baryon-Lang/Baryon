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

/// Places on the plane that are not numbers: one coordinate NaN and the other 0, and for two conic
/// maps an infinite one.
const NO_PLACE: &str = "\
from astrobaryon.wcs import Prjprm
from math import inf, nan


def main() -> Raises[None, ValueError]:
    for code in [\"TAN\", \"STG\", \"SIN\", \"ARC\", \"ZEA\", \"CAR\", \"AIT\", \"COP\", \"COO\"]:
        prj = Prjprm()
        prj.code = code.copy()
        prj.set_pvi(1, 40.0)
        if code == \"SIN\":
            prj.set_pvi(1, 0.0)
        phi, _ = prj.prjx2s(Array([0.0, -0.0, nan, nan]), Array([nan, nan, 0.0, -0.0]))
        print(code, phi)
        if code.startswith(\"CO\"):
            print(prj.prjx2s(Array([inf, -inf]), Array([1.0, 1.0])))
";

/// A place that is not a number has no longitude, NaN, though `AstroPy` can give 180 or -90 for it
/// (roadmap 3.32.10).
#[test]
fn a_place_that_is_not_a_number_has_no_longitude() -> io::Result<()> {
    let around = ["TAN", "STG", "SIN", "ARC", "ZEA", "CAR", "AIT"];
    let conic = ["COP", "COO"];
    let shown = around
        .map(|code| format!("{code} [nan nan nan nan]\n"))
        .concat()
        + &conic
            .map(|code| format!("{code} [nan nan nan nan]\n([nan nan], [nan nan])\n"))
            .concat();
    prints("astrobaryon-wcs-no-place", NO_PLACE, &shown)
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
