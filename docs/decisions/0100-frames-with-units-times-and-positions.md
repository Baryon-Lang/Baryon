# 0100. A frame's columns may have units, be times and be sky positions, and `Table` reads and writes them

Status: Accepted (the chief designer, 2026-12-23, cards 251 and 252)
Date: 2026-12-23
Roadmap: 4.2.6

## Context

An astronomer's table has columns with units, times and positions on the sky. AstroPy's `Table`
holds all three, finds out what a file has when it is read, and stops an hour in when a column is
misspelled or a unit is wrong.

A [`DataFrame`](0045-dataframe.md) has held numbers, `bool` and `str` since decision 0045, and its
struct names the columns when the program is compiled. Units are part of a type since
[decision 0078](0078-units-syntax.md), and cost nothing when the program runs. A trial in the
compiler gave a frame columns of quantities with four small edits, and filtering, sorting, grouping
and arithmetic on 2,000,000 rows took the same time as without units.

Three designs were compared: the frame holds such columns; a second, run-time table type as
AstroPy has; or plain numbers only, as `read_csv` gives them.

## Decision

The frame holds them: its struct says so. There is no second table type.

```python
class Star(Struct):
    name: str
    c: SkyCoord
    parallax: Quantity[u.mas]
    seen: Time


stars: DataFrame[Star] = Table.read("stars.ecsv")
near = stars[stars.parallax > 10.0 * u.mas]
```

1. **Columns.** A frame's column may be `Quantity[unit]`, `Time` or `SkyCoord`. Read, it is the
   array form of the type: `Quantity[Array[f64, 1], u.mas]`, `Time[Array[f64, 1]]`,
   `SkyCoord[Array[f64, 1]]`.
2. **Units.** Filter, sort, choose, join, stack and group keep them. `sum`, `mean`, `min`, `max`,
   `first`, `last`, `median` and `std` keep the unit, `var` squares it, `count` and `size` give
   plain numbers. Assigning converts a unit of the same kind; a plain array is a compile error.
3. **Reading.** `Table.read` converts the file's unit to the field's. A unit of another kind, a
   `Quantity` field on a column with no unit, and a plain field on a column that has one are each a
   `ValueError` naming the column.
4. **Files.** `Table.read` and `Table.write` do ECSV first, then FITS, with units from `TUNITn`,
   then VOTable, chosen by the file's ending or `format=`. `fits.getdata`, `read_csv`, `to_csv` and
   Parquet keep to plain columns; a unit, time or position column there is a compile error that
   names `Table`. `Table` also takes a plain CSV file, by the ending `.csv` or `format="csv"`, for
   columns without units: a field with a unit, a time or a position is a `ValueError` that names the
   column, in both directions, and an ECSV file named `.csv` is one that names `format="ecsv"`
   (card 301, approved 2026-12-24).
5. **Names.** `columns={"b_v": "B-V"}` on `Table.read` and `Table.write` ties a field to a column
   whose name is not a Baryon name. The column's name may be any text, including one the program
   gets from its user. A field whose column the file lacks is a `ValueError` that lists the columns
   the file has, also for an optional field, so a misspelling never passes. A file's column that no
   field names is skipped without a word.
6. **Times.** A column has one scale. Rows or frames with different scales are converted to the
   first's. To or from UT1 this needs the Earth orientation table; for a date outside it the
   program stops with a message that names the date, and a program that wants to catch the error
   converts first with `t.to_scale("ut1", table)`, which raises.
7. **Positions.** A column has one frame. Stacking two frames of reference stops the program.
   Sorting, grouping or joining by a position is a compile error.
8. **Missing values.** A missing number in a `Quantity` column reads as NaN. A missing time or
   position is a `ValueError` naming the row, except that `TimeSeries.read` drops rows with no time.
   `Quantity[u.mas] | None` and the joins that would make one (left, right and outer) are compile
   errors at first, and can be allowed later without breaking a program. Since roadmap 4.2.6.20 the
   three joins are allowed and leave NaN in the `Quantity` column.
9. **Printing.** `print` shows a second heading line with the units when a column has one. Frames
   without units print as before. `describe` is a compile error on a frame with such a column: its
   result puts a count, a mean and a minimum in one column, and a count has no unit.

For a file whose columns the program does not know, `Table.info(path)` says what is in it.
`print(info)` lists each column's name, type, unit and description, `info.meta` holds the file's
notes, and `print(info.struct("Star"))` prints the struct to paste into the program.

## Consequences

- A wrong unit or a misspelled column in the program is found when compiling. Filter, sort, group
  and join exist once.
- A time series is a frame with a `time: Time` column and needs no class of its own.
  `TimeSeries.read(path, format="tess.fits")` gives such a frame.
- The program must list the columns it wants, and cannot open a file with an unknown number of
  columns into a table. A run-time table can still be added beside the frame, under another name.
- No program that compiled before changes: a frame with such a column was refused.
- These cannot change later without breaking programs: that a column is the type's array form, how
  units pass through operations (rule 2), converting to the field's unit (rule 3), skipping a
  file's other columns (rule 5), the scale of a column of times (rule 6) and NaN for a missing
  number (rule 8). The errors can each be relaxed.

## How it is built

A quantity column is stored as the plain array it holds: lowering erases the unit, as it does
everywhere (decisions [0059](0059-units-compile-time-first.md) and 0078). `Table.read` passes the
library each field's unit as text, as a scale and as its irreducible units; the library reads the
file's unit when the program runs and multiplies by one factor.

Roadmap rows 4.2.6.1 to 4.2.6.3 build ECSV and units. Times (4.2.6.4), positions (4.2.6.5), FITS,
VOTable (4.2.6.6) and `Table.info` follow. Until each is built, its column type or format is an
error that says so.

AstroPy refuses to write times and positions to a VOTable, so row 4.2.6.18 follows the format's own
standard there: a `TIMESYS` element for each column of times and a `COOSYS` for each of positions
([Times and positions](../reference/votable-files.md#times-and-positions)).

## Alternatives considered

- **A run-time table, nearest to AstroPy**, `stars.quantity("parallax", u.mas)`. It needs no
  struct, and the program can choose a column while it runs. A misspelled column or a wrong unit
  then stops the program after it has started, filter, sort, group and join are written a second
  time, and a text column costs one allocation a row.
- **Plain numbers only**, with `DataFrame.read_csv` recognising an ECSV file. It drops the units
  silently, the mistake this library exists to stop.
- **Handing back the file's own unit**, as AstroPy does. A type cannot wait for the file.
