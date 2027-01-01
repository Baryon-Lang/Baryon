//! Photutils-Baryon's models of a star's image and PSF photometry, `photutils.psf` (roadmap
//! 4.7.11), against the results Photutils recorded in `tests/fixtures/psf_models/`,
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

/// The image-based models give a point the same value and derivatives, to the last bit, alone, in a
/// cutout, in a row longer than the 256 points whose bases are kept, among points in no order, and
/// beside NaN places.
#[test]
fn image_psf_models_give_a_point_the_same_value_in_any_company() -> io::Result<()> {
    prints_beside(
        "photutils-psf-together",
        include_str!("../fixtures/psf_images/together.byn"),
        "psf_images",
        "True True\nTrue True\nTrue True\nTrue True\nTrue\n",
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

/// Forty-nine stars that overlap, fitted together, have the places, fluxes and errors that
/// Levenberg and Marquardt's method finds for them, which takes another way to its steps; so have
/// they with near bounds on how far they move. Their 147 parameters are more than the 128 past which a
/// step of the fit goes by matrix products (roadmap 4.7.91).
#[test]
fn a_large_group_of_stars_is_fitted_as_by_another_method() -> io::Result<()> {
    let program = "\
from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError, TRFLSQFitter
from photutils.datasets import make_model_image
from photutils.psf import CircularGaussianPRF, PSFInitParams, PSFPhotometry, SourceGrouper


def main() -> Raises[None, ValueError | NonFiniteValueError | RuntimeError]:
    x = Array.zeros(49)
    y = Array.zeros(49)
    flux = Array.zeros(49)
    for k in range(49):
        x[k] = 12.0 + f64(k % 7) * 7.0 + f64(k * 37 % 11) * 0.13
        y[k] = 12.0 + f64(k // 7) * 7.0 + f64(k * 53 % 13) * 0.11
        flux[k] = 300.0 + f64(k * 71 % 97) * 9.0
    model = CircularGaussianPRF(fwhm=3.0)
    places = {\"x_0\": x.copy(), \"y_0\": y.copy(), \"flux\": flux.copy()}
    image = make_model_image((69, 69), model, places, model_shape=(15, 15))
    for i in range(69):
        for j in range(69):
            image[i, j] += f64((i * 7919 + j * 104729) % 1009) * 0.002
    start = PSFInitParams(x + 0.2, y - 0.1, flux=flux * 1.1)
    group = SourceGrouper(12.0)
    other = PSFPhotometry(
        model, (5, 5), grouper=group, aperture_radius=4.0, fitter=LevMarLSQFitter(),
        group_warning_threshold=50,
    )(image, init_params=start)
    for reach in [100.0, 1.0]:
        found = PSFPhotometry(
            model, (5, 5), grouper=group, aperture_radius=4.0, fitter=TRFLSQFitter(),
            group_warning_threshold=50, xy_bounds=(reach, reach),
        )(image, init_params=start)
        if found is None or other is None:
            return
        print(
            found.group_size.min(),
            abs(found.x_fit - other.x_fit).max() < 1e-5,
            abs(found.y_fit - other.y_fit).max() < 1e-5,
            abs(found.flux_fit / other.flux_fit - 1.0).max() < 1e-7,
            abs(found.x_err / other.x_err - 1.0).max() < 1e-6,
            abs(found.flux_err / other.flux_err - 1.0).max() < 1e-6,
        )
";
    prints(
        "photutils-psf-large-group",
        program,
        &"49 True True True True True\n".repeat(2),
    )
}

/// A fit finds the same place and the same share of the flux in every unit, from 1e-30 to 1e30,
/// from starts 0.1 and 0.3 pixels off, with and without the pixels' errors, and gives the same errors. Near
/// 1e-17 Photutils gives back the start without errors, and errors of 0 with them.
#[test]
fn psf_fits_do_not_depend_on_the_image_s_unit() -> io::Result<()> {
    let program = "\
from astrobaryon.modeling.fitting import NonFiniteValueError
from photutils.psf import CircularGaussianPRF, PSFInitParams, PSFPhotometry


def main() -> Raises[None, RuntimeError | ValueError | NonFiniteValueError]:
    star = CircularGaussianPRF(flux=20.0, x_0=9.3, y_0=8.8, fwhm=2.7)
    image: Array[f64, 2] = Array.zeros((18, 19))
    for i in range(18):
        for j in range(19):
            image[i, j] = star(f64(j), f64(i))
    image[9, 10] += 0.05
    for unit in [1.0, 1.0e-30, 3.3e-28, 1.0e-24, 1.0e-17, 1.0e-9, 1.0e17, 1.0e22, 1.0e30]:
        for (given, x) in [(True, 9.0), (False, 9.0), (False, 9.2)]:
            start = PSFInitParams(Array([x]), Array([9.0]), flux=Array([23.0]) * unit)
            photometry = PSFPhotometry(CircularGaussianPRF(fwhm=2.7), (5, 5), aperture_radius=4.0)
            errors: Array[f64, 2] | None = None
            if given:
                errors = image * 0.0 + 0.02 * unit
            found = photometry(image * unit, error=errors, init_params=start)
            if found is not None:
                place = f\"{found.x_fit[0]:.6f} {found.y_fit[0]:.6f} {found.flux_fit[0] / unit:.6f}\"
                sure = f\"{found.x_err[0]:.6f} {found.y_err[0]:.6f} {found.flux_err[0] / unit:.6f}\"
                print(place, sure, found.flags[0])
";
    let lines = "\
9.306009 8.801657 20.083734 0.007104 0.007083 0.084062 0
9.306009 8.801657 20.083734 0.003214 0.003204 0.038024 0
9.306009 8.801657 20.083734 0.003214 0.003204 0.038024 0
";
    prints("photutils-psf-unit", program, &lines.repeat(9))
}

/// `GriddedPSFModel.make_cutout_model` moves the grid, the star and its bounds together, so that
/// the cutout's model has the bits of the whole image's, for an origin as a pair or as a
/// `CutoutImage` has it, and says what is wrong with an origin in Photutils 3.2.0's words.
#[test]
fn a_cutout_s_model_is_the_whole_image_s() -> io::Result<()> {
    let program = "\
from math import nan

from photutils.psf import CircularGaussianPRF, GriddedPSFModel


def main() -> Raises[None, ValueError]:
    places = Array([[0.0, 0.0], [100.0, 0.0], [0.0, 100.0], [100.0, 100.0]])
    images: Array[f64, 3] = Array.zeros((4, 9, 9))
    for k in range(4):
        shape = CircularGaussianPRF(flux=1.0, x_0=4.0, y_0=4.0, fwhm=3.0 + f64(k))
        for i in range(9):
            for j in range(9):
                images[k, i, j] = shape(f64(j), f64(i))
    grid = GriddedPSFModel(images, places, oversampling=1, flux=9.0, x_0=70.25, y_0=40.5)
    grid.x_0.min = 60.0
    grid.y_0.max = 45.0
    grid.y_0.fixed = True
    small = grid.make_cutout_model((60.0, 30.0))
    print(small.grid_xypos)
    print(small.x_0.value, small.x_0.bounds, small.y_0.value, small.y_0.bounds, small.y_0.fixed)
    print(grid.x_0.value, grid.grid_xypos[3, 0])
    again = grid.make_cutout_model(Array([60, 30]))
    same = True
    for i in range(36, 46):
        for j in range(65, 76):
            whole = grid(f64(j), f64(i))
            same = same and small(f64(j - 60), f64(i - 30)) == whole
            same = same and again(f64(j - 60), f64(i - 30)) == whole
    print(same)
    try:
        grid.make_cutout_model((nan, 1.0))
    except ValueError as error:
        print(error.message)
";
    prints(
        "photutils-psf-cutout",
        program,
        "[[-60. -30.]\n [ 40. -30.]\n [-60.  70.]\n [ 40.  70.]]\n\
         10.25 (0.0, None) 10.5 (None, 15.0) True\n\
         70.25 100.0\n\
         True\n\
         xyorigin must contain only finite values, got (nan, 1.0)\n",
    )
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
    let page = include_str!("../../../../docs/reference/photutils-psf.md");
    let cutout = page.split("### A grid of models and a cutout\n").nth(1);
    let (program, shown) = example_of(cutout.unwrap_or_default());
    prints("photutils-psf-cutout-page", program, shown)?;
    let (program, shown) = example_of(include_str!(
        "../../../../docs/reference/photutils-psf-photometry.md"
    ));
    prints("photutils-psf-photometry-page", program, shown)?;
    let page = include_str!("../../../../docs/reference/photutils-psf-photometry.md");
    let own = page
        .split("## A fitter or a finder of your own choice")
        .nth(1);
    let (program, shown) = example_of(own.unwrap_or_default());
    prints("photutils-psf-photometry-own-page", program, shown)?;
    let sky = page.split("## Stars on the sky\n").nth(1);
    let (program, shown) = example_of(sky.unwrap_or_default());
    prints("photutils-psf-photometry-sky-page", program, shown)
}

/// A star with turned axes has, on a grid and at points in any order, the bits it has at each point
/// alone, although pixels that touch share their corners; and so have its derivatives (roadmap
/// 4.7.104).
#[test]
fn a_turned_star_has_the_bits_of_each_pixel_alone() -> io::Result<()> {
    let program = r"
from photutils.psf import GaussianPRF


def main():
    rows = 203
    columns = 211
    x = Array.zeros((rows, columns))
    y = Array.zeros((rows, columns))
    for i in range(rows):
        for j in range(columns):
            x[i, j] = f64(j)
            y[i, j] = f64(i)
    for x_0, theta in [(100.0, 30.0), (97.3718, -71.0), (0.1, 45.0), (40.2, 90.0)]:
        star = GaussianPRF(flux=70.0, x_0=x_0, y_0=x_0 / 3.0, x_fwhm=9.0, y_fwhm=4.0, theta=theta)
        grid = star(x, y)
        small = star(x[:20, :30].copy(), y[:20, :30].copy())
        apart = 0
        for i in range(rows):
            for j in range(columns):
                alone = star(x[i, j], y[i, j])
                apart += int(alone != grid[i, j])
                if i < 20 and j < 30:
                    apart += int(alone != small[i, j])
        # Rows with gaps, as masked pixels leave them, then the same backwards.
        some_x: list[f64] = []
        some_y: list[f64] = []
        for k in range(900):
            if k * 7919 % 11 > 2:
                some_x.append(f64(k % 30) + 0.25)
                some_y.append(f64(k // 30))
        for k in range(len(some_x)):
            some_x.append(some_x[len(some_x) - 1 - 2 * k])
            some_y.append(some_y[len(some_y) - 1 - 2 * k])
        across = Array(some_x)
        up = Array(some_y)
        values = star(across, up)
        slopes = star.fit_deriv(across, up, 70.0, x_0, x_0 / 3.0, 9.0, 4.0, theta)
        for k in range(len(across)):
            one = star.fit_deriv(
                across[k : k + 1], up[k : k + 1], 70.0, x_0, x_0 / 3.0, 9.0, 4.0, theta,
            )
            apart += int(star(across[k], up[k]) != values[k])
            for row in range(6):
                apart += int(one[row, 0] != slopes[row, k])
        print(len(across), apart)
";
    let directory = package("photutils-psf-turned", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "1312 0\n1312 0\n1312 0\n1312 0\n",
        "{run:?}"
    );
    Ok(())
}
