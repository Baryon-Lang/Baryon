"""Writes `calls.txt`: what Photutils 3.1.1, AstroPy 8.0.3 and SciPy give for the calls of
`calls.byn`. Run it with `python record.py > calls.txt`."""

import numpy as np
from astropy.modeling import Fittable2DModel, Parameter
from astropy.table import Table
from photutils.psf import (CircularGaussianPRF, PSFPhotometry, SourceGrouper, fit_2dgaussian,
                           fit_fwhm)
from photutils.segmentation import SegmentationImage
from photutils.utils import circular_footprint
from scipy.ndimage import binary_closing, binary_dilation, binary_erosion, binary_opening


class DoubleGaussianPSF(Fittable2DModel):
    """A star with a narrow core and faint wings, each a round Gaussian."""

    flux = Parameter(default=1.0)
    x_0 = Parameter(default=0.0)
    y_0 = Parameter(default=0.0)
    sigma_core = Parameter(default=1.0, fixed=True)
    sigma_wing = Parameter(default=3.0, fixed=True)
    wing_ratio = Parameter(default=0.1, fixed=True)

    @staticmethod
    def evaluate(x, y, flux, x_0, y_0, sigma_core, sigma_wing, wing_ratio):
        """The star's light at each point."""
        r2 = (x - x_0)**2 + (y - y_0)**2
        light = np.exp(-0.5 * r2 / sigma_core**2) + wing_ratio * np.exp(-0.5 * r2 / sigma_wing**2)
        return flux * light / (2.0 * np.pi * (sigma_core**2 + wing_ratio * sigma_wing**2))


def show(mask):
    """Prints a mask, one digit a pixel."""
    for row in mask:
        print("".join("1" if pixel else "0" for pixel in row))


def main():
    """Prints what each function of `calls.byn` prints."""
    model = DoubleGaussianPSF(sigma_core=1.2, sigma_wing=3.5)
    yy, xx = np.mgrid[:41, :51]
    data = (model.evaluate(xx, yy, 600.0, 14.3, 20.8, 1.2, 3.5, 0.1)
            + model.evaluate(xx, yy, 350.0, 36.6, 18.1, 1.2, 3.5, 0.1))
    stars = PSFPhotometry(model, (9, 9), aperture_radius=4.0)(
        data, init_params=Table({"x": [14.0, 37.0], "y": [21.0, 18.0]}))
    for star in stars:
        print(f"{star['x_fit']:.5f} {star['y_fit']:.5f} {star['flux_fit']:.4f}")

    yy, xx = np.mgrid[:41, :61]
    image = (CircularGaussianPRF(flux=9.7, x_0=22.2, y_0=18.9, fwhm=3.1)(xx, yy)
             + CircularGaussianPRF(flux=5.0, x_0=43.6, y_0=20.3, fwhm=2.4)(xx, yy))
    places = [(22.0, 19.0), (44.0, 20.0)]
    for width in fit_fwhm(image, xypos=places, fwhm=2.0, fit_shape=(7, 7)):
        print(f"{width:.6f}")
    fit = fit_2dgaussian(image, xypos=places, fix_fwhm=False, fit_shape=(7, 7))
    for flux in fit.results["flux_fit"]:
        print(f"{flux:.6f}")

    x, y = np.array([0.0, 20.0, 4.0, 7.0]), np.array([0.0, 20.0, 1.0, 0.0])
    groups = SourceGrouper(min_separation=5.0)(x, y, return_groups_object=True)
    print(groups.n_groups, groups.groups, groups.sizes)
    for group, (column, row) in groups.group_centers.items():
        print(group, f"{column:.4f} {row:.4f}")

    labels = np.zeros((14, 18), dtype=int)
    labels[4, 5] = 1
    labels[8:11, 10:13] = 2
    circle = circular_footprint(radius=3)
    show(SegmentationImage(labels).make_source_mask(footprint=circle))
    sources = labels != 0
    grown = binary_dilation(sources, structure=circle)
    show(grown)
    small = circular_footprint(radius=1)
    show(binary_erosion(grown, small, iterations=2))
    show(binary_opening(grown, small))
    show(binary_closing(sources, small))


main()
