"""Record AstroPy 8.0.3's `SkyCoord` results of world coordinate systems for the tests of
`astrobaryon.wcs` (roadmap 3.32.1).

Usage: python3 -I skycoords.py

Run it with AstroPy 8.0.3 installed. For the headers of `cd.fits` (ICRS), `pc.fits` (FK5 at
J2000), `crota.fits` (Galactic), `pv.fits` (ICRS, latitude axis first) and the first system of
`sip.fits` (ICRS with a SIP distortion), and for the `cd.fits` system given `EQUINOX = 1990`
and no `RADESYS` (FK5 at J1990), it writes `skycoords.txt`: the frame's name; the longitude and
latitude in degrees of `pixel_to_world` of the 0-based pixels (0.25, 0.5), (4.5, 3.25) and
(9, 7); the pixel `world_to_pixel` gives for the position of (4.5, 3.25) transformed to ICRS,
to Galactic coordinates and to FK5 at J1975; `pixel_to_skycoord` of the 1-based pixel
(4.5, 3.25) with `mode="wcs"`; and `skycoord_to_pixel` of the ICRS position with `origin=1`.
Every number to nine decimals.
"""

import warnings
from pathlib import Path

import astropy
from astropy.coordinates import FK5, ICRS, Galactic
from astropy.io import fits
from astropy.wcs import WCS
from astropy.wcs.utils import pixel_to_skycoord, skycoord_to_pixel

HERE = Path(__file__).parent


def degrees(c):
    """The position's longitude and latitude, degrees, nine decimals."""
    return f"{c.spherical.lon.degree:.9f} {c.spherical.lat.degree:.9f}"


def pixel(x, y):
    """A pixel to nine decimals."""
    return f"{float(x):.9f} {float(y):.9f}"


def lines(name, w):
    """The lines of one system."""
    out = [f"{name} {w.pixel_to_world(0, 0).frame.name}"]
    for x, y in [(0.25, 0.5), (4.5, 3.25), (9.0, 7.0)]:
        out.append(degrees(w.pixel_to_world(x, y)))
    middle = w.pixel_to_world(4.5, 3.25)
    for frame in [ICRS(), Galactic(), FK5(equinox="J1975")]:
        out.append(pixel(*w.world_to_pixel(middle.transform_to(frame))))
    out.append(degrees(pixel_to_skycoord(4.5, 3.25, w, origin=1, mode="wcs")))
    out.append(pixel(*skycoord_to_pixel(middle.transform_to(ICRS()), w, origin=1)))
    return out


def main():
    """Writes `skycoords.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    warnings.simplefilter("ignore")
    out = []
    for name in ["cd", "pc", "crota", "pv"]:
        out += lines(name, WCS(fits.getheader(HERE / f"{name}.fits")))
    out += lines("sip", WCS(fits.getheader(HERE / "sip.fits", ext=0)))
    header = fits.getheader(HERE / "cd.fits")
    del header["RADESYS"]
    header["EQUINOX"] = 1990.0
    out += lines("equinox", WCS(header))
    (HERE / "skycoords.txt").write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
