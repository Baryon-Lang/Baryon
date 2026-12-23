"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_barycentric.rs`.

Run it in this directory with AstroPy 8.0.3, jplephem 2.24 and NumPy 2.5: `python3 generate.py`.

It picks bodies and times with a fixed seed and writes a Baryon program that prints each body's
barycentric position and velocity, from ERFA's series and from the small kernel in
`../jpl_ephemeris/`, and what AstroPy prints for the same calls. AstroPy answers in km from the
kernel, so those are its values after its own `.to(u.au)` and `.to(u.au / u.day)`. Every float
is its shortest round-trip text, so the test checks each digit.
"""

import random
import warnings
from pathlib import Path

import astropy.units as u
from astropy.coordinates import get_body_barycentric, get_body_barycentric_posvel
from astropy.time import Time
from astropy.utils import iers

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
random.seed(42410)
KERNEL = str(Path("../jpl_ephemeris/earth_sun_2025.bsp").resolve())
BUILTIN = ["sun", "Moon", "EARTH", "mercury", "venus", "earth-moon-barycenter", "mars",
           "jupiter", "saturn", "uranus", "neptune"]
calls = []
expected = []


def shortest(vector, unit):
    """A vector's three numbers in `unit` as Baryon's `print` writes them."""
    return " ".join(repr(float(value)) for value in vector.xyz.to_value(unit))


def add(body, when, source):
    """One call of each function: the program's line, and what AstroPy prints for it."""
    calls.append(f'    shown("{body}", Time("{when}"), "{source}")')
    path = KERNEL if source != "builtin" else source
    place = get_body_barycentric(body, Time(when), ephemeris=path)
    also, speed = get_body_barycentric_posvel(body, Time(when), ephemeris=path)
    expected.extend([
        f"{body} {shortest(place, u.au)}",
        f"{shortest(also, u.au)} {shortest(speed, u.au / u.day)}",
    ])


for body in BUILTIN:
    for _ in range(12):
        day = Time("1980-01-01") + random.uniform(0.0, 25000.0) * u.day
        add(body, day.iso, "builtin")
for body in ["sun", "earth", "Moon", "earth-moon-barycenter"]:
    for _ in range(12):
        day = Time("2025-01-02") + random.uniform(0.0, 360.0) * u.day
        add(body, day.iso, "earth_sun_2025.bsp")

HEAD = '''"""Written by generate.py: barycentric positions and velocities beside AstroPy 8.0.3's."""

from astrobaryon import units as u
from astrobaryon.coordinates import get_body_barycentric, get_body_barycentric_posvel
from astrobaryon.time import Time


def shown(body: str, when: Time[f64], source: str) -> Raises[None, ValueError]:
    """Prints `body`'s place, then its place and velocity, from the ephemeris `source`."""
    p = get_body_barycentric(body, when, ephemeris=source).value
    print(body, p[0], p[1], p[2])
    place, speed = get_body_barycentric_posvel(body, when, source)
    q = place.value
    v = speed.value
    print(q[0], q[1], q[2], v[0], v[1], v[2])


def main() -> Raises[None, ValueError]:
    """Prints every body at its times."""
'''
Path("main.byn").write_text(HEAD + "\n".join(calls) + "\n")
Path("expected.txt").write_text("\n".join(expected) + "\n")
