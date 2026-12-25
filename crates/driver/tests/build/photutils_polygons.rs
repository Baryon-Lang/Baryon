//! The ways to make a polygon aperture (roadmap 4.7.29): corners in the image or on the sky,
//! regular polygons and other apertures as polygons, with `area_overlap` and
//! `BoundingBox.from_float`, against what Photutils 3.1.1 recorded in `tests/fixtures/polygons/`.

use super::examples::prints;
use super::photutils_psf::{example_of, prints_beside};
use std::io;

/// Corners, positions, measures, overlaps and boxes of 144 cases, and the weights of six combs
/// with up to 100 teeth in one pixel, agree with Photutils' to 1e-14, and each of the seven shapes
/// overlaps an image that holds it by its whole area.
#[test]
fn polygons_match_photutils() -> io::Result<()> {
    prints_beside(
        "photutils-polygons",
        include_str!("../fixtures/polygons/polygons.byn"),
        "polygons",
        "150 of 150\n\
         True True True True True True True\n",
    )
}

/// Corners, counts, radii and edges that make no polygon or box raise Photutils' messages, and so
/// does a regular polygon's measure read of any other polygon.
#[test]
fn bad_polygons_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-polygon-errors",
        include_str!("../fixtures/polygons/errors.byn"),
        include_str!("../fixtures/polygons/errors.txt"),
    )
}

/// The polygon page's first example runs and prints what the page shows, which is what Photutils
/// prints.
#[test]
fn the_polygon_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-polygon-apertures.md");
    let (program, shown) = example_of(page);
    prints("photutils-polygon-page", program, shown)
}

/// The sky page's example of polygons runs and prints what the page says.
#[test]
fn the_sky_page_s_polygons_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-sky-apertures.md");
    let section = page.split("## Polygons on the sky\n").nth(1);
    let program = section
        .and_then(|section| section.split("```python\n").nth(1))
        .and_then(|program| program.split("```").next())
        .unwrap_or_default();
    prints(
        "photutils-sky-polygon-page",
        program,
        "1.500 arcsec 1.299 arcsec 30.0 deg\n150.1000 2.1500 3599.0 arcsec\n",
    )
}
