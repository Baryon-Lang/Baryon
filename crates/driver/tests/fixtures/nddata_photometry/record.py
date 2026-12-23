"""Records what Photutils measures in an `NDData` and a `CCDData`, and in apertures whose angle has
a unit, for `images.byn` to print the same (roadmap 4.7.31).

Run with Python 3.13, NumPy 2, AstroPy 8.0.3 and Photutils 3.1.1: `python record.py > images.txt`,
with the variables that `../rounded/README.md` sets.
"""

import warnings

import astropy.units as u
import numpy as np
from astropy.nddata import (CCDData, InverseVariance, NDData, StdDevUncertainty,
                            VarianceUncertainty)
from astropy.table import QTable
from astropy.wcs import WCS
from photutils import aperture as ap
from photutils import psf
from photutils.profiles import EllipticalCurveOfGrowth

ROWS = 40


def show(name, *columns):
    """Prints a name and each number of the columns to ten digits."""
    values = [float(getattr(value, "value", value)) for column in columns
              for value in np.ravel(column)]
    print(name, *(f"{value:.9e}" for value in values))


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    i, j = np.mgrid[:ROWS, :ROWS]
    data = ((7 * i + 3 * j) % 11) / 4.0
    for x, y, flux in ((12.3, 14.1, 900.0), (26.8, 20.6, 1500.0)):
        data = data + psf.CircularGaussianPRF(flux=flux, x_0=x, y_0=y, fwhm=2.7)(j, i)
    errors = 1.0 + ((3 * i + 5 * j) % 7) / 8.0
    mask = np.zeros(data.shape, bool)
    mask[14, 13] = mask[20, 25] = True
    wcs = WCS(naxis=2)
    wcs.wcs.crpix = [20.0, 20.0]
    wcs.wcs.cdelt = [-0.0002, 0.0002]
    wcs.wcs.crval = [150.0, 2.0]
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]

    kinds = {"none": None, "std": StdDevUncertainty(errors),
             "var": VarianceUncertainty(errors**2), "ivar": InverseVariance(1.0 / errors**2)}
    places = [(12.3, 14.1), (26.8, 20.6)]
    circles = ap.CircularAperture(places, r=4.0)
    ellipses = ap.EllipticalAperture(places, 5.0, 3.0, theta=30.0 * u.deg)
    model = psf.CircularGaussianPRF(fwhm=2.7)
    start = QTable({"x": [12.0, 27.0], "y": [14.0, 21.0], "flux": [800.0, 1400.0]})
    for kind, uncertainty in kinds.items():
        for image in (NDData(data, uncertainty=uncertainty, mask=mask, wcs=wcs),
                      CCDData(data, uncertainty=uncertainty, mask=mask, wcs=wcs, unit="adu")):
            name = f"{type(image).__name__}-{kind}"
            one = ap.AperturePhotometry(image, circles)
            err = np.nan if one.flux_err is None else one.flux_err
            show(f"{name} one", one.flux, np.broadcast_to(err, 2), one.area)
            show(f"{name} sky", one.sky_center.ra.deg, one.sky_center.dec.deg)
            sky = ap.AperturePhotometry(image, circles.to_sky(wcs))
            show(f"{name} on-sky", sky.flux, sky.area)
            both = ap.AperturePhotometry(image, [circles, ap.CircularAperture(places, r=3.0)])
            show(f"{name} two", np.transpose(both.flux))
            mixed = ap.AperturePhotometry(image, [circles, ellipses])
            show(f"{name} mixed", np.transpose(mixed.flux))
            stats = ap.ApertureStats(image, circles)
            show(f"{name} stats", stats.sum, stats.mean, stats.sky_centroid.ra.deg)
            stats = ap.ApertureStats(image, circles.to_sky(wcs))
            show(f"{name} sky-stats", stats.sum, stats.median)
            photometry = psf.PSFPhotometry(model, (5, 5))
            first = start.copy()
            if image.unit is not None:
                first["flux"] = first["flux"] * image.unit
            table = photometry(image, init_params=first)
            show(f"{name} psf", table["x_fit"], table["y_fit"], table["flux_fit"],
                 table["flux_err"])

    turned = {
        "ellipse": ap.EllipticalAperture(places[0], 5.0, 3.0, theta=30.0 * u.deg),
        "ellipse-ring": ap.EllipticalAnnulus(places[0], 3.0, 6.0, 4.0, theta=0.4 * u.rad),
        "box": ap.RectangularAperture(places[0], 6.0, 3.0, theta=75.0 * u.arcmin),
        "frame": ap.RectangularAnnulus(places[0], 3.0, 6.0, 4.0, theta=-120.0 * u.deg),
        "hexagon": ap.PolygonAperture.from_regular_polygon(places[0], 6, 5.0, theta=20.0 * u.deg),
    }
    for name, shape in turned.items():
        show(name, ap.AperturePhotometry(data, shape).flux)
    growth = EllipticalCurveOfGrowth(data, places[0], [2.0, 4.0, 6.0], axis_ratio=0.5,
                                     theta=40.0 * u.deg)
    show("growth", growth.profile)
    for make in (psf.GaussianPSF, psf.GaussianPRF):
        star = make(flux=100.0, x_0=5.0, y_0=4.0, x_fwhm=3.0, y_fwhm=2.0, theta=0.5 * u.rad)
        show(make.__name__, star(6.0, 4.5))
    for call in (lambda: ap.AperturePhotometry(NDData(data), circles.to_sky(wcs)),):
        try:
            call()
        except ValueError as error:
            print(error)


if __name__ == "__main__":
    main()
