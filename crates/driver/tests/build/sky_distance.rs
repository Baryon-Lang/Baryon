//! `AstroPy`'s `Distance` and `concatenate` (roadmap 4.2.18.11 and 4.2.18.12).
//!
//! `tests/fixtures/sky_distance/astropy_lines.py` is the same program for `AstroPy` 8.0.3, which
//! wrote the expected output, and every digit is compared.

use super::examples::prints;
use std::io;

/// Distances made from each thing that gives one, read in each unit, positions made at them and
/// positions joined, print what `AstroPy` prints.
#[test]
fn distances_and_joined_positions_match_astropy() -> io::Result<()> {
    prints(
        "sky-distance",
        include_str!("../fixtures/sky_distance/main.byn"),
        include_str!("../fixtures/sky_distance/expected.txt"),
    )
}

/// A unit that is no length, a negative distance or parallax, and positions of different frames or
/// kinds in one list are refused with a message.
#[test]
fn impossible_distances_and_joins_say_why() -> io::Result<()> {
    prints(
        "sky-distance-refused",
        include_str!("../fixtures/sky_distance/refused.byn"),
        include_str!("../fixtures/sky_distance/refused.expected"),
    )
}
