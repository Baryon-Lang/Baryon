"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_itrs.rs`.

Run it in this directory with AstroPy 8.0.2 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL
AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from `astropy-iers-data`'s
`finals2000A.all`, the file the release's table is made from, with downloads off.

It picks times and positions with a fixed seed, writes a Baryon program that takes each
position, with and without a distance, from ICRS, GCRS and CIRS into `ITRS` and back, from one
`ITRS` time to another, from `ITRS` into `AltAz` with and without refraction and back, and from
`AltAz` into the `ITRS` at its place, and writes what AstroPy prints for the same calls, every
float as its shortest round-trip text, so the test checks each digit.
"""

import math
import random
import warnings

import astropy.units as u
from astropy.coordinates import CIRS, GCRS, ITRS, AltAz, EarthLocation, SkyCoord
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(5353)
program = [
    '"""Written by generate.py: sky coordinates in ITRS, compared with AstroPy 8.0.2."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import AltAz, CIRS, EarthLocation, GCRS, ITRS, SkyCoord",
    "from astrobaryon.time import Time",
    "from astrobaryon.utils.iers import IERS_A, IERSRangeError",
    "",
    "",
    "def main() -> Raises[None, OSError | ValueError | IERSRangeError]:",
    "    table = IERS_A.open()",
]
expected = []


def emit(line, output):
    """Adds one statement to the program and the line AstroPy prints for it, if it prints."""
    program.append("    " + line)
    if output is not None:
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


def xyz(name, coordinate):
    """Prints `name`'s ITRS x, y and z as AstroPy gives them, in parsecs with a distance, and
    its unit vector: AstroPy's dimensionless x, y and z for a direction, and x, y and z in the
    unit AstroPy holds them in over their length, worked the way Baryon's `unit_vector` does,
    with a distance."""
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
    emit(f"ux, uy, uz = {name}.unit_vector", None)
    emit("print(ux, uy, uz)", " ".join(shortest(value) for value in values))


def itrs_frames(when, other):
    """Adds `itrs` and `itrs2` frames at the UTC texts `when` and `other` to the program and
    returns AstroPy's."""
    program.append(f'    itrs = ITRS(obstime=Time("{when}"), table=table)')
    program.append(f'    itrs2 = ITRS(obstime=Time("{other}"), table=table)')
    return ITRS(obstime=Time(when)), ITRS(obstime=Time(other))


# ICRS, GCRS and CIRS into ITRS and back, and from one ITRS time to another.
for index in range(10):
    when = utc_text()
    other = utc_text() if index % 3 else when
    gcrs, cirs, gcrs2, cirs2 = frames(when, other)
    itrs, itrs2 = itrs_frames(when, other)
    here = star()
    program.append("    t = here.transform_to(itrs)")
    t = here.transform_to(itrs)
    xyz("t", t)
    shown("t.icrs", t.icrs)
    shown("t.transform_to(gcrs2)", t.transform_to(gcrs2))
    shown("t.transform_to(cirs2)", t.transform_to(cirs2))
    xyz("t.transform_to(itrs2)", t.transform_to(itrs2))
    xyz("here.transform_to(gcrs).transform_to(itrs2)", here.transform_to(gcrs).transform_to(itrs2))
    xyz("here.transform_to(cirs).transform_to(itrs2)", here.transform_to(cirs).transform_to(itrs2))
    shown("t.galactic", t.galactic, ("l", "b"))

PLACES = [
    (-70.73, -29.257, 2400.0),
    (-155.4681, 19.8283, 4160.0),
    (17.8792, 28.7569, 2396.0),
]

# ITRS into AltAz and back, with and without refraction, and AltAz into the ITRS at its place.
for index in range(9):
    lon, lat, height = PLACES[index % len(PLACES)]
    when = utc_text()
    itrs, itrs2 = itrs_frames(when, utc_text())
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
    program.append("    t = here.transform_to(itrs)")
    t = here.transform_to(itrs)
    up = t.transform_to(seen)
    program.append("    up = t.transform_to(there)")
    shown("up", up, ("az", "alt"))
    xyz("up.transform_to(itrs)", up.transform_to(itrs))
    xyz("up.transform_to(itrs2)", up.transform_to(itrs2))
    shown("up.icrs", up.icrs)
    shown("here.transform_to(there).transform_to(itrs).transform_to(there)",
          here.transform_to(seen).transform_to(itrs).transform_to(seen), ("az", "alt"))
    shown("t.transform_to(itrs2).transform_to(there)", t.transform_to(itrs2).transform_to(seen),
          ("az", "alt"))

with open("main.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(expected) + "\n")
