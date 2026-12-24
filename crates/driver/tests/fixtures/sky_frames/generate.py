"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_frames.rs`: the frames roadmap 4.2.4.9 adds to `SkyCoord`.

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains:
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py`.

It picks positions with a fixed seed and writes a Baryon program that builds each in one of the
frames, FK4 and FK4NoETerms at their equinoxes and times of observation, Supergalactic and the
barycentric true ecliptic among them, transforms it to every frame, by class and by name, for
one position and for an array, and writes what AstroPy prints for the same calls, every float
as its shortest round-trip text, so the test checks each digit.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import random
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import (
    FK4,
    FK5,
    ICRS,
    BarycentricMeanEcliptic,
    BarycentricTrueEcliptic,
    FK4NoETerms,
    Galactic,
    SkyCoord,
    Supergalactic,
)
from astropy.time import Time

warnings.simplefilter("ignore")
random.seed(4291)
program = [
    '"""Written by generate.py: the frames of roadmap 4.2.4.9, compared with AstroPy 8.0.3."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import (",
    "    BarycentricMeanEcliptic, BarycentricTrueEcliptic, FK4, FK4NoETerms, FK5, Galactic,",
    "    ICRS, SkyCoord, Supergalactic,",
    ")",
    "from astrobaryon.time import Time",
    "",
    "",
    "def main() -> Raises[None, ValueError]:",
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


# The time of observation the frames below are given: a UTC Julian date, as `Time` reads one.
SEEN = 2444239.5
SEEN_TEXT = f'Time({SEEN!r}, format="jd")'
SEEN_TIME = Time(SEEN, format="jd")

# Each frame: the Baryon expression that names it, the AstroPy frame, the Baryon properties of
# its longitude and latitude, and its keyword names.
FRAMES = [
    ("ICRS()", ICRS(), "ra", "dec"),
    ('FK5(equinox="J1975.5")', FK5(equinox="J1975.5"), "ra", "dec"),
    ("Galactic()", Galactic(), "l", "b"),
    ("Supergalactic()", Supergalactic(), "sgl", "sgb"),
    ("BarycentricMeanEcliptic()", BarycentricMeanEcliptic(), "lon", "lat"),
    ("BarycentricTrueEcliptic()", BarycentricTrueEcliptic(), "lon", "lat"),
    (
        'BarycentricTrueEcliptic(equinox="J2010")',
        BarycentricTrueEcliptic(equinox="J2010"),
        "lon",
        "lat",
    ),
    ("FK4()", FK4(), "ra", "dec"),
    ('FK4(equinox="B1975")', FK4(equinox="B1975"), "ra", "dec"),
    (
        f'FK4(equinox="B1900", obstime={SEEN_TEXT})',
        FK4(equinox="B1900", obstime=SEEN_TIME),
        "ra",
        "dec",
    ),
    ("FK4NoETerms()", FK4NoETerms(), "ra", "dec"),
    ('FK4NoETerms(equinox="J2000")', FK4NoETerms(equinox="J2000"), "ra", "dec"),
]

# The frames a coordinate is made in: a name, an equinox or none, an `obstime` or none.
SOURCES = [
    ("icrs", None, False),
    ("fk5", "J1975.5", False),
    ("galactic", None, False),
    ("supergalactic", None, False),
    ("barycentrictrueecliptic", "J2010", False),
    ("fk4", None, False),
    ("fk4", "B1975", False),
    ("fk4", None, True),
    ("fk4noeterms", "B1925", False),
]
KEYWORDS = {
    "icrs": ("ra", "dec"),
    "fk5": ("ra", "dec"),
    "fk4": ("ra", "dec"),
    "fk4noeterms": ("ra", "dec"),
    "galactic": ("l", "b"),
    "supergalactic": ("sgl", "sgb"),
    "barycentrictrueecliptic": ("lon", "lat"),
}


def built(source, lon, lat, distance):
    """The Baryon expression and the AstroPy coordinate at `lon`, `lat` (degrees) in the frame
    `source`, an entry of `SOURCES`, with `distance` in parsecs or `None`."""
    name, equinox, seen = source
    lon_name, lat_name = KEYWORDS[name]
    keywords = f"{lon_name}={lon!r} * u.deg, {lat_name}={lat!r} * u.deg"
    astropy_keywords = {lon_name: lon * u.deg, lat_name: lat * u.deg, "frame": name}
    if distance is not None:
        keywords += f", distance={distance!r} * u.pc"
        astropy_keywords["distance"] = distance * u.pc
    keywords += f', frame="{name}"'
    if equinox is not None:
        keywords += f', equinox="{equinox}"'
        astropy_keywords["equinox"] = equinox
    if seen:
        keywords += f", obstime={SEEN_TEXT}"
        astropy_keywords["obstime"] = SEEN_TIME
    return f"SkyCoord({keywords})", SkyCoord(**astropy_keywords)


def shown(target, distance, there):
    """The Baryon print of `there` in the frame `target`, an entry of `FRAMES`, and its line."""
    call = f"there.{target[2]}.degree, there.{target[3]}.degree"
    text = lon_lat(there)
    if distance is not None:
        call += ", there.distance"
        text += " " + shortest(there.distance.to_value(u.pc)) + " pc"
    return f"print({call})", text


# Every frame to every frame, with and without a distance.
for _ in range(4):
    lon = random.uniform(-30.0, 390.0)
    lat = random.uniform(-90.0, 90.0)
    distance = random.choice([None, random.uniform(1.0, 50000.0)])
    for source in SOURCES:
        expression, coordinate = built(source, lon, lat, distance)
        program.append(f"    here = {expression}")
        for target in FRAMES:
            there = coordinate.transform_to(target[1])
            program.append(f"    there = here.transform_to({target[0]})")
            emit(*shown(target, distance, there))

# By name, the frame properties, and chains of transforms, which carry the equinox and the
# time of observation a transform into FK4 sets.
NAMED = [
    ("fk4", "ra", "dec"),
    ("fk4noeterms", "ra", "dec"),
    ("supergalactic", "sgl", "sgb"),
    ("barycentrictrueecliptic", "lon", "lat"),
    ("FK4", "ra", "dec"),
]
for _ in range(6):
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-90.0, 90.0)
    coordinate = SkyCoord(ra=ra * u.deg, dec=dec * u.deg)
    program.append(f"    here = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg)")
    for name, lon_name, lat_name in NAMED:
        there = coordinate.transform_to(name.lower())
        program.append(f'    there = here.transform_to("{name}")')
        emit(f"print(there.{lon_name}.degree, there.{lat_name}.degree)", lon_lat(there))
    emit("print(here.fk4.ra.degree, here.fk4.dec.degree)", lon_lat(coordinate.fk4))
    emit("print(here.fk4.fk5.ra.degree, here.fk4.fk5.dec.degree)", lon_lat(coordinate.fk4.fk5))
    emit("print(here.fk4.icrs.ra.degree, here.fk4.icrs.dec.degree)", lon_lat(coordinate.fk4.icrs))
    emit(
        "print(here.fk4.galactic.l.degree, here.fk4.galactic.b.degree)",
        lon_lat(coordinate.fk4.galactic),
    )
    emit(
        "print(here.supergalactic.galactic.l.degree, here.fk4noeterms.fk4.dec.degree)",
        f"{shortest(coordinate.supergalactic.galactic.l.degree)} "
        + shortest(coordinate.fk4noeterms.fk4.dec.degree),
    )
    emit(
        'print(here.transform_to(FK4(equinox="B1975")).fk5.ra.degree)',
        shortest(coordinate.transform_to(FK4(equinox="B1975")).fk5.ra.degree),
    )
    emit(
        "print(here.barycentrictrueecliptic.lon.degree, here.supergalactic.sgb.degree)",
        f"{shortest(coordinate.barycentrictrueecliptic.lon.degree)} "
        + shortest(coordinate.supergalactic.sgb.degree),
    )

# Arrays: each element holds the bits one position gets, through FK4 at one time of
# observation and at one per position.
for _ in range(3):
    ras = [random.uniform(0.0, 360.0) for _ in range(4)]
    decs = [random.uniform(-90.0, 90.0) for _ in range(4)]
    seen = [random.uniform(2430000.0, 2460000.0) for _ in range(4)]
    many = SkyCoord(ra=ras * u.deg, dec=decs * u.deg)
    timed = SkyCoord(ra=ras * u.deg, dec=decs * u.deg, obstime=Time(seen, format="jd"))
    program.append(f"    ras = Array({ras!r})")
    program.append(f"    decs = Array({decs!r})")
    program.append(f'    seen = Time(Array({seen!r}), format="jd")')
    program.append("    many = SkyCoord(ra=ras * u.deg, dec=decs * u.deg)")
    program.append("    timed = SkyCoord(ra=ras * u.deg, dec=decs * u.deg, obstime=seen)")
    cases = [
        ("many.transform_to(FK4())", many.transform_to(FK4()), "ra", "dec"),
        ("many.fk4noeterms", many.fk4noeterms, "ra", "dec"),
        ("many.supergalactic", many.supergalactic, "sgl", "sgb"),
        ("many.barycentrictrueecliptic", many.barycentrictrueecliptic, "lon", "lat"),
        ("timed.fk4", timed.fk4, "ra", "dec"),
        ("timed.fk4.galactic", timed.fk4.galactic, "l", "b"),
        ("timed.fk4.icrs", timed.fk4.icrs, "ra", "dec"),
    ]
    for call, there, lon_name, lat_name in cases:
        program.append(f"    them = {call}")
        lons = there.spherical.lon.degree
        lats = there.spherical.lat.degree
        for k in range(4):
            emit(
                f"print(them.{lon_name}.degree[{k}], them.{lat_name}.degree[{k}])",
                f"{shortest(lons[k])} {shortest(lats[k])}",
            )

# Proper motions through FK4: the position, which AstroPy carries through the E-terms with
# the motion beside it.
for _ in range(3):
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-80.0, 80.0)
    pm = (random.uniform(-50.0, 50.0), random.uniform(-50.0, 50.0))
    distance = random.uniform(1.0, 500.0)
    coordinate = SkyCoord(
        ra=ra * u.deg, dec=dec * u.deg, distance=distance * u.pc,
        pm_ra_cosdec=pm[0] * u.mas / u.yr, pm_dec=pm[1] * u.mas / u.yr,
    )
    program.append(
        f"    here = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg, "
        + f"distance={distance!r} * u.pc, "
        + f"pm_ra_cosdec={pm[0]!r} * (u.mas / u.yr), pm_dec={pm[1]!r} * (u.mas / u.yr))"
    )
    for target in [FRAMES[7], FRAMES[10], FRAMES[3]]:
        there = coordinate.transform_to(target[1])
        program.append(f"    there = here.transform_to({target[0]})")
        emit(*shown(target, distance, there))

# Errors: an unknown frame, and an equinox that is neither a Julian nor a Besselian epoch.
for line, call in [
    ('SkyCoord(ra=10.0 * u.deg, dec=1.0 * u.deg, frame="fk4x")',
     lambda: SkyCoord(ra=10 * u.deg, dec=1 * u.deg, frame="fk4x")),
]:
    program += [
        "    try:",
        f"        bad = {line}",
        "        print(bad.ra.degree)",
        "    except ValueError as error:",
        "        print(error.message)",
    ]
    try:
        call()
    except ValueError as error:
        names = str(error).split("(")[0]
        built_names = [
            "barycentricmeanecliptic", "barycentrictrueecliptic", "fk4", "fk4noeterms", "fk5",
            "galactic", "galacticlsr", "galactocentric", "geocentricmeanecliptic",
            "geocentrictrueecliptic", "hcrs", "heliocentriceclipticiau76",
            "heliocentricmeanecliptic", "heliocentrictrueecliptic", "icrs",
            "lsr", "lsrd", "lsrk", "precessedgeocentric", "supergalactic",
        ]
        expected.append(f"{names}({built_names})")
program += [
    "    try:",
    '        frame = FK4(equinox="X1950")',
    "        print(frame.name)",
    "    except ValueError as error:",
    "        print(error.message)",
]
expected.append("Equinox 'X1950' is not an epoch such as \"J2000\" or \"B1950\"")

with open("main.byn", "w") as handle:
    handle.write("\n".join(program) + "\n")
with open("expected.txt", "w") as handle:
    handle.write("\n".join(expected) + "\n")
