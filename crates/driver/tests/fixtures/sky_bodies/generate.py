"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_bodies.rs`.

Run it in this directory with AstroPy 8.0.2 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL
AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from `astropy-iers-data`'s
`finals2000A.all`, the file the release's table is made from, with downloads off.

It picks times, bodies and places with a fixed seed, writes a Baryon program that finds the
Sun, the Moon and the planets with `get_body`, from the Earth's centre and from a place, and the
Sun with `get_sun`, and moves each into ICRS, CIRS, `AltAz` with and without refraction, a GCRS
at another time and `ITRS`, and writes what AstroPy prints for the same calls, every float as
its shortest round-trip text, so the test checks each digit. It prints, but does not write, the
largest angle between `get_sun` and `get_body("sun")`, which the reference quotes.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import math
import random
import warnings

import astropy.units as u
from astropy.coordinates import CIRS, GCRS, ITRS, AltAz, EarthLocation, get_body, get_sun
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(5454)
program = [
    '"""Written by generate.py: the Sun, the Moon and the planets, compared with AstroPy 8.0.2."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import AltAz, CIRS, EarthLocation, GCRS, ITRS, get_body, get_sun",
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


PLACES = [
    (-70.73, -29.257, 2400.0),
    (-155.4681, 19.8283, 4160.0),
    (17.8792, 28.7569, 2396.0),
]
BODIES = ["sun", "moon", "Moon", "mercury", "venus", "earth-moon-barycenter", "mars", "jupiter",
          "saturn", "uranus", "neptune"]


def moved(name, coordinate, when, other, place):
    """Prints `name` moved into ICRS, the CIRS at `when`, the `AltAz` at `place` and `when`
    with and without refraction, the GCRS at `other` and the ITRS at `when`."""
    shown(f"{name}.icrs", coordinate.icrs)
    program.append(f'    cirs = CIRS(obstime=Time("{when}"), table=table)')
    shown(f"{name}.transform_to(cirs)", coordinate.transform_to(CIRS(obstime=Time(when))))
    program.append(f'    there = AltAz(obstime=Time("{when}"), location=place, table=table)')
    seen = AltAz(obstime=Time(when), location=place)
    shown(f"{name}.transform_to(there)", coordinate.transform_to(seen), ("az", "alt"))
    program.append(
        f'    wet = AltAz(obstime=Time("{when}"), location=place, table=table, '
        + "pressure=1013.25 * u.hPa, temperature=10.0 * u.deg_C)"
    )
    wet = AltAz(obstime=Time(when), location=place, pressure=1013.25 * u.hPa,
                temperature=10.0 * u.deg_C)
    shown(f"{name}.transform_to(wet)", coordinate.transform_to(wet), ("az", "alt"))
    program.append(f'    gcrs2 = GCRS(obstime=Time("{other}"))')
    shown(f"{name}.transform_to(gcrs2)", coordinate.transform_to(GCRS(obstime=Time(other))))
    program.append(f'    itrs = ITRS(obstime=Time("{when}"), table=table)')
    xyz(f"{name}.transform_to(itrs)", coordinate.transform_to(ITRS(obstime=Time(when))))


widest = 0.0
for index in range(22):
    lon, lat, height = PLACES[index % len(PLACES)]
    body = BODIES[index % len(BODIES)]
    when = utc_text()
    other = utc_text()
    place = EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)
    program.append(
        f"    place = EarthLocation.from_geodetic({lon!r} * u.deg, {lat!r} * u.deg, "
        + f"{height!r} * u.m)"
    )
    if index % 2:
        program.append(f'    c = get_body("{body}", Time("{when}"), place, table)')
        coordinate = get_body(body, Time(when), place)
    else:
        program.append(f'    c = get_body("{body}", Time("{when}"))')
        coordinate = get_body(body, Time(when))
    shown("c", coordinate)
    moved("c", coordinate, when, other, place)
    if index % 4 == 0:
        program.append(f'    s = get_sun(Time("{when}"))')
        sun = get_sun(Time(when))
        shown("s", sun)
        moved("s", sun, when, other, place)
        widest = max(widest, sun.separation(get_body("sun", Time(when))).arcsec)

print(f"get_sun and get_body differ by up to {widest:.6f} arcseconds")
with open("main.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(expected) + "\n")
