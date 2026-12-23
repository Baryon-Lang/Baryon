"""Write the FITS files of this directory with AstroPy 8.0.3.

Run as `python3 generate.py` in an environment with `astropy==8.0.3`. `README.md` says what each
file holds and which test reads it.
"""

import warnings
from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.coordinates import SkyCoord
from astropy.io import fits
from astropy.table import MaskedColumn, QTable, Table
from astropy.time import Time

HERE = Path(__file__).parent

# The unit of each column of `units.fits`: some that FITS has, some it writes another way.
UNITS = {
    "speed": "km / s", "motion": "mas / yr", "flux": "erg / (Angstrom s cm2)", "wave": "micron",
    "pressure": "bar", "volume": "l", "angle": "uas", "warm": "deg_C", "part": "%", "ratio": "",
    "count": "ct / s", "mass": "solMass / yr", "root": "Jy(1/2) / Hz(1/2)", "far": "Mpc",
    "energy": "MeV", "force": "dyn", "tone": "Ms", "bright": "mag / arcsec2",
}


def main() -> None:
    """Writes every file."""
    units = Table()
    for at, (name, unit) in enumerate(UNITS.items()):
        kind = "f4" if name == "flux" else "f8"
        units[name] = np.array([at + 0.1, -at / 3.0, np.nan], dtype=kind)
        units[name].unit = u.Unit(unit)
    units.write(HERE / "units.fits", overwrite=True)

    stars = Table()
    stars["name"] = np.array(["Vega", "", "it's"])
    stars["plx"] = np.array([130.23, np.nan, 1.5])
    stars["plx"].unit = u.mas
    stars["rate"] = MaskedColumn(np.array([3, 4, 5], dtype="i4"), mask=[False, True, False])
    stars["rate"].unit = u.ct / u.min
    stars["seen"] = MaskedColumn(np.array([7, 8, 9], dtype="i2"), mask=[True, False, False])
    stars["id"] = np.array([2**63 + 1, 0, 5], dtype="u8")
    stars["B-V"] = np.array([0.0, 0.5, 1.0], dtype="f4")
    stars["good"] = np.array([True, False, True])
    stars["pair"] = np.array([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]])
    stars["day"] = np.array([1.0, 2.0, 3.0])
    stars["tag"] = np.array(["x", "y", "z"])
    stars.meta["OBSERVER"] = "O'Neil"
    stars.meta["EXPTIME"] = 3.5
    stars.meta["LONG"] = "a note that does not fit in one card of eighty characters, " * 2 + "end"
    stars.meta["comments"] = ["one", "two"]
    stars.write(HERE / "stars.fits", overwrite=True)
    with fits.open(HERE / "stars.fits") as file:
        # What AstroPy does not write but archives do: units that are not units, and one of texts.
        file[1].header.set("TUNIT9", "BJD - 2457000, days", after="TFORM9")
        file[1].header.set("TUNIT10", "m", after="TFORM10")
        file.writeto(HERE / "stars.fits", overwrite=True)

    parts = QTable()
    parts["far"] = [1.0, 2.0] * u.km
    parts["far"].info.description = "how far"
    parts["place"] = SkyCoord([1, 2] * u.deg, [3, 4] * u.deg, frame="fk5")
    parts["when"] = Time([51544.5, 51545.5], format="mjd", scale="tdb")
    parts.write(HERE / "parts.fits", overwrite=True)

    fits.PrimaryHDU(np.zeros((2, 2))).writeto(HERE / "image.fits", overwrite=True)


if __name__ == "__main__":
    warnings.simplefilter("ignore")
    main()
