"""Record Photutils 3.1.1's photometry with sky apertures for the tests of `photutils.aperture`
(roadmap 4.7.6).

Usage: python3 -I photometry.py, after record.py

Reads the first 20 systems of `systems.fits` and measures the image whose pixel `(x, y)` holds
`(37 x + 11 y) % 101`, exact in any arithmetic. Per system it writes `photometry.txt`, 8 lines,
every float by `repr`:

- three sky positions in the system's frame, degrees, and their radii `r r_in r_out a b`,
  arcseconds, and `theta`, degrees;
- `aperture_photometry` of a `SkyCircularAperture` with `wcs`: `x_center y_center` of each,
  then the sums;
- `AperturePhotometry` of a `SkyCircularAnnulus`: the fluxes, then the areas;
- `ApertureStats` of a `SkyEllipticalAperture`: the sums, then each centroid `x y`;
- its `sky_centroid`, longitude and latitude in the system's frame, degrees;
- its `sky_centroid_icrs`, degrees;
- its `sky_orientation`, degrees;
- `aperture_photometry` of a `CircularAperture` of 4 pixels at the first pixel centres, with
  `wcs`: its `sky_center`, degrees.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings
from pathlib import Path

import astropy
import numpy as np
import photutils
from astropy import units as u
from astropy.io import fits
from astropy.wcs import WCS
from photutils.aperture import (AperturePhotometry, ApertureStats, CircularAperture,
                                SkyCircularAnnulus, SkyCircularAperture, SkyEllipticalAperture,
                                aperture_photometry)

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(getattr(values, "value", values)))


def degrees(coordinates):
    """Longitudes and latitudes of `coordinates` in their own frame, degrees."""
    sphere = coordinates.spherical
    return floats(np.column_stack([sphere.lon.degree, sphere.lat.degree]))


def case(rng, w, data):
    """One system's lines."""
    places = w.pixel_to_world(*rng.uniform(100, 900, (2, 3)))
    r, r_in = rng.uniform(2, 8), rng.uniform(2, 6)
    r_out = r_in * rng.uniform(1.3, 2.0)
    a = rng.uniform(3, 9)
    b = a * rng.uniform(0.4, 0.9)
    theta = rng.uniform(0, 360)
    lines = [degrees(places) + " " + floats([r, r_in, r_out, a, b, theta])]
    arc = u.arcsec
    table = aperture_photometry(data, SkyCircularAperture(places, r * arc), wcs=w)
    lines.append(floats(np.column_stack([table["x_center"], table["y_center"]]))
                 + " " + floats(table["aperture_sum"]))
    phot = AperturePhotometry(data, SkyCircularAnnulus(places, r_in * arc, r_out * arc), wcs=w)
    lines.append(floats(phot.flux) + " " + floats(phot.area))
    stats = ApertureStats(data, SkyEllipticalAperture(places, a * arc, b * arc,
                                                       theta * u.deg), wcs=w)
    lines.append(floats(stats.sum) + " " + floats(stats.centroid))
    lines.append(degrees(stats.sky_centroid))
    lines.append(degrees(stats.sky_centroid_icrs))
    lines.append(floats(stats.sky_orientation.to_value(u.deg)))
    pixels = np.column_stack(w.world_to_pixel(places))
    table = aperture_photometry(data, CircularAperture(pixels, 4.0), wcs=w)
    lines.append(degrees(table["sky_center"]))
    return lines


def main():
    """Writes `photometry.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    y, x = np.mgrid[0:1000, 0:1000]
    data = ((37 * x + 11 * y) % 101).astype(float)
    rng = np.random.default_rng(20261220)
    lines = []
    for number in range(20):
        lines.extend(case(rng, WCS(fits.getheader(HERE / "systems.fits", number)), data))
    (HERE / "photometry.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
