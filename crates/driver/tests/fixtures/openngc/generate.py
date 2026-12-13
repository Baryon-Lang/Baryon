"""Writes `positions.txt`: the position AstroPy 8.0.2's `Angle` reads from every tenth row of
the OpenNGC extract in `data/openngc/openngc.tsv`, 1,338 rows, the right ascension as hours and
the declination as degrees, both in degrees and written with `repr`, one row per line as
`name<TAB>ra<TAB>dec`. Every tenth row keeps the file small; any row can be checked.

The build test `tests/build/openngc.rs` looks every name up in the extract with Baryon's
`Catalogs.add_openngc` and expects these numbers to the last bit (roadmap 4.2.4.4).
"""

import csv
import pathlib

from astropy.coordinates import Angle

HERE = pathlib.Path(__file__).resolve().parent
EXTRACT = HERE.parents[4] / "data" / "openngc" / "openngc.tsv"

with open(EXTRACT, newline="", encoding="utf-8") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
with open(HERE / "positions.txt", "w", encoding="utf-8") as out:
    for row in rows[::10]:
        ra = Angle(row["ra"], unit="hourangle").degree
        dec = Angle(row["dec"], unit="deg").degree
        out.write(f"{row['name']}\t{float(ra)!r}\t{float(dec)!r}\n")
