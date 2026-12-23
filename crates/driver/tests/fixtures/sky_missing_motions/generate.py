"""Writes `expected.txt`, what `main.byn` must print: arrays of positions of which some lack a
proper motion, through two transforms each.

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


def show(name, motion):
    """Prints three positions with the proper motions `motion` after two transforms."""
    motion = np.array(motion) * RATE
    c = SkyCoord(
        [10.0, 20.0, 30.0] * u.deg, [5.0, 15.0, 25.0] * u.deg,
        distance=[10.0, 20.0, 30.0] * u.pc, pm_ra_cosdec=motion, pm_dec=motion,
    )
    for way, seen in (("fk5", c.galactic.fk5), ("gcrs", c.galactic.transform_to(FRAME))):
        for ra, dec in zip(seen.ra.degree, seen.dec.degree):
            print(name, way, float(ra), float(dec))


show("later", [np.nan, 4.0, np.nan])
show("first", [4.0, np.nan, 4.0])
show("none", [np.nan, np.nan, np.nan])
