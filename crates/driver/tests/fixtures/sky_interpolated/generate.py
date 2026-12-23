"""Writes `main.byn` and `expected.txt`, the program and output of the interpolated-transform
test in `../../build/sky_interpolated.rs` (roadmap 4.2.4.6).

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL
AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from `astropy-iers-data`'s
`finals2000A.all`, the file the release's table is made from, with downloads off.

It picks 60 positions and 60 different times over five hours with a fixed seed. The program moves
them from ICRS into `GCRS`, `CIRS`, `ITRS` and `AltAz` with refraction, with and without a
distance (`ITRS` with one, as its x, y and z), and back, each at its own time, with
`erfa_astrom=` an interpolator of 300 s; then the same at times in TT, from `GCRS` into `AltAz`, from `AltAz` into FK5, at one
time for all, one position alone, and the Moon from `get_body` seen from a site. AstroPy does
the same under `erfa_astrom.set(ErfaAstromInterpolator(300 * u.s))`. Each line is a longitude
and a latitude in degrees, and a distance or an x, y and z in parsecs with `pc`, as shortest
round-trip text.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import random
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import CIRS, FK5, GCRS, ICRS, ITRS, AltAz, EarthLocation, SkyCoord
from astropy.coordinates import get_body
from astropy.coordinates.erfa_astrom import ErfaAstromInterpolator, erfa_astrom
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(4246)

N = 60
lon = [random.uniform(0.0, 360.0) for _ in range(N)]
lat = [random.uniform(-90.0, 90.0) for _ in range(N)]
distance = [random.uniform(1.0, 5000.0) for _ in range(N)]
offsets = sorted(random.uniform(0.0, 5.0 / 24.0) for _ in range(N))
times = Time("2025-03-01 01:00:00") + np.array(offsets) * u.day
site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)


def literal(values):
    """`values` as a Baryon list display of floats, each as Python's `repr` writes it."""
    return "[" + ", ".join(repr(float(v)) for v in values) + "]"


def rows(name, coordinate):
    """`name`, then one line for each position: longitude and latitude in degrees, and the
    distance in parsecs when it has one."""
    spherical = coordinate.spherical
    lons = np.atleast_1d(spherical.lon.degree)
    lats = np.atleast_1d(spherical.lat.degree)
    has_distance = coordinate.distance.unit != u.dimensionless_unscaled
    out = [name]
    for i in range(len(lons)):
        line = f"{float(lons[i])!r} {float(lats[i])!r}"
        if has_distance:
            line += f" {float(np.atleast_1d(coordinate.distance.to_value(u.pc))[i])!r} pc"
        out.append(line)
    return out


air = {"pressure": 1013.25 * u.hPa, "temperature": 10.0 * u.deg_C}
when = Time("2025-03-01 01:02:03")
stars = SkyCoord(ra=lon * u.deg, dec=lat * u.deg)
far = SkyCoord(ra=lon * u.deg, dec=lat * u.deg, distance=distance * u.pc)
expected = []
with erfa_astrom.set(ErfaAstromInterpolator(300 * u.s)):
    for label, start in [("direction", stars), ("distance", far)]:
        for frame in [GCRS(obstime=times), CIRS(obstime=times), ITRS(obstime=times),
                      AltAz(obstime=times, location=site, **air)]:
            if label == "direction" and frame.name == "itrs":
                continue
            moved = start.transform_to(frame)
            if frame.name == "itrs":
                expected.append("itrs x, y and z")
                expected += [f"{float(x)!r} {float(y)!r} {float(z)!r} pc" for x, y, z in
                             zip(moved.x.value, moved.y.value, moved.z.value)]
            else:
                expected += rows(f"{frame.name} {label}", moved)
            expected += rows(f"{frame.name} back", moved.transform_to(ICRS()))
    observed = AltAz(obstime=times, location=site, **air)
    expected += rows("altaz at times in tt",
                     stars.transform_to(AltAz(obstime=times.tt, location=site, **air)))
    expected += rows("gcrs to altaz", far.transform_to(GCRS(obstime=times)).transform_to(observed))
    expected += rows("altaz to fk5", stars.transform_to(observed).transform_to(FK5()))
    at_once = AltAz(obstime=when, location=site, **air)
    expected += rows("altaz at one time", stars.transform_to(at_once))
    expected += rows("back from one time", stars.transform_to(at_once).transform_to(ICRS()))
    alone = SkyCoord(ra=lon[0] * u.deg, dec=lat[0] * u.deg)
    expected += rows("one position", alone.transform_to(at_once))
    expected += rows("one position back", alone.transform_to(at_once).transform_to(ICRS()))
moon = get_body("moon", when, site)
with erfa_astrom.set(ErfaAstromInterpolator(300 * u.s)):
    expected += rows("moon to altaz", moon.transform_to(at_once))

program = f'''"""Written by generate.py: transforms with `erfa_astrom=` beside AstroPy 8.0.3's under
its `ErfaAstromInterpolator`."""

from astrobaryon import units as u
from astrobaryon.coordinates import AltAz, CIRS, EarthLocation, FK5, GCRS, ICRS, ITRS, SkyCoord
from astrobaryon.coordinates import get_body
from astrobaryon.coordinates.erfa_astrom import ErfaAstromInterpolator
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError
from math import isnan


def shown(
    name: str, lon: Array[f64, 1], lat: Array[f64, 1], distance: Array[f64, 1],
) -> None:
    """Prints `name`, then each position in degrees, with its distance when it has one."""
    print(name)
    for i in range(lon.shape[0]):
        if isnan(distance[i]):
            print(lon[i], lat[i])
        else:
            print(lon[i], lat[i], distance[i], "pc")


def equatorial(name: str, c: SkyCoord[Array[f64, 1]]) -> None:
    """Prints positions in a frame of right ascensions and declinations."""
    shown(name, c.ra.degree, c.dec.degree, c.distance.value)


def horizontal(name: str, c: SkyCoord[Array[f64, 1]]) -> None:
    """Prints positions in `AltAz`."""
    shown(name, c.az.degree, c.alt.degree, c.distance.value)


def each_frame(
    label: str, start: SkyCoord[Array[f64, 1]], times: Time[Array[f64, 1]],
    observed: AltAz[Array[f64, 1]], by: ErfaAstromInterpolator,
) -> Raises[None, OSError | ValueError | IERSRangeError]:
    """Moves `start` into each frame at `times` and back, and prints both."""
    gcrs = start.transform_to(GCRS(obstime=times), erfa_astrom=by)
    equatorial("gcrs " + label, gcrs)
    equatorial("gcrs back", gcrs.transform_to(ICRS(), erfa_astrom=by))
    cirs = start.transform_to(CIRS(obstime=times), erfa_astrom=by)
    equatorial("cirs " + label, cirs)
    equatorial("cirs back", cirs.transform_to(ICRS(), erfa_astrom=by))
    if label == "distance":
        itrs = start.transform_to(ITRS(obstime=times), erfa_astrom=by)
        print("itrs x, y and z")
        x = itrs.x.value
        y = itrs.y.value
        z = itrs.z.value
        for i in range(x.shape[0]):
            print(x[i], y[i], z[i], "pc")
        equatorial("itrs back", itrs.transform_to(ICRS(), erfa_astrom=by))
    altaz = start.transform_to(observed, erfa_astrom=by)
    horizontal("altaz " + label, altaz)
    equatorial("altaz back", altaz.transform_to(ICRS(), erfa_astrom=by))


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    """Moves the positions through each frame and prints them."""
    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
    jd1 = Array({literal(times.jd1)})
    jd2 = Array({literal(times.jd2)})
    lon = Array({literal(lon)})
    lat = Array({literal(lat)})
    distance = Array({literal(distance)})
    times = Time(jd1, jd2, format="jd", scale="utc")
    when = Time("2025-03-01 01:02:03")
    stars = SkyCoord(ra=lon * u.deg, dec=lat * u.deg)
    far = SkyCoord(ra=lon * u.deg, dec=lat * u.deg, distance=distance * u.pc)
    by = ErfaAstromInterpolator(300 * u.s)
    pressure = 1013.25 * u.hPa
    warmth = 10.0 * u.deg_C
    observed = AltAz(obstime=times, location=site, pressure=pressure, temperature=warmth)
    each_frame("direction", stars, times, observed, by)
    each_frame("distance", far, times, observed, by)
    in_tt = AltAz(obstime=times.tt, location=site, pressure=pressure, temperature=warmth)
    horizontal("altaz at times in tt", stars.transform_to(in_tt, erfa_astrom=by))
    gcrs = far.transform_to(GCRS(obstime=times), erfa_astrom=by)
    horizontal("gcrs to altaz", gcrs.transform_to(observed, erfa_astrom=by))
    seen = stars.transform_to(observed, erfa_astrom=by)
    equatorial("altaz to fk5", seen.transform_to(FK5(), erfa_astrom=by))
    at_once = AltAz(obstime=when, location=site, pressure=pressure, temperature=warmth)
    together = stars.transform_to(at_once, erfa_astrom=by)
    horizontal("altaz at one time", together)
    equatorial("back from one time", together.transform_to(ICRS(), erfa_astrom=by))
    alone = SkyCoord(ra=lon[0] * u.deg, dec=lat[0] * u.deg).transform_to(at_once, erfa_astrom=by)
    print("one position")
    print(alone.az.degree, alone.alt.degree)
    back = alone.transform_to(ICRS(), erfa_astrom=by)
    print("one position back")
    print(back.ra.degree, back.dec.degree)
    moon = get_body("moon", when, site).transform_to(at_once, erfa_astrom=by)
    print("moon to altaz")
    print(moon.az.degree, moon.alt.degree, moon.distance.value, "pc")
'''
with open("main.byn", "w") as handle:
    handle.write(program)
with open("expected.txt", "w") as handle:
    handle.write("\n".join(expected) + "\n")
