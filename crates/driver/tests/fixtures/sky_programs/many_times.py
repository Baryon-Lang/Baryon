"""What `many_times.byn` prints, from AstroPy 8.0.3: `python many_times.py > many_times.txt`."""

import numpy as np
from astropy import units as u
from astropy.coordinates import (AltAz, CIRS, EarthLocation, FK4, FK5, GCRS, ITRS, SkyCoord, TETE,
                                 get_body, get_sun)
from astropy.time import Time
from astropy.utils import iers

iers.conf.auto_download = False
iers.earth_orientation_table.set(iers.IERS_A.open(iers.IERS_A_FILE))

site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.25 * u.deg, 2400.0 * u.m)
times = Time("2025-03-01 00:00:00") + np.linspace(0.0, 60.0, 7) * u.hour
star = SkyCoord(ra=101.28 * u.deg, dec=-16.71 * u.deg)
near = SkyCoord(ra=101.28 * u.deg, dec=-16.71 * u.deg, distance=2.64 * u.pc)


def equatorial(name, c):
    """Every right ascension and declination of `c`, degrees."""
    for ra, dec in zip(c.ra.degree, c.dec.degree):
        print(name, float(ra), float(dec))


def horizontal(name, c):
    """Every azimuth, altitude and airmass of `c`."""
    for az, alt, secz in zip(c.az.degree, c.alt.degree, c.secz):
        print(name, float(az), float(alt), float(secz))


def terrestrial(name, c):
    """Every unit vector of `c`."""
    for x, y, z in zip(*c.represent_as("unitspherical").to_cartesian().xyz.value):
        print(name, float(x), float(y), float(z))


for one in (star, near):
    horizontal("altaz", one.transform_to(AltAz(obstime=times, location=site)))
    equatorial("gcrs", one.transform_to(GCRS(obstime=times)))
    equatorial("cirs", one.transform_to(CIRS(obstime=times)))
    equatorial("tete", one.transform_to(TETE(obstime=times)))
    terrestrial("itrs", one.transform_to(ITRS(obstime=times)))
equatorial("sun", get_sun(times))
for body in ("moon", "venus", "jupiter"):
    equatorial(body, get_body(body, times))
    seen = get_body(body, times, site)
    equatorial(body, seen)
    horizontal(body, seen.transform_to(AltAz(obstime=times, location=site)))
far = get_body("moon", times, site).distance.to_value(u.pc)
print("distance", *(float(v) * 1e9 for v in far))
when = Time("2026-12-24 05:00:00")
print("equinox", float(star.transform_to(FK5(equinox=when)).ra.degree),
      float(star.transform_to(FK5(equinox=when)).dec.degree))
print("equinox", float(star.transform_to(FK4(equinox=Time("B1975"))).ra.degree))
