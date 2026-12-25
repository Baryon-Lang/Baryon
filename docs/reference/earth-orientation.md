# Earth orientation data: `astrobaryon.utils.iers`

[What works and what is coming](status.md#astronomy) says which parts of this page the compiler
builds into programs yet.

The Earth does not spin at a steady rate, and its axis wanders. Two corrections measure how far
it has strayed, and any calculation that turns a time into the Earth's angle, or a sky position
into one seen from a place on the ground, needs them:

- **UT1-UTC**, in seconds: how far the time the Earth's rotation keeps, UT1, is from UTC. It
  stays within 0.9 s, since a leap second is added to UTC before it grows past that.
- **Polar motion**, x and y in arcseconds: where the Earth's rotation pole stands against the
  crust, a few tenths of an arcsecond from its mean place.

Both are measured, not computed, so they come from a table. The International Earth Rotation and
Reference Systems Service (IERS) publishes them in its Rapid Service file `finals2000A`: one line a
day since 1973, with the final values of IERS Bulletin B, the rapid values of Bulletin A, and
Bulletin A's predictions for about a year ahead. The `astrobaryon.utils.iers` module reads it,
with the names of AstroPy's `astropy.utils.iers`
([decision 0039](../decisions/0039-astrobaryon-keeps-astropy-names.md); roadmap 4.2.2.1). It is
the first part of AstroBaryon, the astronomy library
([decision 0061](../decisions/0061-astrobaryon-ships-with-baryon.md)); time scales (4.2.2.2) and
the frames fixed to the Earth (4.2.4.2) read it. Converting ICRS to Galactic, or any other
transform that does not involve the Earth's rotation, never needs it.

## The table the release carries

Every release carries a copy of `finals2000A`, refreshed before each tag, so a program works
offline:

```python
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, IERSRangeError]:
    table = IERS_A.open()
    # 2017-01-01 06:00 UTC as a two-part Julian date, six hours after a leap second.
    jd1 = 2457755.0
    jd2 = -0.25
    print(f"UT1-UTC: {table.ut1_utc(jd1, jd2):.7f}")
    x, y = table.pm_xy(jd1, jd2)
    print(f"pole: x = {x:.6f}, y = {y:.6f}")
```

It prints `UT1-UTC: 0.5910268 s` and `pole: x = 0.080406 arcsec, y = 0.263204 arcsec`. The same
steps in AstroPy, with the table read from the same file, print the same numbers:

```python
from astropy.utils import iers

table = iers.IERS_A.open("finals2000A.all")
print(f"UT1-UTC: {table.ut1_utc(2457755.0, -0.25).value:.7f} s")
x, y = table.pm_xy(2457755.0, -0.25)
print(f"pole: x = {x.value:.6f} arcsec, y = {y.value:.6f} arcsec")
```

`iers.bundled_date()` gives the date the release's copy was taken from USNO's file, and
`table.last_date()` the last day it covers, about a year later. The release's table holds about
20,000 days; `IERS_A.open()` reads it in about 0.5 ms and keeps about 700 KiB. A file read with
`IERS_A.read(path)` takes some milliseconds.

## Reading a newer file

Download `finals2000A.all` from the U.S. Naval Observatory,
<https://maia.usno.navy.mil/ser7/finals2000A.all>, and read it with `IERS_A.read(path)`:

```python
from astrobaryon.utils.iers import IERS_A


def table(path: str) -> Raises[IERS_A, OSError | ValueError]:
    return IERS_A.read(path)
```

Any file in the `finals2000A` format works: `finals2000A.all`, `finals2000A.data` and
`finals2000A.daily`. `read` raises `OSError` when the file cannot be read, and `ValueError` for a
line that is not in the format, a day or a measurement that is not finite or is a billion or
more, a file with no days, or days that skip one, with a message that names the file and what is
wrong.

## Dates before 1973, and final values

`IERS_B.read(path)` reads the other table of the IERS, `eopc04.1962-now`, the C04 series of the Paris
Observatory, from <https://hpiers.obspm.fr/iers/eop/eopc04/eopc04.1962-now>. It begins in 1962, where
`finals2000A` begins in 1973, and holds final values only: no predictions, so it ends about a month
before the day it was downloaded.

```python
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_B, IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    table = IERS_B.read("eopc04.1962-now")
    print(Time("1965-03-04 05:06:07").to_scale("ut1", table).iso)
```

`read` gives an `IERS_A`, the one type of table here, so whatever takes the release's table takes
this one; every value's source is `FROM_IERS_B`. It raises as `IERS_A.read` does. The file in the
older format, `eopc04_IAU2000.62-now`, is not read and raises `ValueError`.

## The table a program uses by default

`earth_orientation_table()`, as AstroPy's `iers.earth_orientation_table.get()`, gives the
table AstroBaryon uses when a program names none: the file the
[settings file](astrobaryon-settings.md) names as `iers_file` in `[utils.iers.iers]`, or the
release's table, with that section's `iers_degraded_accuracy`. With no settings file it is
`IERS_A.open()`. It reads the settings file and the table on each call, so a program keeps the
table it gets rather than calling it for each time it converts:

```python
from astrobaryon.utils.iers import IERS_A, earth_orientation_table


def default_table() -> Raises[IERS_A, OSError | ValueError]:
    return earth_orientation_table()
```

It raises `OSError` when either file cannot be read, and `ValueError` for a settings file or a
table not in its format. A table a program opens or reads itself never looks at the settings
file.

## How a value is found

The table holds one value a day, at 0h UTC. For a time between two days,
`table.ut1_utc(jd1, jd2)` and `table.pm_xy(jd1, jd2)` take the straight line between them, as
AstroPy does, and give quantities in seconds and in arcseconds. `.value` is the number alone, as
the functions of [`erfa`](erfa.md) take it:

- **The time is UTC**, as a two-part Julian date `jd1 + jd2`. The two parts keep the precision
  one `f64` would lose: a Julian date of today in one `f64` is good to about 40 microseconds.
- **Each day keeps the best value the file has**: Bulletin B's final value where the file has
  one, else Bulletin A's measured or predicted value, as AstroPy combines them. The fields
  `ut1_flags` and `pm_flags` hold, one letter a day, which it is: `B`, `I` for Bulletin A's
  measured values, `P` for a prediction, or a space for a day whose flag the file leaves blank.
  `table.predictive_mjd()` gives the first day that is a prediction, or the day after the
  table's last when none is.
- **`return_status=True` adds where the value came from**: `ut1, status = table.ut1_utc(jd1, jd2,
  return_status=True)` and `x, y, status = table.pm_xy(jd1, jd2, return_status=True)`, with
  AstroPy's codes, `FROM_IERS_B` (0), `FROM_IERS_A` (1) and `FROM_IERS_A_PREDICTION` (2). Outside
  the table the status is `TIME_BEFORE_IERS_RANGE` (-1) or `TIME_BEYOND_IERS_RANGE` (-2), the value
  the first or last day's, and nothing is raised, as in AstroPy.
- **`table.mjd_utc(jd1, jd2)`** gives the modified Julian date of a UTC time in two parts, the whole
  day and the fraction, as AstroPy splits it to look a value up, and **`table.data_path`** the file
  the table was read from, `"bundled"` for the one in the release.
- **A leap second is taken out of the step.** UT1-UTC jumps by a whole second where UTC gains a
  leap second, so the step between two days loses its whole seconds before the line is drawn,
  and a time on the day of a leap second gets a value without the jump.
- **The values are AstroPy's to the last bit.** The arithmetic runs in AstroPy's order, so for
  every time the tests check, 408 of them across the table and around the leap seconds of 2015
  and 2016, the value is AstroPy 8.0.2's exactly.

## A time outside the table

A time after the table's last day, or before its first, raises `IERSRangeError`, whose `message`
gives the table's dates and how to get a newer file (the chief designer, 2026-12-08):

```text
the time MJD 61425.0 is outside the Earth orientation table, which covers 2026-11-16 to
2026-12-26 (finals2000A-slice.all). Read a newer finals2000A file, from
https://maia.usno.navy.mil/ser7/finals2000A.all, with IERS_A.read(path) or as iers_file in
[utils.iers.iers] of the settings file, or set iers_degraded_accuracy = "ignore" to use the
table's end values with reduced accuracy.
```

`t.ut1` of a [`Time`](astrobaryon-time.md#ut1) and the sky frames raise it too, from the default
table; `iers_degraded_accuracy = ignore` in the [settings file](astrobaryon-settings.md) has
all of them accept the table's end values.

A program that accepts reduced accuracy sets the table's `iers_degraded_accuracy` field, as
AstroPy's setting of the same name:

```python
from astrobaryon import units as u
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def far_future_ut1_utc(jd1: f64, jd2: f64) -> Raises[Quantity[u.s], IERSRangeError]:
    table = IERS_A.open()
    table.iers_degraded_accuracy = "ignore"
    return table.ut1_utc(jd1, jd2)
```

With `"ignore"`, a time past the end gets the last day's values and a time before the start the
first day's. UT1-UTC then drifts from the truth, by up to about a second over the years, and an
`AltAz` position moves 15 arcseconds for each second it is off; polar motion drifts by up to a
few tenths of an arcsecond. `"warn"` gives the same values, with an
`IERSDegradedAccuracyWarning` for each time outside the table, or one with their number from a
`prange` loop. Any other value raises, as `"error"`, the default, does.

## Coming from AstroPy

| AstroPy | Baryon | Note |
| --- | --- | --- |
| `from astropy.utils import iers` | `from astrobaryon.utils.iers import IERS_A` | AstroBaryon's modules sit under `astrobaryon`, in AstroPy's places (the chief designer, card 144, 2026-12-09) |
| `iers.earth_orientation_table.get()` | `earth_orientation_table()` | Reads the settings file on each call; AstroPy keeps one table for the session |
| `iers.IERS_A.open()` | `IERS_A.open()` | The release's table; AstroPy's default table also substitutes the IERS EOP C04 values for past days |
| `iers.IERS_A.open(path)` | `IERS_A.read(path)` | `read` as in AstroPy; Baryon reads the file every call, where AstroPy's `open` keeps the first table it read |
| `iers.IERS_B.read(path)`, `iers.IERS_B.open(path)` | The same | Gives an `IERS_A`. The path is needed: the release carries no copy of this file |
| `table.ut1_utc(jd1, jd2)` | `table.ut1_utc(jd1, jd2)` | A quantity in seconds, as in AstroPy; one time a call |
| `table.pm_xy(jd1, jd2)` | `table.pm_xy(jd1, jd2)` | A tuple of two quantities in arcseconds, as in AstroPy |
| `table.ut1_utc(jd1, jd2, return_status=True)` | The same | The status is an `int` of the same codes |
| `table.meta["predictive_mjd"]` | `table.predictive_mjd()` | |
| `iers.conf.iers_degraded_accuracy = "warn"` | `table.iers_degraded_accuracy = "warn"` | A field of the table, not a global setting, or the same key in the settings file |
| `IERSRangeError` | `IERSRangeError` | Baryon's message names the table's dates and the file to read |

## Coming

Arrays of times in one call;
`IERS_Auto` and downloading, which wait for networking (roadmap
3.30); the nutation corrections `dX` and `dY`, which AstroPy's transforms do not use either; the
leap-second table, which comes with ERFA (roadmap 3.31.1); and AstroPy's other settings in
`[utils.iers.iers]`, such as `auto_download`, which have nothing to set while Baryon does not
download.
