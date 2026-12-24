"""Write `statuses.txt`, what AstroPy 8.0.3's `ut1_utc` and `pm_xy` give with `return_status=True`
for times in, before and after `finals2000A-slice.all`, for the test of roadmap 4.2.18.6 in
`../../build/iers.rs`.

Usage: python3 statuses.py
"""

from pathlib import Path

import numpy as np
from astropy.utils import iers

HERE = Path(__file__).parent


def main():
    """Write the file: a day's MJD, UT1-UTC and its status, the pole and its status, a line."""
    table = iers.IERS_A.open(str(HERE / "finals2000A-slice.all"))
    lines = []
    for quarter in range(-2, 172):
        mjd = 61359.75 + quarter * 0.25
        ut1, status = table.ut1_utc(2400000.5, np.float64(mjd), return_status=True)
        x, y, pole = table.pm_xy(2400000.5, np.float64(mjd), return_status=True)
        values = [float(value.value) for value in (ut1, x, y)]
        lines.append(f"{mjd} {values[0]} {status} {values[1]} {values[2]} {pole}")
    (HERE / "statuses.txt").write_text("\n".join(lines) + "\n")


main()
