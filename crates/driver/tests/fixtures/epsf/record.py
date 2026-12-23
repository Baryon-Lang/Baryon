"""Records what Photutils' `EPSFBuilder` and `extract_stars` give, for the Baryon test to check.

Run with Python 3.13, NumPy 2, SciPy 1.18, AstroPy 8.0.3 and Photutils 3.1.1:
`python record.py > models.txt`. Each case is five lines: its name; the number of passes, whether
it converged, the stars given up, the box last fitted and the numbers of the stars left out; the
centre of mass less that of symmetry, the last shift and share and the kernel's middle weight; every
third pixel of every third row of the model; and each star's place and flux.

The images are made here and in `models.byn` by the same rule, so only results are recorded.
Missing pixels are filled by `one_triangulation.py`, which says why; `python record.py --plain`
records Photutils as it is.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import sys
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import SkyCoord
from astropy.nddata import CCDData, StdDevUncertainty
from astropy.table import Table
from astropy.wcs import WCS
from photutils.centroids import centroid_com, centroid_quadratic
from photutils.psf import CircularGaussianPRF, EPSFBuilder, ImagePSF, extract_stars
from photutils.psf import epsf_builder, epsf_stars

from one_triangulation import interpolate_missing


def places(count, seed):
    """The places of `count` stars, 25 pixels apart, each off a whole pixel by its own amount."""
    side = int(np.ceil(np.sqrt(count)))
    out = []
    for k in range(count):
        x = 20 + 25 * (k % side) + ((k * 379 + seed * 53) % 997) / 997 - 0.5
        y = 20 + 25 * (k // side) + ((k * 617 + seed * 71) % 991) / 991 - 0.5
        out.append((x, y))
    return np.array(out)


def field(at, side, noise, width=2.7):
    """An image of `side` pixels a side of stars `width` pixels wide at `at`, with values up to
    `noise` either way that look like noise."""
    rows, columns = np.mgrid[:side, :side]
    image = noise * (((rows * 7919 + columns * 104729 + rows * columns * 31) % 1009) / 1009 - 0.5)
    for k, (x, y) in enumerate(at):
        star = CircularGaussianPRF(flux=4000 + 40 * k, x_0=x, y_0=y, fwhm=width, bbox_factor=10)
        image = image + star(columns, rows)
    return image


def frame(turn):
    """A world coordinate system turned by about `turn` radians."""
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crpix = [70.5, 70.5]
    wcs.wcs.crval = [0.001, 12.2]
    wcs.wcs.cd = [[-1e-4, turn * 1e-4], [turn * 1e-4, 1e-4]]
    return wcs


def numbers(values):
    """The values as text that reads back to the same bits."""
    return " ".join(repr(float(value)) for value in np.ravel(values))


def show(name, stars, result, missing=()):
    """Prints one case."""
    box = "None" if result.fit_shape is None else "{}x{}".format(*result.fit_shape)
    print(name)
    print(result.iterations, bool(result.converged), result.n_excluded_stars, box, *missing)
    kernel = result.smoothing_kernel
    middle = 0.0 if kernel is None else kernel[kernel.shape[0] // 2, kernel.shape[1] // 2]
    asymmetry = result.center_asymmetry
    asymmetry = (0.0, 0.0) if asymmetry is None else asymmetry
    print(numbers([*asymmetry, result.final_center_accuracy, result.final_converged_fraction,
                   middle]))
    print(numbers(result.epsf.data[::3, ::3]))
    fitted = result.fitted_stars.all_stars
    print(numbers([(*star.center, star.flux) for star in fitted]))


def cut(image, at, size, **columns):
    """The stars at the whole pixels nearest `at`."""
    table = Table({"x": np.round(at[:, 0]), "y": np.round(at[:, 1]), **columns})
    return extract_stars(image, table, size=size)


def linked():
    """Two images of the same sky, turned from each other, with errors and a masked pixel; the
    last star is off the edge of both."""
    at = places(25, 3)
    at[24] = (1.0, 100.0)
    sky = frame(0.0).pixel_to_world(at[:, 0], at[:, 1])
    images = []
    for k in range(2):
        wcs = frame(0.02 * k)
        x, y = wcs.world_to_pixel(sky)
        mask = np.zeros((140, 140), bool)
        mask[45, 46] = True
        images.append(CCDData(field(np.column_stack([x, y]), 140, 2.0), unit="adu", mask=mask,
                              uncertainty=StdDevUncertainty(np.full((140, 140), 1.5 + k)), wcs=wcs))
    stars = extract_stars(images, Table({"skycoord": sky}), size=13)
    return stars


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    if "--plain" not in sys.argv:
        epsf_builder._interpolate_missing_data = interpolate_missing
        epsf_stars._interpolate_missing_data = interpolate_missing

    def build(name, stars, epsf=None, **options):
        """Builds and prints one case, and gives its result."""
        builder = EPSFBuilder(progress_bar=False, **options)
        result = builder.build_epsf(stars, epsf=epsf)
        show(name, stars, result)
        return result

    at = places(25, 1)
    stars = cut(field(at, 140, 2.0), at, 15)
    first = build("defaults", stars)
    few = places(8, 2)
    build("few stars", cut(field(few, 90, 2.0), few, 11))
    build("oversampling by axis", stars, oversampling=(2, 3), smoothing_kernel="quadratic")
    build("own settings", stars, oversampling=2, smoothing_kernel=np.full((3, 3), 1 / 9),
          alias_passband=0.6, fit_shape=(5, 7), sigma_clip=None, recentering_func=centroid_com,
          maxiters=4, wing_smoothing=False)
    build("nothing automatic", stars, oversampling=3, smoothing_kernel=None, alias_passband=None,
          fit_shape=None, recentering_func=centroid_quadratic, shape=(50, 47), maxiters=3)
    build("detector pixels", stars, oversampling=1, maxiters=5)
    build("from a model", stars, epsf=ImagePSF(first.epsf.data, oversampling=4), maxiters=3,
          refinement_iters=2)
    build("wide cutouts", cut(field(at, 140, 2.0, 1.6), at, 21), maxiters=3, refinement_iters=1)
    astray = at.copy()
    astray[3] += (6.0, 0.0)
    astray[11] += (0.0, 6.0)
    build("stars given up", cut(field(at, 140, 2.0), astray, 13), oversampling=2, maxiters=8)
    stars = linked()
    result = EPSFBuilder(oversampling=2, maxiters=6, progress_bar=False)(stars)
    show("linked", stars, result, (24, 49))


if __name__ == "__main__":
    main()
