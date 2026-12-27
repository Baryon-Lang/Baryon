"""Writes `eopc04-made.txt` and `eopc04-made.expected`: an `eopc04` file of made-up numbers, and what
AstroPy 8.0.3 reads from it.

    python make_eopc04.py  # in this folder

The numbers are invented, so the file is nobody's data; its columns, heading and digits are those of
`eopc04.1962-now`. The days run over the end of June 2015, where UT1-UTC jumps by a leap second.
"""

import math
import pathlib

from astropy.time import Time
from astropy.utils import iers

here = pathlib.Path(__file__).parent
lines = ["# A made-up file in the format of eopc04.1962-now"]
lines += ["# "] * 4 + ["# YR  MM  DD  HH       MJD        x(\")        y(\")  UT1-UTC(s)"]
for k in range(12):
    mjd = 57198 + k
    year, month, day = Time(mjd, format="mjd").iso[:10].split("-")
    x = 0.1 * math.sin(k) - 0.02
    y = 0.3 + 0.05 * math.cos(2 * k)
    ut1 = -0.67 - 0.0011 * k - 0.0003 * math.sin(3 * k) + (1.0 if mjd >= 57204 else 0.0)
    line = f"{int(year):4d}{int(month):4d}{int(day):4d}   0{mjd:10.2f}{x:12.6f}{y:12.6f}{ut1:12.7f}"
    line += "    0.000100   -0.000200    0.000300    0.000400   0.0010000"
    lines.append(line + "    0.000030    0.000030   0.0000100" + "    0.000010" * 4 + "   0.0000100")
made = here / "eopc04-made.txt"
made.write_text("\n".join(lines) + "\n")

table = iers.IERS_B.read(made)
iers.conf.iers_degraded_accuracy = "ignore"
with open(here / "eopc04-made.expected", "w") as out:
    for jd1, jd2 in [
        (2457198.5, 0.0), (2457200.0, 0.1), (2457203.5, 0.999), (2457204.5, 0.25),
        (2457209.0, 0.25), (2457209.5, 0.5), (2457198.0, 0.25),
    ]:
        ut1, source = table.ut1_utc(jd1, jd2, return_status=True)
        x, y, pole = table.pm_xy(jd1, jd2, return_status=True)
        print(ut1.value, x.value, y.value, source, pole, file=out)
