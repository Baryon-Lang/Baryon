"""Makes table.fits, and its text files table.txt, table.cd and table.h, with AstroPy 8.0.3's
`fits.tabledump`. Its `fits.tableload` gives each column of them an empty TDIM card and writes a
False as a missing one, so what the program loads is compared with table.fits.

    python3 record.py
"""

import numpy as np
from astropy.io import fits

column = fits.Column
columns = [
    column(name="target", format="8A", array=["M31", "a b", ""]),
    column(name="flux", format="E", unit="Jy", array=[1.5, np.nan, -1e-30]),
    column(name="d", format="D", array=[0.1, 1e300, np.inf], disp="F8.3"),
    column(name="n", format="4J", array=[[1, 2, 3, 0], [4, 5, 6, 0], [7, 8, -9, 0]], dim="(2,2)"),
    column(name="good", format="L", array=[True, False, True]),
    column(name="b", format="B", array=[1, 2, 255]),
    column(name="i", format="I", null=-1, array=[1, -1, 3]),
    column(name="k", format="K", array=[1, 2, 2**62]),
    column(name="c", format="M", array=[1.5 + 2j, 0, 3 + 1e30j]),
    column(name='q"x', format="4A", array=['a"b', "c'd", "e"]),
]
table = fits.BinTableHDU.from_columns(columns, name="CAT")
table.header["OBJECT"] = ("M31", "what it is")
table.writeto("table.fits", overwrite=True)
fits.tabledump("table.fits", "table.txt", "table.cd", "table.h", overwrite=True)
