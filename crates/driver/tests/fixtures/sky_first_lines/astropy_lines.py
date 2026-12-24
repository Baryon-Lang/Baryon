"""What `main.byn` prints, from AstroPy 8.0.3: `python astropy_lines.py > expected.txt`.

Each line here is the line of the same place in `main.byn`, written the same way.
"""

import numpy as np
from astropy import units as u
from astropy.coordinates import Angle, EarthLocation, Latitude, Longitude, SkyCoord
from astropy.time import Time

inf = np.inf
nan = np.nan


def show(*values):
    """Prints `values` with one space between, numbers as Python's shortest text for them."""
    print(*[float(v) if isinstance(v, np.floating) else v for v in values])


def numbers():
    """Two numbers, in each form `unit=` takes. AstroPy wants the units of a distance there too."""
    for c in [
        SkyCoord(ra=10.684, dec=41.269, unit="deg"),
        SkyCoord(10.684, 41.269, unit="deg"),
        SkyCoord(10.684, 41.269, unit="hourangle,deg"),
        SkyCoord(10.684, 41.269, unit="hourangle, deg"),
        SkyCoord(1.684, 0.269, unit="rad"),
        SkyCoord(1.684, 0.269, unit="radian"),
        SkyCoord(1.684, 4.269, unit="hourangle"),
        SkyCoord(-10.684, -41.269, unit="deg"),
        SkyCoord(ra=10, dec=41, unit="deg"),
        SkyCoord(10.684, 41.269, unit="deg", frame="fk5", equinox="J2010"),
    ]:
        show(c.ra.degree, c.dec.degree)
    near = SkyCoord(10.684 * u.deg, 41.269 * u.deg, distance=778.0 * u.kpc)
    show(near.distance.to(u.kpc).value)
    galactic = SkyCoord(121.17, -21.57, unit="deg", frame="galactic")
    show(galactic.l.degree, galactic.b.degree)
    ras = np.array([10.0, 20.5, 359.25])
    decs = np.array([-30.0, 0.0, 45.125])
    for many in [
        SkyCoord(ra=ras, dec=decs, unit="deg"),
        SkyCoord(ras, decs, unit="deg"),
        SkyCoord(ras / 15.0, decs, unit="hourangle,deg"),
    ]:
        for one in many:
            show(one.ra.degree, one.dec.degree)


def texts():
    """Text, in one piece or two, with its units or with `unit=`."""
    for c in [
        SkyCoord("10 41 03", "41 16 09", unit="hourangle,deg"),
        SkyCoord("10:41:03", "-41:16:09.5", unit="hourangle,deg"),
        SkyCoord("10.5", "41.25", unit="deg"),
        SkyCoord("10 41 03 +41 16 09", unit="hourangle,deg"),
        SkyCoord("10 41 03 -41 16 09", unit="hourangle,deg"),
        SkyCoord("10:41:03 +41:16:09", unit="hourangle,deg"),
        SkyCoord("10:41:03+41:16:09", unit="hourangle,deg"),
        SkyCoord("10h41m03s +41d16m09s"),
        SkyCoord("10h41m03s-41d16m09s"),
        SkyCoord("0h42m44.3s", "+41d16m09s"),
        SkyCoord(ra="0h42m44.3s", dec="+41d16m09s"),
        SkyCoord("10.5 41.25", unit="deg"),
        SkyCoord("10.5 -41.25", unit="deg"),
        SkyCoord("10 41 -41 16", unit="hourangle,deg"),
        SkyCoord("J103203.5+411609.7", unit="hourangle,deg"),
        SkyCoord("J103203-411609", unit="hourangle,deg"),
        SkyCoord("J1032003.5-411609.75", unit="deg"),
        SkyCoord("10h41m03s +41d16m09s", frame="fk5"),
    ]:
        show(c.ra.degree, c.dec.degree)


def parts():
    """The hours or degrees, minutes and seconds of angles of either sign."""
    c = SkyCoord(10.684, -0.269, unit="deg")
    show(c.ra.hms.h, c.ra.hms.m, c.ra.hms.s)
    show(c.ra.dms.d, c.ra.dms.m, c.ra.dms.s)
    show(c.dec.dms.d, c.dec.dms.m, c.dec.dms.s)
    signed = c.dec.signed_dms
    show(signed.sign, signed.d, signed.m, signed.s)
    show(c.ra.hms[0], c.ra.hms[1], c.ra.hms[2], c.ra.hms[-1])
    show(c.dec.dms[0], c.dec.signed_dms[0])
    for value in [0.0, -0.0, 10.5, -3.5, 359.999999999, 1.0 / 3.0, -90.0, 1.0e-9, 720.25]:
        angle = Angle(value, "deg")
        show(angle.hms.h, angle.hms.m, angle.hms.s)
        show(angle.dms.d, angle.dms.m, angle.dms.s)
        show(angle.signed_dms.sign, angle.signed_dms.d, angle.signed_dms.m, angle.signed_dms.s)
    for angle in [Angle(nan, "deg"), Angle(inf, "deg"), Angle(-inf, "deg")]:
        show(angle.dms.d, angle.dms.m, angle.dms.s)
        show(angle.signed_dms.sign, angle.signed_dms.d)
    show(Longitude(-1.25, "hourangle").hms.h, Longitude(-1.25, "hourangle").hms.m)
    show(Latitude(-1.25, "rad").dms.d, Latitude(-1.25, "rad").dms.m, Latitude(-1.25, "rad").dms.s)
    many = Angle(np.array([10.684, -0.269, 200.0]), "deg")
    for i in range(3):
        show(many.hms.h[i], many.hms.m[i], many.hms.s[i])
        show(many.dms.d[i], many.dms.m[i], many.dms.s[i])
        signs = many.signed_dms
        show(signs.sign[i], signs.d[i], signs.m[i], signs.s[i])


def places():
    """A place on the Earth by longitude, latitude and height, in any order."""
    for site in [
        EarthLocation(lat=30.0 * u.deg, lon=-100.0 * u.deg, height=1000.0 * u.m),
        EarthLocation(lat=30.0 * u.deg, lon=-100.0 * u.deg),
        EarthLocation(lon=-6.5 * u.hourangle, lat=0.5 * u.rad, height=2500.0 * u.m),
        EarthLocation(-70.8 * u.deg, -30.2 * u.deg, 2241.4 * u.m),
        EarthLocation.from_geodetic(lat=30.0 * u.deg, lon=-100.0 * u.deg, ellipsoid="GRS80"),
        EarthLocation(1814985.3 * u.m, -5213916.8 * u.m, -3187738.1 * u.m),
    ]:
        show(site.x.to_value(u.m), site.y.to_value(u.m), site.z.to_value(u.m))


def main():
    """Prints every line."""
    numbers()
    texts()
    parts()
    places()
    now = Time.now()
    show(now.format, now.scale, bool(now > Time("2026-12-01")))
    show(bool((Time.now() - now).sec < 60.0), len(now.iso))


main()
