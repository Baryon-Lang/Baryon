"""Writes the machine-readable tables that `tests/build/table_mrt.rs` reads, with AstroPy 8.0.3.

Run it in this directory with `python3 generate.py`.
"""

import gzip

import numpy as np
from astropy import units as u
from astropy.table import MaskedColumn, Table

ARCHIVE = """\
Made-up stars for a test                                     (Nobody, 2026)
================================================================================
Description:
    A catalog in the form of a CDS ReadMe with its table below. The names and
    the values are made up.

File Summary:
--------------------------------------------------------------------------------
 FileName      Lrecl  Records   Explanations
--------------------------------------------------------------------------------
stars.dat         60        4   The stars
--------------------------------------------------------------------------------

Byte-by-byte Description of file: stars.dat
--------------------------------------------------------------------------------
   Bytes Format Units    Label    Explanations
--------------------------------------------------------------------------------
   1-  7  A7    ---      Name     Name, in the order
                                  2 lists of stars give it
       9  A1    ---    n_Name     [AB] Component
  11- 12  I2    h        RAh      Right ascension (hours)
  14- 15  I2    min      RAm      Right ascension (minutes)
  17- 20  F4.1  s        RAs      Right ascension (seconds)
      22  A1    ---      DE-      Sign of the declination
  23- 24  I2    deg      DEd      Declination (degrees)
  26- 30  F5.2  mag      Vmag     [-2/20]?=99.99 Magnitude in V
  32- 34  I3    ---      Nobs     ?=- Observations
  36- 43  E8.2  10-3W/m2 Flux     ? Flux
  45- 49  F5.2  [-]      [Fe/H]   ?=-9.99 Metallicity
  51- 57  F7.2  mas/yr   pmRA     Proper motion
      59  A1    ---    l_Flux     Limit flag on Flux
--------------------------------------------------------------------------------
Note (1): A note between the description and the rows.
--------------------------------------------------------------------------------
HD 1    A 05:16:41.4 +45  0.08  12 1.25E-03 -0.13 +75.520 <
HD 22     18:36:56.3 -38 99.99 --- 2.50E+00 -9.99  200.94
HD 333  B 00:00:00.0 -00 -1.46   -          +0.42 -546.01 >
------  A 23:59:59.9 +07 19.99 999 1.00E-10  0.00    0.00
"""

CATALOG = """J/Made/Up/1        Two tables of one catalog               (Nobody, 2026)
================================================================================
File Summary:
--------------------------------------------------------------------------------
 FileName      Lrecl  Records   Explanations
--------------------------------------------------------------------------------
ReadMe            80        .   This file
bright.dat        21        3   Bright stars
field_?.dat       14        2   Stars of each field
--------------------------------------------------------------------------------

Byte-by-byte Description of file: field_*.dat, other.dat
--------------------------------------------------------------------------------
   Bytes Format Units   Label     Explanations
--------------------------------------------------------------------------------
   1-  6  A6    ---     Name      Name of the star
   8- 14  F7.3  deg     GLON      Galactic longitude
--------------------------------------------------------------------------------

Byte-by-byte Description of file: bright.dat
--------------------------------------------------------------------------------
   Bytes Format Units   Label     Explanations
--------------------------------------------------------------------------------
   1-  6  A6    ---     Name      Name of the star
   8- 12  F5.2  mag     Vmag      ?=99.99 Magnitude in V
  14- 21  F8.2  mas     Plx       Parallax (1)
--------------------------------------------------------------------------------
Note (1): Made up, as is all of this.
--------------------------------------------------------------------------------
"""
BRIGHT = """HD 1   -1.46   379.21
HD 22  99.99     4.20
------  5.00     0.11
"""
FIELD = """HD 7   359.500
HD 8     0.125
"""


def main() -> None:
    """Writes each file."""
    table = Table()
    table["name"] = ["Vega", 'it\'s a "b"', "é Per"]
    table["speed"] = [-20.6, 5.0, 123.456] * u.km / u.s
    table["flux"] = [1.5e-20, 2.25e-19, 1e-22] * u.erg / u.s / u.cm**2 / u.AA
    table["RAdeg"] = [279.23473479, 0.0, 359.5] * u.deg
    table["n"] = [np.iinfo("i8").min, 1, np.iinfo("i8").max]
    table["same"] = [7, 7, 7]
    table["small"] = np.array([-128, 5, 127], dtype="i1")
    table["note"] = MaskedColumn(["a", "", "naïve"], mask=[False, True, False])
    table["ratio"] = MaskedColumn([1.0, 0.0, 2.5], mask=[False, True, False])
    table.write("stars.mrt", format="ascii.mrt", overwrite=True)
    with open("archive.dat", "w", encoding="utf-8") as out:
        out.write(ARCHIVE)
    with open("ReadMe", "w", encoding="utf-8") as out:
        out.write(CATALOG)
    with open("bright.dat", "w", encoding="utf-8") as out:
        out.write(BRIGHT)
    # Without the time of the compression, so that the bytes are the same each time.
    with open("field_1.dat.gz", "wb") as out:
        out.write(gzip.compress(FIELD.encode(), mtime=0))


if __name__ == "__main__":
    main()
