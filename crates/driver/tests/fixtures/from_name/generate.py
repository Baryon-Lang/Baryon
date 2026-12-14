"""Writes `expected.txt`: what AstroPy 8.0.2 gives for `SkyCoord.from_name` of each name in
`NAMES` when Sesame answers with the position the OpenNGC extract in `data/openngc/openngc.tsv`
holds, right ascension and declination in degrees as AstroPy's `Angle` reads the row's text.
AstroPy reads Sesame's answer as `ICRS(ra * u.deg, dec * u.deg)`, then transforms it to the
frame asked for. Each name gets one line per frame, ICRS, Galactic, FK5 and the barycentric
mean ecliptic, `name<TAB>frame<TAB>lon<TAB>lat` in degrees, written with `repr`.

The build test `tests/build/from_name.rs` asks Baryon's `SkyCoord.from_name` for the same names
in the same frames and expects these lines to the last bit (roadmap 4.2.4.3).
"""

import csv
import pathlib

import astropy.units as u
from astropy.coordinates import ICRS, Angle, SkyCoord

HERE = pathlib.Path(__file__).resolve().parent
EXTRACT = HERE.parents[4] / "data" / "openngc" / "openngc.tsv"

NAMES = {"M31": "NGC0224", "m 13": "NGC6205", "Ring Nebula": "NGC6720", "M45": "Mel022",
         "NGC 7000": "NGC7000", "IC 434": "IC0434", "M 1": "NGC1952"}
FRAMES = ["icrs", "galactic", "fk5", "barycentricmeanecliptic"]

with open(EXTRACT, newline="", encoding="utf-8") as source:
    rows = {row["name"]: row for row in csv.DictReader(source, delimiter="\t")}
with open(HERE / "expected.txt", "w", encoding="utf-8") as out:
    for name, own in NAMES.items():
        row = rows[own]
        ra = float(Angle(row["ra"], unit="hourangle").degree)
        dec = float(Angle(row["dec"], unit="deg").degree)
        found = SkyCoord(ICRS(ra * u.deg, dec * u.deg))
        for frame in FRAMES:
            there = found if frame == "icrs" else found.transform_to(frame)
            lon = there.spherical.lon.degree
            lat = there.spherical.lat.degree
            out.write(f"{name}\t{frame}\t{float(lon)!r}\t{float(lat)!r}\n")
