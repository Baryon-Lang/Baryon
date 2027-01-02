//! `std`, `var` and `stats.median` of whole numbers, as a camera writes its pixels (roadmap
//! 3.16.5), against `NumPy` 2.5.5, which wrote the expected output with
//! `tests/fixtures/camera_numbers/numpy_lines.py`, the same program.

use super::examples::prints;
use std::io;

/// Every kind of whole number, `bool`s, an empty array, a `Fixed` one and values past 2⁵³ have the
/// spread and the median `NumPy` prints, whole and along an axis.
#[test]
fn spreads_and_medians_of_whole_numbers_match_numpy() -> io::Result<()> {
    prints(
        "camera-numbers",
        include_str!("../fixtures/camera_numbers/main.byn"),
        include_str!("../fixtures/camera_numbers/expected.txt"),
    )
}
