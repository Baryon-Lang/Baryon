//! Photutils-Baryon's photometry of images that carry their own mask, errors and world coordinate
//! system, and apertures whose angle has a unit (roadmap 4.7.31), against what Photutils 3.1.1
//! printed in `tests/fixtures/nddata_photometry/`.

use super::examples::prints;
use super::photutils_psf::example_of;
use std::io;

/// An `NDData` and a `CCDData`, with no uncertainty and with each of the three kinds, measured by
/// every form of `AperturePhotometry` and `ApertureStats` and by `PSFPhotometry`, and apertures and
/// Gaussian models turned by an angle with a unit, print what Photutils prints. A sky aperture on
/// an image without a world coordinate system raises Photutils' message.
#[test]
fn images_with_their_own_errors_match_photutils() -> io::Result<()> {
    prints(
        "photutils-nddata",
        include_str!("../fixtures/nddata_photometry/images.byn"),
        include_str!("../fixtures/nddata_photometry/images.txt"),
    )
}

/// The results of an `NDData` and a `CCDData` name the image's unit, and those of an array none,
/// also after a call that had one.
#[test]
fn results_name_the_image_s_unit() -> io::Result<()> {
    prints(
        "photutils-nddata-units",
        include_str!("../fixtures/nddata_photometry/units.byn"),
        include_str!("../fixtures/nddata_photometry/units.txt"),
    )
}

/// The example of an image that carries its own mask and errors prints what the page shows.
#[test]
fn the_reference_s_image_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-aperture.md");
    let section = page
        .split("### Images that carry their own mask and errors")
        .nth(1);
    let (program, shown) = example_of(section.unwrap_or_default());
    prints("photutils-nddata-page", program, shown)
}
