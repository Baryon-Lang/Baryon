"""Writes `expected.txt`, what `main.byn` must print: arrays of positions of which only some have
the time of the frame they go into, on to a third frame.

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned off,
as `../sky_coord/generate.py` explains:
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py > expected.txt`.
"""

from astropy import units as u
from astropy.coordinates import CIRS, GCRS, ITRS, AltAz, EarthLocation, SkyCoord
from astropy.time import Time
from astropy.utils import iers

iers.conf.auto_download = False

ONE = Time("2020-01-01")
TIMES = Time(["2020-01-01", "2020-04-01", "2020-01-01"])
SITE = EarthLocation.from_geodetic(-110.0 * u.deg, 30.0 * u.deg, 2000.0 * u.m)


def show(name, c):
    """Prints each position's right ascension and declination in degrees."""
    for ra, dec in zip(c.ra.degree, c.dec.degree):
        print(name, float(ra), float(dec))


RAS = [10.0, 20.0, 30.0] * u.deg
DECS = [5.0, 15.0, 25.0] * u.deg
for start in (SkyCoord(RAS, DECS), SkyCoord(RAS, DECS, distance=[10.0, 20.0, 30.0] * u.pc)):
    each = start.transform_to(ITRS(obstime=TIMES))
    same = start.transform_to(ITRS(obstime=ONE))
    gcrs = GCRS(obstime=ONE)
    show("into one", each.transform_to(CIRS(obstime=ONE)).transform_to(gcrs))
    show("into each", same.transform_to(CIRS(obstime=TIMES)).transform_to(gcrs))
    seen = same.transform_to(AltAz(obstime=ONE, location=SITE))
    again = seen.transform_to(AltAz(obstime=TIMES, location=SITE))
    show("altaz", again.transform_to(ITRS(obstime=ONE)).transform_to(gcrs))
