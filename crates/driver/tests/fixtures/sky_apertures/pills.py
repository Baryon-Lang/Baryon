"""Records Photutils 3.2.0's sky pill apertures for the tests of `photutils.aperture` (roadmap
4.7.79).

    python3 -I pills.py

Run it after `record.py`, with Photutils 3.2.0, AstroPy 8.0.3 and NumPy 2.5.5, and with NumPy on
correctly rounded functions, as `../rounded/README.md` says. It reads the 40 systems of
`systems.fits` and measures the image of `photometry.py`. Per system it writes 5 lines to
`pills.txt`, every float by `repr`:

- two sky positions in the system's frame, degrees, then `length width length_in length_out
  width_in`, arcseconds, and the position angle, degrees;
- `to_pixel` of the pill and of the annulus: the positions, sizes and angle in degrees;
- `aperture_photometry` of each with `wcs`: the sums;
- a pixel pill's and annulus's positions, the five sizes in pixels and the angle in radians;
- their `to_sky`: the sizes in arcseconds and the position angle in degrees of each.

In every eighth system the pills are circles, which a sheared system can carry to a shape wider
than long.
"""

import warnings
from pathlib import Path

import numpy as np
import photutils
from astropy import units as u
from astropy.io import fits
from astropy.wcs import WCS
from photutils.aperture import (PillAnnulus, PillAperture, SkyPillAnnulus, SkyPillAperture,
                                aperture_photometry)

HERE = Path(__file__).parent


def floats(*values):
    """The floats of `values`, in C order, each by `repr`; angles in the unit they are given in."""
    flat = [np.ravel(getattr(value, "value", value)) for value in values]
    return " ".join(repr(float(value)) for value in np.concatenate(flat))


def degrees(coordinates):
    """Longitudes and latitudes of `coordinates` in their own frame, degrees."""
    sphere = coordinates.spherical
    return np.column_stack([sphere.lon.degree, sphere.lat.degree])


def sizes(rng, number):
    """`length width length_in length_out width_in`."""
    width, width_in = rng.uniform(2.0, 8.0, 2)
    longer, longer_in = (0.0, 0.0) if number % 8 == 0 else rng.uniform(0.0, 30.0, 2)
    length_in = width_in + longer_in
    return [width + longer, width, length_in, length_in + rng.uniform(1.0, 9.0), width_in]


def shape(pill, ring):
    """Both shapes' sizes, each followed by its angle in degrees."""
    return floats(pill.length, pill.width, pill.theta.to(u.deg), ring.length_in, ring.length_out,
                  ring.width_in, ring.theta.to(u.deg))


def case(rng, number, w, data):
    """One system's lines."""
    places = w.pixel_to_world(*rng.uniform(100, 900, (2, 2)))
    given = sizes(rng, number)
    theta = rng.uniform(-180.0, 360.0)
    angles = np.array(given) * u.arcsec
    pill = SkyPillAperture(places, angles[0], angles[1], theta=theta * u.deg)
    ring = SkyPillAnnulus(places, angles[2], angles[3], angles[4], theta=theta * u.deg)
    lines = [floats(degrees(places), given, theta)]
    carried, carried_ring = pill.to_pixel(w), ring.to_pixel(w)
    lines.append(floats(carried.positions) + " " + shape(carried, carried_ring))
    sums = [aperture_photometry(data, one, wcs=w)["aperture_sum"] for one in (pill, ring)]
    lines.append(floats(*sums))
    positions = rng.uniform(100, 900, (2, 2))
    given = sizes(rng, number)
    theta = rng.uniform(-3.0, 6.0)
    pill = PillAperture(positions, given[0], given[1], theta=theta)
    ring = PillAnnulus(positions, given[2], given[3], given[4], theta=theta)
    lines.append(floats(positions, given, theta))
    lines.append(shape(pill.to_sky(w), ring.to_sky(w)))
    return lines


def main():
    """Writes `pills.txt`."""
    assert photutils.__version__ == "3.2.0", photutils.__version__
    warnings.simplefilter("ignore")
    y, x = np.mgrid[0:1000, 0:1000]
    data = ((37 * x + 11 * y) % 101).astype(float)
    rng = np.random.default_rng(20261224)
    lines = []
    for number in range(40):
        lines.extend(case(rng, number, WCS(fits.getheader(HERE / "systems.fits", number)), data))
    (HERE / "pills.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
