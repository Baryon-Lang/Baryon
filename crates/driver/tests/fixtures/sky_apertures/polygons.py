"""Record Photutils 3.1.1's sky polygon apertures for the tests of `photutils.aperture`
(roadmap 4.7.6).

Usage: python3 -I polygons.py, after record.py

Reads the first 20 systems of `systems.fits`, and measures the image of `photometry.py`. Per
system it writes `polygons.txt`, 7 lines, every float by `repr`:

- two sky positions in the system's frame, degrees, then a polygon's corner offsets
  `d_lon d_lat`, arcseconds (a pentagon, its corners clockwise in odd systems, and a square
  notched at the top in the rest);
- the polygon's stored offsets, then its perimeter, arcseconds;
- its `vertices` about each position, degrees;
- `to_pixel`: the positions `x y`, then the corner offsets;
- `aperture_photometry` of it with `wcs`: the sums;
- a pixel polygon at two pixels: its corner offsets, pixels;
- its `to_sky`: the positions, degrees, then the corner offsets, arcseconds.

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
from photutils.aperture import PolygonAperture, SkyPolygonAperture, aperture_photometry

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(getattr(values, "value", values)))


def degrees(coordinates):
    """Longitudes and latitudes of `coordinates` in their own frame, degrees."""
    sphere = coordinates.spherical
    return floats(np.column_stack([np.ravel(sphere.lon.degree), np.ravel(sphere.lat.degree)]))


def corners(rng, number):
    """A polygon's corner offsets, arcseconds."""
    if number % 2 == 0:
        angles = 2 * np.pi * np.arange(5) / 5 + rng.uniform(-0.4, 0.4, 5)
        radii = rng.uniform(4, 12, 5)
        offsets = np.column_stack([radii * np.cos(angles), radii * np.sin(angles)])
        return offsets[::-1] if number % 4 == 0 else offsets
    size = rng.uniform(4, 10)
    return np.array([[-size, -size], [size, -size], [size, size], [0.2 * size, 0.3 * size],
                     [-size, size]])


def case(rng, number, w, data):
    """One system's lines."""
    places = w.pixel_to_world(*rng.uniform(100, 900, (2, 2)))
    offsets = corners(rng, number)
    sky = SkyPolygonAperture(places, offsets * u.arcsec)
    lines = [degrees(places) + " " + floats(offsets)]
    lines.append(floats(sky.vertex_offsets.to_value(u.arcsec)) + " "
                 + floats(sky.perimeter.to_value(u.arcsec)))
    lines.append(degrees(sky.vertices))
    pixels = sky.to_pixel(w)
    lines.append(floats(pixels.positions) + " " + floats(pixels.vertex_offsets))
    lines.append(floats(aperture_photometry(data, sky, wcs=w)["aperture_sum"]))
    shape = corners(rng, number + 1) / 3.0
    polygon = PolygonAperture(rng.uniform(100, 900, (2, 2)), shape)
    lines.append(floats(polygon.positions) + " " + floats(polygon.vertex_offsets))
    back = polygon.to_sky(w)
    lines.append(degrees(back.positions) + " "
                 + floats(back.vertex_offsets.to_value(u.arcsec)))
    return lines


def main():
    """Writes `polygons.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    y, x = np.mgrid[0:1000, 0:1000]
    data = ((37 * x + 11 * y) % 101).astype(float)
    rng = np.random.default_rng(20261223)
    lines = []
    for number in range(20):
        lines.extend(case(rng, number, WCS(fits.getheader(HERE / "systems.fits", number)), data))
    (HERE / "polygons.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
