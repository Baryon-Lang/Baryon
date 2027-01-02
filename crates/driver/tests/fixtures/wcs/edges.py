"""Record what AstroPy 8.0.3 does at the edges of its maps, for the tests of `astrobaryon.wcs`
(roadmap 1.9.1293 to 1.9.1295).

Usage: python3 -I edges.py

Run it with AstroPy 8.0.3 installed. It writes `edges.txt`, which `edges.byn` must print:

- for each all-sky projection and three reference points, whether each of nine positions, the
  poles and the antimeridian among them, comes back from its own pixel: `y` within a hundredth of
  an arcsecond, `n` otherwise, as for NaN;
- for each edge of those maps, whether points at the edge and just past it are on the map: `y`,
  or `n` for NaN;
- the frame each pair of axes and `RADESYS` gives, or the message of the error;
- for five `CD` matrices, whether the axes are celestial and a pixel's area, or `False` alone
  where a row of zeros makes AstroPy raise `SingularMatrixError` for both.
"""

from pathlib import Path

import numpy as np
from astropy.coordinates import angular_separation
from astropy.wcs import WCS, SingularMatrixError
from astropy.wcs.utils import proj_plane_pixel_area, wcs_to_celestial_frame

CODES = ["ARC", "ZEA", "AIT", "CAR", "CEA", "MER"]
RADIAN = 57.295779513082323
ROOT = 1.4142135623730951
EDGES = [
    ("ARC", 180.0, 180.0), ("ZEA", 2.0 * RADIAN, 2.0 * RADIAN),
    ("AIT", 2.0 * ROOT * RADIAN, ROOT * RADIAN), ("CAR", 180.0, 90.0), ("CEA", 180.0, RADIAN),
    ("MER", 180.0, 0.0),
]
PAST = [0.0, 5.0e-14, 5.0e-13, 4.0e-12, 2.0e-11]


def system(first, second, longitude, latitude):
    """A system of the axes `first` and `second` around a reference point, one degree a pixel."""
    w = WCS(naxis=2)
    w.wcs.ctype = [first, second]
    w.wcs.crval = [longitude, latitude]
    return w


def flag(good):
    """`y` or `n`."""
    return "y" if good else "n"


def there_and_back():
    """The lines of positions mapped to pixels and back."""
    ras = np.array([0.0, 0.0, 180.0, -180.0, 90.0, 270.0, 179.0, 30.0, 350.0])
    decs = np.array([90.0, -90.0, 0.0, 0.0, 90.0, -90.0, 0.0, -45.0, 0.0])
    out = []
    for code in CODES:
        for longitude, latitude in [(0.0, 0.0), (0.0, 90.0), (30.0, -20.0)]:
            w = system(f"RA---{code}", f"DEC--{code}", longitude, latitude)
            w.wcs.cdelt = [0.7, 1.3]
            x, y = w.wcs_world2pix(ras, decs, 0)
            ra, dec = w.wcs_pix2world(x, y, 0)
            apart = np.degrees(
                angular_separation(*(np.radians(part) for part in (ras, decs, ra, dec)))
            )
            marks = "".join(flag(value < 3.0e-6) for value in apart)
            out.append(f"{code} {longitude:.1f} {latitude:.1f} {marks}")
    return out


def edges():
    """The lines of points at the edges and past them, by degrees in the plane."""
    out = []
    for code, across, up in EDGES:
        w = system(f"RA---{code}", f"DEC--{code}", 0.0, 0.0)
        marks = ""
        for past in PAST:
            for sign in [1.0, -1.0]:
                x = np.array([sign * (across + past), 0.0])
                y = np.array([0.0, sign * (up + past)])
                ra, _ = w.wcs_pix2world(x, y, 1)
                marks += flag(not np.isnan(ra[0])) + flag(not np.isnan(ra[1]))
        out.append(f"{code} {marks}")
    return out


def refused(first, second, name):
    """What Baryon says, in its own words, where AstroPy finds no frame."""
    if first == "SLON":
        axes = f"{first}-TAN and {second}-TAN"
        known = "it knows those of RA, GLON, ELON and HLON"
        return f"no frame built here has the axes {axes}: {known}"
    return f"RADESYS is '{name}', no frame built here: use 'ICRS', 'FK5', 'FK4' or 'FK4-NO-E'"


def frames():
    """The lines of frames."""
    out = []
    for first, second in [("GLON", "GLAT"), ("SLON", "SLAT"), ("RA--", "DEC-"), ("ELON", "ELAT")]:
        for name in ["", "ICRS", "FK5", "GALACTIC"]:
            w = system(f"{first}-TAN", f"{second}-TAN", 0.0, 0.0)
            w.wcs.radesys = name
            try:
                found = wcs_to_celestial_frame(w).name
            except ValueError:
                found = refused(first, second, name)
            out.append(f"{first} '{name}' {found}")
    return out


def areas():
    """The lines of pixel areas."""
    out = []
    for cd in [(0, 1, 0, 1), (1, 1, 1, 1), (1, 0, 0, 0), (0, 0, 0, 1), (2, 0, 0, 3)]:
        w = system("RA---TAN", "DEC--TAN", 0.0, 0.0)
        w.wcs.cd = np.array(cd, dtype=float).reshape(2, 2)
        try:
            out.append(f"{w.has_celestial} {proj_plane_pixel_area(w):.12f}")
        except SingularMatrixError:
            out.append("False")
    return out


text = "\n".join(there_and_back() + edges() + frames() + areas()) + "\n"
(Path(__file__).parent / "edges.txt").write_text(text)
