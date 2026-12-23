"""Writes `expected.txt`, what `main.byn` must print: positions made from `Longitude`s,
`Latitude`s and arrays of `Angle`s, in Galactic coordinates (roadmap 4.2.4.14).

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned off,
as `../sky_coord/generate.py` explains:
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py > expected.txt`. Each
angle is in degrees, the unit `SkyCoord` holds; AstroPy keeps hours and radians as given, which can
change the last bit.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import numpy as np
from astropy import units as u
from astropy.coordinates import Angle, Latitude, Longitude, SkyCoord


def show(name, c):
    """Prints a position's Galactic longitude and latitude."""
    print(name, float(c.galactic.l.degree), float(c.galactic.b.degree))


def show_many(name, c):
    """Prints each of an array of positions."""
    for l, b in zip(c.galactic.l.degree, c.galactic.b.degree):
        print(name, float(l), float(b))


def one():
    """Single positions, each keyword and frame."""
    lon, lat = Longitude(370.25, "deg"), Latitude(-5.5, "deg")
    show("pair", SkyCoord(lon, lat))
    show("fk5", SkyCoord(lon, lat, frame="fk5", equinox="J1975"))
    show("angles", SkyCoord(Angle("10d15m"), Angle("-5d30m"), distance=3.0 * u.pc))
    rate = u.mas / u.yr
    c = SkyCoord(ra=lon, dec=lat, distance=3.0 * u.pc, pm_ra_cosdec=3.0 * rate, pm_dec=-2.0 * rate)
    show("named", c)
    print(*(f"{v.value:.9f}" for v in (c.pm_ra_cosdec, c.pm_dec, c.distance)))
    print(float(SkyCoord(ra=lon, dec=lat, radial_velocity=7.0 * u.km / u.s).radial_velocity.value))
    show("round", SkyCoord(ra=c.ra, dec=c.dec))
    g = c.galactic
    show("galactic", SkyCoord(l=g.l, b=g.b, frame="galactic"))
    show("in order", SkyCoord(g.l, g.b, frame="galactic"))
    e = c.barycentricmeanecliptic
    show("ecliptic", SkyCoord(lon=e.lon, lat=e.lat, frame="barycentricmeanecliptic"))
    s = c.supergalactic
    show("supergalactic", SkyCoord(sgl=s.sgl, sgb=s.sgb, frame="supergalactic"))


def many():
    """Arrays of positions."""
    k = np.arange(24)
    lons, lats = 17.375 * k - 40.0, 7.25 * k - 83.5
    ras, decs = Angle(lons, "deg"), Angle(lats, "deg")
    c = SkyCoord(ras, decs)
    show_many("angles", c)
    show_many("fk4", SkyCoord(ras, decs, frame="fk4", distance=(lats + 100.0) * u.pc))
    show_many("lonlat", SkyCoord(Longitude(lons, "deg"), Latitude(lats, "deg")))
    show_many("named", SkyCoord(ra=c.ra, dec=c.dec, frame="fk5", equinox="J2015.5"))
    g = c.galactic
    show_many("galactic", SkyCoord(l=g.l, b=g.b, frame="galactic"))
    e = c.barycentricmeanecliptic
    show_many("ecliptic", SkyCoord(lon=e.lon, lat=e.lat, frame="barycentricmeanecliptic"))


def refused():
    """The errors, each with AstroPy's message."""
    lon, lat = Longitude(10.0, "deg"), Latitude(5.0, "deg")
    three = Angle([1.0, -2.0, 95.0], "deg")
    for make in (
        lambda: SkyCoord(three, Angle([1.0, 2.0], "deg")),
        lambda: SkyCoord(three, three),
        lambda: SkyCoord(ra=lon, dec=lat, frame="galactic"),
        lambda: SkyCoord(lon, lat, distance=-1.0 * u.pc),
    ):
        try:
            make()
        except ValueError as error:
            print(error)


one()
many()
refused()
