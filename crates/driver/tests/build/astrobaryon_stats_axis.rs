//! `sigma_clip` of stacks of images and `sigma_clipped_stats` along an axis (roadmap 4.2.19.10),
//! against `AstroPy` 8.0.3 bit for bit on 50 random cases recorded in
//! `tests/fixtures/astrobaryon_stats_axis/` by its `record.py`. The programs run under Valgrind on
//! Linux.

use super::time_columns::run;
use std::io;

/// Images and stacks of every small shape, clipped along each axis and as a whole, with masks,
/// a `mask_value`, NaNs and infinities, give `AstroPy`'s values to the last bit.
#[test]
fn clipping_along_an_axis_matches_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_stats_axis/clipped.byn");
    let files = ["astrobaryon_stats_axis/cases.txt"];
    let (shown, _) = run("stats-axis", program, &files, &[])?;
    assert_eq!(
        shown,
        include_str!("../fixtures/astrobaryon_stats_axis/clipped.txt")
    );
    Ok(())
}

/// An axis the array lacks and a mask of another shape raise `NumPy`'s messages; a value that is
/// not finite warns unless the mask leaves it out.
const ERRORS: &str = r#"
import warnings
from math import isnan, nan

from astrobaryon.stats import sigma_clip, sigma_clipped_stats


def main() -> Raises[None, ValueError]:
    stack = Array.ones((2, 3, 4))
    try:
        print(sigma_clip(stack, axis=3))
    except ValueError as error:
        print(error.message)
    mask: Array[bool, 3] = Array.zeros((2, 3, 3), dtype=bool)
    try:
        mean, _, _ = sigma_clipped_stats(stack, mask, axis=0)
        print(mean)
    except ValueError as error:
        print(error.message)
    stack[0, 0, 0] = nan
    marked = isnan(stack)
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        sigma_clipped_stats(stack, axis=0)
        sigma_clipped_stats(stack, marked, axis=0)
        sigma_clip(stack)
        sigma_clip(stack, axis=-1)
    for warning in caught:
        print(warning.message)
"#;

/// The errors and warnings of `ERRORS`.
#[test]
fn a_wrong_axis_or_mask_raises() -> io::Result<()> {
    let (shown, _) = run("stats-axis-errors", ERRORS, &[], &[])?;
    let invalid = "Input data contains invalid values (NaNs or infs), which were automatically \
                   clipped.\n";
    assert_eq!(
        shown,
        format!(
            "axis 3 is out of bounds for array of dimension 3\n\
             Mask and data not compatible: data size is 24, mask size is 18.\n{}",
            invalid.repeat(3)
        )
    );
    Ok(())
}
