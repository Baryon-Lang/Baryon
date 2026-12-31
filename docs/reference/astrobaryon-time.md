# Times and intervals: `astrobaryon.time`

`astrobaryon.time` is AstroPy's `Time` and `TimeDelta` for one time at a time, with AstroPy's
names, scales, formats and error messages, and AstroPy's results to the last bit (roadmaps
4.2.2.2 and 4.2.2.3). [What works and what is coming](status.md#fundamental-astronomy) lists what is
in and what is not.

```python
from astrobaryon.time import Time, TimeDelta


def main() -> Raises[None, ValueError]:
    t = Time("2016-12-31 23:59:00", scale="utc")
    t2 = t + TimeDelta(90.0, format="sec")
    print(t2.iso)                   # 2017-01-01 00:00:29.000: the night had a leap second
    print(t2.tt.iso)                # 2017-01-01 00:01:38.184
    print((t2 - t).sec)             # 90.00000000000448, as AstroPy prints it
    print(t2 > Time(57754.0, format="mjd", scale="tt"))   # True
```

The worked example is [`leap_second_night.byn`](../examples/leap_second_night.byn): four
exposures across the leap second at the end of 2016, read in UTC, TT and TDB.

## How a time is held

A `Time` holds one instant as AstroPy holds it: two `f64`s of Julian days, `jd1 + jd2`, with
`jd1` holding the whole days and `jd2` the fraction, so the instant keeps a precision of
picoseconds where one `f64` of days would keep tens of microseconds. Beside them it keeps its
scale, the format it was given in and the precision it prints with. A `TimeDelta` holds an
interval the same way, as two `f64`s of days, with a scale or none. Both are small `Copy`
structs, copied when passed.

The fields `jd1` and `jd2` can be read, as in AstroPy. Change a time by making a new one; the
other fields are the module's own.

## Building a time

| Call | Reads |
| --- | --- |
| `Time("2025-01-15 08:00:00.5")` | Text with no format named: the first of ISO, ISOT (`"2025-01-15T08:00:00.5"`), day-of-year, FITS, Besselian and Julian year text that reads it, as AstroPy guesses |
| `Time(text, format="iso")` | Text in the format named, from the text formats below |
| `Time.now()` | The moment the call runs, in UTC by the system's clock, with the format `datetime`: `Time.now().iso` |
| `Time(2460690.5, format="jd")` | A number in the format named, from the number formats below |
| `Time(2460690.0, 0.25, format="jd")` | Two numbers whose sum is the value, AstroPy's `val` and `val2`, which keep a precision one `f64` cannot |
| `Time(datetime(2025, 1, 15, 8))`, `Time([start, end])` | A [`datetime`](datetime.md), or a list of them, in UTC unless `scale=` says otherwise ([To and from `datetime`](#to-and-from-datetime)) |
| `Time(t, format="mjd", scale="tt", precision=6)` | Another time, in the format, scale and precision named and in `t`'s where none is |
| `t.copy(format="isot")`, `t.replicate(format="isot")` | The same time in another format; `t.copy()` is `t` again. AstroPy also sets `t.format = "isot"`, which Baryon does not take |

| Format | Number or text | Own scale | Example |
| --- | --- | --- | --- |
| `jd`, `mjd` | Number | UTC | `2460690.5`, `60690.0` |
| `unix` | Number | UTC | `1736928000.0`: seconds from 1970-01-01 00:00:00 UTC, 86,400 to every day, so leap seconds are left out |
| `unix_tai` | Number | TAI | `1736928037.0`: seconds from 1970-01-01 00:00:00 TAI, leap seconds counted |
| `gps` | Number | TAI | `1420963218.0`: seconds from 1980-01-06 00:00:19 TAI, which was midnight UTC |
| `cxcsec` | Number | TT | `853315269.184`: Chandra X-ray Center seconds from 1998-01-01 00:00:00 TT |
| `galexsec` | Number | UTC | `1420963200.0`: the GALEX satellite's seconds from 1980-01-06 00:00:00 UTC, without leap seconds, so `unix` less 315,964,800 |
| `stardate` | Number | TAI | `-269469.72`: units of 0.397766856 days from 2318-07-05 11:00:00 TAI |
| `plot_date` | Number | UTC | `20103.333333333332`: days from 1970-01-01 00:00:00 UTC, the number Matplotlib places a date at |
| `decimalyear` | Number | UTC | `2025.0392694063928`: the year and the fraction of it elapsed, of 365 or 366 days |
| `jyear`, `byear` | Number | TT | `2025.0399269906457`, `2025.0417393328569`: Julian and Besselian epoch years |
| `iso`, `isot` | Text | UTC | `"2025-01-15 08:00:00.000"`, `"2025-01-15T08:00:00.000"` |
| `yday` | Text | UTC | `"2025:015:08:00:00.000"`: the year, the day of the year and the time of day |
| `fits` | Text | UTC | `"2025-01-15T08:00:00.000"`, or with a signed five-digit year, `"+12025-01-15"` |
| `jyear_str`, `byear_str` | Text | TT | `"J2025.040"`, `"B2025.042"`, the letter in either case |
| `datetime` | A `datetime`, or text when named | UTC | `datetime(2025, 1, 15, 8)`, or `"2025-01-15 08:00:00.500000"`, what `str` writes for one |

Every form takes `scale=`, one of `"utc"`, `"ut1"`, `"tai"`, `"tt"`, `"tdb"`, `"tcg"` and `"tcb"`;
without it the time is in its format's own scale, from the table. A count of seconds measures from
its epoch in the epoch's scale, so `Time(0.0, format="unix", scale="tt")` is 1970-01-01 00:00:00 UTC
told in TT, whose `iso` is `"1970-01-01 00:00:40.184"`. `precision=` sets the digits of seconds that
the text formats write, 0 to 9 (default 3, but 0 for a time read from `galexsec`, as in AstroPy).
Text is read by AstroPy's rules: a time of day may be left out, seconds may carry a fraction, and in
UTC a leap second, `23:59:60`, is accepted on the days that had one. FITS text that names its scale,
as older files do, `"2000-01-01T00:00:00(TT)"`, is read in that scale, which must agree with any
`scale=`.

The constructor raises `ValueError` with AstroPy's message for text no format reads, a date
that does not exist, a number that is NaN or infinite, an unknown scale or format and a
precision outside 0 to 9. So does a count such as `unix` or `gps` too large for the scale asked for,
`Time(1e300, format="unix", scale="tai")`. A time asked for in UT1, `Time(t, scale="ut1")`, raises
it too when the
[Earth orientation table](#ut1) cannot be read or ends before the date.

## Reading a time

| Member | Gives |
| --- | --- |
| `t.jd`, `t.mjd` | The date as one `f64`, as AstroPy's `t.jd` and `t.mjd` |
| `t.iso`, `t.isot`, `t.yday`, `t.fits` | The date as text, `"2025-01-15 08:00:00.500"`, `"2025-01-15T08:00:00.500"`, `"2025:015:08:00:00.500"` and `"2025-01-15T08:00:00.500"`, with `precision` digits of seconds |
| `t.unix`, `t.unix_tai`, `t.gps`, `t.cxcsec`, `t.galexsec` | Seconds from each format's epoch, the time changed to the epoch's scale first |
| `t.stardate` | The stardate |
| `t.plot_date` | Days from 1970-01-01 00:00:00 UTC, `t.unix / 86400` |
| `t.decimalyear`, `t.jyear`, `t.byear` | The decimal, Julian and Besselian year |
| `t.jyear_str`, `t.byear_str` | The Julian and Besselian year as text, `"J2025.040"`, with `precision` digits |
| `t.datetime`, `t.to_datetime(timezone=None, leap_second_strict="raise")` | The time as a [`datetime`](datetime.md), rounded to the microsecond ([To and from `datetime`](#to-and-from-datetime)) |
| `t.ymdhms` | The calendar and clock as numbers, in the time's scale: `t.ymdhms.year`, `month`, `day`, `hour`, `minute` (each an `int`) and `second` (an `f64`, to the nanosecond). For one time; it panics before the year -4799 |
| `t.scale`, `t.format` | Their names, `"utc"` and `"iso"` |
| `t.utc`, `t.ut1`, `t.tai`, `t.tt`, `t.tdb`, `t.tcg`, `t.tcb` | The same instant in another scale |
| `t.to_scale("ut1", table)` | The same, in the scale named, with UT1 − UTC from an Earth orientation table the program read; raises `IERSRangeError` past the table's end |
| `t.delta_ut1_utc`, `t.get_delta_ut1_utc()` | UT1 − UTC at the time, as a number of seconds and as a quantity; the method takes `iers_table=`, a table the program read. Both raise as [`t.ut1`](#ut1) does |
| `t.isscalar`, `t.size`, `t.ndim` | `True`, 1 and 0 for one time |

A change of scale runs the chain of ERFA routines AstroPy runs, through [`erfa`](erfa.md),
so its two parts are AstroPy's to the last bit. TDB is taken at the geocentre, as AstroPy takes
it for a time with no location. Each member is a [property](properties.md): it is worked out
each time it is read, so a program that reads `t.tdb` in a loop should keep it in a variable.

## UT1

UT1 follows the Earth's rotation, which drifts from UTC by up to 0.9 s, so changing to or from
it needs UT1 − UTC, read from an [Earth orientation table](earth-orientation.md) as AstroPy
reads it, to the last bit. There are two ways (card 168):

- `t.ut1` reads the default table, `earth_orientation_table()`, at each use: the release's
  table, or the file the [settings file](astrobaryon-settings.md) names. That costs about
  0.5 ms a time for the release's table and some milliseconds for a file. A date past the table's
  end raises `IERSRangeError`, whose message gives the table's dates and how to get a newer file.
  A table that cannot be read raises `OSError` or `ValueError`.
- `t.to_scale("ut1", table)` takes a table the program read once, `IERS_A.open()` or
  `IERS_A.read(path)`, and raises `IERSRangeError` past its end. Use it in a loop.

To accept reduced accuracy instead of the error, put one line in the settings file. Every date
past the table's end then takes the table's last value, which drifts from the truth by up to
about a second over the years; `warn` does the same with a warning:

```ini
[utils.iers.iers]
iers_degraded_accuracy = ignore
```

A change **from** UT1 to another scale, `t.utc` or `t.tt` of a time in UT1, reads the default
table too, but still stops the program past its end: `t.utc` and `t.tt` work for every time and
raise for none, so the many programs that read them handle no error (card 263).
`t.to_scale("utc", table)` raises instead.

```python
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    t = Time("2020-06-01 12:00:00")
    print(t.ut1.iso)                            # 2020-06-01 11:59:59.745
    table = IERS_A.open()
    print(t.to_scale("ut1", table).jd2)         # -2.950895833303416e-06
```

## Intervals

| Call | Makes |
| --- | --- |
| `TimeDelta(1.5)`, `format="jd"` | An interval of 1.5 days |
| `TimeDelta(30.0, format="sec")` | An interval of 30 seconds |
| `TimeDelta(1.0, 0.25)` | Two numbers whose sum is the interval |
| `TimeDelta(5.0 * u.min)` | An interval from a quantity in any unit of time, from [`astrobaryon.units`](astrobaryon-units.md), in days; it takes `scale=` too |
| `TimeDelta("1d 3hr 20min 5.6s")` | An interval from text: any of `yr`, `d`, `hr`, `min` and `s`, in that order, with one sign before them all; a year is 365.25 days |
| `TimeDelta(timedelta(hours=3))` | An interval from a `timedelta` of the [`datetime`](datetime.md) module |
| `scale=` | `"tai"`, `"tt"`, `"tdb"`, `"tcg"`, `"tcb"` or `"ut1"`, or `None` (the default) for an interval of no scale |

`d.jd`, `d.sec`, `d.value` (in the interval's own format), `d.scale` (a `str` or `None`),
`d.format` and `d.quantity`, the interval as a quantity of days, read it, and `d.to(u.s)` and
`d.to_value(u.s)` in any unit of time ([one rule](angles-and-locations.md#reading-in-any-unit) for
angles too). `d.tai`, `d.tt`, `d.tdb`, `d.tcg` and `d.tcb` give the same interval in
another scale: TAI, TT and TCG change to one another, and TDB and TCB to each other, as in
AstroPy; an interval in UT1 stays in UT1. An interval cannot be in UTC, whose days differ in
length; `scale="utc"` raises `ValueError` with AstroPy's message.

`d.quantity_str` writes an interval as such text, whole parts first and seconds to the thousandth,
and `d.datetime`, or `d.to_datetime()`, is a `timedelta`, to the microsecond. Text that is no
interval, such as `"3hr 1d"`, raises `ValueError`. An interval made from text or from a `timedelta`
prints in its own form:

```python
from datetime import timedelta
from astrobaryon.time import Time, TimeDelta


def main() -> Raises[None, ValueError]:
    exposure = TimeDelta("1hr 30min")
    print(exposure, exposure * 3.0, exposure.sec)
    print((Time("2025-01-16 05:12:30") - Time("2025-01-15 08:00:00")).quantity_str)
    start = Time("2025-01-15 08:00:00")
    print(start + exposure, start + timedelta(days=1))
    print(start.ymdhms.year, start.ymdhms.hour)
```

```text
1hr 30min 4hr 30min 5400.0
21hr 12min 30.0s
2025-01-15 09:30:00.000 2025-01-16 08:00:00.000
2025 8
```

## Arithmetic and comparisons

| Expression | Result |
| --- | --- |
| `t + d`, `d + t`, `t - d` | A `Time` in `t`'s scale and format |
| `t + 90.0 * u.s`, `t - 2.0 * u.h` | The same, with the quantity as an interval of no scale, as AstroPy takes it |
| `t + timedelta(hours=1)`, `t - timedelta(hours=1)` | The same, with a `timedelta`, for one time or many |
| `t1 - t2` | A `TimeDelta` in days, in `t1`'s scale, or TAI when `t1` is in UTC |
| `d1 + d2`, `d1 - d2` | A `TimeDelta`; raises `ValueError` when the scales cannot meet |
| `-d`, `d * 2.0`, `2.0 * d`, `d / 2.0` | A `TimeDelta` |
| `d + 1.0 * u.h`, `d - 1.0 * u.h`, `1.0 * u.h + t` | The quantity as an interval of no scale, on either side of a time or an interval |
| `d1 / d2` | How many times `d2` goes into `d1`, a quantity without a unit |
| `t1 < t2`, `==`, and the rest | Whether one instant comes first, whatever the two scales |
| `d1 < d2`, `==`, and the rest | Whether one interval is shorter |
| `d < 1.0 * u.day`, and `<=`, `>`, `>=` | The same, with a quantity |
| `d / (2.2 * u.day)` | How many times the quantity goes into the interval, a quantity without a unit: a phase |

Each of `t`, `d` and the quantity may hold many, and the result then holds as many, each with the
bits that one pair gives: `start + Array.linspace(0.0, 8.0, 50) * u.hour` is a night's times.

Every one follows AstroPy's rules for the scale it works in. Adding an interval of no scale
works in TAI, so a UTC time moved by `TimeDelta(60.0, format="sec")` across a leap second
lands one second earlier on the clock. Adding an interval with a scale works in the time's
scale where the interval can be given in it, and otherwise in the interval's. Sums and
products keep the two `f64`s exact with ERFA's `day_frac`, so results match AstroPy's bits.

## Many times at once

A `Time` holds one time or many, `Time[Array[f64, 1]]`, chosen from what it is built from
([decision 0084](../decisions/0084-one-time-or-many.md)):

```python
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    nights = Time(["2025-01-01 00:00:00", "2025-06-01 12:00:00.5"])
    print(nights.tdb.jd2[1])   # 0.0008065380810412748, as AstroPy
    print(nights.isot[1])      # 2025-06-01T12:00:00.500
    dates = Time(Array([2460000.5, 2460001.25]), format="jd")
    print(dates[1].iso)        # 2023-02-25 18:00:00.000
    print(dates.yday[1])       # 2023:056:18:00:00.000
    print(dates.unix[0])       # 1677283200.0
```

- **Joining them**: `Time([start, end])` puts times side by side, each moved to the first one's
  scale, or to the one `scale=` names, in the first one's format. `Time(ts, format="jd")` and
  `ts.copy(format="jd")` are the same times in another format.
- **Making them**: a `list[str]` or an `Array[str, 1]` of texts in any text format one `Time`
  reads, so `Time(log.date_obs)` makes them of a frame's column, or a list or array of numbers in
  any number format, with an optional `val2` array of the same length. The arrays are copied, and
  each format's own scale is the default, as for one time. Texts with no
  format named take the first of AstroPy's guesses that reads every text, as AstroPy guesses
  for an array, and FITS texts with no scale named take the scale of the first that names one,
  so texts naming two scales are refused. A text or number that cannot be read raises one
  time's `ValueError` for the first such value, and no texts with no format raise AstroPy's
  `cannot guess format from input values with zero-size array or all elements masked`.
- **Reading them**: `jd1` and `jd2` are arrays, and every format a single time reads out,
  `jd`, `mjd`, `unix`, `gps`, `decimalyear`, `jyear` and the rest, gives an `Array[f64, 1]`,
  and every text format, `iso`, `yday`, `fits`, `jyear_str` and the rest, an `Array[str, 1]`,
  each element as the single time writes it. `t.datetime` and `t.to_datetime()` give a list of
  `datetime`s, and raise for the first time in a leap second. `scale`, `format` and `precision`
  are shared by every time.
- **Choosing among them**: `t[i]` is the time at `i`, one `Time`, and `t[-1]` the last. `t[1:3]`,
  `t[mask]` with one `bool` for each time and `t[order]` with an array of positions are the chosen
  times, copied, in the same scale, format and precision. `len(t)` counts them and `for time in t`
  visits each. A bound or a position outside the times, or a mask of another length, panics, as
  for an [array](arrays.md); AstroPy cuts a range short. `t.at(i)` is `t[i]`'s older name.
- **Comparing**: `t > start`, `t <= other` and the other four give one `bool` for each time, with
  one time on the other side or as many. The other side is moved to this one's scale first, as for
  one time. So `t[t > start]` is the times after `start`.
- **Putting them in order**: `t.min()`, `t.max()` and `t.mean()` are one `Time`, `t.sort()` the
  times in order, `t.argmin()` and `t.argmax()` a position, and `t.argsort()` the positions in
  order, which put another array in the same order, `flux[t.argsort()]`. Each looks past the date as
  one `f64`, so times a picosecond apart are told apart, as in AstroPy; `sort` leaves `t` itself as
  it is. Times in UTC are averaged in TAI, so a leap second between them counts. `min`, `max`,
  `mean`, `argmin` and `argmax` panic for no times.
- **Counting them**: `t.shape` is `(3,)` and `t.size` 3 for three times, as `len(t)`, with
  `t.ndim` 1 and `t.isscalar` `False`.
- **Changing scale**: `t.tt`, `t.tdb`, `t.ut1` and the rest, and `t.to_scale(scale, table)`,
  run the one-time change on every element in parallel, with the path and ERFA's `dtdb` table
  found once for them all, so each element holds the bits a single time gets, at any thread
  count. `t.ut1` reads the default Earth orientation table once for all the times. A date past
  the table's end raises for the first such date.

Cost: a `Time` of many holds two arrays of 8 bytes per time, and each change of scale makes
two new ones. For 1,000,000 times built with `baryon build --release`, on 4 cores, making them
from Julian dates takes 0.013 s, UTC to TT 0.02 s and UTC to TDB 3.9 s, against AstroPy 8.0.3's
0.03, 0.10 to 0.13 and 13.6 s on the same machine; on one core 0.02, 0.03 and 15.1 s. TDB is
ERFA's `dtdb` series for every time. A UTC time plus 1,000,000 intervals takes 0.04 s, 0.14 on one
core, and the times less one of them 0.03 s, 0.07 on one core; AstroPy takes 0.43 and 0.19.

Texts take little longer with no format named than with one, as the first text rules out the
formats that cannot be meant: 100,000 ISOT texts in UTC take 18 ms on one core, AstroPy 25. Decimal
years find the start of each calendar year once for all the times in it: 100,000 of them take 5 ms
on one core, or 16 in UTC, whose leap seconds are looked up for each date, where AstroPy takes 29.

A time of many changes each run of equal neighbouring times once and copies the result along
the run, so a million rows taken at 2,000 exposures change scale in 0.04 s on one core.

Intervals hold many too, `TimeDelta[Array[f64, 1]]`, made from many numbers or a quantity of many,
`TimeDelta(steps * u.min)` or `TimeDelta(steps, format="sec")`, as the light travel time gives them,
or as the difference of times. `jd1`, `jd2`, `jd`, `sec`, `value` and `quantity` hold one element for
each, `scale` and `format` are shared, and `d[i]`, `d[1:3]`, `d[mask]`,
`d[order]`, `len(d)` and a loop choose among them as among times, and `min`, `max`, `mean`, `sort`,
`argmin`, `argmax`, `argsort`, `shape` and `size` are as for times.

Sums and differences take one or many on either side, element by element, each with the bits that
[one time's arithmetic](#arithmetic-and-comparisons) gives:

| Expression | Result |
| --- | --- |
| `t + d`, `t - d`, one time and many intervals | A time for each interval |
| `ts + d`, `ts - d`, many times and one interval | Every time moved by it |
| `ts + ds`, `ts - ds`, as many of each | Each time moved by its own interval |
| any of these with a quantity, `t + steps * u.min` | The same, with the quantity as intervals of no scale |
| `ts - t`, `ts - others`, `t - ts` | A `TimeDelta` of many: from the one time, or from the other time of its row, to each; or from each to the one |
| `ds + others`, `ds - others`, `ds * 2.0`, `ds / 2.0`, `ds / (2.2 * u.day)` | As one interval's, row by row; `others` may be one interval or as many, and either may stand first |
| `d * steps`, `steps * d`, `ds * steps` | An interval for each number of the array |
| `ds / d`, `ds / others` | How many times one goes into the other, plain numbers |
| `ds < d`, `ds == others`, and the rest | A mask, against one interval or as many |
| `ds < 1.0 * u.day`, and `<=`, `>`, `>=` | A mask |

So the times of a camera that takes a picture every 30 seconds, and the hours since the first one, are:

```python
from astrobaryon import units as u
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    start = Time("2025-01-01 22:00:00")
    times = start + Array.arange(0.0, 4.0) * 30.0 * u.s
    print(times.iso)
    print((times - start).quantity.to(u.h))
```

```text
['2025-01-01 22:00:00.000' '2025-01-01 22:00:30.000'
 '2025-01-01 22:01:00.000' '2025-01-01 22:01:30.000']
[0.         0.00833333 0.01666667 0.025     ] h
```

The times keep the format and precision of the times they come from. Counts that differ stop the
program, as for two arrays.

The same times from an interval, the last of them, and what lies between them:

```python
from astrobaryon.time import Time, TimeDelta


def main() -> Raises[None, ValueError]:
    start = Time("2025-01-01 22:00:00")
    step = TimeDelta(30.0, format="sec")
    times = start + step * Array.arange(0.0, 4.0)
    print(times.max(), times.mean())
    print((times - start) / step)
    print(Time([start, times[-1]], scale="tt"))
```

```text
2025-01-01 22:01:30.000 2025-01-01 22:00:45.000
[0. 1. 2. 3.]
['2025-01-01 22:01:09.184' '2025-01-01 22:02:39.184']
```

## Light travel time

`t.light_travel_time(skycoord, kind="barycentric", location=site)` is the time light from
`skycoord` takes to travel from `site` to the solar system's barycentre, AstroPy's
`light_travel_time` with its default `kind="barycentric"`; add it to the time in TDB for the
barycentric Julian date, BJD_TDB:

```python
from astrobaryon import units as u
from astrobaryon.coordinates import EarthLocation, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    site = EarthLocation.from_geodetic(-70.7375 * u.deg, -30.2407 * u.deg, 2715.0 * u.m)
    star = SkyCoord(ra=83.822083 * u.deg, dec=-5.391111 * u.deg)
    when = Time(60000.25, format="mjd", scale="utc")
    delay = when.light_travel_time(star, location=site)
    print((when.tdb + delay).jd)   # 2460000.752254078, BJD_TDB as AstroPy gives it
```

- **One time, many positions**: a `SkyCoord` of many gives an interval of many, the site's
  place found once.
- **Many times, one star**: a light curve's, one interval per time.
- **`kind="heliocentric"`** gives the time to the Sun's centre, for the HJD of older papers: add it
  to the time in UTC, as they did, or in TT.
- **A time per row**: a `Time` of many and a `SkyCoord` of as many give one interval per row,
  the site's place found once per distinct time and the rows run in parallel. Counts that
  differ raise `ValueError`, "500 positions cannot be paired with 2000 times".
- **The place**: a `Time` here holds no site, so `location=` is required; without it,
  `ValueError` with AstroPy's message, "An EarthLocation needs to be set or passed in to
  calculate bary- or heliocentric corrections". AstroPy's TDB includes a site's term, up to
  about 2 µs, when its `Time` carries one, and then its BJD can differ in the last bit; with no
  site on AstroPy's `Time` the two agree bit for bit.
- Any other `kind` raises AstroPy's `ValueError`. The `ephemeris=` argument is not built: a JPL file
  named in the settings file stands in for it.

Cost, with `baryon build --release` on a 2.3 GHz Xeon: a million rows at 2,000 times take
0.33 s on one core and 0.12 s on 4, against 0.36 s for AstroPy's code broadcast per exposure
and 76 s for its code with one time per row.

## To and from `datetime`

`t.datetime` is a `datetime` of the [`datetime`](datetime.md) module: its `year`, `hour` and
`strftime` name files, label plots and compare with a schedule.

```python
from datetime import datetime, timedelta, timezone
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    t = Time("2025-01-15 08:00:00.5")
    moment = t.datetime
    print(moment.year, moment.strftime("%d %b"))
    arizona = timezone(timedelta(hours=-7))
    print(t.to_datetime(arizona))
    start = Time(datetime(2025, 1, 15, 1, 30, tzinfo=arizona))
    print(start.iso)
```

```text
2025 15 Jan
2025-01-15 01:00:00.500000-07:00
2025-01-15 08:30:00.000
```

- **What is lost.** A `datetime` counts microseconds, so the time is rounded to the nearest one; a
  `Time` holds well under a nanosecond. A `datetime` has no scale either: it shows a clock in the
  time's own, so `t.tt.datetime` is 69 s ahead of `t.datetime`. Keep the `Time` for arithmetic,
  since a `datetime` counts no leap seconds, and take the `datetime` last. The way back,
  `Time(t.datetime)`, is in UTC unless `scale=` names another.
- **A leap second** has no `datetime`. `t.datetime` and `t.to_datetime()` raise `ValueError` in one,
  with AstroPy's message. `t.to_datetime(leap_second_strict="silent")` moves to the same part of the
  next second, and `"warn"` does so with an `AstropyDatetimeLeapSecondWarning`. A year outside 1 to
  9999 raises too.
- **Time zones.** `t.to_datetime(zone)` shows the time on that zone's clock, for a time in UTC;
  another scale raises `ValueError`. `Time(moment)` of a `datetime` with a `tzinfo` reads the
  instant it names. As in AstroPy, `scale=` then only labels the UTC clock's numbers.
- **Many times** give a `list[datetime]`, where AstroPy gives an array of objects, and a list of
  `datetime`s makes one `Time` that holds them all.

A million times become `datetime`s in 0.38 s on one core and 0.14 s on 4 (2.3 GHz Xeon,
`baryon build --release`), and AstroPy takes 1.9 s.

## Sidereal time and patterns

```python
from astrobaryon import units as u
from astrobaryon.coordinates import EarthLocation
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, ValueError | OSError | IERSRangeError]:
    site = EarthLocation.from_geodetic(-70.73 * u.deg, -29.257 * u.deg, 2400.0 * u.m)
    t = Time("2025-01-15 08:09:05")
    print(t.sidereal_time("apparent", longitude=site))    # 11h06m17.92848735s
    print(t.sidereal_time("mean", "greenwich").hour)      # 15.820293423728598
    print(t.strftime("%d %b %Y, %H:%M"))                  # 15 Jan 2025, 08:09
    print(Time.strptime("30/06/2012 23:59", "%d/%m/%Y %H:%M"))  # 2012-06-30T23:59:00.000
```

| Call | Gives |
| --- | --- |
| `t.sidereal_time(kind, longitude, model=None)` | The local sidereal time, the right ascension on the meridian, a `Longitude` in hours. `kind` is `"mean"`, which counts precession alone, or `"apparent"`, which counts nutation too |
| `t.earth_rotation_angle(longitude)` | The Earth rotation angle, the CIRS right ascension on the meridian, a `Longitude` in hours |
| `t.strftime(pattern)` | The time as text, `%f` with as many digits as `precision` |
| `Time.strptime(text, pattern, scale=None, precision=3)` | The time a text gives, with the format `isot`. Raises `ValueError` with Python's message for text that does not fit |
| `t.isclose(other, atol=None)` | Whether two times are within `atol`, a length of time, or about 40 picoseconds |
| `abs(t1 - t2)` | How far apart two times are |

- **The longitude** is an `EarthLocation`, a `Longitude` or `Angle`, a quantity, or text, in degrees
  unless it names its unit. `"greenwich"` or `"tio"` gives ERFA's own angle, without the pole's motion.
- **The models** are AstroPy's: `IAU2006`, `IAU2000` and `IAU1982` for the mean time, `IAU2006A`,
  `IAU2000A`, `IAU2000B` and `IAU1994` for the apparent one. The first of each is used unless
  another is named.
- **The Earth orientation table** is the default one, read once at each call, so give many times as one
  `Time` rather than in a loop. A time past the table raises `IERSRangeError`. The mean sidereal
  times of 100,000 times take 0.06 s on one core of a 2.1 GHz Xeon and 0.02 s on four, where AstroPy
  takes 0.08.
- **Patterns** write the directives of C's `strftime`, with names in English and the flags `%-d`,
  `%_d`, `%0e` and `%^a`; one that does not exist is written as it stands, and `%Z` and `%z` write
  nothing, as in AstroPy, since a `Time` has no time zone. `strptime` reads all of Python 3.14's but
  `%U`, `%W`, `%V`, `%G`, `%u`, `%w` and `%z`, which raise `ValueError`. It reads one text;
  `strftime` and the other calls take one time or many.

## For AstroPy users

| AstroPy | Baryon |
| --- | --- |
| `from astropy.time import Time, TimeDelta` | `from astrobaryon.time import Time, TimeDelta` |
| `Time("2025-01-15 08:00:00")` | The same |
| `Time.now()` | The same |
| `Time(2460690.5, format="jd", scale="tt")` | The same |
| `t.tt`, `t.jd`, `t.iso`, `t.mjd`, `t.unix`, `t.yday`, `t.jyear` and the other formats | The same |
| `Time(1736928000, format="unix")` | The same, with `1736928000.0`: the value is an `f64` |
| `t.datetime`, `t.to_datetime(timezone)`, `Time(datetime_object)` | The same; many times give and take a list, not an array of objects ([To and from `datetime`](#to-and-from-datetime)) |
| `(t2 - t1).sec`, `TimeDelta(30, format="sec")` | The same, with `30.0`: the value is an `f64` |
| `Time(["2025-01-01 00:00:00", "2025-01-02 00:00:00"])`, `Time(array, format="jd")` | The same ([Many times at once](#many-times-at-once)) |
| `t[i]`, `t[1:3]`, `t[mask]`, `t[order]`, `len(t)` | The same |
| `t > start`, `t1 == t2` for many | The same |
| `Time([t1, t2])`, `Time(t, format="mjd")`, `t.copy(format="mjd")` | The same |
| `t.format = "mjd"` | `t = t.copy(format="mjd")`, or read `t.mjd` |
| `t.min()`, `t.max()`, `t.mean()`, `t.sort()`, `t.argsort()`, `t.shape`, `t.size` for many | The same, with no `axis=` |
| `np.ptp(t)` | `t.max() - t.min()` |
| `d * np.arange(n)`, `d1 / d2`, `d + 1 * u.hour` | The same, with `Array.arange(0.0, n)` and `1.0` |
| `t1 - t2`, `t + dt * np.arange(n)`, `TimeDelta(array * u.s)` for many | The same, with `Array.arange(0.0, n)` times a unit for the steps |
| `(t - t0) / period`, `(t - t0).to(u.day)`, `t - t0 < 1 * u.day` | The same |
| `t.ut1`, `Time(..., scale="ut1")` | The same, from the default table at each use ([UT1](#ut1)) |
| `iers.earth_orientation_table.set(table)` | `t.to_scale("ut1", table)`, or `iers_file` in the settings file |
| `Time(..., location=site)` | Not taken: give `location=site` to the call that needs it. TDB is taken at the geocentre, at most 2.1 µs from the place's |
| `TimeDelta(5 * u.min)`, `t + 90 * u.s` | The same, with `5.0` and `90.0` |
| `d.to(u.s)`, `d.to_value(u.s)` | The same |
| `TimeDelta("1d 3hr")`, `TimeDelta(timedelta(days=1))`, `d.quantity_str`, `d.datetime` | The same, for one interval; `d.to_value("quantity_str", subfmt="d")` is not built |
| `t.ymdhms["year"]`, `t.ymdhms.year` | `t.ymdhms.year`, for one time; `Time({"year": 2025, "month": 1})` is `Time("2025-01-01")` |
| `t.sidereal_time("mean", longitude=site)`, `t.earth_rotation_angle(site)` | The same; a longitude is always given, since a `Time` holds no place |
| `t.strftime("%H:%M")`, `Time.strptime(text, "%d/%m/%Y")`, `t.isclose(other, 1 * u.s)` | The same, with `1.0`. A year outside 1 to 9999, where AstroPy raises, is written |
| `print(t)`, `print(d)`, `[t]` | The same text ([What they print](printing-sky-values.md)); no format, `f"{t:…}"`, in either |

These also differ from AstroPy, each on purpose:

- **Some errors stop the program** and cannot be caught. A change of scale ERFA refuses, a
  `TimeDelta` moved to a scale it cannot change to, such as TT to TDB, and a comparison of two
  intervals whose scales cannot meet stop the program, as does `t.utc` or `t.tt` of a time in UT1
  past the end of the default Earth orientation table. The panic shows AstroPy's message, or the
  table's dates. `t.to_scale` and `t.to_datetime()` raise instead, with the message.
- **The adding of intervals whose scales cannot meet raises `ValueError`**, with AstroPy's
  message, where AstroPy raises `TypeError`, which Baryon does not have yet.
- **The supported formats are the nineteen in the table** for a `Time`, and `jd`, `sec`,
  `quantity_str` and `datetime` for a `TimeDelta`. An unknown format's message lists only those that
  read a number; AstroPy's also lists `datetime64` and `astropy_time`, which are not
  built, and `ymdhms`, which is read as `t.ymdhms` and is no format to build from.
- **`plot_date` always counts from 1970**, as AstroPy does where Matplotlib is installed and its
  `date.epoch` unchanged. Without Matplotlib AstroPy counts from the day before 0001-01-01.
- **`d.value` is always a number**, of days for an interval made from text or a `timedelta`, where
  AstroPy gives the text or the `timedelta`: read `d.quantity_str` or `d.datetime`.
- **The format `datetime` also reads text**, what `str` or `isoformat()` writes for a `datetime`:
  `Time("2025-01-15 08:00:00.500000", format="datetime")`, with a time of day left out or cut after
  the hour or minute. Time zones are not read. AstroPy takes only `datetime` objects.
- **A number format reads a number only.** AstroPy also reads `Time("1736928000",
  format="unix")` from text, through `Decimal`; here that raises `ValueError`.
- **A number needs its format named.** `Time(2460690.5)` raises `ValueError`, "A number needs
  its format named, such as format="jd" or "unix"", where AstroPy tries its formats in turn.
- **There is no local scale.** `scale="local"` and FITS text naming it, `(LOCAL)`, raise
  `ValueError`, and the message's list of allowed scales leaves `local` out, where AstroPy's
  has it.
- **A decimal year no date reaches raises `ValueError` in every scale**, such as
  `Time(1e20, format="decimalyear", scale="tai")`. AstroPy raises for one in UTC, with the same
  message, and gives a date of no meaning in the other scales.
- **Day-of-year text of a year outside 1 to 9999 is `"?"`**, as `iso` gives for a date ERFA
  cannot write; AstroPy raises there.
- **`t.value` and `t.to_value("mjd")` are not built**, since their type would depend on the format;
  read the format's own member, `t.jd`, `t.unix`, `t.yday` and the rest.
- **A "dubious" year warns once for each `erfa` routine.** A UTC date before 1960 or past the
  leap-second table's reach gives AstroPy's `ErfaWarning`s, `yielded 2 of "dubious year"` for two
  such dates of an array ([Errors and warnings](erfa.md#errors-and-warnings)). AstroPy can call a
  routine several times for one operation and repeats its warning each time, which Python's
  default action then hides; here the operation gives it once.
- **A time remembers no earlier change of scale.** AstroPy keeps TDB − TT from a change and
  reuses it when the time changes again; Baryon works it out each time, as a fresh AstroPy
  `Time` does.

## Accuracy

Every result above is checked against AstroPy by `crates/driver/tests/build/astrobaryon_time.rs` to
the last bit: about 1,400 checks against AstroPy 8.0.2 of every constructor, member, scale pair,
operator and error message on random inputs, and about 4,400 against AstroPy 8.0.3 of the formats
of roadmap 4.2.2.3, at random dates from 1800 to 2200 and at leap seconds, UTC before 1972, the
turn of a year and five-digit FITS years. Many times are checked against single times, element by
element, in every scale and format, to the last bit. TDB goes through `sin` and `cos`: AstroPy was
recorded on Baryon's [correctly rounded functions](array-functions.md#correct-rounding), and an
ordinary AstroPy's TDB and TCB may differ in the last bit or two ([ERFA's
Accuracy](erfa.md#accuracy)).

A quantity reaches `TimeDelta` and `t + q` as seconds: the compiler converts it with one multiply,
then the seconds are divided by 86,400 exactly. That gives AstroPy's bits for any number of seconds
and for whole numbers of minutes, hours, days, weeks and years. AstroPy splits a value in its own
unit, keeping more digits, so for a fraction of a longer unit, such as `3.7 * u.h`, or for a smaller
unit, such as `u.ns`, the last bits of `jd2` may differ, by picoseconds, or by nanoseconds for
decades given in years. For a unit whose day AstroPy divides by an inexact number, such as `u.ks`,
Baryon's result is the closer one. Giving AstroPy's bits for every unit needs a function generic
over a unit, a later language record ([decision 0078](../decisions/0078-units-syntax.md)).
