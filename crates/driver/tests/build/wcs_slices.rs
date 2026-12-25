//! The systems of parts of images and cubes, `w[10:50, 20:80]` (roadmap 4.2.18.69), against what
//! `AstroPy` 8.0.3 prints for the headers of `tests/fixtures/wcs/`, the reference page's example
//! and what is said of a slice that cannot be taken.

use super::examples::prints;
use super::wcs::fixture_output;
use std::io;

/// Thirteen images, with a matrix, a rotation, SIP polynomials or lookup tables, and a cube are cut
/// as `AstroPy` cuts them: with steps, from the end, past the end, in either order of the axes and
/// twice over.
#[test]
fn slices_match_astropy() -> io::Result<()> {
    let ran = fixture_output(
        "astrobaryon-wcs-slices",
        include_str!("../fixtures/wcs/slices.byn"),
        &[
            "cd.fits",
            "pc.fits",
            "crota.fits",
            "sip.fits",
            "tables.fits",
        ],
    )?;
    let expected = include_str!("../fixtures/wcs/slices.txt");
    for (line, (ours, theirs)) in ran.lines().zip(expected.lines()).enumerate() {
        assert_eq!(ours, theirs, "line {}", line + 1);
    }
    assert_eq!(ran.lines().count(), expected.lines().count());
    Ok(())
}

/// The reference page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_slicing_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page
        .split("## Part of an image\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-wcs-slices-page", program, shown)
}

/// Slices that `AstroPy` refuses, and a part without rows.
const REFUSED: &str = "\
from astrobaryon.wcs import WCS


def main() -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    said(w, slice(-5, None), slice(0, 5))
    w.pixel_shape = (20, 10)
    said(w, slice(-5, None), slice(None, None, 0))
    said(w, slice(0, 5), slice(None, None, -1))
    try:
        print(w[1:2, 1:2, 1:2].naxis)
    except ValueError as e:
        print(e)
    print(w[5:5, 2:].pixel_shape, w[-5:, 2:].pixel_shape)


def said(w: WCS, rows: slice, columns: slice):
    try:
        print(w[rows, columns].naxis)
    except ValueError as e:
        print(e)
";

/// A slice the system cannot be cut by says why, in `AstroPy`'s words.
#[test]
fn slices_that_cannot_be_taken_say_why() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-slices-refused",
        REFUSED,
        "Cannot use a negative slice start for dimension 0 since its size is not known\n\
         slice step cannot be zero\n\
         Reversing an axis is not implemented.\n\
         The dimensionality of the basic index can not be greater than the dimensionality (2) of \
         the data.\n\
         (18, 0) (18, 5)\n",
    )
}
