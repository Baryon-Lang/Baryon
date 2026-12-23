"""Writes the tables of this directory with AstroPy; `README.md` says what they hold."""

from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.table import QTable

HERE = Path(__file__).parent


def main() -> None:
    """Writes one table in three formats."""
    table = QTable()
    table["ratio"] = [1.0, 2.0] * u.dimensionless_unscaled
    table["share"] = [10.0, 20.0] * u.percent
    table["bright"] = [1.0, 2.0] * u.mag
    table["number"] = [3.0, 4.0]
    table["single"] = np.array([1.5, 2.5], dtype="f4") * u.dimensionless_unscaled
    table.write(HERE / "ratios.ecsv", overwrite=True)
    table.write(HERE / "ratios.fits", overwrite=True)
    table.write(HERE / "ratios.vot", format="votable", overwrite=True)


if __name__ == "__main__":
    main()
