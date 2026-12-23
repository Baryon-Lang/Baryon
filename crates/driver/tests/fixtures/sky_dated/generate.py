"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_dated.rs`.

Run it in this directory with AstroPy 8.0.2 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL
AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from `astropy-iers-data`'s
`finals2000A.all`, the file the release's table is made from, with downloads off.

It picks times and positions with a fixed seed, writes a Baryon program that takes each
position, with and without a distance, from ICRS into `GCRS` and `CIRS` and back, between
`GCRS` and `CIRS` at the same and at other times, between both and `AltAz`, from Galactic
coordinates into both and back, into an `AltAz` frame that leaves out the air, which then
takes the air of the `AltAz` frame the position came through, as a `CIRS` frame takes its
place, and compares positions in `CIRS`, and writes what AstroPy
prints for the same calls, every float as its shortest round-trip text, so the test checks
each digit.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import random
import warnings

import astropy.units as u
from astropy.coordinates import CIRS, GCRS, AltAz, EarthLocation, SkyCoord
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(5252)
program = [
    '"""Written by generate.py: sky coordinates in GCRS and CIRS, compared with AstroPy 8.0.2."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import AltAz, CIRS, EarthLocation, GCRS, SkyCoord",
    "from astrobaryon.time import Time",
    "from astrobaryon.utils.iers import IERS_A, IERSRangeError",
    "",
    "",
    "def main() -> Raises[None, OSError | ValueError | IERSRangeError]:",
    "    table = IERS_A.open()",
]
expected = []


def emit(line, output):
    """Adds one statement to the program and the line AstroPy prints for it."""
    program.append("    " + line)
    expected.append(output)


def shortest(value):
    """`value` as Python's `repr` writes a float, as Baryon's `print` does."""
    return repr(float(value))


def lon_lat(coordinate):
    """The longitude and latitude AstroPy gives, in degrees, as one line."""
    spherical = coordinate.spherical
    return f"{shortest(spherical.lon.degree)} {shortest(spherical.lat.degree)}"


def shown(name, coordinate, names=("ra", "dec")):
    """Prints `name`'s angles, and its distance when it has one, as AstroPy gives them."""
    text = lon_lat(coordinate)
    printed = f"{name}.{names[0]}.degree, {name}.{names[1]}.degree"
    if coordinate.spherical.distance.unit != u.one:
        printed += f", {name}.distance"
        text += " " + shortest(coordinate.distance.to_value(u.pc)) + " pc"
    emit(f"print({printed})", text)


def utc_text():
    """A random UTC time from 2000 to 2026 as ISO text with milliseconds."""
    day = Time("2000-01-01 00:00:00") + random.uniform(0.0, 9800.0) * u.day
    return day.iso


def frames(when, other):
    """Adds `gcrs`, `cirs`, `gcrs2` and `cirs2` frames at the UTC texts `when` and `other` to
    the program and returns AstroPy's."""
    program.append(f'    gcrs = GCRS(obstime=Time("{when}"))')
    program.append(f'    cirs = CIRS(obstime=Time("{when}"), table=table)')
    program.append(f'    gcrs2 = GCRS(obstime=Time("{other}"))')
    program.append(f'    cirs2 = CIRS(obstime=Time("{other}"), table=table)')
    return (
        GCRS(obstime=Time(when)),
        CIRS(obstime=Time(when)),
        GCRS(obstime=Time(other)),
        CIRS(obstime=Time(other)),
    )


def star():
    """Adds `here`, a random ICRS position with or without a distance, and returns AstroPy's."""
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-90.0, 90.0)
    distance = random.choice([None, random.uniform(1.3, 5000.0)])
    keywords = f"ra={ra!r} * u.deg, dec={dec!r} * u.deg"
    given = {"ra": ra * u.deg, "dec": dec * u.deg}
    if distance is not None:
        keywords += f", distance={distance!r} * u.pc"
        given["distance"] = distance * u.pc
    program.append(f"    here = SkyCoord({keywords})")
    return SkyCoord(**given)


# ICRS into GCRS and CIRS and back, and between the two at one time and at another.
for index in range(12):
    when = utc_text()
    gcrs, cirs, gcrs2, cirs2 = frames(when, utc_text() if index % 3 else when)
    here = star()
    program.append("    g = here.transform_to(gcrs)")
    program.append("    c = here.transform_to(cirs)")
    g = here.transform_to(gcrs)
    c = here.transform_to(cirs)
    shown("g", g)
    shown("c", c)
    shown("g.icrs", g.icrs)
    shown("c.icrs", c.icrs)
    program.append("    gc = g.transform_to(cirs2)")
    program.append("    cg = c.transform_to(gcrs2)")
    gc = g.transform_to(cirs2)
    cg = c.transform_to(gcrs2)
    shown("gc", gc)
    shown("cg", cg)
    shown("gc.icrs", gc.icrs)
    shown("cg.transform_to(cirs)", cg.transform_to(cirs))
    shown("c.transform_to(gcrs)", c.transform_to(gcrs))
    shown("c.transform_to(cirs2)", c.transform_to(cirs2))
    shown("g.transform_to(gcrs2)", g.transform_to(gcrs2))
    shown("gc.galactic", gc.galactic, ("l", "b"))

PLACES = [
    (-70.73, -29.257, 2400.0),
    (-155.4681, 19.8283, 4160.0),
    (17.8792, 28.7569, 2396.0),
]

# CIRS and GCRS to and from AltAz, and Galactic positions into GCRS and CIRS.
for index in range(9):
    lon, lat, height = PLACES[index % len(PLACES)]
    when = utc_text()
    gcrs, cirs, gcrs2, cirs2 = frames(when, utc_text())
    place = EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)
    program.append(
        f"    place = EarthLocation.from_geodetic({lon!r} * u.deg, {lat!r} * u.deg, "
        + f"{height!r} * u.m)"
    )
    air = {}
    air_text = ""
    if index % 2:
        air = {"pressure": 1013.25 * u.hPa, "temperature": 10.0 * u.deg_C}
        air_text = ", pressure=1013.25 * u.hPa, temperature=10.0 * u.deg_C"
    seen = AltAz(obstime=Time(when), location=place, **air)
    program.append(
        f'    there = AltAz(obstime=Time("{when}"), location=place, table=table{air_text})'
    )
    here = star()
    program.append("    c = here.transform_to(cirs)")
    program.append("    g = here.transform_to(gcrs2)")
    c = here.transform_to(cirs)
    g = here.transform_to(gcrs2)
    up = c.transform_to(seen)
    program.append("    up = c.transform_to(there)")
    shown("up", up, ("az", "alt"))
    shown("g.transform_to(there)", g.transform_to(seen), ("az", "alt"))
    shown("up.transform_to(cirs)", up.transform_to(cirs))
    shown("up.transform_to(cirs2)", up.transform_to(cirs2))
    shown("up.transform_to(gcrs)", up.transform_to(gcrs))
    # A CIRS frame takes the place of the AltAz frame, and steps to GCRS through a GCRS there.
    shown("up.transform_to(cirs).transform_to(gcrs2)", up.transform_to(cirs).transform_to(gcrs2))
    shown("up.transform_to(gcrs).transform_to(cirs2)", up.transform_to(gcrs).transform_to(cirs2))
    # Air left out of a frame is the air of the AltAz frame the coordinate came through.
    lon2, lat2, height2 = PLACES[(index + 1) % len(PLACES)]
    place2 = EarthLocation.from_geodetic(lon2 * u.deg, lat2 * u.deg, height2 * u.m)
    program.append(
        f"    place = EarthLocation.from_geodetic({lon2!r} * u.deg, {lat2!r} * u.deg, "
        + f"{height2!r} * u.m)"
    )
    later = utc_text()
    program.append(f'    later = AltAz(obstime=Time("{later}"), location=place, table=table)')
    program.append(
        f'    warm = AltAz(obstime=Time("{later}"), location=place, table=table, '
        + "temperature=25.0 * u.deg_C)"
    )
    seen2 = AltAz(obstime=Time(later), location=place2)
    warm = AltAz(obstime=Time(later), location=place2, temperature=25.0 * u.deg_C)
    shown("up.transform_to(later)", up.transform_to(seen2), ("az", "alt"))
    shown("up.transform_to(warm)", up.transform_to(warm), ("az", "alt"))
    shown("up.icrs.transform_to(later)", up.icrs.transform_to(seen2), ("az", "alt"))
    l = random.uniform(0.0, 360.0)
    b = random.uniform(-90.0, 90.0)
    galactic = SkyCoord(l=l * u.deg, b=b * u.deg, frame="galactic")
    program.append(f'    here = SkyCoord(l={l!r} * u.deg, b={b!r} * u.deg, frame="galactic")')
    shown("here.transform_to(gcrs)", galactic.transform_to(gcrs))
    shown("here.transform_to(cirs)", galactic.transform_to(cirs))
    shown("here.transform_to(cirs).galactic", galactic.transform_to(cirs).galactic, ("l", "b"))

# Separations and position angles in CIRS and GCRS, and a position moved into its own frame.
for index in range(6):
    when = utc_text()
    gcrs, cirs, gcrs2, cirs2 = frames(when, utc_text())
    first = (random.uniform(0.0, 360.0), random.uniform(-90.0, 90.0))
    second = (random.uniform(0.0, 360.0), random.uniform(-90.0, 90.0))
    one = SkyCoord(ra=first[0] * u.deg, dec=first[1] * u.deg)
    two = SkyCoord(ra=second[0] * u.deg, dec=second[1] * u.deg).transform_to(gcrs2)
    two = two.transform_to(cirs)
    program.append(f"    one = SkyCoord(ra={first[0]!r} * u.deg, dec={first[1]!r} * u.deg)")
    program.append(
        f"    two = SkyCoord(ra={second[0]!r} * u.deg, dec={second[1]!r} * u.deg)"
        + ".transform_to(gcrs2).transform_to(cirs)"
    )
    emit(
        "print(two.separation(one).degree, two.position_angle(one).degree)",
        f"{shortest(two.separation(one).degree)} {shortest(two.position_angle(one).degree)}",
    )
    emit(
        "print(one.separation(two).degree, one.position_angle(two).degree)",
        f"{shortest(one.separation(two).degree)} {shortest(one.position_angle(two).degree)}",
    )
    shown("two.transform_to(cirs)", two.transform_to(cirs))
    emit("print(two.frame_name)", "cirs")

with open("main.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(expected) + "\n")
