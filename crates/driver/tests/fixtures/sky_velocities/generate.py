"""Writes `expected.txt`, what `main.byn` must print: positions with a distance and a proper
motion, a radial velocity or both, taken through two transforms (roadmap 1.9.2111).

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned off,
as `../sky_coord/generate.py` explains:
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py > expected.txt`.
"""

import numpy as np
from astropy import units as u
from astropy.coordinates import SkyCoord

K = np.arange(12)
LON, LAT, FAR = 29.375 * K + 10.25, 14.75 * K - 81.5, 3.7 * K + 1.3
PM_LON, PM_LAT, SPEED = 41.0 * K - 200.0, 90.0 - 17.0 * K, 7.5 * K - 40.0
RATE, SPEED_UNIT = u.mas / u.yr, u.km / u.s


def show(name, c):
    """Prints the positions `c` in Galactic and then FK5 coordinates, and by way of FK4 in
    Supergalactic ones."""
    g, s = c.galactic, c.fk4.supergalactic
    f = g.fk5
    rows = (g.l, g.b, f.ra, f.dec, s.sgl, s.sgb)
    for i in range(len(K)):
        print(name, *(float(row.degree[i]) for row in rows))


for frame in ("icrs", "fk5"):
    motion = {"pm_ra_cosdec": PM_LON * RATE, "pm_dec": PM_LAT * RATE}
    speed = {"radial_velocity": SPEED * SPEED_UNIT}
    for name, velocity in (("motion", motion), ("speed", speed), ("both", motion | speed)):
        place = {"frame": frame, "distance": FAR * u.pc}
        show(f"{frame} {name}", SkyCoord(LON * u.deg, LAT * u.deg, **place, **velocity))
