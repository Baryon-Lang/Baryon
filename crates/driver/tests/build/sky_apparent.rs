//! `AstroPy`'s `TETE` and `TEME` frames, and `SkyCoord` made in a frame of a time from its angles
//! or its x, y and z (roadmap 4.2.18.8 and 4.2.18.9), of `docs/reference/sky-of-date.md`.
//!
//! The program and the output it must print are written by
//! `tests/fixtures/sky_apparent/generate.py` from `AstroPy` 8.0.3, and every digit is compared,
//! but where `AstroPy`'s path takes other steps, which the program itself compares.

use super::examples::prints;
use std::io;

/// Positions into and out of the two frames from every other dated frame, and made in each frame of
/// a time, one, many and many at a time each, print what `AstroPy` prints.
#[test]
fn apparent_places_and_satellites_match_astropy() -> io::Result<()> {
    prints(
        "sky-apparent",
        include_str!("../fixtures/sky_apparent/main.byn"),
        include_str!("../fixtures/sky_apparent/expected.txt"),
    )
}

/// Angles, lengths and counts that make no position are refused with a message, and so is an
/// interpolated way out of `TETE`, which is not built.
#[test]
fn refused_positions_of_date_say_why() -> io::Result<()> {
    prints(
        "sky-apparent-refused",
        include_str!("../fixtures/sky_apparent/refused.byn"),
        include_str!("../fixtures/sky_apparent/refused.expected"),
    )
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_satellite_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-of-date.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("sky-apparent-page", program, shown)
}
