//! Units written as text, `u.Unit("km / s")`, `q.to("m / s")` and `u.Quantity("3 m/s")` (card 299,
//! roadmap 3.35.9), against `AstroPy` 8.0.3, which `tests/fixtures/units_as_text/generate.py` asks
//! for the expected output.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;

/// Text in every form of `AstroPy`'s grammar gives the unit, and prints the text, it gives there.
#[test]
fn units_as_text_match_astropy() -> io::Result<()> {
    prints(
        "units-as-text",
        include_str!("../fixtures/units_as_text/main.byn"),
        include_str!("../fixtures/units_as_text/expected.txt"),
    )
}

/// A constant, a type, a default and a field take a unit written as text wherever they take one
/// written with `u.`, a function's text is not read as a unit, and the types are the same.
const PLACES: &str = "\
from astrobaryon import units as u

REST: Final = u.Quantity(\"21.1 cm\")
FAR: Final = u.Quantity(1.5, u.kpc)
NEAR: Final = u.Quantity(FAR, \"pc\")
MILLI: Final = u.Unit(\"mJy\")


class Star(Struct):
    flux: Quantity[u.Jy] = 2.0 * u.Unit(\"mJy\")


def moved(
    x: Quantity[u.Unit(\"km\")], time: Quantity[u.s] = u.Quantity(\"2 s\")
) -> Quantity[u.km]:
    return x + (time * u.Quantity(\"1 km/s\")).to(\"km\")


def main():
    print(REST, FAR, NEAR, 3.0 * MILLI)
    print(Star().flux, Star(u.Quantity(\"7 Jy\")).flux)
    print(moved(3.0 * u.km), moved(u.Quantity(\"1 m\"), u.Quantity(\"1 min\")))
    speeds: list[Quantity[u.km / u.s]] = [u.Quantity(\"1 km / s\"), 2.0 * u.Unit(\"km s-1\")]
    print(speeds[1], \"km / s\")
";

#[test]
fn units_as_text_are_types_and_constants() -> io::Result<()> {
    let expected = "\
21.1 cm 1.5 kpc 1500.0 pc 3.0 mJy
0.002 Jy 7.0 Jy
5.0 km 60.001 km
2.0 km / s km / s
";
    prints("units-as-text-places", PLACES, expected)
}

/// Text that is no unit, and text only the running program knows, are each reported once, at the
/// text.
#[test]
fn text_that_is_no_unit_is_reported() -> io::Result<()> {
    let program = include_str!("../fixtures/units_as_text/refused.byn");
    let directory = package("units-as-text-refused", &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output).trim_end(),
        include_str!("../fixtures/units_as_text/refused.expected").trim_end()
    );
    Ok(())
}

/// The units of one kind print as `AstroPy`'s table, with and without those with a prefix, and a
/// loop gives their names, as the page's example does.
#[test]
fn units_of_one_kind_match_astropy() -> io::Result<()> {
    prints(
        "units-alike",
        include_str!("../fixtures/units_alike/main.byn"),
        include_str!("../fixtures/units_alike/expected.txt"),
    )?;
    let page = include_str!("../../../../docs/reference/quantity-functions.md");
    let page = page.split("### The units of one kind").nth(1);
    let page = page.unwrap_or_default();
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("units-alike-page", program, shown)
}
