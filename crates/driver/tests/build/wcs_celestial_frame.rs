//! `wcs_to_celestial_frame` of `astrobaryon.wcs.utils` and a `transform_to` that takes what it found
//! (roadmap 3.32.7), against what `AstroPy` 8.0.3 prints, and the reference page's example.

use super::examples::prints;
use std::io;

/// Eleven headers give the frames `AstroPy` gives, one position and two go into each, and three
/// headers without a frame on the sky raise `AstroPy`'s error.
#[test]
fn the_frame_of_a_header_is_astropy_s() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-celestial-frames",
        include_str!("../fixtures/wcs/celestial_frames.byn"),
        include_str!("../fixtures/wcs/celestial_frames.txt"),
    )
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_the_frame_of_an_image_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page.split("\n### The frame of an image\n").nth(1);
    let section = section.unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "astrobaryon-wcs-celestial-frame-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}
