# FITS tables with units

A FITS binary table is the format of telescopes and archives. `Table` of
[`astrobaryon.table`](astrobaryon-table.md) reads and writes one with its units and its columns of times
and of sky positions (roadmap 4.2.6.7, 4.2.6.11 and 4.2.6.14): `Table.read("stars.fits")`, `Table.write(stars, "stars.fits")` and
`Table.info("stars.fits")`. [`fits.getdata`](fits-tables.md) reads the same tables without units. The
rules of [`Table.read`](astrobaryon-table.md#tableread) hold: the struct chooses the columns by name and
the file's unit is converted to the field's.

- **The table read is the file's first**, as in AstroPy, unless [`hdu=`](#files-of-several-tables)
  chooses another. It may be an [ASCII table](fits-tables.md#ascii-tables).
  A [gzipped file](data-files.md#gzipped-files), `.fits.gz`, is read, and none is written: under
  that name `Table.write` writes a plain file.
- **A column's unit is its `TUNITn` card**, `erg s-1 cm-2`. A blank card is no unit, and a field
  `Quantity[u.dimensionless_unscaled]` reads a column without one, since FITS cannot say that a
  number has none.
- **A missing value** is NaN in a column of floats, the column's `TNULLn` in one of whole numbers, and
  an empty text. It is `None` in a field that may be, and NaN in a `Quantity`.
- **A plain field on a column whose unit is not one**, such as `BJD - 2457000, days` in the files of
  the TESS telescope, or on a text with a unit, is a `ValueError`. `fits.getdata` reads such a column.
- **A part of a `SkyCoord` that AstroPy wrote**, `place.ra`, read as a plain angle is a `ValueError`,
  since its frame stands in other cards. Read the whole [position](#positions-in-fits-files).
- **`Table.write` gives the bytes AstroPy 8.0.3 gives** for a `Table` of the same columns with units,
  but for a column of texts shorter than the `Table` declares, whose width is that of its longest
  text here.
- **A unit FITS does not have is written with those it has**, as AstroPy writes it: `bar` as
  `10**5 Pa`, `micron` as `um`. A unit it cannot write is a `ValueError`: `u.electron`, which has no
  name there, or a week, 7 days, since a FITS unit's number is a power of 10. AstroPy warns of the
  first and leaves the unit out.

## Files of several tables

Archives put several tables in one file, each in an HDU of its own. `hdu=` of `Table.read` and
`Table.info` chooses one, as in AstroPy (roadmap 4.2.6.23): by its number, the file's first HDU being 0,
or by its name, the card `EXTNAME`, in small letters or capitals. A number below 0 counts from the
file's end, -1 being the last, as in [`fits.getdata`](fits-tables.md), which AstroPy's `Table.read` does not take. The number or the
name may be one that the program works out. `fits.info(path)` lists them.

```python
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    id: int
    width: Quantity[u.arcsec]


def main() -> Raises[None, OSError | ValueError]:
    print(Table.info("survey.fits", hdu="STARS"))
    stars: DataFrame[Star] = Table.read("survey.fits", hdu="STARS")
    last: DataFrame[Star] = Table.read("survey.fits", hdu=-1)
    print(len(stars), len(last))
```

An HDU that is not a binary table, or that the file does not have, is an error: `ValueError`, or
`OSError` for a number past the file's end. So is `hdu=` for a file that is not FITS. When a file has only one
table, AstroPy 8.0.3 reads that one whatever `hdu=` says, with a warning that this will be an error in a
later version.

## Times in FITS files

A field `seen: Time` reads a column that the file says holds times, and `Table.write` writes one as
AstroPy does (roadmap 4.2.6.11): two `f64`s in each row, whose sum is the Julian date, with the scale in
the column's `TCTYPn` card. A time keeps every bit, where a text in an ECSV file keeps the digits of
its precision. FITS has no place for a column's format and precision, so they come back as `jd` and 3.

AstroPy's `Table.read` gives such a column as numbers unless it is given `astropy_native=True`. Here
the field's type says which is meant, and a column of times read as plain numbers is an error, since its
scale would be lost.

Files that other programs wrote are read by the same rules as AstroPy's:

- **A column holds times** when its `TCTYPn` is a scale, `TDB`, or `TIME`, which stands for the scale in
  the table's `TIMESYS`; or when it has no `TCTYPn` and has a `TCUNIn` of `d` or a `TRPOSn`. `TDT`, `ET`,
  `UT`, `GMT` and `IAT` are older names of scales.
- **One number in each row** is a Modified Julian date, or a Julian date when the table has
  `JDREF = 0`. **A text** is a date and time, `2020-01-01T01:02:03.4`.
- **`TRPOSn`, the place the times are for**, such as `BARYCENTER`, is not kept by a `Time`. `Table.info`
  lists it with the file's notes.

### Times that count from a date

X-ray and gamma-ray telescopes write the seconds since a date that the header gives. A field that is a
`Time` reads them as times (roadmap 4.2.6.25), and a `Quantity` reads the same column as seconds:

```python
from astrobaryon.table import Table
from astrobaryon.time import Time


class Event(Struct):
    time: Time


def main() -> Raises[None, OSError | ValueError]:
    events: DataFrame[Event] = Table.read("events.fits", columns={"time": "TIME"})
    print(events.time.iso[0], events.time.scale)
```

- **The date** is `MJDREF`, or the sum of `MJDREFI` and `MJDREFF`; without those `JDREF`, `JDREFI` and
  `JDREFF`; without those the text in `DATEREF`. This is the order of the FITS standard.
- **The unit** is the column's `TCUNIn` or `TUNITn`, or else the table's `TIMEUNIT`: `s`, `min`, `h` or `d`.
  Numbers without any of these stay numbers: AstroPy would count days, and the standard seconds.
- **The scale** is the column's `TCTYPn`, or else the table's `TIMESYS`, or UTC when it has neither, as the
  standard says. In UTC a day with a leap second is a second longer.
- **`TIMEOFFS`**, or in a file without it `TIMEZERO`, or `TIMEZERI` and `TIMEZERF`, is added to every
  time, in the unit `TIMEUNIT`, or seconds.
- **Any column that counts in a unit of time** can be read so, such as `START` and `STOP` of a table of good
  time intervals. The header does not say which columns are dates and which are lengths of time, like an
  exposure, so the field's type decides.

Each time is the date plus an interval, with the bits of AstroPy's `Time(...) + TimeDelta(...)`. AstroPy's
own `Table.read(path, astropy_native=True)` adds a `MJDREF`, and overlooks `MJDREFI`, `TIMEOFFS` and
`TIMEZERO`, which gives wrong dates without an error.

### Columns that stay numbers

These columns are read as numbers with their unit, not as a `Time`, and `Table.info` lists their
`TCTYPn` with the notes:

- Times that count in another unit than those above or in none, or in the scale `GPS`.
- Seconds in a table whose header gives no date.
- A column with a scale of its own, a `TSCALn`, a `TZEROn`, a `TCRVLn` other than 0 or a `TCDLTn` other
  than 1.
- Times at a place on Earth, `TOPOCENTER` with the place in `OBSGEO-X`, which a column does not hold.
  Two numbers in each row are an error then.

A missing time is an error that names its row, since a `Time` cannot be missing. So is a time that
counts to a day no date can name, before 4800 BC or more than 2.7 million years from now, as a
damaged row of 1e17 seconds does. AstroPy's `Time` holds such a day in TT and raises when its date is asked for;
in UTC it raises at once.

## Positions in FITS files

A field `place: SkyCoord` reads a column of positions that AstroPy or Baryon wrote, and `Table.write`
writes one as AstroPy does (roadmap 4.2.6.14). FITS has no cards for the frame of two columns, so AstroPy
writes a column of numbers for each part, `place.ra` and `place.dec`, and describes the frame, its
equinox and the time of observation as YAML in the header's `COMMENT` cards, the text that an
[ECSV file](astrobaryon-table.md#columns-of-positions) has.

This keeps the stars within a degree of a point, with their frame and motions:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import Table


class Star(Struct):
    place: SkyCoord
    flux: Quantity[u.Jy]


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("stars.fits")
    center = SkyCoord(ra=10.68 * u.deg, dec=41.27 * u.deg)
    near = stars[stars.place.separation(center).degree < 1.0]
    Table.write(near, "near.fits", overwrite=True)
```

The frames, the units and what is an error are those of an ECSV file, with one difference: when each row
has its own time of observation, the file holds the two parts of its Julian date, `place.obstime.jd1` and
`place.obstime.jd2`, so the time keeps every bit.

Other programs write no such description. Read the two angles of their tables as numbers with a unit,
and make the column with the frame that the archive's documentation names:
`DataFrame({"place": SkyCoord(stars.ra, stars.dec, frame="fk5")})`.

## Cost

Built with `--release` on a four-core Linux x86-64 container, a table of 5,000,000 rows of an `i64` and
three `f64` columns with units, 160 MB, reads in 0.17 to 0.39 seconds, one
column converted, and writes in 0.24 to 0.33, three runs each. AstroPy writes it in 0.60 to 0.75. It
reads in 0.13 to 0.16 when two of the four columns are used, since it leaves the file's bytes as they
are until a column is asked for; Baryon builds every column the struct names.

A table of 2,000,000 rows of an `f64`, a `Time` and an `i64` reads in 0.16 to 0.19 seconds and writes in
0.13 to 0.15. AstroPy takes 0.25 to 0.29 and 0.20 to 0.24.

A table of 1,000,000 rows of an `i64`, an `f64` and positions with distances, motions and a time each,
72 MB, reads in 0.13 to 0.19 seconds and writes in 0.17 to 0.20. AstroPy takes 0.14 to 0.16 and 0.24 to
0.58, and its reading leaves the bytes as they are until a column is asked for. One of the parts is
read twice.

## Validation

`tests/build/table_fits_positions.rs` reads a table AstroPy wrote with a column of positions in each of
fifteen forms, frames, distances, motions and times of observation, and writes it again byte for byte. It
reads parts in other units and number types with AstroPy's values, and prints the message of each
refusal. A table of 1,000,000 random positions with distances, motions and times also gave AstroPy's bytes.

`tests/build/table_fits_times.rs` reads a table AstroPy wrote with a column of times in each of seven
scales, writes it again byte for byte, and reads times in one number and as text with the bits AstroPy
gives them. A table of 2,000,000 random times also gave AstroPy's bytes.

`tests/build/table_fits.rs` reads the FITS tables AstroPy 8.0.3 wrote in
[`tests/fixtures/fits_units/`](../../crates/driver/tests/fixtures/fits_units/README.md), writes one
again byte for byte, and prints the message of each refusal. When FITS tables were built, 4,829 unit
texts gave AstroPy's FITS text, or were refused where AstroPy refuses them, and 40 random tables were
read and written back: 38 gave AstroPy's bytes, and two differed by the width of a column of texts.
