"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/sky_chains.rs`: `SkyCoord` positions, one and arrays, through chains of transforms
between every kind of frame, so that what a coordinate carries from one frame to a later one,
its time of observation, its equinox and its observer's place, is what AstroPy's carries.

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with NumPy's AVX-512 code turned
off, as `../sky_coord/generate.py` explains:
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 generate.py`. AstroPy reads
Earth orientation from `astropy-iers-data`'s `finals2000A.all`, the file the release's table is
made from, with downloads off.

It picks each chain's frames and their attributes, given or left out, with a fixed seed. A chain
runs for one position and for an array of two; an array may also go through a frame at two times,
one for each position. Every position has a distance, some near the Earth, where a place or a time
left behind shows in the first digits. Only a position past a parsec goes to Galactocentric: 8
kiloparsecs from its origin, a near one keeps few digits of its direction, which macOS's maths
library would then change.
"""

import random
import sys
import warnings

import astropy.units as u
import numpy as np
from astropy.coordinates import (
    CIRS,
    FK4,
    FK5,
    GCRS,
    HCRS,
    ITRS,
    AltAz,
    EarthLocation,
    Galactocentric,
    GeocentricMeanEcliptic,
    GeocentricTrueEcliptic,
    HeliocentricMeanEcliptic,
    HeliocentricTrueEcliptic,
    PrecessedGeocentric,
    SkyCoord,
)
from astropy.time import Time
from astropy.utils import iers
from astropy.utils.iers import IERS_A_FILE

warnings.simplefilter("ignore")
iers.conf.auto_download = False
iers.conf.auto_max_age = None
iers.earth_orientation_table.set(iers.IERS_A.open(IERS_A_FILE))
random.seed(int(sys.argv[1]) if len(sys.argv) > 1 else 6)
CHAINS = int(sys.argv[2]) if len(sys.argv) > 2 else 24

SITE = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
TIMES = ["2025-03-01 03:00:00", "2025-09-15 18:30:00", "2010-06-21 12:00:00"]
T = [Time(text) for text in TIMES]
MANY = Time(np.array([2460700.5, 2460701.5]), format="jd", scale="utc")
SOLAR = [
    "HCRS", "HeliocentricMeanEcliptic", "HeliocentricTrueEcliptic", "GeocentricMeanEcliptic",
    "GeocentricTrueEcliptic", "PrecessedGeocentric",
]
PLAIN = ["icrs", "galactic", "supergalactic", "barycentricmeanecliptic"]
KINDS = [*SOLAR, "FK4", "FK4", "FK5", "GCRS", "CIRS", "ITRS", "AltAz", "Galactocentric", "PLAIN"]
CLASSES = {
    kind.__name__: kind
    for kind in [
        HCRS, HeliocentricMeanEcliptic, HeliocentricTrueEcliptic, GeocentricMeanEcliptic,
        GeocentricTrueEcliptic, PrecessedGeocentric, FK4, FK5, GCRS, CIRS, ITRS, AltAz,
        Galactocentric,
    ]
}
program = [
    '"""Written by generate.py: chains of transforms compared with AstroPy 8.0.3."""',
    "",
    "from astrobaryon import units as u",
    "from astrobaryon.coordinates import (",
    "    AltAz, CIRS, EarthLocation, FK4, FK5, GCRS, Galactocentric, GeocentricMeanEcliptic,",
    "    GeocentricTrueEcliptic, HCRS, HeliocentricMeanEcliptic, HeliocentricTrueEcliptic, ITRS,",
    "    PrecessedGeocentric, SkyCoord,",
    ")",
    "from astrobaryon.time import Time",
    "from astrobaryon.utils.iers import IERS_A, IERSRangeError",
    "",
    "",
    "def main() -> Raises[None, OSError | ValueError | IERSRangeError]:",
    "    table = IERS_A.open()",
    "    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)",
]
for number, text in enumerate(TIMES):
    program.append(f'    t{number} = Time("{text}")')
program.append('    many = Time(Array([2460700.5, 2460701.5]), format="jd", scale="utc")')
expected = []


def hop(mixed, far):
    """A frame to go to next from positions `far` parsecs away: its Baryon source, AstroPy's
    frame, and whether positions of an array are at two times in it. `mixed` says they are now,
    and `None` that the chain is for one position: a frame of `SOLAR` then needs its own time,
    as one frame cannot hold two yet."""
    kind = random.choice(KINDS)
    if kind == "PLAIN" or (kind == "Galactocentric" and far < 1.0):
        name = random.choice(PLAIN)
        return f'"{name}"', name, mixed
    if kind == "Galactocentric":
        return "Galactocentric()", Galactocentric(), mixed
    words, values = [], {}
    if kind in ("FK4", "FK5", *SOLAR[1:]) and random.random() < 0.6:
        equinox = random.choice(["J2000", "J2020", "B1950", "J2050"])
        words.append(f'equinox="{equinox}"')
        values["equinox"] = equinox
    observed = kind in ("GCRS", "CIRS", "ITRS", "AltAz")
    now = mixed
    if observed and mixed is not None and random.random() < 0.5:
        words.append("obstime=many")
        values["obstime"] = MANY
        now = True
    elif kind != "FK5" and (observed or (mixed and kind != "FK4") or random.random() < 0.6):
        number = random.randrange(len(T))
        words.append(f"obstime=t{number}")
        values["obstime"] = T[number]
        now = None if mixed is None else False
    if kind == "AltAz":
        words.append("location=site")
        values["location"] = SITE
    if kind in ("CIRS", "ITRS", "AltAz"):
        words.append("table=table")
    return f"{kind}({', '.join(words)})", CLASSES[kind](**values), now


def shown(c, name, index):
    """The parts of position `index` of `c`, or of one, that the program prints: each part's
    Baryon source and AstroPy's value."""
    frame = c.frame.name
    if frame in ("itrs", "galactocentric"):
        return [
            (f"{name}.{part}.value{index}", getattr(c, part).to_value(u.pc)) for part in "xyz"
        ]
    names = {"galactic": ("l", "b"), "supergalactic": ("sgl", "sgb"), "altaz": ("az", "alt")}
    pair = names.get(frame, ("lon", "lat") if "ecliptic" in frame else ("ra", "dec"))
    parts = [(f"{name}.{part}.degree{index}", getattr(c, part).degree) for part in pair]
    return [*parts, (f"{name}.distance.value{index}", c.distance.to_value(u.pc))]


for chain in range(CHAINS):
    array = chain % 2 == 1
    lon = [random.uniform(0.0, 360.0) for _ in range(2)]
    lat = [random.uniform(-85.0, 85.0) for _ in range(2)]
    far = random.choice([1e-7, 1e-4, 2.64])
    if array:
        start = SkyCoord(
            ra=np.array(lon) * u.deg, dec=np.array(lat) * u.deg,
            distance=np.array([far, 2 * far]) * u.pc,
        )
        given = [f"Array([{a!r}, {b!r}])" for a, b in (lon, lat, (far, 2 * far))]
    else:
        start = SkyCoord(ra=lon[0] * u.deg, dec=lat[0] * u.deg, distance=far * u.pc)
        given = [repr(lon[0]), repr(lat[0]), repr(far)]
    name = f"c{chain}"
    program.append(f"    {name} = SkyCoord(")
    program.append(f"        ra={given[0]} * u.deg,")
    program.append(f"        dec={given[1]} * u.deg,")
    program.append(f"        distance={given[2]} * u.pc,")
    program.append("    )")
    mixed = False if array else None
    for step in range(random.choice([2, 3, 3])):
        source, frame, mixed = hop(mixed, far)
        start = start.transform_to(frame)
        program.append(f"    {name}_{step} = {name}.transform_to(")
        program.append(f"        {source}")
        program.append("    )")
        name = f"{name}_{step}"
        for k in range(2 if array else 1):
            parts = shown(start, name, f"[{k}]" if array else "")
            program.append(f'    print("{chain}.{step}", {parts[0][0]})')
            program.append(f"    print({parts[1][0]}, {parts[2][0]})")
            row = [repr(float(np.atleast_1d(value)[k])) for _, value in parts]
            expected.append(f"{chain}.{step} {row[0]}")
            expected.append(f"{row[1]} {row[2]}")
with open("main.byn", "w", encoding="utf-8") as file:
    file.write("\n".join(program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as file:
    file.write("\n".join(expected) + "\n")
