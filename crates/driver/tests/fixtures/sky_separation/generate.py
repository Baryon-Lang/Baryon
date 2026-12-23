"""Writes `main.byn` and `expected.txt`, the program and output of the test of angles between
many positions in `../../build/sky_separation.rs` (roadmap 4.2.6.13).

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, set up as `../rounded/README.md`
says, so that AstroPy's sines and cosines are the correctly rounded ones Baryon computes.
AstroPy reads Earth orientation from `astropy-iers-data`'s `finals2000A.all`, the file the
release's table is made from, with downloads off.

`CASES` holds pairs of expressions that mean the same in Python and in Baryon. Each pair is
evaluated here with AstroPy and written into the program, which prints the separation in degrees
and the position angle in radians of every pair of positions, as shortest round-trip text. The
positions are spread evenly over the sky with a fixed seed. Two of them are the center itself
and the point opposite it, where a formula by the cosine would lose its digits.
"""

import math
import random
import warnings

import numpy as np
from astropy import units as u
from astropy.coordinates import (
    FK4, FK5, GCRS, HCRS, AltAz, EarthLocation, Galactocentric, GeocentricTrueEcliptic, SkyCoord,
    Supergalactic,
)
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(42613)

COUNT = 12

# What both programs make first, a name and an expression each.
MADE = [
    ("when", 'Time("2025-03-01 01:00:00")'),
    ("nights", 'Time(Array.linspace(2460700.5, 2460711.5, 12), format="jd")'),
    ("site", "EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)"),
    ("center", "SkyCoord(ra=150.0 * u.deg, dec=20.0 * u.deg)"),
    ("near", "SkyCoord(ra=150.0 * u.deg, dec=20.0 * u.deg, distance=40.0 * u.pc)"),
    ("stars", "SkyCoord(ra=lon * u.deg, dec=lat * u.deg)"),
    ("spaced", "SkyCoord(ra=lon * u.deg, dec=lat * u.deg, distance=far * u.pc)"),
    ("others", "SkyCoord(ra=lat * u.deg, dec=lat * u.deg)"),
    ("seen", "SkyCoord(ra=lon * u.deg, dec=lat * u.deg, obstime=nights)"),
]

# The two sides of each comparison, one position or many.
CASES = [
    ("stars", "center"),
    ("center", "stars"),
    ("stars", "others"),
    ("seen", "center.galactic"),
    ('stars.transform_to("galactic")', "center"),
    ("center", 'stars.transform_to("galactic")'),
    ('spaced.transform_to(FK5(equinox="J1975"))', "near"),
    ('stars.transform_to(FK4(equinox="B1950", obstime=when))', "center"),
    ("center.transform_to(Supergalactic())", "stars"),
    ("spaced.transform_to(HCRS(obstime=when))", "near"),
    ("near.transform_to(GeocentricTrueEcliptic(obstime=when))", "spaced"),
    ("spaced.transform_to(Galactocentric())", "near"),
    ("spaced.transform_to(GCRS(obstime=when))", "near"),
    ("near.transform_to(GCRS(obstime=when))", "spaced"),
    ("stars.transform_to(AltAz(obstime=when, location=site))", "center"),
    ("stars.transform_to(AltAz(obstime=nights, location=site))", "center"),
    ("stars.transform_to(AltAz(obstime=nights, location=site))", "center.fk5"),
    ("center", "stars.transform_to(AltAz(obstime=nights, location=site))"),
    ("stars.transform_to(AltAz(obstime=nights, location=site))", "others"),
    ("stars.transform_to(GCRS(obstime=nights))", "others.galactic"),
]


class Array:
    """Baryon's `Array`, as far as `MADE` uses it."""

    linspace = staticmethod(np.linspace)


def sky(n):
    """`n` positions spread evenly over the sphere, and a distance each."""
    lon = [random.uniform(0.0, 360.0) for _ in range(n)]
    lat = [math.degrees(math.asin(random.uniform(-1.0, 1.0))) for _ in range(n)]
    far = [random.uniform(1.0, 5000.0) for _ in range(n)]
    lon[0], lat[0] = 150.0, 20.0
    lon[1], lat[1] = 330.0, -20.0
    lon[2], lat[2] = 150.0001, 20.0001
    return lon, lat, far


def literal(values):
    """`values` as a Baryon list display of floats, each as Python's `repr` writes it."""
    return "[" + ", ".join(repr(float(v)) for v in values) + "]"


LON, LAT, FAR = sky(COUNT)
lon, lat, far = (np.array(values) for values in (LON, LAT, FAR))
for name, expression in MADE:
    globals()[name] = eval(expression)

expected = []
body = []
for number, (left, right) in enumerate(CASES):
    here, there = eval(left), eval(right)
    apart, toward = here.separation(there).degree, here.position_angle(there).radian
    expected.append(f"case {number}")
    expected += [f"{float(a)!r} {float(b)!r}" for a, b in zip(apart, toward)]
    sides = []
    for side, side_text in (("left", left), ("right", right)):
        if side_text.isidentifier():
            sides.append(side_text)
        else:
            sides.append(f"{side}{number}")
            body.append(f"    {side}{number} = {side_text}")
    body.append(f'    show("case {number}", {sides[0]}.separation({sides[1]}),')
    body.append(f"         {sides[0]}.position_angle({sides[1]}))")

made = "\n".join(f"    {name} = {expression}" for name, expression in MADE)
program = f'''"""Angles between many positions, compared with AstroPy. Written by `generate.py`."""

from astrobaryon import units as u
from astrobaryon.coordinates import (
    FK4, FK5, GCRS, HCRS, AltAz, Angle, EarthLocation, Galactocentric, GeocentricTrueEcliptic,
    SkyCoord, Supergalactic,
)
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def show(name: str, apart: Angle[Array[f64, 1]], toward: Angle[Array[f64, 1]]):
    """Prints the name, then the separation and the position angle of each pair."""
    print(name)
    degrees = apart.degree
    radians = toward.radian
    for i in range(degrees.shape[0]):
        print(degrees[i], radians[i])


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    """Compares the positions each way and prints every angle."""
    lon = Array({literal(LON)})
    lat = Array({literal(LAT)})
    far = Array({literal(FAR)})
{made}
''' + "\n".join(body) + "\n"
with open("main.byn", "w") as handle:
    handle.write(program)
with open("expected.txt", "w") as handle:
    handle.write("\n".join(expected) + "\n")
