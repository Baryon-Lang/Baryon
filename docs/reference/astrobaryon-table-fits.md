# FITS tables with units

A FITS binary table is the format of telescopes and archives. `Table` of
[`astrobaryon.table`](astrobaryon-table.md) reads and writes one with its units and its columns of times
(roadmap 4.2.6.7 and 4.2.6.11): `Table.read("stars.fits")`, `Table.write(stars, "stars.fits")` and
`Table.info("stars.fits")`. [`fits.getdata`](fits-tables.md) reads the same tables without units. The
rules of [`Table.read`](astrobaryon-table.md#tableread) hold: the struct chooses the columns by name and
the file's unit is converted to the field's.

- **The table read is the file's first**, as in AstroPy. An ASCII table and a compressed file, `.gz`,
  are not read yet.
- **A column's unit is its `TUNITn` card**, `erg s-1 cm-2`. A blank card is no unit, and a field
  `Quantity[u.dimensionless_unscaled]` reads a column without one, since FITS cannot say that a
  number has none.
- **A missing value** is NaN in a column of floats, the column's `TNULLn` in one of whole numbers, and
  an empty text. It is `None` in a field that may be, and NaN in a `Quantity`.
- **A plain field on a column whose unit is not one**, such as `BJD - 2457000, days` in the files of
  the TESS telescope, or on a text with a unit, is a `ValueError`. `fits.getdata` reads such a column.
- **A part of a `SkyCoord` that AstroPy wrote**, whose frame stands in other cards, is a `ValueError`
  that names the object.
- **`Table.write` gives the bytes AstroPy 8.0.3 gives** for a `Table` of the same columns with units,
  but for a column of texts shorter than the `Table` declares, whose width is that of its longest
  text here.
- **A unit FITS does not have is written with those it has**, as AstroPy writes it: `bar` as
  `10**5 Pa`, `micron` as `um`. A unit it cannot write is a `ValueError`: `u.electron`, which has no
  name there, or a week, 7 days, since a FITS unit's number is a power of 10. AstroPy warns of the
  first and leaves the unit out.
- **A frame with a column of positions** is a `ValueError` for now. An ECSV file holds it.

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

These columns are read as numbers with their unit, not as a `Time`, and `Table.info` lists their
`TCTYPn` with the notes:

- Times counted from a date in the header, a `MJDREF` other than 0, `MJDREFI` or `DATEREF`, as X-ray
  telescopes write them. The program below makes times of them. AstroPy adds a `MJDREF` and overlooks a
  `MJDREFI`, which gives wrong dates.
- Times in another unit than days, and in the scale `GPS`.
- Times at a place on Earth, `TOPOCENTER` with the place in `OBSGEO-X`, which a column does not hold.
  Two numbers in each row are an error then.

This makes times of seconds that count from the Modified Julian date 50814:

```python
from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Event(Struct):
    time: Quantity[u.s]


def main() -> Raises[None, OSError | ValueError]:
    events: DataFrame[Event] = Table.read("events.fits")
    days = events.time.to(u.day).value
    start = Array.fill((len(days),), 50814.0)
    print(Time(start, days, format="mjd", scale="tt").iso)
```

A missing time is an error that names its row, since a `Time` cannot be missing.

## Cost

Built with `--release` on a four-core Linux x86-64 container, a table of 5,000,000 rows of an `i64` and
three `f64` columns with units, 160 MB, reads in 0.17 to 0.39 seconds, one
column converted, and writes in 0.24 to 0.33, three runs each. AstroPy writes it in 0.60 to 0.75. It
reads in 0.13 to 0.16 when two of the four columns are used, since it leaves the file's bytes as they
are until a column is asked for; Baryon builds every column the struct names.

A table of 2,000,000 rows of an `f64`, a `Time` and an `i64` reads in 0.16 to 0.19 seconds and writes in
0.13 to 0.15. AstroPy takes 0.25 to 0.29 and 0.20 to 0.24.

## Validation

`tests/build/table_fits_times.rs` reads a table AstroPy wrote with a column of times in each of seven
scales, writes it again byte for byte, and reads times in one number and as text with the bits AstroPy
gives them. A table of 2,000,000 random times also gave AstroPy's bytes.

`tests/build/table_fits.rs` reads the FITS tables AstroPy 8.0.3 wrote in
[`tests/fixtures/fits_units/`](../../crates/driver/tests/fixtures/fits_units/README.md), writes one
again byte for byte, and prints the message of each refusal. When FITS tables were built, 4,829 unit
texts gave AstroPy's FITS text, or were refused where AstroPy refuses them, and 40 random tables were
read and written back: 38 gave AstroPy's bytes, and two differed by the width of a column of texts.
