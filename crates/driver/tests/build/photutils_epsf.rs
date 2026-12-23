//! Photutils-Baryon's effective PSFs built from stars, `extract_stars`, `EPSFBuilder` and
//! `make_epsf_from_psf` of `photutils.psf` (roadmap 4.7.12), against the results Photutils 3.1.1
//! recorded in `tests/fixtures/epsf/`, and their errors.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::photutils_psf::{example_of, prints_beside};
use std::io;

/// Ten builds give Photutils' models to 1e-8 of their peak, and the places and fluxes of every star
/// to 1e-7 pixels and 1e-4 counts: few stars and many, every setting automatic, given and off, a
/// starting model, stars given up, and stars linked between two images. Photutils was given
/// Baryon's choice of triangles for the gaps (`one_triangulation.py`), which is what makes them
/// comparable to that depth.
#[test]
fn effective_psfs_match_photutils() -> io::Result<()> {
    prints_beside(
        "photutils-epsf",
        include_str!("../fixtures/epsf/models.byn"),
        "epsf",
        "10 of 10\n",
    )
}

/// `make_epsf_from_psf` gives Photutils' averages, to 12 digits, for odd and even oversampling, by
/// axis, between the points and for several images at once.
#[test]
fn averaged_psfs_match_photutils() -> io::Result<()> {
    prints(
        "photutils-epsf-from-psf",
        include_str!("../fixtures/epsf/from_psf.byn"),
        include_str!("../fixtures/epsf/from_psf.txt"),
    )
}

/// Stars, settings and catalogs that cannot be used raise Photutils' messages.
#[test]
fn bad_effective_psfs_raise_their_errors() -> io::Result<()> {
    prints_and_warns(
        "photutils-epsf-errors",
        include_str!("../fixtures/epsf/errors.byn"),
        include_str!("../fixtures/epsf/errors.txt"),
        "AstropyUserWarning: Input data array contains invalid data that will be masked.\n\
         AstropyUserWarning: The FWHM of the ePSF could not be measured, so the 'auto' \
         smoothing_kernel and fit_shape fall back to the 'quartic' kernel and a fit \
         shape of 5.\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_effective_psf_example_runs() -> io::Result<()> {
    let (program, shown) = example_of(include_str!("../../../../docs/reference/photutils-epsf.md"));
    prints("photutils-epsf-page", program, shown)
}

/// A clipper that grows drops the stars beside a clipped one too, as Photutils' builder does:
/// the values, printed to ten digits, are those Photutils 3.1.1 gives for the same 25 stars
/// without and with `grow=1` (roadmap 4.7.27).
#[test]
fn a_clipper_that_grows_builds_photutils_model() -> io::Result<()> {
    let program = "\
from math import exp

from astrobaryon.modeling.fitting import NonFiniteValueError
from astrobaryon.stats import SigmaClip
from photutils.psf import EPSFBuilder, PSFInitParams, extract_stars


def main() -> Raises[None, ValueError | RuntimeError | NonFiniteValueError]:
    x: Array[f64, 1] = Array.zeros(25)
    y: Array[f64, 1] = Array.zeros(25)
    for k in range(25):
        x[k] = 10.0 + 20.0 * float(k % 5) + 0.1 * float((3 * k) % 7)
        y[k] = 10.0 + 20.0 * float(k // 5) + 0.1 * float((5 * k) % 9)
    image: Array[f64, 2] = Array.zeros((100, 100))
    for i in range(100):
        for j in range(100):
            image[i, j] = float((7 * i + 11 * j * j) % 13)
            for k in range(25):
                squared = (float(j) - x[k]) ** 2 + (float(i) - y[k]) ** 2
                image[i, j] += 1000.0 * exp(-squared / 6.0)
    stars = extract_stars(image, PSFInitParams(x, y), size=(11, 11))
    for grow in [0.0, 1.0]:
        clip = SigmaClip(sigma=2.0, maxiters=3, grow=grow)
        model = EPSFBuilder(oversampling=1, maxiters=2, sigma_clip=clip)(stars).epsf.data.copy()
        print(f\"{model[5, 5]:.10f} {model[7, 8]:.10f} {model[3, 4]:.10f}\")
";
    prints(
        "photutils-epsf-grown",
        program,
        "0.0505627835 0.0060999216 0.0224682338\n\
         0.0506273777 0.0061129088 0.0219889028\n",
    )
}
