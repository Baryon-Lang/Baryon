"""Record Photutils 3.1.1's `as_ellipse=True` conversions for the tests of
`photutils.aperture` (roadmap 4.7.6).

Usage: python3 -I ellipses.py, after record.py

Reads all 40 systems of `systems.fits`. Per system it writes `ellipses.txt`, 3 lines, every
float by `repr`:

- a pixel position `x y`, its position on the sky in the system's frame, degrees, and radii
  `r r_in r_out`, used as pixels and as arcseconds;
- `to_sky(w, as_ellipse=True)` of a `CircularAperture` of `r` and a `CircularAnnulus` of
  `r_in r_out` there: `a b theta`, then `a_in a_out b_in b_out theta`, arcseconds and
  degrees;
- `to_pixel(w, as_ellipse=True)` of a `SkyCircularAperture` and a `SkyCircularAnnulus` of the
  same radii at the sky position: the same, in pixels and degrees.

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
from photutils.aperture import (CircularAnnulus, CircularAperture, SkyCircularAnnulus,
                                SkyCircularAperture)

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(getattr(values, "value", values)))


def shape(ellipse, ring, unit):
    """The ellipse's and the elliptical ring's sizes in `unit` and angles in degrees."""
    return floats([ellipse.a.to_value(unit) if unit else ellipse.a,
                   ellipse.b.to_value(unit) if unit else ellipse.b,
                   ellipse.theta.to_value(u.deg),
                   ring.a_in.to_value(unit) if unit else ring.a_in,
                   ring.a_out.to_value(unit) if unit else ring.a_out,
                   ring.b_in.to_value(unit) if unit else ring.b_in,
                   ring.b_out.to_value(unit) if unit else ring.b_out,
                   ring.theta.to_value(u.deg)])


def case(rng, w):
    """One system's lines."""
    x, y = rng.uniform(100, 900, 2)
    place = w.pixel_to_world(x, y)
    sphere = place.spherical
    r, r_in = rng.uniform(2, 8), rng.uniform(2, 6)
    r_out = r_in * rng.uniform(1.3, 2.0)
    lines = [floats([x, y, sphere.lon.degree, sphere.lat.degree, r, r_in, r_out])]
    lines.append(shape(CircularAperture((x, y), r).to_sky(w, as_ellipse=True),
                       CircularAnnulus((x, y), r_in, r_out).to_sky(w, as_ellipse=True),
                       u.arcsec))
    arc = u.arcsec
    lines.append(shape(SkyCircularAperture(place, r * arc).to_pixel(w, as_ellipse=True),
                       SkyCircularAnnulus(place, r_in * arc, r_out * arc).to_pixel(
                           w, as_ellipse=True), None))
    return lines


def main():
    """Writes `ellipses.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261224)
    lines = []
    for number in range(40):
        lines.extend(case(rng, WCS(fits.getheader(HERE / "systems.fits", number))))
    (HERE / "ellipses.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
