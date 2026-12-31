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
| `floatComplex`, `doubleComplex` | `complex64`, `complex128`: a field of either ([Complex numbers](astrobaryon-table.md#complex-numbers)) |
| Any with several values in a row | Listed by `Table.info`, and not read yet |

- **A missing value** is an empty cell, a NaN, the number that the column's `VALUES` element gives as
  `null=`, or `?` in a `boolean`. It is `None` in a field that may be, and NaN in a column of floats.
  A `BINARY` row cannot say that a `bit` is missing, so AstroPy writes `False` there.
- **A column's name** is its `name`. A field also finds a column by its `ID`, which is what AstroPy
  calls the column, when no column has that name.
- **The spaces around a text** are not part of it, as in AstroPy. An ECSV file keeps them.
- **The notes in `info.meta`** are the table's `ID`, name and description, each `PARAM` with its unit,
  and the file's `COOSYS` and `TIMESYS` elements, which say what frame its positions are in and what
  scale [its times](#times-and-positions) are in.

Each of these is a `ValueError` that names the file, since going on would lose something:

| The file | The message |
| --- | --- |
| holds several tables, and [`table_id=`](#files-of-several-tables) is not given | `x.vot: the file holds 2 tables; choose one with table_id=: 0 to 1, or 'stars', 'far'` |
| has no table that `table_id=` names | `x.vot: no table is table_id='moons'; choose 0 to 1, or 'stars', 'far'` |
| gives a unit Baryon does not know | `x.vot: the column 'x' has the unit 'log(cm.s**-2)', which Baryon does not know; give it a meaning with def_unit, and declare the field as a Quantity in that` |
| keeps its rows in FITS | `x.vot: the table's rows are in FITS, which Table does not read in a VOTable` |
| keeps its rows in another file | `x.vot: the table's rows are in another file, which is not read` |
| is an archive's answer that the query failed | `x.vot: No table found: `, then what the archive says |
| is cut short | `x.vot: row 1 is cut short`, or the line and column where the XML stops being well formed |

## Files of several tables

A catalog of VizieR may come as one file with several tables. `table_id=` of `Table.read` and
`Table.info` chooses one, as in AstroPy (roadmap 4.2.6.24): by its number, the first being 0 whatever
`RESOURCE` it stands in, or by its `ID`, in the same letters. A table without an `ID` is chosen by its
`name`. The number or the name may be one that the program works out.

```python
from astrobaryon import units as u
from astrobaryon.table import Table


class Source(Struct):
    id: int
    wide: Quantity[u.arcmin]


def main() -> Raises[None, OSError | ValueError]:
    print(Table.info("several.vot", table_id="far"))
    far: DataFrame[Source] = Table.read("several.vot", table_id="far")
    first: DataFrame[Source] = Table.read("several.vot", table_id=0)
    print(len(far), len(first))
```

Without `table_id=` such a file is an error that lists its tables, which is also the way to see what a
file holds. A number below 0 is an error. So is `table_id=` for a file that is not a VOTable, and
together with `hdu=`, which chooses a table of a [FITS
file](astrobaryon-table-fits.md#files-of-several-tables).

The tables that were not chosen are passed over, not kept, and the reading stops at the end of the
chosen one. The file is still read into memory whole.

## Times and positions

AstroPy 8.0.3 refuses to write a column of times or of positions to a VOTable, and reads such columns
as plain numbers. `Table` follows the format's standard, version 1.4, which has a place for both
(roadmap 4.2.6.18): a `TIMESYS` element gives the scale of times and the Julian date they count from,
a `COOSYS` element gives a frame and its equinox, and each column names the element it is in with
`ref`. Any program that reads VOTables opens the files, AstroPy included.

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table
from astrobaryon.time import Time


class Transit(Struct):
    middle: Time
    place: SkyCoord


def main() -> Raises[None, OSError | ValueError]:
    middle = Time("2024-01-01T10:00:00", scale="tdb")
    place = SkyCoord(ra=10.5 * u.deg, dec=41.0 * u.deg)
    Table.write(DataFrame([Transit(middle, place)]), "transits.vot", overwrite=True)
    print(Table.info("transits.vot"))
    transits: DataFrame[Transit] = Table.read("transits.vot")
    print(transits.middle.scale, transits.middle.isot, transits.place.galactic.l.deg)
```

```text
transits.vot: 1 rows, 3 columns
name       type      unit
middle     Time
place.ra   SkyCoord  deg
place.dec  SkyCoord  deg
tdb ['2024-01-01T10:00:00.000'] [121.01374279]
```

A column is read by a field `Time` when its `TIMESYS` has one of the scales a `Time` has, or an older
name of one, such as `TDT` for `tt` or `GMT` for `utc`:

| The column holds | The `Time`'s format |
| --- | --- |
| Numbers that count from `JD-origin` or `MJD-origin`, in days | `jd` or `mjd` |
| Numbers that count from another Julian date, such as Gaia's `timeorigin="2455197.5"`, or in another unit of time | `jd`. The date and the numbers are kept apart, so no digit is lost |
| Years, with no `timeorigin` | `jyear` |
| Texts, `2024-01-01T10:00:00.5` | `isot`, with the digits the column has room for, or 3 when it does not say |

A field that is a `Quantity`, a float or a `str` reads the same column as it stands, whatever the
`TIMESYS` says. That is how to read times in a scale `Time` does not have, such as `GPS`.

A field `place: SkyCoord` reads the columns `place.ra` and `place.dec`, with `place.distance` and the
other parts when they are there, as [in an ECSV file](astrobaryon-table.md#columns-of-positions), and `place.l`
and `place.b` in a galactic frame. An archive gives its angles names of their own, `ra` and `dec`, so
read those as two quantities and make the `SkyCoord` of them:
`SkyCoord(ra=stars.ra, dec=stars.dec, frame="icrs")`. The notes in `info.meta` say which frame they
are in, and the date they are of, its `epoch`.

A `COOSYS` with an `epoch`, such as `J2016.0`, gives the positions that time of observation, their
`obstime`, unless the file has a column `place.obstime`.

What `Table.write` makes of each column:

| The column | What the file has |
| --- | --- |
| Times in the format `jd`, `mjd`, `jyear` or `jyear_str` | Numbers in days or years. A number of days keeps a `jd` to 40 microseconds and an `mjd` to one |
| Times in the format `isot`, `iso`, `fits` or `datetime` | Texts, with a `T` between date and time and the digits of the times' `precision`. They come back as `isot` |
| Positions in ICRS, FK5, FK4, galactic or supergalactic | A column for each part, with a `COOSYS`. The times of observation are a column of their own, `place.obstime` |

A `Time` does not know where its times were taken, so the `refposition` the standard asks for is
`UNKNOWN`.

Each of these is a `ValueError` that names the file and the column:

- A column read as a `Time` or a `SkyCoord` that names no `TIMESYS` or `COOSYS`, or one with a scale,
  a date or a frame that is not read. An equinox and an epoch must be years of at most four digits.
- Positions whose columns name two frames, such as `place.ra` in ICRS and `place.dec` in FK5.
- An empty cell in either: a `Time` and a `SkyCoord` cannot be missing.
- Writing times in another format, such as `unix`, or positions in another frame, such as an ecliptic
  one. The message says what to convert to.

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

Each of these is a `ValueError` but the last, and nothing is written:

- Times or positions the format has [no place for](#times-and-positions).
- A column of `i8`, `u16`, `u32` or `u64`, which the format does not have. Convert it to a wider type.
- A text with a character XML does not allow, such as the one numbered 0.
- A path that ends in `.bz2`, `.xz` or another compressed name, an `OSError`. One that ends in `.gz`
  gives a gzipped file, as in AstroPy.

## Cost

`Table.read` holds the file's bytes in memory, twice for a compressed file or one with rows in base64.

Every core reads its own part of a long table. A file with a mistake in its rows is read a second
time, one row after another, to name the row or the line.

Built with `--release` on a four-core Linux x86-64 container, a table of 300,000 rows and six columns
reads in 0.10 seconds from text and 0.14 from `BINARY2`, and on one core in 0.23 and 0.42. AstroPy
8.0.3 takes 2.1 and 2.7 seconds on the same machine. A like table is written in 0.34 seconds, or 0.6
on one core, where AstroPy takes 5.2. The same table is smaller and faster to read as
[FITS](astrobaryon-table-fits.md).

## For AstroPy users

| AstroPy | Baryon | Differences |
| --- | --- | --- |
| `QTable.read("stars.vot")` | `stars: DataFrame[Star] = Table.read("stars.vot")` | Columns are found by `name` first, then by `ID`; AstroPy uses `ID` unless `use_names_over_ids=True` |
| `t.write("stars.vot")` | `Table.write(stars, "stars.vot")` | |
| `t.write("shots.vot")` with a `Time` or a `SkyCoord` column | `Table.write(shots, "shots.vot")` | AstroPy raises; the file here has [`TIMESYS` and `COOSYS`](#times-and-positions) |
| `Time(t["time"], format="jd", scale="tcb")` after reading | `time: Time` in the struct | The file gives the scale and the date the numbers count from |
| `t.write(path, tabledata_format="binary2")` | Not built | The rows are written as text |
| `Table.read(path, table_id=1)`, `table_id="far"` | The same | -1 is an error; AstroPy reads the last table. Of two tables with one name the first is read, AstroPy's the last. The numbers follow the file, where AstroPy counts a `RESOURCE`'s own tables before those of a `RESOURCE` inside it. A space in a name stays a space, which AstroPy makes `_` |
| `votable.parse(path)`, its resources, groups and links | Not built | `Table.info(path).meta` has the notes above |

## Validation

`tests/build/table_votable.rs` reads the files AstroPy 8.0.3 wrote in
[`tests/fixtures/votable/`](../../crates/driver/tests/fixtures/votable/README.md): one table in each
of the three forms, with every type and with missing values, and a file with markup an archive uses,
whose values are those AstroPy reads. It writes a table of eighteen units again byte for byte, but for
the comment, and prints the message of each refusal.

`tests/build/table_votable_objects.rs` writes a time in each format and a position in several frames
and reads them back, and reads an archive's times and positions, which are those AstroPy's `Time` and
`SkyCoord` make of the same numbers. During development, 400 random files AstroPy wrote, in every
scale, five frames and the three forms, gave its times to the last bit and its positions to 3e-14
degrees, and 3,200 damaged ones gave an error or a table, never a crash.

`tests/build/table_votable_parts.rs` reads tables of 9,000 rows, long enough for several cores to
share. During development, 700 random tables of up to 9,000 rows in the three forms, a third of them
damaged, gave the rows and the messages that reading them row by row gives.
