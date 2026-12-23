//! Photutils-Baryon's simulated images, `make_model_image` and the tables of parameters of
//! `photutils.datasets`, and `make_psf_model_image` of `photutils.psf` (roadmap 4.7.2 and
//! 4.7.15), against the images Photutils 3.1.1 recorded in `tests/fixtures/model_images/`.

use super::examples::prints;
use super::photutils_psf::{example_of, prints_beside};
use std::io;

/// Images of five models agree with Photutils' to 1e-14, with every way of making a pixel, a
/// box for all sources, one for each and the models' own (roadmap 4.7.28),
/// sources off the edges and missing values, a local level and columns under other names. The
/// random tables keep their limits, separations and borders, and repeat with their seed.
#[test]
fn simulated_images_match_photutils() -> io::Result<()> {
    prints_beside(
        "photutils-model-images",
        include_str!("../fixtures/model_images/images.byn"),
        "model_images",
        "12 of 12\n\
         x_0 40, y_0 40, flux 40, fwhm 40\n\
         True True True True True\n\
         True True True\n\
         True False\n\
         True 0\n\
         1000 True\n\
         40 True True\n\
         x_0, y_0, flux True\n",
    )
}

/// Shapes, names, methods and tables that cannot be used raise Photutils' messages.
#[test]
fn bad_simulated_images_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-model-image-errors",
        include_str!("../fixtures/model_images/errors.byn"),
        include_str!("../fixtures/model_images/errors.txt"),
    )
}

/// The datasets page's example of simulated galaxies runs and prints what the page shows, which
/// is what Photutils prints.
#[test]
fn the_datasets_page_s_simulated_image_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-datasets.md");
    let section = page.split("## Simulated images\n").nth(1);
    let (program, shown) = example_of(section.unwrap_or_default());
    prints("photutils-model-image-page", program, shown)
}
