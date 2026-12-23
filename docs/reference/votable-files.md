# VOTable files: `Table.read` and `Table.write`

VOTable is the XML format in which the Gaia archive, VizieR and the other services of the Virtual
Observatory give their tables. `Table` of [`astrobaryon.table`](astrobaryon-table.md) reads and writes
it, units included (roadmap 4.2.6.6,
[decision 0100](../decisions/0100-frames-with-units-times-and-positions.md)), and `Table.info` lists
what a file holds.

This program writes a small table and reads it back:

```python
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str
    parallax: Quantity[u.mas]
    visits: i32 | None


def main() -> Raises[None, OSError | ValueError]:
    stars = DataFrame([
        Star("Wolf 359", 415.18 * u.mas, 7),
        Star("Ross 128", 296.31 * u.mas, None),
    ])
    Table.write(stars, "stars.vot", overwrite=True)
    print(Table.info("stars.vot"))
    again: DataFrame[Star] = Table.read("stars.vot")
    print(again)
```

```text
stars.vot: 2 rows, 3 columns
name      type     unit  missing
name      string
parallax  float64  mas
visits    int32          1
       name  parallax  visits
                  mas        
0  Wolf 359    415.18       7
1  Ross 128    296.31    <NA>
```

The format is chosen by a path that ends in `.vot` or `.votable`, each also with `.gz` after it, or by
`format="votable"`. The rules of [`Table.read`](astrobaryon-table.md#tableread) hold: the struct
chooses the columns by name, `columns=` ties a field to a column of another name, and the file's unit
is converted to the field's.

## What is read

Versions 1.1 to 1.4 of the format, with the rows in any of three forms: `TABLEDATA`, which is text,
and `BINARY` and `BINARY2`, which are bytes in base64. A file compressed with gzip is read as it is.

| The column's `datatype` | The type `Table.info` gives, and the field that reads it |
| --- | --- |
| `boolean`, `bit` | `bool` |
| `unsignedByte`, `short`, `int`, `long` | `uint8`, `int16`, `int32`, `int64`: a field of whole numbers, `i32`, or of floats |
| `float`, `double` | `float32`, `float64`: a `Quantity`, `f32` or `f64` |
| `char`, `unicodeChar`, with any `arraysize` of one dimension | `string`: a `str` |
| `floatComplex`, `doubleComplex`, and any with several values in a row | Listed by `Table.info`, and not read yet |

- **A missing value** is an empty cell, a NaN, the number that the column's `VALUES` element gives as
  `null=`, or `?` in a `boolean`. It is `None` in a field that may be, and NaN in a column of floats.
  A `BINARY` row cannot say that a `bit` is missing, so AstroPy writes `False` there.
- **A column's name** is its `name`. A field also finds a column by its `ID`, which is what AstroPy
  calls the column, when no column has that name.
- **The spaces around a text** are not part of it, as in AstroPy. An ECSV file keeps them.
- **The notes in `info.meta`** are the table's `ID`, name and description, each `PARAM` with its unit,
  and the file's `COOSYS` and `TIMESYS` elements, which say what frame its positions are in and what
  scale its times are in. A column of angles reads as a plain `Quantity` whatever they say, so look
  there before making a `SkyCoord` or a `Time` of the columns.

Each of these is a `ValueError` that names the file, since going on would lose something:

| The file | The message |
| --- | --- |
| holds several tables | `x.vot: the file holds 2 tables, and Table reads one` |
| gives a unit Baryon does not know | `x.vot: the column 'x' has the unit 'log(cm.s**-2)', which Baryon does not know; give it a meaning with def_unit, and declare the field as a Quantity in that` |
| keeps its rows in FITS | `x.vot: the table's rows are in FITS, which Table does not read in a VOTable` |
| keeps its rows in another file | `x.vot: the table's rows are in another file, which is not read` |
| is an archive's answer that the query failed | `x.vot: No table found: `, then what the archive says |
| is cut short | `x.vot: row 1 is cut short`, or the line and column where the XML stops being well formed |

## Units

A VOTable names its units by the VOUnits standard, `mas.yr**-1`, and an older one by the rules of the
CDS in Strasbourg, `mas.yr-1` or `10+3J`. Both are read. A unit on a column of texts that is no unit,
such as `"h:m:s"`, only says how the text is written, and is left alone.

Archives give the surface gravity of a star in `log(cm.s**-2)`, which is no product of units. Give it a
meaning of its own, and its numbers keep it:

```python
from astrobaryon import units as u
from astrobaryon.table import Table

logg: Final = def_unit("log(cm.s**-2)", 1.0 * u.dex)


class Star(Struct):
    source_id: i64
    gravity: Quantity[logg]


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("gaia.vot", columns={"gravity": "logg_gspphot"})
    print(stars)
```

## What is written

`Table.write` writes version 1.4 with the rows as text. The bytes are those AstroPy 8.0.3's
`Table.write(path, format="votable")` gives for the same columns, but for these:

- **The comment on the second line** names Baryon, not AstroPy.
- **A number in front of a unit keeps all its digits.** `jupiterMass` is
  `1.8981245973360505e+27kg`, where AstroPy writes eight digits.
- **A unit the standard does not name is written in quotes**, `'electron'.s**-1`, as the standard
  says to and as AstroPy reads. AstroPy stops with an error when it is to write one.
- **Two columns whose names would make one `ID`**, such as `B V` and `B_V`, get different ones: the
  second is `B_V_2`, since the format allows an `ID` only once in a file.

Each of these is a `ValueError`, and nothing is written:

- A column of `Time` or `SkyCoord`. A VOTable keeps their scale and frame apart from the columns, which
  `Table` does not write yet; an ECSV file holds them. AstroPy refuses them too.
- A column of `i8`, `u16`, `u32` or `u64`, which the format does not have. Convert it to a wider type.
- A text with a character XML does not allow, such as the one numbered 0.
- A path that ends in `.gz`.

## Cost

`Table.read` holds the file's bytes in memory, twice for a compressed file or one with rows in base64.

Built with `--release` on a four-core Linux x86-64 container, a table of 300,000 rows and five columns
reads in 0.52 seconds from text and 0.70 from `BINARY2`, and writes in 0.83 to 0.85. AstroPy 8.0.3 takes
2.22, 2.63 and 5.2 seconds on the same machine. The same table is smaller and faster to read as
[FITS](astrobaryon-table.md#fits-files).

## For AstroPy users

| AstroPy | Baryon | Differences |
| --- | --- | --- |
| `QTable.read("stars.vot")` | `stars: DataFrame[Star] = Table.read("stars.vot")` | Columns are found by `name` first, then by `ID`; AstroPy uses `ID` unless `use_names_over_ids=True` |
| `t.write("stars.vot")` | `Table.write(stars, "stars.vot")` | |
| `t.write(path, tabledata_format="binary2")` | Not built | The rows are written as text |
| `Table.read(path, table_id=1)` | Not built | A file of several tables is an error, as it is in AstroPy without `table_id` |
| `votable.parse(path)`, its resources, groups and links | Not built | `Table.info(path).meta` has the notes above |

## Validation

`tests/build/table_votable.rs` reads the files AstroPy 8.0.3 wrote in
[`tests/fixtures/votable/`](../../crates/driver/tests/fixtures/votable/README.md): one table in each
of the three forms, with every type and with missing values, and a file with markup an archive uses,
whose values are those AstroPy reads. It writes a table of eighteen units again byte for byte, but for
the comment, and prints the message of each refusal.
