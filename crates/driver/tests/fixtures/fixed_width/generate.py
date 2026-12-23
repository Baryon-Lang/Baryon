"""Writes the tables of text that `tests/build/table_ipac.rs` reads, with AstroPy 8.0.3.

Run it in this directory with a Python that has AstroPy; it prints what AstroPy reads in
`archive.tbl`, for the test's expected output.
"""

import numpy as np
from astropy import units as u
from astropy.io import ascii as text
from astropy.table import MaskedColumn, Table

ARCHIVE = r"""\fixlen = T
\RowsRetrieved = 3
\ORIGIN = 'IPAC Infrared Science Archive'
\SQL = 'SELECT name, ra '
\SQL = 'FROM made_up'
\radius =    2.5E+00
\ Written for a test; the stars are made up
\ é is a letter of two bytes

|--name------|     ra|      dec|--Kmag---|  err|n   |       when|  ratio|
|           c| double|        d|        r|float|   i|         da|      d|
|            |    deg|      deg|      mag|  mag| ---|      y-m-d|       |
|        null|       |         |    -99.9|  nul|  -1|       null|   null|
 Véga à côté   279.23   38.7837      0.03   .02    7  2025-01-02  1.5e-3
\ a comment between the rows
 b Per A        79.17   -45.998     -99.9   nul   -1        null    null

 null             -.5       +7.       1e1   0.5   12    2025-1-3     nan
"""


def main():
    table = Table()
    table["name"] = ["Vega", "it's a \"b\"", "Wolf 359"]
    table["ra"] = np.array([279.23473479, 1e-20, -0.0]) * u.deg
    table["flux"] = np.array([3.6e-9, 1.0, 1e22], dtype="f4") * u.erg / u.s / u.cm**2 / u.AA
    table["pm"] = np.array([1.5, np.nan, np.inf]) * u.mas / u.yr
    table["n"] = np.array([1, -(2**63), 2**63 - 1])
    table["small"] = np.array([1, -128, 127], dtype="i1")
    table["word"] = np.array([0, 65535, 1], dtype="u2")
    table["good"] = [True, False, True]
    table["note"] = MaskedColumn(["a", "b", "naïve"], mask=[False, True, False])
    table["count"] = MaskedColumn([1, 2, 3], mask=[True, False, False], dtype="i4")
    table["x"] = MaskedColumn([1.0, 2.0, 2.5], mask=[False, True, False])
    table.write("stars.tbl", format="ascii.ipac", overwrite=True)
    table[:0].write("empty.tbl", format="ascii.ipac", overwrite=True)
    for name in ["ra", "flux", "pm"]:
        table[name] = table[name].value
    table.write("stars.bars", format="ascii.fixed_width", overwrite=True)
    table.write("stars.dashes", format="ascii.fixed_width_two_line", overwrite=True)
    table.write("stars.plain", format="ascii.fixed_width_no_header", overwrite=True)
    with open("archive.tbl", "w", encoding="utf-8") as out:
        out.write(ARCHIVE)
    archive = text.read("archive.tbl", format="ipac")
    print(archive)
    print(archive.info)
    print(archive.meta)


main()
