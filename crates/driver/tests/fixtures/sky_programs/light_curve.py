"""What `light_curve.byn` prints, from AstroPy 8.0.3: `python light_curve.py > light_curve.txt`."""

import warnings

import numpy as np
from astropy import units as u
from astropy.coordinates import EarthLocation, SkyCoord
from astropy.time import Time, TimeDelta
from astropy.utils import iers

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.earth_orientation_table.set(iers.IERS_A.open(iers.IERS_A_FILE))

site = EarthLocation.from_geodetic(-155.47 * u.deg, 19.83 * u.deg, 4160.0 * u.m)
times = Time("2025-01-15 06:30:00") + np.linspace(0.0, 360.0, 5) * u.day


def parts(name, times):
    """Both parts of each time or interval."""
    for jd1, jd2 in zip(times.jd1, times.jd2):
        print(name, float(jd1), float(jd2))


def numbers(name, values):
    """Each of `values`."""
    for value in values:
        print(name, float(value))


zero = Time("2024-02-29 12:00:00.123", scale="tdb")
hours = np.array([1.5, -2.25, 0.0, 1e-7, 1000.0]) * u.hour
parts("+ hours", times + hours)
parts("- hours", times - hours)
parts("+ one", times + 90.0 * u.s)
parts("- one", times - 90.0 * u.s)
parts("one + hours", zero + hours)
parts("one - hours", zero - hours)
apart = times.tdb - zero
parts("times - t", apart)
parts("t - times", zero - times)
parts("times - times", times.tt - times[::-1].tt)
parts("+ intervals", times.tdb + apart)
parts("intervals +", apart + times.tdb)
parts("- intervals", zero - apart)
parts("+ interval", times + TimeDelta(0.1, format="jd"))
parts("- interval", times - TimeDelta(0.1, format="jd"))
parts("negative", -apart)
parts("times 3.3", apart * 3.3)
parts("0.1 times", 0.1 * apart)
parts("over 7.7", apart / 7.7)
parts("sum", apart + apart * 0.3)
parts("difference", apart - apart * 0.3)
numbers("in days", apart.to_value(u.day))
numbers("in hours", apart.to(u.hour).value)
numbers("orbits", (apart / (2.2 * u.day)).to_value(u.one))
print("orbits", float((apart[1] / (50.0 * u.hour)).to_value(u.one)))
print("longer", *(int(v) for v in apart > 400.0 * u.day), *(int(v) for v in apart <= 400.0 * u.day),
      int(apart[0] < 1.0 * u.yr), int(apart[0] >= 1.0 * u.yr))

far = SkyCoord(ra=217.4 * u.deg, dec=-62.7 * u.deg)
near = SkyCoord(ra=217.4 * u.deg, dec=-62.7 * u.deg, distance=1.3 * u.pc)
moving = SkyCoord(ra=217.4 * u.deg, dec=-62.7 * u.deg, distance=1.3 * u.pc,
                  pm_ra_cosdec=-3781.7 * u.mas / u.yr, pm_dec=769.5 * u.mas / u.yr,
                  radial_velocity=-22.4 * u.km / u.s, obstime=Time("J2000"))
timeless = SkyCoord(ra=217.4 * u.deg, dec=-62.7 * u.deg, distance=1.3 * u.pc,
                    pm_ra_cosdec=-3781.7 * u.mas / u.yr, pm_dec=769.5 * u.mas / u.yr,
                    radial_velocity=-22.4 * u.km / u.s)
partly = SkyCoord(ra=217.4 * u.deg, dec=-62.7 * u.deg, distance=1.3 * u.pc,
                  pm_ra_cosdec=-3781.7 * u.mas / u.yr, pm_dec=769.5 * u.mas / u.yr,
                  obstime=Time("J2000"))
for kind in ("barycentric", "heliocentric"):
    numbers(kind, times.light_travel_time(far, kind, site).sec)
    for star in (far, near, moving, timeless, partly, moving.galactic):
        correction = star.radial_velocity_correction(kind, times, site)
        numbers(kind, correction.to_value(u.m / u.s))
