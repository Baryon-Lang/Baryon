"""Writes `main.byn` and `expected.txt`, the program and output of the catalog matching test
in `../../build/sky_match.rs` (roadmap 4.2.4.5).

Run it in this directory with AstroPy 8.0.3, SciPy 1.18.1 and NumPy 2.5, with NumPy's AVX-512
code turned off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4
AVX512_ICL AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from
`astropy-iers-data`'s `finals2000A.all`, the file the release's table is made from, with
downloads off.

It picks 300 positions and a catalog of 500 with a fixed seed, spread evenly over the sky,
with distances for the cases that use them, and writes a program that matches and searches
them as AstroPy's `match_to_catalog_sky` and `search_around_sky` do: in one frame, across the
galactic frame, FK5 with and without distances, GCRS and `AltAz`, the frames of roadmap 4.2.4.9
(FK4, Supergalactic, the true ecliptics, HCRS and Galactocentric), with rows that lack a
distance, the first among them, with a second neighbour, with limits per position, for one
position, through the module functions, and the errors
AstroPy raises. Each match prints the index, the angle in degrees and the distance in parsecs,
each number as shortest round-trip text. Where a side has no distance AstroPy gives the chord
between unit vectors as a dimensionless quantity, which AstroBaryon gives as NaN parsecs; the
expected output says `nan` there.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import math
import random
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import (
    FK4, FK5, GCRS, HCRS, AltAz, BarycentricTrueEcliptic, EarthLocation, Galactocentric,
    GeocentricTrueEcliptic, SkyCoord, Supergalactic, match_coordinates_sky, search_around_sky,
)
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(4245)


def sky(n):
    """`n` positions spread evenly over the sphere, and a distance each."""
    lon = [random.uniform(0.0, 360.0) for _ in range(n)]
    lat = [math.degrees(math.asin(random.uniform(-1.0, 1.0))) for _ in range(n)]
    far = [random.uniform(1.0, 5000.0) for _ in range(n)]
    return lon, lat, far


LON, LAT, FAR = sky(300)
CLON, CLAT, CFAR = sky(500)
GAPS = [math.nan if i % 7 == 0 else far for i, far in enumerate(FAR[:60])]
CGAPS = [math.nan if i % 9 == 0 else far for i, far in enumerate(CFAR)]
LIMITS = [random.uniform(0.5, 6.0) for _ in range(300)]
WHEN = Time("2025-03-01 01:00:00")
SITE = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)


def literal(values):
    """`values` as a Baryon list display of floats, each as Python's `repr` writes it."""
    return "[" + ", ".join(repr(float(v)) for v in values) + "]"


def number(value):
    """A number as Baryon prints it: shortest round-trip text, `nan` for NaN."""
    return "nan" if math.isnan(value) else repr(float(value))


def matches(name, idx, d2d, d3d):
    """The name, then one line per position: index, angle in degrees, distance in parsecs."""
    lines = [name]
    parsecs = d3d.to_value(u.pc) if d3d.unit != u.one else np.full(np.shape(idx), np.nan)
    for i, at in enumerate(np.atleast_1d(idx)):
        lines.append(f"{at} {number(np.atleast_1d(d2d.degree)[i])} "
                     f"{number(np.atleast_1d(parsecs)[i])}")
    return lines


def pairs(name, found):
    """The name, then one line per pair: both indices, angle in degrees, distance in pc. The
    pairs of each first index are put in rising order of the second, AstroBaryon's order:
    AstroPy gives them in that order for one limit, and for a limit per position in the order
    SciPy's `query_ball_point` meets them, which comes from the C++ library's partition."""
    one, two, d2d, d3d = found
    parsecs = d3d.to_value(u.pc) if d3d.unit != u.one else np.full(len(one), np.nan)
    order = np.lexsort((two, one))
    one, two, d2d, parsecs = one[order], two[order], d2d[order], parsecs[order]
    lines = [f"{name} {len(one)}"]
    for k in range(len(one)):
        lines.append(f"{one[k]} {two[k]} {number(d2d.degree[k])} {number(parsecs[k])}")
    return lines


def error(name, action):
    """The name and the error `action` raises, as `Kind: message`."""
    try:
        action()
    except (ValueError, IndexError) as raised:
        return [f"{name} {type(raised).__name__}: {raised}"]
    raise AssertionError(name)


c = SkyCoord(ra=LON * u.deg, dec=LAT * u.deg)
cat = SkyCoord(ra=CLON * u.deg, dec=CLAT * u.deg)
cd = SkyCoord(ra=LON * u.deg, dec=LAT * u.deg, distance=FAR * u.pc)
catd = SkyCoord(ra=CLON * u.deg, dec=CLAT * u.deg, distance=CFAR * u.pc)
galactic = SkyCoord(l=LON * u.deg, b=LAT * u.deg, frame="galactic")
fk5 = cat.transform_to(FK5(equinox="J1975"))
fk5d = catd.transform_to(FK5(equinox="J1975"))
gcrs = catd.transform_to(GCRS(obstime=WHEN))
altaz = cat.transform_to(AltAz(obstime=WHEN, location=SITE))
one = SkyCoord(ra=LON[0] * u.deg, dec=LAT[0] * u.deg)
few = SkyCoord(ra=LON[:60] * u.deg, dec=LAT[:60] * u.deg)
fewd = SkyCoord(ra=LON[:60] * u.deg, dec=LAT[:60] * u.deg, distance=FAR[:60] * u.pc)
nan_cat = SkyCoord(ra=[1.0, float("nan"), 3.0] * u.deg, dec=[0.0, 1.0, 2.0] * u.deg)
small = SkyCoord(ra=[1.0, 2.0, 3.0] * u.deg, dec=[0.0, 1.0, 2.0] * u.deg)
empty = SkyCoord(ra=[] * u.deg, dec=[] * u.deg)

expected = []
expected += matches("icrs", *c.match_to_catalog_sky(cat))
expected += matches("second", *cat.match_to_catalog_sky(cat, 2))
expected += matches("distance", *cd.match_to_catalog_sky(catd))
expected += matches("galactic", *galactic.match_to_catalog_sky(cat))
expected += matches("fk5", *c.match_to_catalog_sky(fk5))
expected += matches("fk5 distance", *cd.match_to_catalog_sky(fk5d))
expected += matches("gcrs", *cd.match_to_catalog_sky(gcrs))
expected += matches("altaz", *c.match_to_catalog_sky(altaz))
expected += matches("one", *one.match_to_catalog_sky(cat))
expected += matches("one third", *one.match_to_catalog_sky(cat, 3))
expected += matches("function", *match_coordinates_sky(c, cat))
expected += pairs("search", cat.search_around_sky(c, 4.0 * u.deg))
expected += pairs("limits", cat.search_around_sky(c, LIMITS * u.deg))
expected += pairs("search distance", catd.search_around_sky(cd, 4.0 * u.deg))
expected += pairs("search fk5", fk5d.search_around_sky(cd, 4.0 * u.deg))
expected += pairs("search function", search_around_sky(c, galactic, 3.0 * u.deg))
in_fk4 = cat.transform_to(FK4(equinox="B1950", obstime=WHEN))
expected += matches("fk4", *few.match_to_catalog_sky(in_fk4))
expected += pairs("search fk4", in_fk4.search_around_sky(few, 4.0 * u.deg))
in_fk4_distance = catd.transform_to(FK4(equinox="B1975"))
expected += matches("fk4 distance", *fewd.match_to_catalog_sky(in_fk4_distance))
expected += pairs("search fk4 distance", in_fk4_distance.search_around_sky(fewd, 4.0 * u.deg))
in_supergalactic = cat.transform_to(Supergalactic())
expected += matches("supergalactic", *few.match_to_catalog_sky(in_supergalactic))
expected += pairs("search supergalactic", in_supergalactic.search_around_sky(few, 4.0 * u.deg))
in_true = catd.transform_to(BarycentricTrueEcliptic(equinox="J2015"))
expected += matches("true ecliptic", *fewd.match_to_catalog_sky(in_true))
expected += pairs("search true ecliptic", in_true.search_around_sky(fewd, 4.0 * u.deg))
in_hcrs = catd.transform_to(HCRS(obstime=WHEN))
expected += matches("hcrs", *fewd.match_to_catalog_sky(in_hcrs))
expected += pairs("search hcrs", in_hcrs.search_around_sky(fewd, 4.0 * u.deg))
in_geocentric = catd.transform_to(GeocentricTrueEcliptic(obstime=WHEN))
expected += matches("geocentric ecliptic", *fewd.match_to_catalog_sky(in_geocentric))
expected += pairs("search geocentric ecliptic", in_geocentric.search_around_sky(fewd, 4.0 * u.deg))
in_galactocentric = catd.transform_to(Galactocentric())
expected += matches("galactocentric", *fewd.match_to_catalog_sky(in_galactocentric))
expected += pairs("search galactocentric", in_galactocentric.search_around_sky(fewd, 4.0 * u.deg))
# The first position and catalog row, and a few more, lack a distance (roadmap 1.9.1429).
gaps = SkyCoord(ra=LON[:60] * u.deg, dec=LAT[:60] * u.deg, distance=GAPS * u.pc)
gapscat = SkyCoord(ra=CLON * u.deg, dec=CLAT * u.deg, distance=CGAPS * u.pc)
expected += matches("gaps", *gaps.match_to_catalog_sky(catd))
expected += matches("catalog gaps", *fewd.match_to_catalog_sky(gapscat))
expected += pairs("search gaps", gaps.search_around_sky(catd, 4.0 * u.deg))
expected += pairs("search catalog gaps", gapscat.search_around_sky(fewd, 4.0 * u.deg))
expected += error("empty", lambda: c.match_to_catalog_sky(empty))
expected += error("nan catalog", lambda: small.match_to_catalog_sky(nan_cat))
expected += error("nan match", lambda: nan_cat.match_to_catalog_sky(small))
expected += error("too few", lambda: c.match_to_catalog_sky(small, 4))
expected += error("no neighbour", lambda: c.match_to_catalog_sky(small, 0))
expected += error("nan search", lambda: small.search_around_sky(nan_cat, 1.0 * u.deg))
expected += error("limits", lambda: cat.search_around_sky(c, [1.0, 2.0] * u.deg))

program = f'''"""Written by generate.py: positions matched to a catalog and searched for close
pairs, compared with AstroPy 8.0.3's `match_to_catalog_sky` and `search_around_sky`."""

from astrobaryon import units as u
from astrobaryon.coordinates import (
    FK4, FK5, GCRS, HCRS, AltAz, Angle, BarycentricTrueEcliptic, EarthLocation, Galactocentric,
    GeocentricTrueEcliptic, SkyCoord, Supergalactic, match_coordinates_sky, search_around_sky,
)
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError
from math import nan


def matches(
    name: str,
    found: Owned[tuple[Array[int, 1], Angle[Array[f64, 1]], Quantity[Array[f64, 1], u.pc]]],
):
    """Prints `name`, then each position's index, angle in degrees and distance in parsecs."""
    print(name)
    idx, d2d, d3d = found
    degrees = d2d.degree
    parsecs = d3d.value
    for i in range(idx.shape[0]):
        print(idx[i], degrees[i], parsecs[i])


def pairs(
    name: str,
    found: Owned[tuple[
        Array[int, 1], Array[int, 1], Angle[Array[f64, 1]], Quantity[Array[f64, 1], u.pc]
    ]],
):
    """Prints `name` and the count, then each pair's indices, angle and distance."""
    one, two, d2d, d3d = found
    print(name, one.shape[0])
    degrees = d2d.degree
    parsecs = d3d.value
    for k in range(one.shape[0]):
        print(one[k], two[k], degrees[k], parsecs[k])


def main() -> Raises[None, OSError | ValueError | IndexError | IERSRangeError]:
    """Matches and searches the positions and prints what each finds."""
    lon = Array({literal(LON)})
    lat = Array({literal(LAT)})
    far = Array({literal(FAR)})
    clon = Array({literal(CLON)})
    clat = Array({literal(CLAT)})
    cfar = Array({literal(CFAR)})
    limits = Array({literal(LIMITS)})
    when = Time("2025-03-01 01:00:00")
    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
    c = SkyCoord(ra=lon * u.deg, dec=lat * u.deg)
    cat = SkyCoord(ra=clon * u.deg, dec=clat * u.deg)
    cd = SkyCoord(ra=lon * u.deg, dec=lat * u.deg, distance=far * u.pc)
    catd = SkyCoord(ra=clon * u.deg, dec=clat * u.deg, distance=cfar * u.pc)
    galactic = SkyCoord(l=lon * u.deg, b=lat * u.deg, frame="galactic")
    fk5 = cat.transform_to(FK5(equinox="J1975"))
    fk5d = catd.transform_to(FK5(equinox="J1975"))
    gcrs = catd.transform_to(GCRS(obstime=when))
    altaz = cat.transform_to(AltAz(obstime=when, location=site))
    one = SkyCoord(ra={LON[0]!r} * u.deg, dec={LAT[0]!r} * u.deg)
    few = SkyCoord(ra=lon[0:60] * u.deg, dec=lat[0:60] * u.deg)
    fewd = SkyCoord(ra=lon[0:60] * u.deg, dec=lat[0:60] * u.deg, distance=far[0:60] * u.pc)
    nan_cat = SkyCoord(ra=Array([1.0, nan, 3.0]) * u.deg, dec=Array([0.0, 1.0, 2.0]) * u.deg)
    small = SkyCoord(ra=Array([1.0, 2.0, 3.0]) * u.deg, dec=Array([0.0, 1.0, 2.0]) * u.deg)
    empty = SkyCoord(ra=Array.zeros(0) * u.deg, dec=Array.zeros(0) * u.deg)
    matches("icrs", c.match_to_catalog_sky(cat))
    matches("second", cat.match_to_catalog_sky(cat, 2))
    matches("distance", cd.match_to_catalog_sky(catd))
    matches("galactic", galactic.match_to_catalog_sky(cat))
    matches("fk5", c.match_to_catalog_sky(fk5))
    matches("fk5 distance", cd.match_to_catalog_sky(fk5d))
    matches("gcrs", cd.match_to_catalog_sky(gcrs))
    matches("altaz", c.match_to_catalog_sky(altaz))
    for k in [1, 3]:
        j, angle, length = one.match_to_catalog_sky(cat, k)
        print("one" if k == 1 else "one third")
        print(j, angle.degree, length.value)
    matches("function", match_coordinates_sky(c, cat))
    pairs("search", cat.search_around_sky(c, 4.0 * u.deg))
    pairs("limits", cat.search_around_sky(c, limits * u.deg))
    pairs("search distance", catd.search_around_sky(cd, 4.0 * u.deg))
    pairs("search fk5", fk5d.search_around_sky(cd, 4.0 * u.deg))
    pairs("search function", search_around_sky(c, galactic, 3.0 * u.deg))
    in_fk4 = cat.transform_to(FK4(equinox="B1950", obstime=when))
    matches("fk4", few.match_to_catalog_sky(in_fk4))
    pairs("search fk4", in_fk4.search_around_sky(few, 4.0 * u.deg))
    in_fk4_distance = catd.transform_to(FK4(equinox="B1975"))
    matches("fk4 distance", fewd.match_to_catalog_sky(in_fk4_distance))
    pairs("search fk4 distance", in_fk4_distance.search_around_sky(fewd, 4.0 * u.deg))
    in_supergalactic = cat.transform_to(Supergalactic())
    matches("supergalactic", few.match_to_catalog_sky(in_supergalactic))
    pairs("search supergalactic", in_supergalactic.search_around_sky(few, 4.0 * u.deg))
    in_true = catd.transform_to(BarycentricTrueEcliptic(equinox="J2015"))
    matches("true ecliptic", fewd.match_to_catalog_sky(in_true))
    pairs("search true ecliptic", in_true.search_around_sky(fewd, 4.0 * u.deg))
    in_hcrs = catd.transform_to(HCRS(obstime=when))
    matches("hcrs", fewd.match_to_catalog_sky(in_hcrs))
    pairs("search hcrs", in_hcrs.search_around_sky(fewd, 4.0 * u.deg))
    in_geocentric = catd.transform_to(GeocentricTrueEcliptic(obstime=when))
    matches("geocentric ecliptic", fewd.match_to_catalog_sky(in_geocentric))
    pairs("search geocentric ecliptic", in_geocentric.search_around_sky(fewd, 4.0 * u.deg))
    in_galactocentric = catd.transform_to(Galactocentric())
    matches("galactocentric", fewd.match_to_catalog_sky(in_galactocentric))
    pairs("search galactocentric", in_galactocentric.search_around_sky(fewd, 4.0 * u.deg))
    far[0:60:7] = nan
    cfar[0:500:9] = nan
    gaps = SkyCoord(ra=lon[0:60] * u.deg, dec=lat[0:60] * u.deg, distance=far[0:60] * u.pc)
    gapscat = SkyCoord(ra=clon * u.deg, dec=clat * u.deg, distance=cfar * u.pc)
    matches("gaps", gaps.match_to_catalog_sky(catd))
    matches("catalog gaps", fewd.match_to_catalog_sky(gapscat))
    pairs("search gaps", gaps.search_around_sky(catd, 4.0 * u.deg))
    pairs("search catalog gaps", gapscat.search_around_sky(fewd, 4.0 * u.deg))
    try:
        c.match_to_catalog_sky(empty)
    except ValueError as error:
        print("empty ValueError:", error.message)
    try:
        small.match_to_catalog_sky(nan_cat)
    except ValueError as error:
        print("nan catalog ValueError:", error.message)
    try:
        nan_cat.match_to_catalog_sky(small)
    except ValueError as error:
        print("nan match ValueError:", error.message)
    try:
        c.match_to_catalog_sky(small, 4)
    except IndexError as error:
        print("too few IndexError:", error.message)
    try:
        c.match_to_catalog_sky(small, 0)
    except ValueError as error:
        print("no neighbour ValueError:", error.message)
    try:
        small.search_around_sky(nan_cat, 1.0 * u.deg)
    except ValueError as error:
        print("nan search ValueError:", error.message)
    try:
        cat.search_around_sky(c, Array([1.0, 2.0]) * u.deg)
    except ValueError as error:
        print("limits ValueError:", error.message)
'''
with open("main.byn", "w") as handle:
    handle.write(program)
with open("expected.txt", "w") as handle:
    handle.write("\n".join(expected) + "\n")
