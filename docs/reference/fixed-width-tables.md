# IPAC and fixed-width tables: `Table.read` and `Table.write`

In these files every column stands at a fixed place in each line, so a person can read them as they
are. `Table` of [`astrobaryon.table`](astrobaryon-table.md) reads and writes them, and `Table.info`
lists what one holds (roadmap 4.2.6.15,
[decision 0100](../decisions/0100-frames-with-units-times-and-positions.md)):

| `format=` | The file |
| --- | --- |
| `"ascii.ipac"`, `"ipac"` | The IPAC table of NASA's infrared archive (IRSA) and exoplanet archive, with types, units and notes |
| `"ascii.fixed_width"` | One line of names, with bars between the columns |
| `"ascii.fixed_width_two_line"` | One line of names, and one of dashes under each column |
| `"ascii.fixed_width_no_header"` | Rows alone, with bars between the columns |

The names are AstroPy's. No ending of a path chooses these formats, not even `.tbl`, so `format=` is
always written.

This program writes an IPAC table and reads it back:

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
    Table.write(stars, "stars.tbl", format="ascii.ipac", overwrite=True)
    print(Path("stars.tbl").read_text())
    again: DataFrame[Star] = Table.read("stars.tbl", format="ascii.ipac")
    print(again)
```

```text
|    name|parallax|visits|
|    char|  double|  long|
|        |     mas|      |
|    null|    null|  null|
 Wolf 359   415.18      7
 Ross 128   296.31   null

       name  parallax  visits
                  mas
0  Wolf 359    415.18       7
1  Ross 128    296.31    <NA>
```

The rules of [`Table.read`](astrobaryon-table.md#tableread) hold: the struct chooses the columns by
name, `columns=` ties a field to a column of another name, and the file's unit is converted to the
field's.

## What is read

- **Where a column stands** comes from the bars of the first line, or from the dashes under the names.
  Places count characters, so a name such as `Véga` moves nothing.
- **Every row is read whole.** Anything but spaces between the columns, or bars in the two formats
  that draw them, is a `ValueError` that names the row. AstroPy drops it: a digit under a bar of
  the header would change a number without a word.
- **Missing values.** An empty cell is missing, and so is the text that the fourth line of an IPAC
  header gives for its column, such as `null` or `-999`. A missing number is NaN in a `Quantity` and
  `None` in a field that may be `None`.
- **Spaces around a value** are not part of it.
- **A row with fewer characters than the header** has empty cells at its end. Blank lines are
  skipped, and so are lines that start with `#` in the three fixed-width formats.
- **A path that ends in `.gz`** is read as the file inside it.

An IPAC header gives each column's type. `integer`, `int` and `long` are whole numbers, `double`,
`float` and `real` are floats, and `char` and `date` are texts; a type may be cut as short as one
letter, as the format allows. Units are read as a [VOTable's](votable-files.md#units) are. The
fixed-width formats have no types and no units: each cell is read as its field's type, a `Quantity`
field cannot be read from them, and `Table.info` works out from the cells whether a column holds whole
numbers, floats or texts, as AstroPy does.

A file without a header has the columns `col1`, `col2` and so on. `columns=` gives them to the fields:

```python
from pathlib import Path

from astrobaryon.table import Table


class Star(Struct):
    name: str
    magnitude: f64


def main() -> Raises[None, OSError | ValueError]:
    Path("stars.txt").write_text("|   Vega | 0.03 |\n| Altair | 0.76 |\n")
    stars: DataFrame[Star] = Table.read(
        "stars.txt",
        format="ascii.fixed_width_no_header",
        columns={"name": "col1", "magnitude": "col2"},
    )
    print(stars)
```

```text
     name  magnitude
0    Vega       0.03
1  Altair       0.76
```

The notes above an IPAC header, `\name = value` and `\ a comment`, are in `Table.info(path,
format="ipac").meta`, the comments as a list named `comments`.

## What is written

The bytes are those AstroPy 8.0.3 writes for the same columns, with this exception: an empty text in
an IPAC table is written `null`, since a blank cell under a header that names `null` means the same
and some programs do not take it. Floats are written in the fewest digits that read back as the same
number.

These formats hold less than an [ECSV file](astrobaryon-table.md), and some columns do not come back as
they were:

- An empty text reads back as a missing value, and the spaces at both ends of a text are gone.
- A `bool` is written `True` or `False` in a column of texts. A field of `bool` reads it.
- A complex number is written `(1+2j)`. An IPAC table calls its column one of texts, as AstroPy does,
  and a field of `str` reads it.
- An IPAC table keeps `f32` as `float` and every whole number as `int` or `long`, which are read as
  `float64` and `int64`. A field of the narrower type still reads them.

What a file would lose without a trace is a `ValueError`, and nothing is written:

| The frame has | The message says |
| --- | --- |
| A column with a unit, in a fixed-width format | `a fixed-width file has no place for` it; write an IPAC or ECSV file |
| A column of `Time` or `SkyCoord` | which formats hold them |
| The text `null` in an IPAC table | an IPAC table writes it for a missing value |
| A text with a line break or another control character | a line cannot hold it |
| A text with a bar in a file without a header | the bar is what separates the columns |
| A row that would be blank, or read as a comment | it would `be lost` |
| A column's name the header cannot hold: in an IPAC table, anything but 1 to 40 letters, digits and underscores | give it another with `columns=` |
| No rows, in a file without a header | such a file cannot hold it |

A path that ends in `.gz` gives a gzipped file, where AstroPy writes a plain one under that name.
Other compressed names, such as `.bz2`, are an `OSError`.

## Cost

`Table.read` holds the file's bytes in memory and passes over them once.

Built with `--release` on a four-core Linux x86-64 container, an IPAC table of 300,000 rows and six
columns, 34 MB, reads in 0.26 to 0.28 seconds and writes in 1.26 to 1.32, three runs each. AstroPy
8.0.3 takes 0.81 to 0.84 and 4.0 to 4.1 seconds on the same machine.

## For AstroPy users

| AstroPy | Baryon | Differences |
| --- | --- | --- |
| `QTable.read(path, format="ascii.ipac")` | `stars: DataFrame[Star] = Table.read(path, format="ascii.ipac")` | A character under a bar of the header is an error, not dropped |
| `definition="left"` and `"right"` | Not built | A character under a bar is never part of a column, which is AstroPy's default, `"ignore"` |
| `t.write(path, format="ascii.ipac", DBMS=True)` | Not built | Names are checked by the rules of `DBMS=False` |
| `col_starts=`, `col_ends=`, `delimiter=`, `names=` | Not built | `columns=` gives the columns names |
| `t.meta["keywords"]`, `t.meta["comments"]` | `Table.info(path, format="ipac").meta` | A frame does not keep them, and `Table.write` writes none |
| `format="ascii.fixed_width"` with a column of units | An error | AstroPy drops the units |

## Validation

`tests/build/table_ipac.rs` reads the tables AstroPy 8.0.3 wrote in
[`tests/fixtures/fixed_width/`](../../crates/driver/tests/fixtures/fixed_width/README.md) and writes
each again byte for byte, reads a table with the forms an archive uses, whose values are those
AstroPy reads, and prints the message of each refusal. Outside the tests, 400 random tables in each
of the four formats came out byte for byte as AstroPy wrote them, and 15,000 damaged files gave a table
or an error, never a stopped program.
