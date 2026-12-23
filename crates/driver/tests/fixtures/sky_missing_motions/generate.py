"""Writes `expected.txt`, what `main.byn` must print: positions of which some lack a proper
motion, or one part of it, through two transforms each.

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned off,
as `../sky_coord/generate.py` explains:
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py > expected.txt`.
"""

import numpy as np
from astropy import units as u
from astropy.coordinates import GCRS, SkyCoord
from astropy.time import Time

FRAME = GCRS(obstime=Time("2020-01-01"))
RATE = u.mas / u.yr


def show(name, along, across):
    """Prints three positions after two transforms, moving by `along` in right ascension and
    `across` in declination."""
    c = SkyCoord(
        [10.0, 20.0, 30.0] * u.deg, [5.0, 15.0, 25.0] * u.deg,
        distance=[10.0, 20.0, 30.0] * u.pc,
        pm_ra_cosdec=np.array(along) * RATE, pm_dec=np.array(across) * RATE,
    )
    for way, seen in (("fk5", c.galactic.fk5), ("gcrs", c.galactic.transform_to(FRAME))):
        for ra, dec in zip(seen.ra.degree, seen.dec.degree):
            print(name, way, float(ra), float(dec))


def show_one(name, along, across):
    """Prints one position after two transforms, and moved by its motion over five years."""
    c = SkyCoord(
        10.0 * u.deg, 5.0 * u.deg, distance=10.0 * u.pc, pm_ra_cosdec=along * RATE,
        pm_dec=across * RATE, obstime=Time("2020-01-01"),
    )
    moved = c.apply_space_motion(new_obstime=Time("2025-01-01"))
    seen = (("fk5", c.galactic.fk5), ("gcrs", c.galactic.transform_to(FRAME)), ("moved", moved))
    for way, there in seen:
        print(name, way, float(there.ra.degree), float(there.dec.degree))


def show_moved(name, along, across):
    """Prints three positions, each moved by its own motion over five years."""
    c = SkyCoord(
        [10.0, 20.0, 30.0] * u.deg, [5.0, 15.0, 25.0] * u.deg,
        distance=[10.0, 20.0, 30.0] * u.pc, pm_ra_cosdec=np.array(along) * RATE,
        pm_dec=np.array(across) * RATE, obstime=Time(["2020-01-01"] * 3),
    )
    moved = c.apply_space_motion(new_obstime=Time("2025-01-01"))
    for ra, dec in zip(moved.ra.degree, moved.dec.degree):
        print(name, "moved", float(ra), float(dec))


ALL = [4.0, 4.0, 4.0]
NONE = [np.nan, np.nan, np.nan]
LATER = [np.nan, 4.0, np.nan]
FIRST = [4.0, np.nan, 4.0]
show("later", LATER, LATER)
show("first", FIRST, FIRST)
show("none", NONE, NONE)
show("across", NONE, ALL)
show("along", ALL, NONE)
show("across later", NONE, LATER)
show_one("one across", np.nan, 4.0)
show_one("one along", 4.0, np.nan)
show_moved("across first", FIRST, ALL)
