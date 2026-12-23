"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_solar.rs`: the frames centred on the Sun or the Earth that roadmap 4.2.4.9 adds
to `SkyCoord`, HCRS, the heliocentric and geocentric mean and true ecliptics, and
`PrecessedGeocentric`.

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains:
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py`. AstroPy reads
Earth orientation from `astropy-iers-data`'s `finals2000A.all`, the file the release's table is
made from, with downloads off.

It picks positions with a fixed seed and writes a Baryon program that builds each in one of the
frames, transforms it to every frame, by class, by name and by property, for one position and
for an array, through chains that carry the equinox and the time of observation, and writes
what AstroPy prints for the same calls, every float as its shortest round-trip text, so the
test checks each digit. A transform AstroPy refuses, a direction across a move of origin, is
left out here; `sky_solar.rs` checks that it stops the program.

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
    GeocentricMeanEcliptic,
    GeocentricTrueEcliptic,
    Galactic,
    HeliocentricMeanEcliptic,
    HeliocentricTrueEcliptic,
    PrecessedGeocentric,
    SkyCoord,
    get_sun,
)
from astropy.time import Time
from astropy.coordinates.errors import UnitsError as FrameUnitsError
from astropy.units import UnitsError
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(4292)
program = [
    '"""Written by generate.py: the frames of roadmap 4.2.4.9 centred on the Sun or the Earth,',
    'compared with AstroPy 8.0.3."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import (",
    "    AltAz, CIRS, EarthLocation, FK4, FK5, GCRS, GeocentricMeanEcliptic,",
    "    GeocentricTrueEcliptic, Galactic, HCRS, HeliocentricMeanEcliptic,",
    "    HeliocentricTrueEcliptic, ICRS, PrecessedGeocentric, SkyCoord, get_sun,",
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


def lon_lat(coordinate):
    """The longitude and latitude AstroPy gives, in degrees, as one line."""
    spherical = coordinate.spherical
    return f"{shortest(spherical.lon.degree)} {shortest(spherical.lat.degree)}"


# Two times of observation, inside the Earth orientation table.
FIRST = "2019-10-10 08:33:48.370"
SECOND = "2021-04-02 11:08:55.707"
T1 = f'Time("{FIRST}")'
T2 = f'Time("{SECOND}")'

# Each frame: the Baryon expression that names it, the AstroPy frame, the Baryon properties of
# its longitude and latitude.
FRAMES = [
    ("ICRS()", ICRS(), "ra", "dec"),
    ('FK5(equinox="J1975.5")', FK5(equinox="J1975.5"), "ra", "dec"),
    ("Galactic()", Galactic(), "l", "b"),
    ("FK4()", FK4(), "ra", "dec"),
    (f"FK4(obstime={T2})", FK4(obstime=Time(SECOND)), "ra", "dec"),
    ("HCRS()", HCRS(), "ra", "dec"),
    (f"HCRS(obstime={T1})", HCRS(obstime=Time(FIRST)), "ra", "dec"),
    ("HeliocentricMeanEcliptic()", HeliocentricMeanEcliptic(), "lon", "lat"),
    (
        f'HeliocentricMeanEcliptic(equinox="J2010", obstime={T1})',
        HeliocentricMeanEcliptic(equinox="J2010", obstime=Time(FIRST)),
        "lon",
        "lat",
    ),
    (
        f'HeliocentricTrueEcliptic(equinox="J1990", obstime={T2})',
        HeliocentricTrueEcliptic(equinox="J1990", obstime=Time(SECOND)),
        "lon",
        "lat",
    ),
    ("GeocentricMeanEcliptic()", GeocentricMeanEcliptic(), "lon", "lat"),
    (
        f'GeocentricMeanEcliptic(equinox="J2010", obstime={T1})',
        GeocentricMeanEcliptic(equinox="J2010", obstime=Time(FIRST)),
        "lon",
        "lat",
    ),
    (
        f"GeocentricTrueEcliptic(obstime={T2})",
        GeocentricTrueEcliptic(obstime=Time(SECOND)),
        "lon",
        "lat",
    ),
    ("PrecessedGeocentric()", PrecessedGeocentric(), "ra", "dec"),
    (
        f'PrecessedGeocentric(equinox="J2030", obstime={T1})',
        PrecessedGeocentric(equinox="J2030", obstime=Time(FIRST)),
        "ra",
        "dec",
    ),
    (f"GCRS(obstime={T1})", GCRS(obstime=Time(FIRST)), "ra", "dec"),
    (f"CIRS(obstime={T2}, table=table)", CIRS(obstime=Time(SECOND)), "ra", "dec"),
    (
        f"AltAz(obstime={T1}, location=site, table=table)",
        AltAz(obstime=Time(FIRST), location=SITE),
        "az",
        "alt",
    ),
]

# The frames a coordinate is made in: a name, an equinox or none, an `obstime` or none.
SOURCES = [
    ("icrs", None, None),
    ("fk5", "J1975.5", None),
    ("fk4", None, SECOND),
    ("hcrs", None, FIRST),
    ("heliocentricmeanecliptic", "J2010", None),
    ("heliocentrictrueecliptic", "J1990", SECOND),
    ("geocentricmeanecliptic", None, None),
    ("geocentrictrueecliptic", "J2010", FIRST),
    ("precessedgeocentric", "J2030", SECOND),
]
ECLIPTICS = {
    "heliocentricmeanecliptic", "heliocentrictrueecliptic", "geocentricmeanecliptic",
    "geocentrictrueecliptic",
}


def built(source, lon, lat, distance):
    """The Baryon expression and the AstroPy coordinate at `lon`, `lat` (degrees) in the frame
    `source`, an entry of `SOURCES`, with `distance` in parsecs or `None`."""
    name, equinox, seen = source
    lon_name, lat_name = ("lon", "lat") if name in ECLIPTICS else ("ra", "dec")
    keywords = f"{lon_name}={lon!r} * u.deg, {lat_name}={lat!r} * u.deg"
    astropy_keywords = {lon_name: lon * u.deg, lat_name: lat * u.deg, "frame": name}
    if distance is not None:
        keywords += f", distance={distance!r} * u.pc"
        astropy_keywords["distance"] = distance * u.pc
    keywords += f', frame="{name}"'
    if equinox is not None:
        keywords += f', equinox="{equinox}"'
        astropy_keywords["equinox"] = equinox
    if seen is not None:
        keywords += f', obstime=Time("{seen}")'
        astropy_keywords["obstime"] = Time(seen)
    return f"SkyCoord({keywords})", SkyCoord(**astropy_keywords)


def shown(lon_name, lat_name, distance, there):
    """The Baryon print of `there`'s longitude, latitude and distance, and its line."""
    call = f"there.{lon_name}.degree, there.{lat_name}.degree"
    text = lon_lat(there)
    if distance:
        call += ", there.distance"
        text += " " + shortest(there.distance.to_value(u.pc)) + " pc"
    return f"print({call})", text


def moved(coordinate, frame):
    """`coordinate` in `frame`, or `None` where AstroPy raises `UnitsError`."""
    try:
        return coordinate.transform_to(frame)
    except (UnitsError, FrameUnitsError):
        return None


# Every frame to every frame, with and without a distance.
for _ in range(4):
    lon = random.uniform(-30.0, 390.0)
    lat = random.uniform(-90.0, 90.0)
    distance = random.choice([None, random.uniform(1.0, 50000.0)])
    for source in SOURCES:
        expression, coordinate = built(source, lon, lat, distance)
        program.append(f"    here = {expression}")
        for target in FRAMES:
            there = moved(coordinate, target[1])
            if there is None:
                continue
            program.append(f"    there = here.transform_to({target[0]})")
            emit(*shown(target[2], target[3], distance, there))

# By name, the frame properties, and chains of transforms, which carry the equinox and the
# time of observation each frame sets.
NAMED = [
    ("hcrs", "ra", "dec"),
    ("heliocentricmeanecliptic", "lon", "lat"),
    ("HeliocentricTrueEcliptic", "lon", "lat"),
    ("geocentricmeanecliptic", "lon", "lat"),
    ("geocentrictrueecliptic", "lon", "lat"),
    ("precessedgeocentric", "ra", "dec"),
]
CHAINS = [
    "here.hcrs.icrs",
    "here.heliocentricmeanecliptic.heliocentrictrueecliptic",
    "here.transform_to(GCRS(obstime={T1})).geocentricmeanecliptic",
    "here.transform_to(GCRS(obstime={T1})).hcrs",
    "here.transform_to(GeocentricTrueEcliptic(obstime={T1})).hcrs",
    "here.transform_to(GeocentricTrueEcliptic(obstime={T1})).fk4",
    "here.transform_to(GeocentricTrueEcliptic(obstime={T1})).transform_to(FK4(obstime={T2}))",
    "here.transform_to(GeocentricTrueEcliptic(obstime={T1})).transform_to(GCRS(obstime={T2}))",
    "here.transform_to(GeocentricMeanEcliptic(obstime={T1})).transform_to(CIRS(obstime={T2}, "
    + "table=table))",
    "here.transform_to(PrecessedGeocentric(obstime={T1})).transform_to(AltAz(obstime={T2}, "
    + "location=site, table=table))",
    "here.transform_to(AltAz(obstime={T1}, location=site, table=table)).geocentrictrueecliptic",
    "here.transform_to(FK5(equinox=\"J1975\")).precessedgeocentric",
    "here.transform_to(FK4(obstime={T2})).geocentricmeanecliptic",
    "here.transform_to(HCRS(obstime={T1})).transform_to(HCRS(obstime={T2}))",
    "here.transform_to(HCRS(obstime={T1})).hcrs",
    "here.transform_to(HeliocentricTrueEcliptic(equinox=\"J2010\", obstime={T1}))"
    + ".heliocentrictrueecliptic",
    "here.transform_to(HeliocentricMeanEcliptic(obstime={T1})).transform_to("
    + "HeliocentricMeanEcliptic(equinox=\"J2030\", obstime={T2}))",
    "here.transform_to(GeocentricMeanEcliptic(obstime={T1})).transform_to("
    + "GeocentricMeanEcliptic(equinox=\"J2030\", obstime={T2}))",
    "here.precessedgeocentric.geocentricmeanecliptic",
]
for _ in range(6):
    ra = random.uniform(0.0, 360.0)
    dec = random.uniform(-90.0, 90.0)
    distance = random.choice([None, random.uniform(1.0, 50000.0)])
    keywords = f"ra={ra!r} * u.deg, dec={dec!r} * u.deg"
    astropy_keywords = {"ra": ra * u.deg, "dec": dec * u.deg}
    if distance is not None:
        keywords += f", distance={distance!r} * u.pc"
        astropy_keywords["distance"] = distance * u.pc
    coordinate = SkyCoord(**astropy_keywords)
    program.append(f"    here = SkyCoord({keywords})")
    for name, lon_name, lat_name in NAMED:
        there = moved(coordinate, name.lower())
        if there is not None:
            program.append(f'    there = here.transform_to("{name}")')
            emit(*shown(lon_name, lat_name, distance, there))
    for chain in CHAINS:
        call = chain.format(T1=T1, T2=T2)
        local = call.replace(", table=table", "")
        local = local.replace(T1, f"Time('{FIRST}')").replace(T2, f"Time('{SECOND}')")
        try:
            there = eval(local, globals(), {"here": coordinate, "site": SITE})
        except (UnitsError, FrameUnitsError):
            continue
        program.append(f"    there = {call}")
        frame = there.frame.name
        if frame in ("altaz",):
            names = ("az", "alt")
        elif "ecliptic" in frame:
            names = ("lon", "lat")
        else:
            names = ("ra", "dec")
        emit(*shown(names[0], names[1], distance, there))

# The Sun, a body with its distance in au, from the GCRS to HCRS and the heliocentric ecliptic
# (at the origin there) and the geocentric true ecliptic.
for seen in [FIRST, SECOND]:
    sun = get_sun(Time(seen))
    program.append(f'    sun = get_sun(Time("{seen}"))')
    for call, there in [
        ("sun.hcrs", sun.hcrs),
        ("sun.heliocentricmeanecliptic", sun.heliocentricmeanecliptic),
        ("sun.geocentrictrueecliptic", sun.geocentrictrueecliptic),
    ]:
        program.append(f"    there = {call}")
        if call == "sun.geocentrictrueecliptic":
            emit(*shown("lon", "lat", True, there))
        else:
            # The Sun sits at these frames' origin: its distance is rounding noise near 1e-21 pc,
            # so its direction is noise too, and only the distance's smallness is checked.
            near = bool(there.distance.to_value(u.pc) < 1e-15)
            emit("print(there.distance.value < 1e-15)", str(near))

# Arrays: each element holds the bits one position gets.
for _ in range(3):
    ras = [random.uniform(0.0, 360.0) for _ in range(4)]
    decs = [random.uniform(-90.0, 90.0) for _ in range(4)]
    distances = [random.uniform(1.0, 50000.0) for _ in range(4)]
    near = SkyCoord(ra=ras * u.deg, dec=decs * u.deg, distance=distances * u.pc)
    far = SkyCoord(ra=ras * u.deg, dec=decs * u.deg)
    program.append(f"    ras = Array({ras!r})")
    program.append(f"    decs = Array({decs!r})")
    program.append(f"    distances = Array({distances!r})")
    program.append("    near = SkyCoord(ra=ras * u.deg, dec=decs * u.deg, distance=distances * u.pc)")
    program.append("    far = SkyCoord(ra=ras * u.deg, dec=decs * u.deg)")
    cases = [
        ("near.hcrs", near.hcrs, "ra", "dec"),
        ("near.heliocentrictrueecliptic.icrs", near.heliocentrictrueecliptic.icrs, "ra", "dec"),
        (
            f"near.transform_to(GeocentricTrueEcliptic(obstime={T2}))",
            near.transform_to(GeocentricTrueEcliptic(obstime=Time(SECOND))),
            "lon",
            "lat",
        ),
        ("far.precessedgeocentric", far.precessedgeocentric, "ra", "dec"),
        ("far.geocentricmeanecliptic.fk5", far.geocentricmeanecliptic.fk5, "ra", "dec"),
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

with open("main.byn", "w") as handle:
    handle.write("\n".join(program) + "\n")
with open("expected.txt", "w") as handle:
    handle.write("\n".join(expected) + "\n")
