"""Records what indexing each of Photutils' fourteen aperture classes gives, for `apertures.byn` to
print the same (roadmap 4.7.20).

Run with Python 3.13, NumPy 2, AstroPy 8.0.3 and Photutils 3.1.1: `python record_apertures.py >
apertures.txt`, with the variables that `../rounded/README.md` sets.
"""

import numpy as np
from astropy import units as u
from astropy.coordinates import SkyCoord
from astropy.wcs import WCS
from photutils import aperture as shapes
from photutils.aperture import AperturePhotometry


def show(name, data, aperture, wcs=None):
    """Prints the sums in the apertures `aperture` chooses, to ten digits, or to seven on the sky,
    where the pixel sizes come from differences."""
    print(name, len(aperture), sum(1 for one in aperture))
    order = np.argsort([3.0, 1.0, 2.0])
    mask = np.array([True, False, True])
    chosen = (aperture[0], aperture[-1], aperture[1:], aperture[::-2], aperture[[2, 0]],
              aperture[order], aperture[mask], aperture[1:][0])
    for part in chosen:
        flux = AperturePhotometry(data, part, wcs=wcs).flux
        print(*(f"{value:.{9 if wcs is None else 6}e}" for value in np.atleast_1d(flux)))


def main():
    """Prints every shape."""
    i, j = np.mgrid[:60, :80]
    data = 1.0 + ((37 * i + 61 * j) % 23) / 7.0 + 0.03 * j
    at = [(20.0, 18.0), (47.3, 30.6), (61.0, 41.2)]
    kite = [(-4.0, 0.0), (0.0, -6.0), (4.0, 0.0), (0.0, 3.0)]
    pixels = {
        "circles": shapes.CircularAperture(at, 5.0),
        "rings": shapes.CircularAnnulus(at, 3.0, 6.0),
        "ellipses": shapes.EllipticalAperture(at, 6.0, 3.0, theta=0.4),
        "elliptical rings": shapes.EllipticalAnnulus(at, 4.0, 8.0, 5.0, b_in=2.0, theta=0.7),
        "rectangles": shapes.RectangularAperture(at, 7.0, 4.0, theta=0.4),
        "rectangular rings": shapes.RectangularAnnulus(at, 4.0, 9.0, 6.0, h_in=2.0, theta=0.7),
        "polygons": shapes.PolygonAperture(at, kite),
    }
    for name, aperture in pixels.items():
        show(name, data, aperture)
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crval = [150.0, 2.0]
    wcs.wcs.crpix = [40.0, 30.0]
    wcs.wcs.cdelt = [-0.001, 0.001]
    sky = SkyCoord([150.02, 149.993, 149.98] * u.deg, [1.99, 2.001, 2.011] * u.deg)
    arcsec = u.arcsec
    skies = {
        "sky circles": shapes.SkyCircularAperture(sky, 18.0 * arcsec),
        "sky rings": shapes.SkyCircularAnnulus(sky, 10.0 * arcsec, 20.0 * arcsec),
        "sky ellipses": shapes.SkyEllipticalAperture(
            sky, 20.0 * arcsec, 11.0 * arcsec, theta=25.0 * u.deg),
        "sky elliptical rings": shapes.SkyEllipticalAnnulus(
            sky, 12.0 * arcsec, 26.0 * arcsec, 16.0 * arcsec, b_in=6.0 * arcsec,
            theta=40.0 * u.deg),
        "sky rectangles": shapes.SkyRectangularAperture(
            sky, 24.0 * arcsec, 13.0 * arcsec, theta=25.0 * u.deg),
        "sky rectangular rings": shapes.SkyRectangularAnnulus(
            sky, 12.0 * arcsec, 30.0 * arcsec, 20.0 * arcsec, h_in=6.0 * arcsec,
            theta=40.0 * u.deg),
        "sky polygons": shapes.SkyPolygonAperture(
            sky, [(-14.0, 0.0), (0.0, -21.0), (14.0, 0.0), (0.0, 11.0)] * arcsec),
    }
    for name, aperture in skies.items():
        show(name, data, aperture, wcs)


if __name__ == "__main__":
    main()
