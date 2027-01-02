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

/// Whole numbers in a slice give the planes, spectra and cubes that `AstroPy` gives, for a cube, a
/// radio map of four axes and a cube whose first axis is the spectrum (roadmap 3.32.2).
#[test]
fn whole_numbers_take_out_an_axis() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-planes",
        include_str!("../fixtures/wcs/planes.byn"),
        include_str!("../fixtures/wcs/planes.txt"),
    )
}

/// The sizes of the parts whole numbers take, and what is said of a number that no part has.
#[test]
fn a_whole_number_that_takes_nothing_says_why() -> io::Result<()> {
    prints("astrobaryon-wcs-planes-refused", PLANES, PLANES_SAID)
}

/// Whole numbers at both ends of an axis and past them, and in places where no axis can go.
const PLANES: &str = "\
import fits

from astrobaryon.wcs import WCS


def main() -> Raises[None, KeyError | ValueError]:
    header = fits.Header()
    for k in range(3):
        header[f\"NAXIS{k + 1}\"] = [300, 200, 64][k]
        header[f\"CTYPE{k + 1}\"] = [\"RA---TAN\", \"DEC--TAN\", \"FREQ\"][k].copy()
        header[f\"CRPIX{k + 1}\"] = 10.0
        header[f\"CRVAL{k + 1}\"] = [150.0, 2.0, 1.4e9][k]
        header[f\"CDELT{k + 1}\"] = [-0.01, 0.01, 1.0e6][k]
    cube = WCS(header)
    print(cube[0].pixel_shape, cube[-1, 10:50].pixel_shape, cube[-64, 10:50, 20:80].pixel_shape)
    print(cube[1:, 0, 0].naxis, cube[-1, ::2, ::2].wcs.crpix)
    said(cube, 64)
    said(cube, -65)
    try:
        print(cube[0, 0].naxis)
    except ValueError as e:
        print(e)
    try:
        print(cube[0, 0, 0].naxis)
    except ValueError as e:
        print(e)
    try:
        print(cube[0, 0, :, :].naxis)
    except ValueError as e:
        print(e)
    try:
        print(WCS(naxis=3)[-2].naxis)
    except ValueError as e:
        print(e)
    header[\"PC3_1\"] = 0.1
    header[\"PC1_3\"] = 0.1
    said(WCS(header), 0)
    image = cube.celestial
    try:
        print(image[5, :].naxis)
    except ValueError as e:
        print(e)


def said(w: WCS, plane: int):
    try:
        print(w[plane].pixel_shape)
    except ValueError as e:
        print(e)
";

/// What `PLANES` prints.
const PLANES_SAID: &str = "\
(300, 200) (300, 40) (60, 40)
1 [5.25 5.25]
the index of axis 0 is past its end, 64
the index of axis 0 is past its end, 64
a row or column of the sky has two world coordinates for each pixel; keep both axes with `5:6`
a number for every axis leaves no axis: keep one with a slice, such as `5:6`, or map the pixel \
with `pixel_to_world_values`
4 slices are too many for 3 axes: give one for each at most
index 0 counts from the end of an axis whose size is not known: set `pixel_shape` first
the matrix joins axis 1 to axis 3, which would be left out: keep both
a row or column of the sky has two world coordinates for each pixel; keep both axes with `5:6`
";

/// Runs the first program under `heading` of the reference page, which prints what the page shows.
fn page_prints(name: &str, heading: &str) -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page.split(heading).nth(1).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints(name, program, shown)
}

/// The reference page's examples, read from the page itself, print what the page shows.
#[test]
fn the_reference_s_slicing_examples_run() -> io::Result<()> {
    page_prints("astrobaryon-wcs-slices-page", "## Part of an image\n")?;
    page_prints(
        "astrobaryon-wcs-planes-page",
        "### One plane or one spectrum\n",
    )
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

/// A slice the system cannot be cut by says why, and what to do.
#[test]
fn slices_that_cannot_be_taken_say_why() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-slices-refused",
        REFUSED,
        "slice 0 counts from the end of an axis whose size is not known: set `pixel_shape` first\n\
         the step of a slice of a system is 1 or more, not 0\n\
         the step of a slice of a system is 1 or more, not -1\n\
         3 slices are too many for 2 axes: give one for each at most\n\
         (18, 0) (18, 5)\n",
    )
}
