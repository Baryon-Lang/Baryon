//! The `constants` module (roadmap 3.36.6): every number against `scipy.constants` of `SciPy` 1.18.1,
//! and the program of its reference page. `tests/fixtures/constants/record.py` writes the module, the
//! page and both expected texts.

use super::examples::prints;

/// Each of the 155 names prints the number `Python` prints for it, so none differs in a bit.
#[test]
fn every_constant_is_scipys() {
    prints(
        "constants-table",
        include_str!("../fixtures/constants/table.byn"),
        include_str!("../fixtures/constants/table.expected"),
    )
    .unwrap();
}

/// The page's formulas print what `Python` prints: `Planck`'s law, `Stefan` and `Boltzmann`'s, the
/// energy of two protons and the molecules in a gram of water.
#[test]
fn the_reference_program_prints_pythons_numbers() {
    let page = include_str!("../../../../docs/reference/constants.md");
    let mut blocks = page.split("```");
    let program = blocks
        .nth(1)
        .and_then(|block| block.strip_prefix("python\n"));
    let expected = blocks.nth(1).and_then(|block| block.strip_prefix("text\n"));
    prints(
        "constants-reference",
        program.unwrap_or_default(),
        expected.unwrap_or("the page has no output"),
    )
    .unwrap();
}
