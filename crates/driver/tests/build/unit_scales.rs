//! `AstroPy`'s unit equivalencies set by a scale or a constant (roadmap 4.2.18.4):
//! `u.beam_angular_area`, `u.pixel_scale`, `u.plate_scale`, `u.zero_point_flux`,
//! `u.thermodynamic_temperature`, `u.magnetic_flux_field`, `u.doppler_redshift`, `u.logarithmic`
//! and `u.molar_mass_amu`.
//!
//! The program and the output it must print are written by
//! `tests/fixtures/unit_scales/generate.py` from `AstroPy` 8.0.3, and every digit is compared.

use super::examples::prints;
use std::io;

/// Values and arrays converted each way through each equivalency, in the units of its pairs and in
/// others, print what `AstroPy` prints, and units no pair joins raise its message.
#[test]
fn scales_and_constants_convert_as_astropy() -> io::Result<()> {
    prints(
        "unit-scales",
        include_str!("../fixtures/unit_scales/main.byn"),
        include_str!("../fixtures/unit_scales/expected.txt"),
    )
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_scales_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-units.md");
    let section = page
        .split("### Scales of a telescope")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("unit-scales-page", program, shown)
}
