//! `AstroBaryon`'s table of units, `astrobaryon.units` (roadmap 4.2.3.1), against `AstroPy`
//! 8.0.2: every unit by every name it has, printed and converted to `AstroPy`'s irreducible
//! units, and conversions between random pairs of units of one kind. The program and the text
//! `AstroPy` prints for it were written by `tests/fixtures/astrobaryon_units/record.py`, which
//! also writes the table. Units are scales multiplied together, with no maths library, so every
//! number is `AstroPy`'s to the last bit on every platform.

use super::examples::prints;
use std::collections::BTreeSet;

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

/// The page of unit names, which `tests/fixtures/astrobaryon_units/page.py` writes, has every unit
/// name of the module: as itself, or as one of its prefixes before a name it has.
#[test]
fn every_unit_name_is_on_the_page() {
    let page = include_str!("../../../../docs/reference/astrobaryon-units-names.md");
    let (head, units) = page.split_once("\n## Angle\n").expect("the first table");
    let quoted = |text: &'static str| -> BTreeSet<&str> {
        let rows = text.lines().filter(|line| line.starts_with("| `"));
        rows.flat_map(|row| row.split('`').skip(1).step_by(2))
            .collect()
    };
    let (prefixes, names) = (quoted(head), quoted(units));
    let module = include_str!("../../library/astrobaryon.units.byn");
    let lacking: Vec<&str> = module
        .lines()
        .filter_map(|line| Some(line.split_once(": Final = ")?.0))
        .filter(|name| {
            let prefixed = |prefix: &&str| {
                name.strip_prefix(prefix)
                    .is_some_and(|rest| names.contains(rest))
            };
            !names.contains(name) && !prefixes.iter().any(prefixed)
        })
        .collect();
    assert_eq!(lacking, [""; 0], "run page.py");
}
