# Tables with units: `astrobaryon.table`

[What works and what is coming](status.md) says which parts of AstroBaryon the compiler
builds into programs.

An astronomer's table has a unit on most of its columns: a parallax in milliarcseconds, a proper
motion in milliarcseconds a year, a colour in magnitudes. In Baryon a table is a
[`DataFrame`](dataframes.md) whose struct gives each column its unit, and `Table` reads one from a
file and writes one
([decision 0100](../decisions/0100-frames-with-units-times-and-positions.md), roadmap 4.2.6). A
misspelled column or a wrong unit in the program is a compile error.

Three formats keep the units. A [FITS table](#fits-files) is the binary format of telescopes and
archives, and a [VOTable](votable-files.md) the XML format of the Virtual Observatory. ECSV is the text format AstroPy recommends for tables: a CSV file whose header, lines
that start with `#`, gives each column's type and unit. This is `stars.ecsv`:

```text
# %ECSV 1.0
# ---
# datatype:
# - {name: name, datatype: string}
# - {name: parallax, unit: mas, datatype: float64, description: Gaia DR3}
# - {name: pm, unit: mas / yr, datatype: float64}
# - {name: B-V, unit: mag, datatype: float64}
# - {name: seen, datatype: int64}
# schema: astropy-2.0
name parallax pm B-V seen
"Barnard's Star" 546.98 10393.3 1.71 12
"Wolf 359" 415.18 4715.9 "" 7
"61 Cyg A" 286.01 5281.0 1.18 ""
```

This program reads it, keeps the near stars and writes them to a new file:

```python
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str
    parallax: Quantity[u.arcsec]
    pm: Quantity[u.mas / u.yr]
    color: Quantity[u.mag]
    seen: i64 | None


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("stars.ecsv", columns={"color": "B-V"})
    print(stars)
    near = stars[stars.parallax > 300.0 * u.mas]
    print(near.parallax.to(u.mas))
    Table.write(near, "near.ecsv", overwrite=True, columns={"color": "B-V"})
```

```text
             name  parallax        pm  color  seen
                     arcsec  mas / yr    mag
0  Barnard's Star   0.54698   10393.3   1.71    12
1        Wolf 359   0.41518    4715.9    NaN     7
2        61 Cyg A   0.28601    5281.0   1.18  <NA>
[546.98 415.18] mas
```

The file gives the parallax in milliarcseconds and the struct asks for arcseconds, so the column
is converted as it is read. The comparison converts `300.0 * u.mas` too.

## Columns with units

A field `parallax: Quantity[u.mas]` is a column of floats with a unit, and `Quantity[f32, u.mag]`
one of `f32`s. Read, `stars.parallax` is a `Quantity[Array[f64, 1], u.mas]`, an
[array with a unit](units.md), with every operation such an array has. The unit is part of the
type and is gone when the program runs, so the column is stored as the plain floats it holds and
costs what they cost.

| Operation | What happens to the unit |
| --- | --- |
| `stars[mask]`, a slice, `head`, `itertuples`, `df[["a", "b"]]`, `drop`, `rename` | Kept |
| `sort_values`, `take`, `round`, `drop_duplicates`, a loop over groups | Kept |
| `dropna`, `fillna` | Kept. A NaN is a missing quantity: `dropna` drops its row, and `fillna({"parallax": 0.0 * u.mas})` fills it with a quantity, which converts |
| `concat`, `merge` | Kept; a column that both frames have must have the same unit in both. A left, right or outer join and `concat(..., join="outer")` leave NaN where a row has no value |
| `groupby(...).agg(...)` with `sum`, `mean`, `min`, `max`, `first`, `last`, `median`, `std` | Kept |
| `agg` with `var` | Squared |
| `agg` with `count`, `size`, `nunique` | None: they are plain numbers |
| `df.d = values`, `assign(d=values)`, `DataFrame({"d": values})` with the frame's type named | A quantity of the same kind is converted to the column's unit; a plain array is a compile error |

`print` shows the units in a second heading line when a column has one, as AstroPy does. A frame
with no units prints as before.

These are compile errors:

- **`describe` of a frame with such a column.** Its result puts a count, a mean and a minimum in
  one column, and a count has no unit. Choose the plain columns first.
- **A field `Quantity[u.mas] | None`.** A missing quantity is NaN, which `isna`, `dropna` and
  `fillna` take as missing.
- **`read_csv`, `to_csv`, `read_parquet`, `to_parquet`, `fits.getdata` and `fits.writeto`** of a
  frame with such a column. Those files hold plain numbers, and the unit would be lost. The error
  names `Table`.

## Columns of times

A field `seen: Time` is a column of [times](astrobaryon-time.md). Read, `stars.seen` is one
`Time[Array[f64, 1]]`, a [`Time` of many](astrobaryon-time.md#many-times-at-once), with every scale and
format such a time has. A column has one scale, one format and one precision (decision 0100, rule 6).

```python
from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time


class Shot(Struct):
    seen: Time
    flux: Quantity[u.Jy]


def main() -> Raises[None, OSError | ValueError]:
    start = Time("2025-01-15 08:00:00", scale="tdb")
    shots = DataFrame([
        Shot(start + 2.0 * u.hour, 1.5 * u.Jy),
        Shot(start, 2.5 * u.Jy),
        Shot(Time("2025-01-15 09:00:00", scale="utc"), 0.5 * u.Jy),
    ])
    print(shots.sort_values("seen"))
    late = shots[shots.seen > start]
    print(late.seen.utc.iso, late.flux)
    Table.write(late, "late.ecsv", overwrite=True)
    again: DataFrame[Shot] = Table.read("late.ecsv")
    print(again.seen.scale, again.seen[0].jd)
```

```text
                     seen  flux
                             Jy
0 2025-01-15 08:00:00.000   2.5
1 2025-01-15 09:01:09.184   0.5
2 2025-01-15 10:00:00.000   1.5
['2025-01-15 09:58:50.816' '2025-01-15 09:00:00.000'] [1.5 0.5] Jy
tdb 2460690.9166666665
```

- **The first time gives a column its scale**, format and precision. A row, a time or a frame of
  another scale put into it is converted to that scale, as the third row is above, and as AstroPy does.
  Converting to or from UT1 reads the default Earth orientation table; a date outside it stops the program
  with a message that names the date. Convert first with
  [`to_scale`](astrobaryon-time.md#ut1) to catch that as an error.
- **`shots[mask]`, a slice, `head`, `itertuples`, `sort_values`, `concat`, the inner `merge`, `dropna`,
  a loop over groups, `assign`, `drop` and `rename`** keep the times. `shots.seen > start` is a mask,
  and `sort_values("seen")` sorts by the time, to all the digits a `Time` holds.
- **`shots.seen = times` replaces the column**, scale and all.
- **`print` shows each time in the column's format**, as AstroPy does.

- **`groupby("night").agg(first=("seen", "min"), last=("seen", "max"))`** gives the earliest and the
  latest time of each group, as columns of times; `first`, `last`, `count` and `size` work too.

These are compile errors that say what to do instead: `groupby` or `merge` by a column of times, the
other reductions of `agg`, and `drop_duplicates` and `describe` of one (make a column of numbers first,
`shots.assign(day=shots.seen.mjd)`); a join that would leave gaps in one, and a field `Time | None`;
and the plain files, `to_csv`, `read_csv`, Parquet and `fits`, which would lose the scale.

A [FITS table](astrobaryon-table-fits.md#times-in-fits-files) keeps every bit of a time. In an ECSV file, a column of times is
written as AstroPy writes it: one column of texts or numbers, in the column's format, with the format, scale and precision in the header. `Table.read` gives each time the
bits AstroPy gives it. Two things to know:

- **A text holds as many digits of the second as `precision` says**, 3 unless the `Time` was made with
  another, so the default loses what is finer than a millisecond, in AstroPy's files too.
  `Time(..., precision=9)` keeps nanoseconds. A Julian date as a number, the format `jd`, holds about 40
  microseconds.
- **A time that says more than a `Time` holds is a `ValueError`** and is never read without it: a
  missing time, times taken at a place on Earth, times with their own UT1 offsets or stored in two
  columns (`serialize_method` `"jd1_jd2"`), and the formats `Time` does not have, such as `datetime64`.

## Columns of positions

A field `place: SkyCoord` is a column of [positions on the sky](sky-coordinates.md). Read,
`stars.place` is one `SkyCoord[Array[f64, 1]]`, a `SkyCoord` of many, with the angles, the transforms and
the catalog matching such a position has. A column has one frame of reference (decision 0100, rule 7).

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord


class Star(Struct):
    name: str
    place: SkyCoord
    flux: Quantity[u.Jy]


def main() -> Raises[None, ValueError]:
    stars = DataFrame([
        Star("a", SkyCoord(ra=10.5 * u.deg, dec=41.0 * u.deg), 1.5 * u.Jy),
        Star("b", SkyCoord("00h42m44.3s", "+41d16m09s"), 0.5 * u.Jy),
        Star("c", SkyCoord(ra=250.25 * u.deg, dec=36.5 * u.deg), 2.5 * u.Jy),
    ])
    print(stars.sort_values("flux"))
    north = stars[stars.place.dec.degree > 40.0]
    print(north.place.ra.degree, north.place.galactic.b.degree)
    andromeda = SkyCoord(ra=10.6847 * u.deg, dec=41.2687 * u.deg)
    near = stars[stars.place.separation(andromeda).degree < 1.0]
    for star in near.itertuples():
        print(star.name, star.flux)
```

```text
  name                                place  flux
                                    deg,deg    Jy
0    b 10.684583333333332,41.26916666666666   0.5
1    a                            10.5,41.0   1.5
2    c                          250.25,36.5   2.5
[10.5        10.68458333] [-21.83659388 -21.57288899]
a 1.5 Jy
b 0.5 Jy
```

`near` is a cone search, the stars within 1° of Andromeda: `separation` gives the angle from each
position to the center, in whatever frame each side is
([Comparing many positions](sky-coordinate-arrays.md#comparing-many-positions)). Near many centers at
once, [`search_around_sky`](sky-matching.md) is faster.

- **Every position of a column is in one frame**, with one equinox. A position in another frame
  stops the program with a message that says so, where AstroPy raises "Input coords are inconsistent."
  Baryon does not transform it for you, because a transform can depend on a time and a place: use
  `transform_to`, or `place.icrs`, first. Positions with a time of observation, `obstime`, do not
  share a column with positions without one.
- **Distances, proper motions, radial velocities and times of observation** stay with their rows.
  Where some positions have a distance and others do not, a missing one is NaN;
  AstroPy refuses to stack those.
- **`stars[mask]`, a slice, `head`, `itertuples`, `sort_values` by another column, `concat`, the inner
  `merge`, `dropna`, a loop over groups, `assign`, `drop` and `rename`** keep the positions.
- **`stars.place = positions` replaces the column**, frame and all: `stars.place = stars.place.galactic`.
- **`print` shows a position as AstroPy does**, its parts with a comma between them and their units in
  the second heading line: the two angles in degrees, and the distance where any position has one.

These are compile errors that say what to do instead: `sort_values`, `groupby` or `merge` by a
position, which has no order, and `agg`, `drop_duplicates` and `describe` of one (make a column of
numbers first, `stars.assign(ra=stars.place.ra.degree)`); a join that would leave gaps in one, and a
field `SkyCoord | None`; and the plain files, `to_csv`, `read_csv`, Parquet and `fits`, which would
lose the frame.

A [FITS table](astrobaryon-table-fits.md#positions-in-fits-files) holds a column of positions too. In an
ECSV file, one is written as AstroPy writes it: a column of numbers for each
part, `place.ra` and `place.dec`, and the frame with its equinox and time of observation in the header.
`Table.write(stars, "stars.ecsv")` of the table above gives

```text
name place.ra place.dec flux
a 10.5 41.0 1.5
b 10.684583333333332 41.26916666666666 0.5
c 250.25 36.5 2.5
```

below the header, and `Table.read` makes the column of the field `place: SkyCoord` from the two,
whatever AstroPy or Baryon wrote there. The column is named `place`, also in `columns=`.

- **The frames are those a `SkyCoord` takes by name but `precessedgeocentric`**: ICRS, FK5, FK4 with
  and without its E-terms, Galactic, Supergalactic, HCRS and the barycentric, heliocentric and
  geocentric ecliptics. Positions in `AltAz`, `GCRS`, `CIRS`, `ITRS` or `Galactocentric` are a
  `ValueError`: transform them first, with `place.icrs`.
- **Angles are written in degrees, distances in parsecs**, proper motions in mas / yr and velocities in
  km / s, and read from any unit of the kind. A column of any of the last three is there when some row
  has one, and a missing value in it is NaN. AstroPy keeps the unit a distance was given in.
- **One time of observation for all rows stands in the header**, to the last bit. A time for each row is a
  column, `place.obstime`, with the digits its precision says, as
  [a column of times](#columns-of-times) has.
- **Positions that say more than a `SkyCoord` or the file holds are a `ValueError`**: a row without a
  position, x, y and z in place of angles, an equinox in another scale than TT, a time with a place on
  Earth, and positions that carry the place or the air of an `AltAz` frame they came through.
- An equinox keeps its date alone, so AstroPy may show `J1975.000` for one that was given as a calendar
  date. The angle at which a file's longitudes wrap is not kept: they run from 0° to 360°.

### Joining on near positions

Two catalogs never give a star the same position to the last digit, so `merge` cannot join on one.
`join_skycoord` gives a function that numbers the positions of two columns so that those within an
angle of each other have one number, and `merge` joins on the numbers:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.table import join_skycoord


class Seen(Struct):
    place: SkyCoord
    flux: Quantity[u.Jy]


class Known(Struct):
    place: SkyCoord
    name: str


def main() -> Raises[None, ValueError]:
    seen = DataFrame([
        Seen(SkyCoord(ra=10.0 * u.deg, dec=5.0 * u.deg), 1.5 * u.Jy),
        Seen(SkyCoord(ra=11.0 * u.deg, dec=5.0 * u.deg), 0.5 * u.Jy),
        Seen(SkyCoord(ra=12.0 * u.deg, dec=5.0 * u.deg), 2.5 * u.Jy),
    ])
    known = DataFrame([
        Known(SkyCoord(ra=12.0002 * u.deg, dec=5.0 * u.deg), "north"),
        Known(SkyCoord(ra=10.0001 * u.deg, dec=5.0 * u.deg), "south"),
    ])
    first, second = join_skycoord(2.0 * u.arcsec)(seen.place, known.place)
    print(first, second)
    both = seen.assign(source=first).merge(known.assign(source=second), on="source")
    print(both)
```

```text
[1 3 2] [2 1]
   place_x  flux  source     place_y   name
   deg,deg    Jy             deg,deg       
0 10.0,5.0   1.5       1 10.0001,5.0  south
1 12.0,5.0   2.5       2 12.0002,5.0  north
```

- **`join_skycoord(0.5 * u.pc, distance_func="search_around_3d")`** compares places in space, so every
  position needs a distance. An angle goes with `"search_around_sky"`, which may be left out.
- **`join_distance(0.2)(a.x, b.x)`** does the same for two columns of numbers, and for two tables with
  a point in each row, `Array[f64, 2]`. It takes a plain number: give columns with a unit in one unit,
  `a.length.to_value(u.m)`.
- **Nearness is handed on.** Where `b` is near `a` and `c` is near `b`, the three can have one number
  though `a` and `c` are further apart, and the join pairs them all. Choose a distance well below that
  between two different objects, or take [the nearest one](sky-matching.md) of each instead.
- **The numbers are AstroPy's**, whose `join` calls the function itself: `join(a, b, keys="place",
  join_funcs={"place": join_skycoord(2 * u.arcsec)})`. Its other joins are `merge`'s `how=`. The rows
  follow `a`, where AstroPy sorts them by number.
- **Errors**: `ValueError` for a `distance_func` that does not fit the distance, a position that is NaN,
  a number that is NaN or infinite, and points of different sizes. Not taken: a function of your own as
  `distance_func=`, and `kdtree_args=` and `query_args=`.
- **Cost**: two columns of 300,000 positions take 0.13 seconds and two of numbers 0.07 on four cores,
  against AstroPy's 0.86 and 0.47, in a release build.

## `Table.read`

`Table.read(path, format=, columns=, readme=, hdu=, table_id=)` gives the frame its context names. It raises `OSError` when
the file cannot be read, and `ValueError` when it does not fit the struct.

- **The struct chooses the columns, by name.** A column of the file that no field names is skipped.
  A field whose column the file lacks is a `ValueError` that lists the columns the file has, also
  for a field that may be `None`.
- **`columns=` ties a field to a column of another name**, as `{"color": "B-V"}` above. The dict is
  written out and its keys are fields. A column's name may be any text, such as one the program's
  user typed.
- **The file's unit is converted to the field's**, by the number AstroPy's `to` multiplies by.
- **`format=`** is `"ascii.ecsv"` or `"ecsv"`, `"csv"` or `"ascii.csv"`, `"fits"`, `"votable"`,
  [`"ascii"`](#columns-split-by-spaces) or one of its sisters, for `Table.write` also
  [`"ascii.latex"` and `"ascii.aastex"`](#tables-for-a-paper), or one of the formats of text at fixed places: [`"ascii.ipac"` and its
  sisters](fixed-width-tables.md), and [`"ascii.cds"` and
  `"ascii.mrt"`](machine-readable-tables.md). It may be left out when the path ends in `.ecsv`, in
  [`.csv`](#plain-csv-files), in `.fits`, `.fit` or `.fts`, or in `.vot` or `.votable`, in small
  letters or capitals.
- **`readme=`** names the file that describes the table of a catalog of the CDS
  ([A catalog with a ReadMe](machine-readable-tables.md#a-catalog-with-a-readme)).
- **`hdu=`** is the number or the name of a table in a FITS file that has several
  ([Files of several tables](astrobaryon-table-fits.md#files-of-several-tables)).
- **`table_id=`** is the number or the `ID` of a table in a VOTable file that has several
  ([Files of several tables](votable-files.md#files-of-several-tables)).

| Field | The file's column |
| --- | --- |
| `Quantity[unit]` | Any real numbers, with a unit of the same kind |
| `f64`, `f32` | Any real numbers, with no unit |
| `i8` to `i64`, `u8` to `u64` | Whole numbers, each within the field's range, with no unit |
| `bool` | `bool` |
| `str` | `string` |
| `Time` | Times AstroPy or Baryon wrote, in the scale, format and precision the header gives |
| `SkyCoord` | Positions AstroPy or Baryon wrote, in the frame the header gives: [the columns of one name](#columns-of-positions), `place.ra`, `place.dec` and the rest |
| any of the four rows before `Time` with `\| None` | The same, where an empty cell, `""`, is `None` |

A column of plain numbers with the unit `''`, which AstroPy holds as a `Quantity` in
`u.dimensionless_unscaled`, is read into a `Quantity` of that unit or one that converts to it, such as
`u.percent`, or into an `f64` or `f32`. `Table.info` names it `Quantity[u.dimensionless_unscaled]`.

A column of `float32` read into a field of `f64` holds the very numbers of the file's `f32`s, as
AstroPy has them, whatever the format: a cell written `0.1` gives `0.10000000149011612`. Read it into
an `f32` to see `0.1`.

A missing number is NaN in a `Quantity` column and an error in a plain column that cannot hold
`None`. A missing time or position is an error that names its row. An empty text in a `str` column is
the empty text; ECSV writes a missing text the same way, so a `str | None` column reads both as
`None`.

Each of these is a `ValueError` whose message names the file and the column:

| The file | The message |
| --- | --- |
| lacks a column | `stars.ecsv: the table has no column 'd'; it has a, e` |
| has two columns of that name | `stars.ecsv: the table has two columns 'd'` |
| gives a unit of another kind | `stars.ecsv: the column 'd' is in 's', which does not convert to 'pc'` |
| gives no unit for a `Quantity` | `stars.ecsv: the column 'd' has no unit, and its field is a quantity in 'pc'; declare the field as a plain number to read it` |
| gives a unit for a plain field | `stars.ecsv: the column 'a' has the unit 'm', which its field would lose; declare the field as a Quantity` |
| holds an angle of a position, and the field is a `Quantity` | `stars.ecsv: the column 'place.ra' is stored as part of 'place', a SkyCoord, whose frame it would lose; read that as a SkyCoord` |
| holds positions in a frame that is not read | `stars.ecsv: the column 'place' is in the frame 'altaz', which Table does not read yet` |
| holds times, and the field is not a `Time` | `stars.ecsv: the column 'when' holds times; declare the field as a Time` |
| holds no times, and the field is a `Time` | `stars.ecsv: the column 'day' holds float64, not times; read it as that type and make a Time of it` |
| holds another type | `stars.ecsv: the column 'd' holds string, which a field of float64 does not read` |

The scale of a time and the frame of a position stand in the file's header, not in their columns, so
reading `when` as text or `place.ra` as an angle would lose them. AstroPy's `Angle`, `Longitude`,
`Latitude` and `Distance` columns read as quantities. A column AstroPy wrote with its mask beside it,
`serialize_method` `"data_mask"`, is the same error.

A file that is not ECSV, a header that cannot be read, a row with too few or too many fields and a
quote that is never closed are `ValueError`s that name the file; a cell that is not a value of its
field's type is one that names the column and the row.

## Plain CSV files

`Table.read("survey.csv")` and `Table.write(stars, "out.csv")` take a plain CSV file, as AstroPy's do:
a line of names, then rows of fields split by commas.

```python
from astrobaryon.table import Table


class Star(Struct):
    name: str
    mag: f64
    visits: i64 | None


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = Table.read("survey.csv")
    Table.write(stars[stars.mag < 15.0], "bright.csv", overwrite=True)
```

- **A CSV file says nothing of units, times or positions**, so a field that has one is a
  `ValueError` that names the column, when the file is read and when it is written. AstroPy writes
  such a column and drops its unit without a word. To add units to the columns of a CSV file, read
  them as numbers and use [`assign`](#columns-with-units).
- **The file names no types**, so each cell is checked against its field's type, and one that is no
  value of it is a `ValueError` that names the column and the row.
- **An empty field is `None`** in a column that may hold it. In a `str` column it is the empty text,
  and in a plain column of numbers an error.
- **`Table.info("survey.csv")`** gives each column the narrowest type that reads all its cells:
  `bool` for `True` and `False`, `int64`, `float64` or `string`. A cell such as `12_3` is text, as
  in AstroPy. Its [`struct("Star")`](#tableinfo) writes the class to paste.
- **An ECSV file named `.csv`** is a `ValueError` that names `format="ecsv"`, which reads it with its
  units.
- **Text comes back as it was**, but for `None` and the empty text, which are one empty field, and a
  carriage return beside a line end. Spaces at the ends of a text are kept, in quotes.

[`DataFrame.read_csv`](csv-files.md) reads the same files, larger ones faster, on every core.

## Columns split by spaces

Most tables that astronomers pass around are plain text whose columns spaces or tabs separate, any
number of them (roadmap 4.2.6.31). `format=` says that a file is one, and where its names are:

| `format=` | The names of the columns | Example of the first lines |
| --- | --- | --- |
| `"ascii"` | In the first line, or, when that has a number in it, in a line above that starts with `#` | either of the next two |
| `"ascii.basic"` | In the first line | `name mag` |
| `"ascii.commented_header"` | In a line above the rows that starts with `#`, the first with as many names as a row has fields | `# name mag` |
| `"ascii.no_header"` | Nowhere: the columns are called `col1`, `col2` and so on | `M31 3.44` |

```python
from astrobaryon.table import Table


class Star(Struct):
    name: str
    mag: f64


def main() -> Raises[None, OSError | ValueError]:
    with open("stars.txt", "w") as out:
        out.write("# name    mag\nVega      0.03\nAltair\t0.76\n")
    stars: DataFrame[Star] = Table.read("stars.txt", format="ascii")
    print(stars)
    Table.write(stars, "again.txt", format="ascii.commented_header", overwrite=True)
```

- **A line that starts with `#`** is skipped, wherever it is, and so is a blank line.
- **A text with a space in it** stands in double quotes, `"NGC 253"`, and a double quote inside is
  written twice. `""` is a missing value.
- **The rest is as for a CSV file:** the file says nothing of units, times or positions, so a field
  that has one is a `ValueError`, and `Table.info(path, format="ascii").struct("Star")` writes the
  class to paste. An ECSV file and one split by commas are errors that name the format that reads
  them.
- **`Table.write`** puts one space between the fields and writes AstroPy's bytes, but that a text that
  starts with `#`, or has a tab in it or a space at an end, stands in quotes, so that it reads back.
  `"ascii"` writes what `"ascii.basic"` does.

AstroPy's `format="ascii"` tries some forty layouts one after another and takes the first that fits.
Baryon's takes the two above, and says so when a file has neither, so a table is never read in a way
nobody asked for.

## `Table.write`

`Table.write(frame, path, format=, overwrite=, columns=)` writes every column with its type and
unit. `columns=` and `format=` are as for `Table.read`.

The bytes are those AstroPy 8.0.3's `Table.write` gives for the same columns, but for two things
AstroPy does not read back as they were:

- **A text that starts with `#`** is put in quotes. AstroPy writes it bare, and skips the row as a
  comment when it reads the file, if the text is the row's first.
- **Spaces and tabs at the ends of a text** are kept, in quotes, where AstroPy drops them.

A file already there is an `OSError` of the kind `FILE_EXISTS`, with AstroPy's message, unless
`overwrite=True`. Two columns of one name are a `ValueError`, and nothing is written.

## FITS files

`Table.read("stars.fits")` and `Table.write(stars, "stars.fits")` read and write FITS binary tables, the
format of telescopes and archives, with units and columns of times (roadmap 4.2.6.7 and 4.2.6.11).
[FITS tables with units](astrobaryon-table-fits.md) says what is read and written.

## VOTable files

`Table.read("stars.vot")` and `Table.write(stars, "stars.vot")` read and write the format of the Gaia
archive and VizieR, units included (roadmap 4.2.6.6), and columns of times and positions, which AstroPy
does not write there (roadmap 4.2.6.18). [VOTable files](votable-files.md) says what is read and written.

## Tables for a paper

`format="ascii.latex"` writes a frame as a LaTeX table, and `format="ascii.aastex"` as the
`deluxetable` of the AAS journals (roadmap 4.2.6.32):

```python
from astrobaryon import units as u
from astrobaryon.table import Table


class Star(Struct):
    name: str
    speed: Quantity[u.km / u.s]


def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = DataFrame({
        "name": Array(["HD_1", "$\\alpha$ Cen"]), "speed": Array([12.5, 21.4]) * u.km / u.s,
    })
    Table.write(stars, "stars.tex", format="ascii.latex", columns={"speed": "$v_r$"})
```

```latex
\begin{table}
\begin{tabular}{cc}
name & $v_r$ \\
 & $\mathrm{km\,s^{-1}}$ \\
HD\_1 & 12.5 \\
$\alpha$ Cen & 21.4 \\
\end{tabular}
\end{table}
```

- **`columns=`** gives a column a heading in LaTeX. The units stand in a line of their own.
- **A name or a text with a `$` or a `\`** is taken as LaTeX and written as it is. Any other gets a
  `\` before each of LaTeX's own signs, `& % # _ { }`, so that it shows as it is. AstroPy leaves
  these too, so its `NGC_1` stops LaTeX, and the rest of a row after a `%` is lost. All else has
  AstroPy's bytes.
- **Numbers have all their digits.** Round a column first, `stars.assign(speed=stars.speed.round(1))`.
- **A missing value** is an empty cell, and a missing quantity, which is NaN, `nan`.
- **Such a file is not read back**, and AstroPy's `caption=` and `latexdict=` are not there: write the
  caption and the label into the paper, around the table.

## IPAC and fixed-width tables

`format="ascii.ipac"` reads and writes the text tables of NASA's infrared and exoplanet archives, units
included, and `"ascii.fixed_width"` and its two sisters read and write AstroPy's other tables whose
columns stand at fixed places (roadmap 4.2.6.15). [IPAC and fixed-width tables](fixed-width-tables.md) says
what is read and written.

## CDS and AAS tables

`format="ascii.cds"` and `"ascii.mrt"` read the tables of the CDS, which runs VizieR, and of the AAS
journals, and `"ascii.mrt"` writes them (roadmap 4.2.6.16).
[CDS and AAS tables](machine-readable-tables.md) says what is read and written.

## `Table.info`

`Table.info(path, format=, readme=, hdu=, table_id=)` says what is in a file whose columns are not known, and
`info.struct("Star")` writes the struct that reads it (roadmap 4.2.6.8). For the file above:

```python
from astrobaryon.table import Table


def main() -> Raises[None, OSError | ValueError]:
    info = Table.info("stars.ecsv")
    print(info)
    print(info.struct("Star"))
```

```text
stars.ecsv: 3 rows, 5 columns
name      type     unit      missing  description
name      string
parallax  float64  mas                Gaia DR3
pm        float64  mas / yr
B-V       float64  mag       1
seen      int64              1
class Star(Struct):
    name: str
    parallax: Quantity[u.mas]
    pm: Quantity[u.mas / u.yr]
    B_V: Quantity[u.mag]
    seen: i64 | None


table: DataFrame[Star] = Table.read("stars.ecsv", columns={"B_V": "B-V"})
```

Paste the struct and the call into a program that imports `astrobaryon.units` as `u`, `Time` from
`astrobaryon.time` and `SkyCoord` from `astrobaryon.coordinates` when a field is one, then delete the fields it does not need. In what `struct` writes:

- A plain column with empty cells gets `| None`; one with a unit does not, since a missing quantity is
  NaN.
- A column whose name is not a Baryon name, or is one of Python's words, gets a field's name, and
  `columns=` ties the two.
- A unit with a number in front, `1e+33 erg / s`, becomes the unit without it, and `Table.read`
  converts the values.
- The columns that hold one column of positions, `place.ra` and `place.dec`, are one field,
  `place: SkyCoord`.
- A column `Table.read` does not read yet, such as a position in `altaz`, is a comment that names its
  type.
- A column of floats in a FITS file or a VOTable that holds a NaN counts it as missing, so its field gets `| None`
  too. Without it the NaN stays a NaN.

`Table.info` gives a `TableInfo`, which a program can also use by its fields. Each list has one item
for each column, in the file's order.

| Field | What it holds |
| --- | --- |
| `path: str`, `rows: int` | The file, and how many rows it has |
| `names`, `types`, `units`, `descriptions`: `list[str]` | What the file says about each column, the last two empty where it says nothing. The type of a column that is part of an object is the object's, `Time` |
| `fields`, `parts_of`: `list[str]` | The type of the field that reads each column, `Quantity[u.mas]`, empty when `Table.read` reads none; and for a part of positions, `place.ra`, the name of their column, `place` |
| `missing: list[int]` | How many cells of each column are empty. In an ECSV file a NaN written as `nan` is a value and is not counted; in a FITS file or a VOTable a NaN is how a missing number is stored, and is |
| `meta: dict[str, str]` | The file's notes, AstroPy's `meta`, each as text: `2016.0`, `[1.45, 0.5]`, `{name: Gaia}`. In a FITS file they are the header's cards, `EXPTIME`, but those that describe the table |
| `text: str` | What `print(info)` writes |

It raises `OSError` when the file cannot be read, and `ValueError` when it is not a table or a
row has too few or too many fields. It does not check that the cells are values of their column's type.

## Cost

`Table.read` reads the file whole, finds the cells in one pass over its bytes, then builds each
column. Every core finds the cells of a part of a long ECSV or CSV file, unless a field holds a
doubled quote; the rows of such a file are found one after another. It holds the file's bytes and
two positions for each cell wanted while it works. `Table.write` makes the text of every cell, on
every core, before it writes the first. `Table.info` reads the file whole and passes over its bytes
once.

Built with `--release` on a four-core Linux x86-64 container, a table of 500,000 rows of an `i64`
and three `f64` columns with units, 31 MB of text, reads in 0.21 to 0.33 seconds and writes in 0.16,
or 0.34 on one core. AstroPy 8.0.3 on the same machine takes 1.22 and 2.42 seconds. A table of a
million rows of one `i64` and three `f64` columns, two with units, reads in 0.32 seconds on one core
and 0.10 on four, where 1.0.0 took 0.45 and 0.39 and AstroPy takes 2.07.

## Coming

- Columns of times or positions in tables of text at fixed places. Each is an error that says so.
- Stacking or joining positions in a frame that is itself at many times, such as an `AltAz` with a time
  for each row, which stops the program.
- Grouping and joining by a time, the mean time of each group in `agg`, and times that may be missing.
- Columns with several values in a row, and complex columns in files: a frame holds complex numbers,
  and neither `Table.read` nor `Table.write` takes them.
- `Table.meta` and the columns' descriptions: a frame does not keep them. `Table.read` skips the
  file's, and `Table.info` gives them.

## For AstroPy users

[Three AstroPy table programs in Baryon](astropy-table-programs.md) shows whole programs side by side.
[Coming from AstroPy's tables](../guide/astropy-tables.md) follows AstroPy's own guide section by
section. In short:

| AstroPy | Baryon | Differences |
| --- | --- | --- |
| `from astropy.table import Table, QTable` | `from astrobaryon.table import Table` | One `Table`, whose columns with units are quantities, as `QTable`'s are |
| `t = QTable.read("stars.ecsv")` | `stars: DataFrame[Star] = Table.read("stars.ecsv")` | The program lists the columns it wants; each is converted to its field's unit |
| `t.write("near.ecsv", overwrite=True)` | `Table.write(near, "near.ecsv", overwrite=True)` | A function, since the table is a frame. `format=` may be left out |
| `Table.read("stars.txt", format="ascii")` | `stars: DataFrame[Star] = Table.read("stars.txt", format="ascii")` | [Two layouts](#columns-split-by-spaces), where AstroPy tries some forty |
| `t.write("stars.tex", format="ascii.latex")`, `"ascii.aastex"` | `Table.write(stars, "stars.tex", format="ascii.latex")` | [LaTeX's own signs](#tables-for-a-paper) in a text get a `\`; no `caption=` or `latexdict=` |
| `t["B-V"]` | `stars.color`, with `columns={"color": "B-V"}` | A field's name is a Baryon name |
| `t["seen"] = Time(...)`, `t[t["seen"] > t0]` | `seen: Time` in the struct, `t[t.seen > t0]` | The same |
| `t["place"] = SkyCoord(...)`, `t["place"].galactic` | `place: SkyCoord` in the struct, `t.place.galactic` | The same |
| `t[t["place"].separation(c) < r]` | `t[t.place.separation(c).degree < 1.0]` | An `Angle` is compared by its number of degrees |
| `t["parallax"].mask` | `stars.parallax.isna()` | A missing quantity is NaN |
| `t.group_by("kind").groups.aggregate(np.mean)` | `stars.groupby("kind").mean()` | [pandas's names](dataframe-operations.md) |
| `vstack([a, b])` | `concat([a, b], join="outer")` | `concat([a, b])` alone is for tables with the same columns, and finds a misspelled one. AstroPy's `join_type="inner"` is `join="inner"` |
| `hstack([a, b])` | `concat([a, b], axis=1)` | Columns with one name are renamed first, where AstroPy adds `_1` and `_2` |
| `join(a, b, keys="name", join_type="left")` | `a.merge(b, on="name", how="left")` | The keys are always written |
| `join(a, b, keys="place", join_funcs={"place": join_skycoord(r)})` | `join_skycoord(r)(a.place, b.place)`, then `merge` | [Joining on near positions](#joining-on-near-positions) |
| `unique(t, keys="name")` | `t.drop_duplicates(subset="name")` | The rows keep their order, where AstroPy sorts them |
| `t.info`, `t.colnames` | `Table.info("stars.ecsv")`, `info.names` | Of a file, before it is read |
| `t.meta`, `t["parallax"].description` | `info.meta`, `info.descriptions` | Of the file, as text. A frame has none |

## Validation

`tests/build/astronomy_tables.rs` reads the tables AstroPy 8.0.3 wrote in
[`tests/fixtures/ecsv_tables/`](../../crates/driver/tests/fixtures/ecsv_tables/README.md) and writes
them again: a column of every type with extreme values, missing values and text that needs quotes
comes back byte for byte. Twelve columns in one unit read into fields of another have the bits of
AstroPy's `to_value`. The struct
`Table.info` writes for a table of odd names and units is built and reads that table.
`tests/build/frame_units.rs` runs each operation on units above, and
`tests/build/time_columns.rs` each on times: a file with a column in each of sixteen formats, over six
scales and every precision, reads with AstroPy's bits and is written back byte for byte.
`tests/build/position_columns.rs` runs each operation on positions, whose cells were compared with
those AstroPy 8.0.3 prints, and reads and writes back byte for byte a file AstroPy wrote with fifteen
columns of positions in eleven frames. When the module was
built, 2,000 random tables were also read and written back, and 60 more of times in those sixteen
formats, and each gave AstroPy's bytes.
