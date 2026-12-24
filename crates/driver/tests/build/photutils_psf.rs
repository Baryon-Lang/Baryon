//! Photutils-Baryon's models of a star's image and PSF photometry, `photutils.psf` (roadmap
//! 4.7.11), against the results Photutils 3.1.1 recorded in `tests/fixtures/psf_models/`,
//! `tests/fixtures/psf_images/` and `tests/fixtures/psf_photometry/`, and their errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Builds `program` as the package `name`, runs it beside a copy of every file of the fixture
/// folder `fixtures`, and compares what it prints with `expected`.
pub(super) fn prints_beside(
    name: &str,
    program: &str,
    fixtures: &str,
    expected: &str,
) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixtures);
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let data = path
            .extension()
            .is_some_and(|extension| extension == "txt" || extension == "fits");
        if let (true, Some(file)) = (data, path.file_name()) {
            fs::copy(&path, directory.join(file))?;
        }
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}

/// The nine functional models give Photutils' values, derivatives and bounding boxes in 36
/// recorded cases, to 1e-13 of the largest of each row, and a point, an array and a grid agree.
#[test]
fn functional_psf_models_match_photutils() -> io::Result<()> {
    prints_beside(
        "photutils-psf-models",
        include_str!("../fixtures/psf_models/models.byn"),
        "psf_models",
        "36 True\n",
    )
}

/// `ImagePSF`, `GriddedPSFModel` and the readers of Hubble's and Webb's files give Photutils'
/// places, values, derivatives and bounding boxes in 42 recorded cases, to 1e-13 of the largest of
/// each row: images with every kind of oversampling, origin and fill value, grids given in any
/// order with stars on, between and outside their places, and every detector of the files.
#[test]
fn image_psf_models_match_photutils() -> io::Result<()> {
    prints_beside(
        "photutils-psf-images",
        include_str!("../fixtures/psf_images/images.byn"),
        "psf_images",
        "42\n",
    )
}

/// Images that are not finite or too small, a bad origin or oversampling, places that make no
/// grid, a missing or unknown detector and a file of another kind raise Photutils' messages.
#[test]
fn bad_psf_images_raise_their_errors() -> io::Result<()> {
    prints_beside(
        "photutils-psf-errors",
        include_str!("../fixtures/psf_images/errors.byn"),
        "psf_images",
        "All elements of input data must be finite\n\
         The length of the x- and y-axes must both be at least 4\n\
         All elements of origin must be finite\n\
         oversampling must be > 0\n\
         The length of the PSF x- and y-axes must both be at least 4\n\
         The number of ePSFs must not be 2 or 3\n\
         The length of grid_xypos must match the number of input ePSFs\n\
         oversampling must be > 0\n\
         grid_xypos must not contain duplicate positions\n\
         grid_xypos must form a rectangular grid, i.e., there must be at least two unique x \
         and y positions and every combination of them must be present\n\
         detector_id must be specified for ACS/WFC and WFC3/UVIS ePSFs\n\
         detector_id must be 1 or 2\n\
         detector_id must be specified for WFPC2 ePSFs\n\
         detector_id must be between 1 and 4, inclusive\n\
         detector_id must be specified for NRCSW ePSFs\n\
         detector_id must be between 1 and 8, inclusive\n\
         Invalid STDPSF FITS file\n\
         Invalid WebbPSF FITS file. Missing \"DET_YX{}\" header keys\n",
    )
}

/// The plots of star groups, of a grid of images, of a file of `NIRCam`'s eight detectors and of an
/// ePSF's passes hold the titles, tick labels, names and colors Photutils' hold; the drawing of
/// images and lines itself is tested with `byplot`.
#[test]
fn psf_plots_say_what_photutils_says() -> io::Result<()> {
    prints_beside(
        "photutils-psf-plots",
        include_str!("../fixtures/psf_plots/plots.byn"),
        "psf_images",
        include_str!("../fixtures/psf_plots/plots.txt"),
    )
}

/// `PSFPhotometry`, `IterativePSFPhotometry`, `fit_2dgaussian` and `fit_fwhm` give every column of
/// Photutils' tables, its flags, and its model and residual images in 49 recorded cases, to 1e-9:
/// stars alone and in groups, with masks, errors, bounds, a sky and a free width, off the edge and
/// from a finder; with either fitter, with a finder and a model without derivatives of the
/// program's own, and turned into the start of another run. A star that no pixel measures has NaN
/// errors and the flag of no covariance, where Photutils gives numbers of no meaning; its
/// neighbours and stars far below the noise keep theirs.
#[test]
fn psf_photometry_matches_photutils() -> io::Result<()> {
    prints_beside(
        "photutils-psf-photometry",
        include_str!("../fixtures/psf_photometry/photometry.byn"),
        "psf_photometry",
        "49 of 49\n",
    )
}

/// The errors of a fit are the same share of the flux in every unit, from 1e-30 to 1e30, and the
/// places' errors the same. With a unit factor such as 1e-17 the star was said to have no known
/// error; Photutils gives errors of 0 there.
#[test]
fn psf_errors_do_not_depend_on_the_image_s_unit() -> io::Result<()> {
    let program = "\
from astrobaryon.modeling.fitting import NonFiniteValueError
from photutils.psf import CircularGaussianPRF, PSFInitParams, PSFPhotometry


def main() -> Raises[None, RuntimeError | ValueError | NonFiniteValueError]:
    star = CircularGaussianPRF(flux=20.0, x_0=9.3, y_0=8.8, fwhm=2.7)
    image: Array[f64, 2] = Array.zeros((18, 19))
    for i in range(18):
        for j in range(19):
            image[i, j] = star(f64(j), f64(i))
    for unit in [1.0, 1.0e-30, 1.0e-17, 1.0e17, 1.0e30]:
        start = PSFInitParams(Array([9.3]), Array([8.8]), flux=Array([20.0]) * unit)
        photometry = PSFPhotometry(CircularGaussianPRF(fwhm=2.7), (5, 5), aperture_radius=4.0)
        found = photometry(image * unit, error=image * 0.0 + 0.02 * unit, init_params=start)
        if found is not None:
            errors = f\"{found.x_err[0]:.6f} {found.y_err[0]:.6f} {found.flux_err[0] / unit:.6f}\"
            print(errors, found.flags[0])
";
    let line = "0.007133 0.007113 0.084060 0\n";
    prints("photutils-psf-errors-unit", program, &line.repeat(5))
}

/// Arguments PSF photometry cannot use raise Photutils' messages, and `SourceGroups` and
/// `decode_psf_flags` give Photutils' groups and names.
#[test]
fn bad_psf_photometry_raises_its_errors() -> io::Result<()> {
    prints(
        "photutils-psf-photometry-errors",
        include_str!("../fixtures/psf_photometry/errors.byn"),
        include_str!("../fixtures/psf_photometry/errors.txt"),
    )
}

/// The first Baryon program of `page` and the output it shows.
pub(super) fn example_of(page: &str) -> (&str, &str) {
    let block = |fence: &str| {
        let text = page.split(fence).nth(1).unwrap_or_default();
        &text[..text.find("```").unwrap_or_default()]
    };
    (block("```python\n"), block("```text\n"))
}

/// The reference pages' examples run and print the output the pages show.
#[test]
fn the_reference_s_psf_examples_run() -> io::Result<()> {
    let (program, shown) = example_of(include_str!("../../../../docs/reference/photutils-psf.md"));
    prints("photutils-psf-page", program, shown)?;
    let (program, shown) = example_of(include_str!(
        "../../../../docs/reference/photutils-psf-photometry.md"
    ));
    prints("photutils-psf-photometry-page", program, shown)?;
    let page = include_str!("../../../../docs/reference/photutils-psf-photometry.md");
    let own = page
        .split("## A fitter or a finder of your own choice")
        .nth(1);
    let (program, shown) = example_of(own.unwrap_or_default());
    prints("photutils-psf-photometry-own-page", program, shown)
}
