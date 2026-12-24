//! `AstroPy`'s `SkyOffsetFrame` and the `SkyCoord` methods that use it, `skyoffset_frame`,
//! `spherical_offsets_to`, `spherical_offsets_by` and `directional_offset_by` (roadmap 4.2.18.3),
//! of `docs/reference/sky-offsets.md`, reached through `astrobaryon.coordinates` as a user's
//! program reaches them.
//!
//! The program and the output it must print are written by
//! `tests/fixtures/sky_offsets/generate.py` from `AstroPy` 8.0.3, and every digit is compared.

use super::examples::prints;
use std::io;

/// Positions into and out of the offset frames of origins in eight frames, one and many, with and
/// without distances, print what `AstroPy` prints.
#[test]
fn offsets_from_a_position_match_astropy() -> io::Result<()> {
    prints(
        "sky-offsets",
        include_str!("../fixtures/sky_offsets/main.byn"),
        include_str!("../fixtures/sky_offsets/expected.txt"),
    )
}

/// The errors, and offsets from origins whose frames have an equinox, a time or a place, which
/// `AstroPy` forgets.
#[test]
fn refused_offsets_say_why_and_origins_keep_their_frames() -> io::Result<()> {
    prints(
        "sky-offsets-refused",
        include_str!("../fixtures/sky_offsets/refused.byn"),
        include_str!("../fixtures/sky_offsets/refused.expected"),
    )
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_offsets_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-offsets.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("sky-offsets-page", program, shown)
}
