//! The lines most `AstroPy` programs begin with, as `AstroPy` writes them: `SkyCoord` from plain
//! numbers and text with `unit=`, `EarthLocation` from a longitude, a latitude and a height,
//! `Time.now()` and an angle's `hms` and `dms` (roadmap 4.2.18.10).
//!
//! `tests/fixtures/sky_first_lines/astropy_lines.py` is the same program for `AstroPy` 8.0.3,
//! which wrote the expected output, and every digit is compared.

use super::examples::prints;
use std::io;

/// Each line, in every form it takes, prints what `AstroPy` prints.
#[test]
fn the_first_lines_of_a_program_match_astropy() -> io::Result<()> {
    prints(
        "sky-first-lines",
        include_str!("../fixtures/sky_first_lines/main.byn"),
        include_str!("../fixtures/sky_first_lines/expected.txt"),
    )
}

/// A unit that is no angle's, text that holds no two angles, a latitude past a pole and arrays of
/// different lengths are refused with a message.
#[test]
fn numbers_and_texts_that_make_no_position_say_why() -> io::Result<()> {
    prints(
        "sky-first-lines-refused",
        include_str!("../fixtures/sky_first_lines/refused.byn"),
        include_str!("../fixtures/sky_first_lines/refused.expected"),
    )
}
