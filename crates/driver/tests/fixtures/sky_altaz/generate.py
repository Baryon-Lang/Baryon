"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_altaz.rs`.

Run it in this directory with AstroPy 8.0.2 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains: `NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL
AVX512_SPR" python3 generate.py`. AstroPy reads Earth orientation from `astropy-iers-data`'s
`finals2000A.all`, the file the release's table is made from, with downloads off.

It picks places, times and positions with a fixed seed, writes a Baryon program that takes
each position into `AltAz` there and then, with and without refraction and a distance, back to
ICRS, on to Galactic coordinates and into another `AltAz`, and compares positions in `AltAz`,
and writes what AstroPy prints for the same calls, every float as its shortest round-trip text,
so the test checks each digit.
"""

import random
import warnings

import astropy.units as u
from astropy.coordinates import AltAz, EarthLocation, SkyCoord
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(5151)
program = [
    '"""Written by generate.py: sky coordinates in AltAz, compared with AstroPy 8.0.2."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import AltAz, EarthLocation, FK5, SkyCoord",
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


def frame(name, lon, lat, height, when, refracted, read=False):
    """Adds an `AltAz` frame called `name` to the program and returns AstroPy's: at the
    geodetic place `lon`, `lat` (degrees), `height` (m), at the UTC text `when`, with
    refraction for typical air when `refracted`, and given the table read at the start when
    `read`."""
    place = EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)
    text = (
        f"place = EarthLocation.from_geodetic({lon!r} * u.deg, {lat!r} * u.deg, "
        + f"{height!r} * u.m)"
    )
    program.append("    " + text)
    air = {}
    air_text = ""
    if refracted:
        air = {
            "pressure": 1013.25 * u.hPa,
            "temperature": 10.0 * u.deg_C,
            "relative_humidity": 0.5,
            "obswl": 0.55 * u.micron,
        }
        air_text = (
            ", pressure=1013.25 * u.hPa, temperature=10.0 * u.deg_C, relative_humidity=0.5,"
            + " obswl=0.55 * u.micron"
        )
    if read:
        air_text = ", table=table" + air_text
    program.append(f'    {name} = AltAz(obstime=Time("{when}"), location=place{air_text})')
    return AltAz(obstime=Time(when), location=place, **air)


def utc_text():
    """A random UTC time from 2000 to 2026 as ISO text with milliseconds."""
    day = Time("2000-01-01 00:00:00") + random.uniform(0.0, 9800.0) * u.day
    return day.iso


PLACES = [
    (-70.73, -29.257, 2400.0),
    (-155.4681, 19.8283, 4160.0),
    (17.8792, 28.7569, 2396.0),
    (-111.6, 31.96, 2096.0),
]

# ICRS to AltAz, with and without refraction and a distance, and back.
for index in range(12):
    lon, lat, height = PLACES[index % len(PLACES)]
    when = utc_text()
    refracted = index % 2 == 1
    seen = frame("there", lon, lat, height, when, refracted)
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-90.0, 90.0)
    distance = random.choice([None, random.uniform(1.3, 5000.0)])
    keywords = f"ra={ra!r} * u.deg, dec={dec!r} * u.deg"
    star = {"ra": ra * u.deg, "dec": dec * u.deg}
    if distance is not None:
        keywords += f", distance={distance!r} * u.pc"
        star["distance"] = distance * u.pc
    here = SkyCoord(**star)
    program.append(f"    here = SkyCoord({keywords})")
    program.append("    up = here.transform_to(there)")
    up = here.transform_to(seen)
    shown = "up.az.degree, up.alt.degree"
    text = lon_lat(up)
    if distance is not None:
        shown += ", up.distance"
        text += " " + shortest(up.distance.to_value(u.pc)) + " pc"
    emit(f"print({shown})", text)
    emit('print("secz", up.secz)', f"secz {shortest(up.secz)}")
    back = up.icrs
    shown = "up.icrs.ra.degree, up.icrs.dec.degree"
    text = lon_lat(back)
    if distance is not None:
        shown += ", up.icrs.distance"
        text += " " + shortest(back.distance.to_value(u.pc)) + " pc"
    emit(f"print({shown})", text)
    emit("print(up.galactic.l.degree, up.galactic.b.degree)", lon_lat(up.galactic))

# Galactic and FK5 positions into AltAz, and AltAz to AltAz at another place and time.
for index in range(6):
    lon, lat, height = PLACES[index % len(PLACES)]
    seen = frame("there", lon, lat, height, utc_text(), False)
    lon2, lat2, height2 = PLACES[(index + 1) % len(PLACES)]
    later = frame("later", lon2, lat2, height2, utc_text(), index % 2 == 0)
    l = random.uniform(0.0, 360.0)
    b = random.uniform(-90.0, 90.0)
    galactic = SkyCoord(l=l * u.deg, b=b * u.deg, frame="galactic")
    program.append(f'    here = SkyCoord(l={l!r} * u.deg, b={b!r} * u.deg, frame="galactic")')
    up = galactic.transform_to(seen)
    emit("print(here.transform_to(there).az.degree, here.transform_to(there).alt.degree)",
         lon_lat(up))
    program.append("    up = here.transform_to(there)")
    emit(
        "print(up.transform_to(later).az.degree, up.transform_to(later).alt.degree)",
        lon_lat(up.transform_to(later)),
    )
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-90.0, 90.0)
    fk5 = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, frame="fk5", equinox="J2025.5")
    program.append(
        f'    here = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg, frame="fk5", '
        + 'equinox="J2025.5")'
    )
    emit(
        "print(here.transform_to(there).az.degree, here.transform_to(there).alt.degree)",
        lon_lat(fk5.transform_to(seen)),
    )
    emit(
        'print(up.transform_to(FK5(equinox="J2025.5")).ra.degree)',
        shortest(up.transform_to(fk5.frame).ra.degree),
    )

# Separations and position angles in AltAz, and from ICRS to AltAz.
for index in range(6):
    lon, lat, height = PLACES[index % len(PLACES)]
    seen = frame("there", lon, lat, height, utc_text(), index % 2 == 0, index % 3 == 0)
    first = (random.uniform(0.0, 360.0), random.uniform(-90.0, 90.0))
    second = (random.uniform(0.0, 360.0), random.uniform(-90.0, 90.0))
    one = SkyCoord(ra=first[0] * u.deg, dec=first[1] * u.deg)
    two = SkyCoord(ra=second[0] * u.deg, dec=second[1] * u.deg).transform_to(seen)
    program.append(f"    one = SkyCoord(ra={first[0]!r} * u.deg, dec={first[1]!r} * u.deg)")
    program.append(
        f"    two = SkyCoord(ra={second[0]!r} * u.deg, dec={second[1]!r} * u.deg)"
        + ".transform_to(there)"
    )
    emit(
        "print(two.separation(one).degree, two.position_angle(one).degree)",
        f"{shortest(two.separation(one).degree)} {shortest(two.position_angle(one).degree)}",
    )
    emit(
        "print(one.separation(two).degree, one.position_angle(two).degree)",
        f"{shortest(one.separation(two).degree)} {shortest(one.position_angle(two).degree)}",
    )
    # Two positions in one frame are compared there, and moving one into its own frame is no
    # change, as AstroPy leaves a position in an equivalent frame as it is.
    three = one.transform_to(seen)
    program.append("    three = one.transform_to(there)")
    emit(
        "print(two.separation(three).degree, two.position_angle(three).degree)",
        f"{shortest(two.separation(three).degree)} "
        + shortest(two.position_angle(three).degree),
    )
    emit(
        "print(two.transform_to(there).az.degree, two.transform_to(there).alt.degree)",
        lon_lat(two.transform_to(seen)),
    )

with open("main.byn", "w", encoding="utf-8") as out:
    out.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as out:
    out.write("\n".join(expected) + "\n")
