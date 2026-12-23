"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_ephemeris.rs`: sky coordinates moved by frames that take the Earth's place
from a JPL file, which the settings file names.

Run it in this directory with AstroPy 8.0.3, `jplephem` 2.24 and NumPy 2.5, with NumPy's
AVX-512 code turned off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES=
"X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from
`astropy-iers-data`'s `finals2000A.all`, the file the release's table is made from, with
downloads off, and the Earth and the Sun from `../jpl_ephemeris/earth_sun_2025.bsp`, which
covers 2025, through `solar_system_ephemeris.set`.

It picks times in 2025 and positions with a fixed seed, writes a Baryon program that takes
each position, with and without a distance, from ICRS into `GCRS`, `CIRS`, `ITRS` and `AltAz`
and back, an array of positions at a time each into `AltAz`, and stars and bodies through the frames
centred on the Sun or the Earth, FK4 and Galactocentric, and writes what AstroPy
prints for the same calls, every float as its shortest round-trip text. The last line is the
message for a time the file does not cover.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import math
import random
import warnings

import astropy.units as u
from astropy.coordinates import (
    CIRS, FK4, GCRS, HCRS, ITRS, AltAz, EarthLocation, Galactocentric, GeocentricMeanEcliptic,
    GeocentricTrueEcliptic, HeliocentricMeanEcliptic, HeliocentricTrueEcliptic,
    PrecessedGeocentric, SkyCoord, get_body, get_sun, solar_system_ephemeris,
)
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
solar_system_ephemeris.set("../jpl_ephemeris/earth_sun_2025.bsp")
random.seed(2025)
program = [
    '"""Written by generate.py: frames with the Earth from a JPL file, compared with AstroPy'
    + ' 8.0.3."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import AltAz, CIRS, EarthLocation, FK4, GCRS, Galactocentric",
    "from astrobaryon.coordinates import GeocentricMeanEcliptic, GeocentricTrueEcliptic, HCRS",
    "from astrobaryon.coordinates import HeliocentricMeanEcliptic, HeliocentricTrueEcliptic",
    "from astrobaryon.coordinates import ITRS, PrecessedGeocentric, SkyCoord, get_body, get_sun",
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


def shown(name, coordinate, names=("ra", "dec")):
    """Prints `name`'s angles, and its distance when it has one, as AstroPy gives them."""
    spherical = coordinate.spherical
    text = f"{shortest(spherical.lon.degree)} {shortest(spherical.lat.degree)}"
    printed = f"{name}.{names[0]}.degree, {name}.{names[1]}.degree"
    if spherical.distance.unit != u.one:
        printed += f", {name}.distance"
        text += " " + shortest(coordinate.distance.to_value(u.pc)) + " pc"
    emit(f"print({printed})", text)


def xyz(name, coordinate):
    """Prints `name`'s ITRS x, y and z in parsecs when it has a distance, and its unit vector:
    AstroPy's dimensionless x, y and z for a direction, else x, y and z over their length,
    as `../sky_itrs/generate.py` works them."""
    cartesian = coordinate.cartesian
    values = [float(value.value) for value in (cartesian.x, cartesian.y, cartesian.z)]
    if cartesian.x.unit != u.one:
        parsecs = [value.to_value(u.pc) for value in (cartesian.x, cartesian.y, cartesian.z)]
        emit(
            f"print({name}.x, {name}.y, {name}.z)",
            " ".join(shortest(value) + " pc" for value in parsecs),
        )
        length = math.sqrt(values[0] * values[0] + values[1] * values[1] + values[2] * values[2])
        values = [value / length for value in values]
    program.append(f"    ux, uy, uz = {name}.unit_vector")
    emit("print(ux, uy, uz)", " ".join(shortest(value) for value in values))


def utc_text():
    """A random UTC time in 2025 as ISO text with milliseconds."""
    day = Time("2025-01-02 00:00:00") + random.uniform(0.0, 360.0) * u.day
    return day.iso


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


PLACES = [
    (-70.73, -29.257, 2400.0),
    (-155.4681, 19.8283, 4160.0),
    (17.8792, 28.7569, 2396.0),
]

for index in range(12):
    when = utc_text()
    lon, lat, height = PLACES[index % len(PLACES)]
    place = EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)
    program.append(f'    gcrs = GCRS(obstime=Time("{when}"))')
    program.append(f'    cirs = CIRS(obstime=Time("{when}"), table=table)')
    program.append(f'    itrs = ITRS(obstime=Time("{when}"), table=table)')
    program.append(
        f"    place = EarthLocation.from_geodetic({lon!r} * u.deg, {lat!r} * u.deg, "
        + f"{height!r} * u.m)"
    )
    program.append(f'    there = AltAz(obstime=Time("{when}"), location=place, table=table)')
    gcrs = GCRS(obstime=Time(when))
    cirs = CIRS(obstime=Time(when))
    itrs = ITRS(obstime=Time(when))
    there = AltAz(obstime=Time(when), location=place)
    here = star()
    for name, frame in (("gcrs", gcrs), ("cirs", cirs), ("there", there)):
        program.append(f"    moved = here.transform_to({name})")
        moved = here.transform_to(frame)
        names = ("az", "alt") if name == "there" else ("ra", "dec")
        shown("moved", moved, names)
        shown("moved.icrs", moved.icrs)
    program.append("    moved = here.transform_to(itrs)")
    moved = here.transform_to(itrs)
    xyz("moved", moved)
    shown("moved.icrs", moved.icrs)

# Positions at a time each into AltAz, the frames made once per distinct time.
count = 8
times = [utc_text() for _ in range(count // 2)] * 2
ras = [random.uniform(0.0, 360.0) for _ in range(count)]
decs = [random.uniform(-90.0, 90.0) for _ in range(count)]
lon, lat, height = PLACES[0]
place = EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)
program.append(
    f"    place = EarthLocation.from_geodetic({lon!r} * u.deg, {lat!r} * u.deg, {height!r} * u.m)"
)
program.append(f"    times = Time({times!r})")
program.append(f"    many = SkyCoord(ra=Array({ras!r}) * u.deg, dec=Array({decs!r}) * u.deg)")
program.append("    up = many.transform_to(AltAz(obstime=times, location=place, table=table))")
up = SkyCoord(ras * u.deg, decs * u.deg).transform_to(
    AltAz(obstime=Time(times), location=place)
)
for i in range(count):
    emit(f"print(up.az.degree[{i}], up.alt.degree[{i}])",
         f"{shortest(up.az.degree[i])} {shortest(up.alt.degree[i])}")

# The Sun and the Moon from the file, the settings file's or named, and from ERFA's series
# with the frames still on the file, then carried into AltAz and ICRS; get_sun is ERFA's.
KERNEL = "../jpl_ephemeris/earth_sun_2025.bsp"
for index in range(6):
    when = utc_text()
    lon, lat, height = PLACES[index % len(PLACES)]
    place = EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)
    program.append(
        f"    place = EarthLocation.from_geodetic({lon!r} * u.deg, {lat!r} * u.deg, "
        + f"{height!r} * u.m)"
    )
    program.append(f'    there = AltAz(obstime=Time("{when}"), location=place, table=table)')
    there = AltAz(obstime=Time(when), location=place)
    body = "moon" if index % 2 else "sun"
    calls = [
        (f'get_body("{body}", Time("{when}"))', get_body(body, Time(when))),
        (
            f'get_body("{body}", Time("{when}"), place, table)',
            get_body(body, Time(when), place),
        ),
        (
            f'get_body("{body}", Time("{when}"), ephemeris="earth_sun_2025.bsp")',
            get_body(body, Time(when), ephemeris=KERNEL),
        ),
        (
            f'get_body("{body}", Time("{when}"), ephemeris="builtin")',
            get_body(body, Time(when), ephemeris="builtin"),
        ),
        (f'get_sun(Time("{when}"))', get_sun(Time(when))),
    ]
    for text, seen in calls:
        program.append(f"    seen = {text}")
        shown("seen", seen)
        program.append("    seen_up = seen.transform_to(there)")
        shown("seen_up", seen.transform_to(there), ("az", "alt"))
        shown("seen.icrs", seen.icrs)

# Stars at a distance and bodies through the frames of roadmap 4.2.4.9: the Sun's place, in
# HCRS and the heliocentric ecliptics, and the Earth's, in the GCRS the geocentric ones and FK4
# step through, come from the file in km, and a body from it is held in km. Times in TT check
# the steps that find the GCRS at another frame's time.
def sun_and_earth_frames(when, scale):
    """The frames at the time `when` in `scale`: each frame's Baryon expression, AstroPy's
    frame and its angles' names."""
    text = f'Time("{when}", scale="{scale}")'
    time = Time(when, scale=scale)
    return [
        (f"HCRS(obstime={text})", HCRS(obstime=time), ("ra", "dec")),
        (
            f'HeliocentricMeanEcliptic(equinox="J2010", obstime={text})',
            HeliocentricMeanEcliptic(equinox="J2010", obstime=time), ("lon", "lat"),
        ),
        (
            f"HeliocentricTrueEcliptic(obstime={text})",
            HeliocentricTrueEcliptic(obstime=time), ("lon", "lat"),
        ),
        (
            f"GeocentricMeanEcliptic(obstime={text})",
            GeocentricMeanEcliptic(obstime=time), ("lon", "lat"),
        ),
        (
            f'GeocentricTrueEcliptic(equinox="J2025", obstime={text})',
            GeocentricTrueEcliptic(equinox="J2025", obstime=time), ("lon", "lat"),
        ),
        (
            f'PrecessedGeocentric(equinox="J2030", obstime={text})',
            PrecessedGeocentric(equinox="J2030", obstime=time), ("ra", "dec"),
        ),
        (f"GCRS(obstime={text})", GCRS(obstime=time), ("ra", "dec")),
        (f"CIRS(obstime={text}, table=table)", CIRS(obstime=time), ("ra", "dec")),
        (f"FK4(obstime={text})", FK4(obstime=time), ("ra", "dec")),
    ]


def far_star():
    """Adds `here`, a random ICRS position at a distance, and returns AstroPy's."""
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-90.0, 90.0)
    distance = 10.0 ** random.uniform(-5.0, 3.0)
    program.append(
        f"    here = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg, "
        + f"distance={distance!r} * u.pc)"
    )
    return SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=distance * u.pc)


for index in range(6):
    here = far_star()
    if index % 2:
        when = utc_text()
        body = "moon" if index % 4 == 1 else "sun"
        program.append(f'    here = get_body("{body}", Time("{when}"))')
        here = get_body(body, Time(when))
    first = sun_and_earth_frames(utc_text(), "utc")
    second = sun_and_earth_frames(utc_text(), "tt")
    for text, frame, names in first:
        program.append(f"    moved = here.transform_to({text})")
        moved = here.transform_to(frame)
        shown("moved", moved, names)
        other_text, other, other_names = random.choice(second)
        program.append(f"    then = moved.transform_to({other_text})")
        then = moved.transform_to(other)
        shown("then", then, other_names)
        shown("then.icrs", then.icrs)
    program.append("    centred = here.transform_to(Galactocentric())")
    centred = here.transform_to(Galactocentric())
    emit(
        "print(centred.x, centred.y, centred.z)",
        " ".join(shortest(v.to_value(u.pc)) + " pc" for v in (centred.x, centred.y, centred.z)),
    )
    shown("centred.icrs", centred.icrs)

# An array of positions into and between them, each element as one position moves.
ras = [random.uniform(0.0, 360.0) for _ in range(4)]
decs = [random.uniform(-90.0, 90.0) for _ in range(4)]
distances = [10.0 ** random.uniform(-5.0, 3.0) for _ in range(4)]
program.append(
    f"    stars = SkyCoord(ra=Array({ras!r}) * u.deg, dec=Array({decs!r}) * u.deg, "
    + f"distance=Array({distances!r}) * u.pc)"
)
stars = SkyCoord(ras * u.deg, decs * u.deg, distance=distances * u.pc)
first = sun_and_earth_frames(utc_text(), "utc")
second = sun_and_earth_frames(utc_text(), "tt")
for (text, frame, names), (other_text, other, other_names) in zip(first, second[3:] + second[:3]):
    program.append(f"    all_moved = stars.transform_to({text}).transform_to({other_text})")
    all_moved = stars.transform_to(frame).transform_to(other)
    spherical = all_moved.spherical
    for i in range(4):
        emit(
            f"print(all_moved.{other_names[0]}.degree[{i}], all_moved.{other_names[1]}.degree[{i}])",
            f"{shortest(spherical.lon.degree[i])} {shortest(spherical.lat.degree[i])}",
        )

# A time the file does not cover.
program.append("    try:")
program.append('        GCRS(obstime=Time("2027-06-01"))')
program.append("    except ValueError as error:")
program.append("        print(error.message)")
try:
    SkyCoord(10 * u.deg, 20 * u.deg).transform_to(GCRS(obstime=Time("2027-06-01")))
except ValueError as error:
    expected.append(str(error))

with open("main.byn", "w") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w") as out:
    out.write("\n".join(expected) + "\n")
