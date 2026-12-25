//! Array indices from world coordinate systems and back, what their axes are, and axes dropped and
//! swapped (roadmap 4.2.18.70), against what `AstroPy` 8.0.3 prints for the headers of
//! `tests/fixtures/wcs/`, the reference page's example and what is said of an axis there is not.

use super::examples::prints;
use super::wcs::fixture_output;
use std::io;

/// The kinds of 43 systems' axes, the images and the cube with their axes dropped, swapped or
/// sorted, and the elements that hold places near the edges of pixels are `AstroPy`'s.
#[test]
fn indices_and_axes_match_astropy() -> io::Result<()> {
    let ran = fixture_output(
        "astrobaryon-wcs-indices",
        include_str!("../fixtures/wcs/indices.byn"),
        &["cd.fits", "pc.fits", "crota.fits", "sip.fits"],
    )?;
    let expected = include_str!("../fixtures/wcs/indices.txt");
    for (line, (ours, theirs)) in ran.lines().zip(expected.lines()).enumerate() {
        assert_eq!(ours, theirs, "line {}", line + 1);
    }
    assert_eq!(ran.lines().count(), expected.lines().count());
    Ok(())
}

/// The reference page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_index_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page
        .split("## Array indices and the order of the axes\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-wcs-indices-page", program, shown)
}

/// Axes that cannot be dropped, swapped or put first, and a place no pixel shows.
const REFUSED: &str = "\
from astrobaryon.wcs import WCS


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    try:
        print(w.reorient_celestial_first().naxis)
    except ValueError as e:
        print(e)
    w.wcs.ctype = [\"RA---TAN\", \"DEC--TAN\"]
    for axis in [2, -3, 1]:
        try:
            print(w.dropaxis(axis).naxis)
        except ValueError as e:
            print(e)
    try:
        print(w.swapaxes(0, 5).naxis)
    except ValueError as e:
        print(e)
    try:
        print(WCS(naxis=1).dropaxis(0).naxis)
    except ValueError as e:
        print(e)
    print(w.world_to_array_index_values(180.0, 0.0))
    rows, columns = w.world_to_array_index_values(Array([0.0, 180.0]), Array([0.0, 0.0]))
    print(rows, columns)
";

/// An axis there is not says so, and a place no pixel shows has no index.
#[test]
fn axes_that_are_not_there_say_so() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-indices-refused",
        REFUSED,
        "no axis is of the sky, a spectrum, Stokes's parameters or time\n\
         axis 2 is out of range for a system of 2 axes\n\
         axis -3 is out of range for a system of 2 axes\n\
         Unmatched celestial axes.\n\
         axis 5 is out of range for a system of 2 axes\n\
         the only axis of a system cannot be dropped\n\
         (-9223372036854775808, -9223372036854775808)\n\
         [                  -1 -9223372036854775808] [                  -1 -9223372036854775808]\n",
    )
}
