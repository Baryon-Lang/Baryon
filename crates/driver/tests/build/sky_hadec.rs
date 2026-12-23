//! `AstroPy`'s `HADec` frame, and `SkyCoord` made from the angles of an instrument in `AltAz` and
//! `HADec` (roadmap 4.2.18.7), of `docs/reference/sky-pointing.md`.
//!
//! The program and the output it must print are written by
//! `tests/fixtures/sky_hadec/generate.py` from `AstroPy` 8.0.3, and every digit is compared.

use super::examples::prints;
use std::io;

/// Positions into and out of `HADec` from every other dated frame, and made in the two frames, one,
/// many and many at a time each, print what `AstroPy` prints.
#[test]
fn hour_angles_and_pointings_match_astropy() -> io::Result<()> {
    prints(
        "sky-hadec",
        include_str!("../fixtures/sky_hadec/main.byn"),
        include_str!("../fixtures/sky_hadec/expected.txt"),
    )
}

/// Angles and counts that make no position are refused with a message, and the air of an `AltAz`
/// carries through an `HADec` given none.
#[test]
fn refused_pointings_say_why() -> io::Result<()> {
    prints(
        "sky-hadec-refused",
        include_str!("../fixtures/sky_hadec/refused.byn"),
        include_str!("../fixtures/sky_hadec/refused.expected"),
    )
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_pointing_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-pointing.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("sky-hadec-page", program, shown)
}
