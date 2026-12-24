"""What `catalogs.byn` prints, from AstroPy 8.0.3: `python catalogs.py > catalogs.txt`."""

import numpy as np
from astropy import units as u
from astropy.coordinates import Angle, Distance, FK4, FK5, Latitude, Longitude, SkyCoord
from astropy.time import Time
from astropy.wcs import WCS


def numbers(name, values):
    """`values` on one line."""
    print(name, *(float(value) for value in values))


def flags(name, values):
    """The `bool`s `values` as 0 and 1."""
    print(name, *(int(value) for value in np.atleast_1d(values)))


angles = Angle(np.array([10.5, -20.25, 0.001, 370.0]) * u.deg)
latitudes = Latitude(np.array([10.5, -20.25, 0.001, 89.0]) * u.deg)
longitudes = Longitude(np.array([10.5, -20.25, 0.001, 370.0]) * u.deg)
for name, some in (("angle", angles), ("latitude", latitudes), ("longitude", longitudes)):
    print(name, len(some), float(some[1].degree), float(some[-1].degree))
    numbers("range", some[1:3].degree)
    numbers("mask", some[some > 5.0 * u.deg].degree)
    numbers("places", some[np.array([3, 0])].degree)
    numbers("arcmin", some.arcmin)
    numbers("arcsec", some.to(u.arcsec).value)
    numbers("radians", some.to_value(u.rad))
    print("one", float(some[0].arcmin), float(some[0].arcsec), float(some[0].to_value(u.mas)))
    flags("below", some < 600.0 * u.arcmin)
    flags("at most", some <= 10.5 * u.deg)
    flags("above", some > 0.001 * u.deg)
    flags("at least", some >= 0.001 * u.deg)
    flags("one", [some[0] < 11.0 * u.deg, some[0] > 11.0 * u.deg, some[0] <= 10.5 * u.deg,
                  some[0] >= 10.5 * u.deg])
flags("angles", [angles[0] < angles[3], angles[0] > angles[3]])

star = SkyCoord("17h57m48.49803s", "+04d41m36.2072s", pm_ra_cosdec=-802.803 * u.mas / u.yr,
                pm_dec=10362.542 * u.mas / u.yr, radial_velocity=-110.51 * u.km / u.s,
                distance=Distance(parallax=548.31 * u.mas), obstime=Time("J2000"))
numbers("text", [star.ra.degree, star.dec.degree, star.distance.to_value(u.pc),
                 star.pm_ra_cosdec.value, star.pm_dec.value, star.radial_velocity.value])
field = SkyCoord(ra=[10.0, 200.0, 359.99] * u.deg, dec=[-5.0, 60.25, 0.0] * u.deg)
for text in (
    field[0].to_string(), field[1].to_string("hmsdms"), field[1].to_string("dms"),
    field[0].to_string("hmsdms", sep=":", precision=1), field[0].to_string("decimal", precision=3),
    field[1].to_string("hmsdms", sep=" ", precision=0, pad=False), star.to_string("hmsdms"),
    star.galactic.to_string("dms", precision=2),
    *field.to_string("hmsdms"), *field.to_string(), *field.galactic.to_string("dms", precision=1),
):
    print(text)
many = SkyCoord(ra=[10.0, 200.0] * u.deg, dec=[-5.0, 60.25] * u.deg,
                pm_ra_cosdec=[100.0, -50.0] * u.mas / u.yr, pm_dec=[20.0, 3000.0] * u.mas / u.yr,
                obstime=Time(2016.0, format="jyear"))
later = many.apply_space_motion(new_obstime=Time("2026-06-01"))
numbers("later", [*later.ra.degree, *later.dec.degree])
when = Time("2026-12-24 05:00:00")
numbers("equinox", many.transform_to(FK5(equinox=when)).ra.degree)
numbers("equinox", many.transform_to(FK4(equinox=Time("B1975"))).ra.degree)
numbers("parallax", [star.distance.parallax.to_value(u.mas),
                     *Distance([10.0, 2.5], u.kpc).parallax.to_value(u.mas)])
numbers("light years", Distance([10.0, 2.5], u.kpc).to_value(u.lyr))

w = WCS(naxis=2)
w.wcs.ctype = ["GLON-SIN", "GLAT-SIN"]
w.wcs.cdelt = [-10.0, 10.0]
w.wcs.crpix = [1.0, 1.0]
seen = w.pixel_to_world([0.0, 2.0, 20.0], [0.0, 1.0, 0.0])
numbers("pixels", [*seen.l.degree, *seen.b.degree])
numbers("pixel", [w.pixel_to_world(2, 1).l.degree])
