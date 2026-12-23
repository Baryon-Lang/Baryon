"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_centre.rs`: AstroPy's `Galactocentric` frame, which roadmap 4.2.4.9 adds to
`SkyCoord`, x, y and z from the centre of the Milky Way.

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains:
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py`. AstroPy reads
Earth orientation from `astropy-iers-data`'s `finals2000A.all`, the file the release's table is
made from, with downloads off.

It picks positions with a fixed seed and writes a Baryon program that builds each in one of the
frames, sends it to Galactocentric frames with AstroPy's defaults and with attributes given, by
class, by name and by property, for one position and for an array, brings it back out to every
frame, and carries a frame's attributes through chains, and writes what AstroPy prints for the
same calls, every float as its shortest round-trip text, so the test checks each digit. A
direction, which AstroPy refuses to move to the Galactic centre, is left out here;
`sky_centre.rs` checks that it stops the program.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import random
import warnings

import astropy.units as u
from astropy.coordinates import (
    CIRS,
    FK4,
    FK5,
    GCRS,
    HCRS,
    ICRS,
    AltAz,
    EarthLocation,
    Galactic,
    Galactocentric,
    GeocentricTrueEcliptic,
    HeliocentricMeanEcliptic,
    PrecessedGeocentric,
    SkyCoord,
    Supergalactic,
)
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(4293)
program = [
    '"""Written by generate.py: the Galactocentric frame of roadmap 4.2.4.9, compared with',
    'AstroPy 8.0.3."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import (",
    "    AltAz, CIRS, EarthLocation, FK4, FK5, GCRS, Galactic, Galactocentric,",
    "    GeocentricTrueEcliptic, HCRS, HeliocentricMeanEcliptic, ICRS, PrecessedGeocentric,",
    "    SkyCoord, Supergalactic,",
    ")",
    "from astrobaryon.time import Time",
    "from astrobaryon.utils.iers import IERS_A, IERSRangeError",
    "",
    "",
    "def main() -> Raises[None, OSError | ValueError | IERSRangeError]:",
    "    table = IERS_A.open()",
    "    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)",
]
expected = []
SITE = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)


def emit(line, output):
    """Adds one statement to the program and the line AstroPy prints for it."""
    program.append("    " + line)
    expected.append(output)


def shortest(value):
    """`value` as Python's `repr` writes a float, as Baryon's `print` does."""
    return repr(float(value))


def xyz(there):
    """The Baryon print of `there`'s x, y and z in parsecs, and AstroPy's line."""
    values = there.cartesian.xyz.to_value(u.pc)
    return (
        "print(there.x.value, there.y.value, there.z.value)",
        " ".join(shortest(v) for v in values),
    )


def angles(lon_name, lat_name, there):
    """The Baryon print of `there`'s longitude, latitude and distance, and AstroPy's line."""
    spherical = there.spherical
    return (
        f"print(there.{lon_name}.degree, there.{lat_name}.degree, there.distance)",
        f"{shortest(spherical.lon.degree)} {shortest(spherical.lat.degree)} "
        + f"{shortest(there.distance.to_value(u.pc))} pc",
    )


FIRST = "2019-10-10 08:33:48.370"
SECOND = "2021-04-02 11:08:55.707"
T1 = f'Time("{FIRST}")'
T2 = f'Time("{SECOND}")'

# The Galactocentric frames: the Baryon expression and the AstroPy frame.
CENTRES = [
    ("Galactocentric()", Galactocentric()),
    (
        "Galactocentric(galcen_distance=8.0 * u.kpc, z_sun=25.0 * u.pc, roll=3.0 * u.deg)",
        Galactocentric(galcen_distance=8.0 * u.kpc, z_sun=25.0 * u.pc, roll=3.0 * u.deg),
    ),
    (
        "Galactocentric(galcen_coord=SkyCoord(ra=266.0 * u.deg, dec=-29.0 * u.deg))",
        Galactocentric(galcen_coord=ICRS(ra=266.0 * u.deg, dec=-29.0 * u.deg)),
    ),
    (
        "Galactocentric(galcen_distance=8300.0 * u.pc, z_sun=0.0 * u.pc)",
        Galactocentric(galcen_distance=8300.0 * u.pc, z_sun=0.0 * u.pc),
    ),
]

# The frames a coordinate leaves Galactocentric for: the Baryon expression, the AstroPy frame,
# and the Baryon properties of its longitude and latitude.
FRAMES = [
    ("ICRS()", ICRS(), "ra", "dec"),
    ('FK5(equinox="J1975.5")', FK5(equinox="J1975.5"), "ra", "dec"),
    ("Galactic()", Galactic(), "l", "b"),
    ("Supergalactic()", Supergalactic(), "sgl", "sgb"),
    (f"FK4(obstime={T2})", FK4(obstime=Time(SECOND)), "ra", "dec"),
    (f"HCRS(obstime={T1})", HCRS(obstime=Time(FIRST)), "ra", "dec"),
    ('HeliocentricMeanEcliptic(equinox="J2010")', HeliocentricMeanEcliptic(equinox="J2010"),
     "lon", "lat"),
    (f"GeocentricTrueEcliptic(obstime={T2})", GeocentricTrueEcliptic(obstime=Time(SECOND)),
     "lon", "lat"),
    ('PrecessedGeocentric(equinox="J2030")', PrecessedGeocentric(equinox="J2030"), "ra", "dec"),
    (f"GCRS(obstime={T1})", GCRS(obstime=Time(FIRST)), "ra", "dec"),
    (f"CIRS(obstime={T2}, table=table)", CIRS(obstime=Time(SECOND)), "ra", "dec"),
    (f"AltAz(obstime={T1}, location=site, table=table)", AltAz(obstime=Time(FIRST),
     location=SITE), "az", "alt"),
]

# The frames a coordinate is made in: a name, an equinox or none, an `obstime` or none.
SOURCES = [
    ("icrs", None, None),
    ("fk5", "J1975.5", None),
    ("galactic", None, None),
    ("fk4", None, SECOND),
    ("hcrs", None, FIRST),
    ("geocentrictrueecliptic", "J2010", FIRST),
]
NAMES = {"galactic": ("l", "b"), "geocentrictrueecliptic": ("lon", "lat")}


def built(source, lon, lat, distance):
    """The Baryon expression and the AstroPy coordinate at `lon`, `lat` (degrees) in the frame
    `source`, an entry of `SOURCES`, at `distance` parsecs."""
    name, equinox, seen = source
    lon_name, lat_name = NAMES.get(name, ("ra", "dec"))
    keywords = f"{lon_name}={lon!r} * u.deg, {lat_name}={lat!r} * u.deg"
    keywords += f', distance={distance!r} * u.pc, frame="{name}"'
    astropy_keywords = {
        lon_name: lon * u.deg, lat_name: lat * u.deg, "distance": distance * u.pc, "frame": name,
    }
    if equinox is not None:
        keywords += f', equinox="{equinox}"'
        astropy_keywords["equinox"] = equinox
    if seen is not None:
        keywords += f', obstime=Time("{seen}")'
        astropy_keywords["obstime"] = Time(seen)
    return f"SkyCoord({keywords})", SkyCoord(**astropy_keywords)


# Every source frame into every Galactocentric frame, and back out to every frame.
for _ in range(3):
    lon = random.uniform(-30.0, 390.0)
    lat = random.uniform(-90.0, 90.0)
    distance = 10.0 ** random.uniform(-1.0, 5.0)
    for source in SOURCES:
        expression, coordinate = built(source, lon, lat, distance)
        program.append(f"    here = {expression}")
        for call, frame in CENTRES:
            there = coordinate.transform_to(frame)
            program.append(f"    there = here.transform_to({call})")
            emit(*xyz(there))
        centred = coordinate.galactocentric
        program.append("    centred = here.galactocentric")
        for call, frame, lon_name, lat_name in FRAMES:
            program.append(f"    there = centred.transform_to({call})")
            emit(*angles(lon_name, lat_name, centred.transform_to(frame)))

# By name and between Galactocentric frames. AstroPy's Galactocentric holds its defaults as if
# given, so a frame made by name or by class takes them over the coordinate's, but the property
# of a coordinate already in the frame is the coordinate itself.
OTHER = CENTRES[1]
for _ in range(4):
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-90.0, 90.0)
    distance = 10.0 ** random.uniform(-1.0, 5.0)
    coordinate = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=distance * u.pc)
    program.append(f"    here = SkyCoord(ra={ra!r} * u.deg, dec={dec!r} * u.deg, "
                   + f"distance={distance!r} * u.pc)")
    other = f"Galactocentric(galcen_distance=8.0 * u.kpc, z_sun=25.0 * u.pc, roll=3.0 * u.deg)"
    cases = [
        ('here.transform_to("galactocentric")', coordinate.transform_to("galactocentric")),
        ('here.transform_to("Galactocentric")', coordinate.transform_to("galactocentric")),
        (f"here.galactocentric.transform_to({other})",
         coordinate.galactocentric.transform_to(OTHER[1])),
        (f"here.transform_to({other}).transform_to(Galactocentric())",
         coordinate.transform_to(OTHER[1]).transform_to(Galactocentric())),
        (f"here.transform_to({other}).galactocentric",
         coordinate.transform_to(OTHER[1]).galactocentric),
        (f'here.transform_to({other}).transform_to("galactocentric")',
         coordinate.transform_to(OTHER[1]).transform_to("galactocentric")),
        (f"here.transform_to({other}).icrs.galactocentric",
         coordinate.transform_to(OTHER[1]).icrs.galactocentric),
        (f"here.transform_to({other}).galactic.transform_to(Galactocentric(z_sun=0.0 * u.pc))",
         coordinate.transform_to(OTHER[1]).galactic.transform_to(
             Galactocentric(z_sun=0.0 * u.pc))),
        (f"here.transform_to({other}).transform_to(Galactocentric(roll=-1.0 * u.deg))",
         coordinate.transform_to(OTHER[1]).transform_to(Galactocentric(roll=-1.0 * u.deg))),
        (f"here.transform_to(AltAz(obstime={T1}, location=site, table=table)).galactocentric",
         coordinate.transform_to(AltAz(obstime=Time(FIRST), location=SITE)).galactocentric),
        (f"here.transform_to(FK4(obstime={T2})).galactocentric",
         coordinate.transform_to(FK4(obstime=Time(SECOND))).galactocentric),
    ]
    for call, there in cases:
        program.append(f"    there = {call}")
        emit(*xyz(there))
    for call, there in [
        ("here.galactocentric.icrs", coordinate.galactocentric.icrs),
        (f"here.transform_to({other}).fk5", coordinate.transform_to(OTHER[1]).fk5),
    ]:
        program.append(f"    there = {call}")
        emit(*angles("ra", "dec", there))

# The frame's attributes, given and default.
for call, frame in CENTRES:
    program.append(f"    frame = {call}")
    emit(
        "print(frame.galcen_distance.value, frame.z_sun.value, frame.roll.value, frame.name)",
        f"{shortest(frame.galcen_distance.to_value(u.kpc))} "
        + f"{shortest(frame.z_sun.to_value(u.pc))} {shortest(frame.roll.to_value(u.deg))} "
        + "galactocentric",
    )

# Arrays: each element holds the bits one position gets.
for _ in range(2):
    ras = [random.uniform(0.0, 360.0) for _ in range(4)]
    decs = [random.uniform(-90.0, 90.0) for _ in range(4)]
    distances = [10.0 ** random.uniform(-1.0, 5.0) for _ in range(4)]
    near = SkyCoord(ra=ras * u.deg, dec=decs * u.deg, distance=distances * u.pc)
    program.append(f"    ras = Array({ras!r})")
    program.append(f"    decs = Array({decs!r})")
    program.append(f"    distances = Array({distances!r})")
    program.append(
        "    near = SkyCoord(ra=ras * u.deg, dec=decs * u.deg, distance=distances * u.pc)"
    )
    for call, there in [
        ("near.galactocentric", near.galactocentric),
        (f"near.transform_to({OTHER[0]})", near.transform_to(OTHER[1])),
        (f"near.galactic.transform_to({OTHER[0]})", near.galactic.transform_to(OTHER[1])),
    ]:
        program.append(f"    them = {call}")
        values = there.cartesian.xyz.to_value(u.pc)
        for k in range(4):
            emit(
                f"print(them.x.value[{k}], them.y.value[{k}], them.z.value[{k}])",
                " ".join(shortest(values[axis][k]) for axis in range(3)),
            )
    for call, there in [
        ("near.galactocentric.icrs", near.galactocentric.icrs),
        (f"near.transform_to({OTHER[0]}).fk5", near.transform_to(OTHER[1]).fk5),
    ]:
        program.append(f"    them = {call}")
        for k in range(4):
            emit(
                f"print(them.ra.degree[{k}], them.dec.degree[{k}])",
                f"{shortest(there.ra.degree[k])} {shortest(there.dec.degree[k])}",
            )

with open("main.byn", "w") as handle:
    handle.write("\n".join(program) + "\n")
with open("expected.txt", "w") as handle:
    handle.write("\n".join(expected) + "\n")
