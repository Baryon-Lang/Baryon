# CDS and AAS tables: `Table.read` and `Table.write`

The CDS in Strasbourg, which runs VizieR, and the AAS journals give their tables as text whose columns
stand at fixed places, under a byte-by-byte description of each column. The AAS calls its form a
machine-readable table, MRT. `Table` of [`astrobaryon.table`](astrobaryon-table.md) reads both and
writes the MRT form, units included, and `Table.info` lists what a file holds (roadmap 4.2.6.16,
[decision 0100](../decisions/0100-frames-with-units-times-and-positions.md)).

This program writes a small table and reads it back:

```python
from pathlib import Path

from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str
    parallax: Quantity[u.mas]
    visits: i64 | None


def main() -> Raises[None, OSError | ValueError]:
    stars = DataFrame([
        Star("Wolf 359", 415.18 * u.mas, 7),
        Star("Ross 128", 296.31 * u.mas, None),
    ])
    Table.write(stars, "stars.mrt", format="ascii.mrt", overwrite=True)
    print(Path("stars.mrt").read_text())
    again: DataFrame[Star] = Table.read("stars.mrt", format="ascii.mrt")
    print(again)
```

```text
Title:
Authors:
Table:
================================================================================
Byte-by-byte Description of file: table.dat
--------------------------------------------------------------------------------
 Bytes Format Units  Label     Explanations
--------------------------------------------------------------------------------
 1- 8  A8     ---    name     Description of name
10-15  F6.2   mas    parallax [296.31/415.18] Description of parallax
   17  I1     ---    visits   [7]? Description of visits
--------------------------------------------------------------------------------
Notes:
--------------------------------------------------------------------------------
Wolf 359 415.18 7
Ross 128 296.31

       name  parallax  visits
                  mas
0  Wolf 359    415.18       7
1  Ross 128    296.31    <NA>
```

The formats are named as in AstroPy: `"ascii.mrt"` or `"mrt"`, and `"ascii.cds"` or `"cds"`, which are
read alike. No ending of a path chooses them. The rules of
[`Table.read`](astrobaryon-table.md#tableread) hold: the struct chooses the columns by name,
`columns=` ties a field to a column of another name, such as `columns={"iron": "[Fe/H]"}`, and the
file's unit is converted to the field's.

## A catalog with a ReadMe

The CDS keeps a catalog as one `ReadMe` and a file of rows for each table, often compressed.
`readme=`, AstroPy's keyword, names the `ReadMe`:

```python
stars: DataFrame[Star] = Table.read("table1.dat.gz", format="ascii.cds", readme="ReadMe")
print(Table.info("table1.dat.gz", format="ascii.cds", readme="ReadMe"))
```

- **The table's own part** of the `ReadMe` is the first whose line `Byte-by-byte Description of file:`
  names the file, without its folder and `.gz`. The line may name several files, and by a pattern,
  `spectra_*.dat`: `*` is any text, `?` one character and `[ab]` one of those. A file that no line names
  is a `ValueError`.
- **Every line of the table's file is a row**, except a blank one.
- **It goes with `format="ascii.cds"`**, as in AstroPy. With another format, or none, it is a
  `ValueError`, and so is a `ReadMe` with `Table.write`, a mistake the compiler finds.
- **A table split into `table1.dat.00`, `table1.dat.01` and so on**, as a few old catalogs have it, is
  read one part at a time only if the `ReadMe` names the parts. AstroPy joins them.

## What is read

- **The description and the rows stand in one file**, as the journals give a table, or the description
  stands in [a `ReadMe` of its own](#a-catalog-with-a-readme), as in most catalogs of VizieR.
- **The rows start after the last line of dashes or equal signs** in the file, so notes may stand
  before them.
- **Each column is described by** its bytes, a Fortran format (`I` is a whole number, `F` and `E` are
  floats, `A` is a text), its unit, its name and an explanation. An explanation may go on over several
  lines.
- **Missing values.** An empty cell is missing. So is the text after `?=` in the explanation, such as
  `?=99.99`, and one to four dashes for `?=-`. A missing number is NaN in a `Quantity` and `None` in
  a field that may be `None`.
- **What stands between the columns** is skipped, since many files have marks there that the
  description leaves out, such as the colons of `05:16:41`. A number that goes on outside its column
  is a `ValueError` that names the row. AstroPy cuts it.
- **Units** are those of the CDS: `mas/yr`, `10-3W/m2`, `Msun`, and `[-]`, which is `u.dex`. A column
  with a unit in brackets, such as `[cm/s2]`, is the logarithm of that unit, `u.dex(u.cm / u.s ** 2)`.
  AstroPy reads it too, but cannot write it; Baryon writes `[cm.s-2]`.
- **A path that ends in `.gz`** is read as the file inside it.

A position is often in seven columns, `RAh`, `RAm`, `RAs`, `DE-`, `DEd`, `DEm` and `DEs`. Read the sign
`DE-` as a `str` and use it: the degrees of `-00 30 15` are 0, which has no sign.

## What is written

`Table.write(stars, "stars.mrt", format="ascii.mrt")` writes the bytes AstroPy 8.0.3 does, with
`Title:`, `Authors:`, `Table:` and `Notes:` left empty for you to fill in, and `Description of` the
column's name as each explanation. These are the exceptions, most of them because AstroPy's file
would not read back as the same numbers:

- **A column with both large and small numbers**, such as `1.5e-20` and `123.456`, is written with an
  exponent and all the digits of each. AstroPy writes the second as `1.2e+02`.
- **Each column is as wide as its widest number.** AstroPy counts too few characters for some
  exponents, which moves the columns after it.
- **Digits past a number's own are zeros.** AstroPy goes on with those of the binary number nearest to
  it, `0.10000000000000001`.
- **Limits and `?`** follow the values: `?` stands where a value is missing. AstroPy decides by the kind
  of its column.
- **A unit** has all its digits, where AstroPy keeps eight, and one the CDS does not name, such as
  `electron`, is written by its name, where AstroPy stops with an error.
- **Complex numbers** raise `ValueError`: write the real and the imaginary parts as two columns.
- **A column named after a magnitude** has no unit unless its field has one. AstroPy writes `mag`.
- **A table of no rows** is written. AstroPy stops with an error.

The format holds less than an [ECSV file](astrobaryon-table.md):

- An empty text reads back as a missing value, and the spaces at both ends of a text are gone.
- A NaN in a `Quantity` is a missing value and is written as an empty cell. One in a field of `f64` is
  written `nan`.
- A `bool` is written `True` or `False` in a column of texts. A field of `bool` reads it.

Each of these is a `ValueError`, and nothing is written:

- A column of `Time` or `SkyCoord`. AstroPy writes a position in the seven columns above, rounded.
- A unit with a power that is not whole, such as `m(1/2)`, which no reader knows.
- A column's name that is empty or has a space.
- A text with a line break or another control character.
- A row that would be blank, only dashes, or the start of another description.
- `format="ascii.cds"`, as in AstroPy.

A path that ends in `.gz` gives a gzipped file, where AstroPy writes a plain one under that name.

## Cost

`Table.read` holds the file's bytes in memory and passes over them twice, once for the last line of
dashes and once for the rows.

Built with `--release` on a four-core Linux x86-64 container, a table of 300,000 rows and six columns,
34 MB, reads in 0.29 to 0.33 seconds and writes in 2.3 to 2.5, three runs each. AstroPy 8.0.3 takes 0.77
to 0.93 and 15 seconds on the same machine.

## For AstroPy users

| AstroPy | Baryon | Differences |
| --- | --- | --- |
| `QTable.read(path, format="ascii.cds")` | `stars: DataFrame[Star] = Table.read(path, format="ascii.cds")` | A number that goes on outside its column is an error; so is a file with several descriptions |
| `Table.read(path, readme="ReadMe", format="ascii.cds")` | The same, with the frame's type named | A table split into several files is not joined |
| `data_start="guess"` | Not built | The rows start after the last line of dashes |
| `t.write(path, format="ascii.mrt")` | `Table.write(stars, path, format="ascii.mrt")` | The exceptions above |
| `t["x"].description` | `Table.info(path, format="ascii.cds").descriptions` | A frame does not keep them |

## Validation

`tests/build/table_mrt.rs` reads the table AstroPy 8.0.3 wrote in
[`tests/fixtures/machine_readable/`](../../crates/driver/tests/fixtures/machine_readable/README.md)
and writes it again byte for byte, reads a table as the CDS gives it, whose values are those AstroPy
reads, and prints the message of each refusal.
It reads two tables of a catalog by their `ReadMe`. The eight tables with a `ReadMe` in AstroPy's own
tests gave the same columns, types, units and rows, and 3,000 random patterns named the same files as
Python's `fnmatch` says.

Outside the tests, `Table.info` gave AstroPy's columns, units and counts of missing values for the six
sample files that AstroPy reads. 2,000 random tables read back as they were written; of 500 of
them, AstroPy read all of Baryon's files right, and 384 of its own. 224 units were written as AstroPy
writes them, but for the exceptions above. 15,000 damaged files gave a table or an error, never a
stopped program.
