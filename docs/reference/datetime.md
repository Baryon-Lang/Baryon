# Dates and times

`datetime` is Python's module of calendar dates, times of day, moments and the spans between them,
with Python's names and results (roadmap 1.7.118):

```python
from datetime import date, datetime, timedelta, timezone


def main() -> Raises[None, ValueError]:
    launch = date(2026, 12, 25)
    print(launch - date(2026, 11, 3), launch + timedelta(weeks=2))   # 52 days, 0:00:00 2027-01-08
    print(f"{launch:%A, %d %B %Y}")                                  # Friday, 25 December 2026
    start = datetime.strptime("24/12/26 18:30", "%d/%m/%y %H:%M")
    print(start + timedelta(hours=7.5))                              # 2026-12-25 02:00:00
    seen = datetime.fromisoformat("2026-12-24T23:15:00+02:00")
    print(seen.astimezone(timezone.utc))                             # 2026-12-24 21:15:00+00:00
```

`date.today()` is the day here and `datetime.now()` the moment, on the computer's own clock. To time
a computation use [`time.perf_counter()`](time.md), which never goes back.

## This module or `astrobaryon.time`

| Use | For |
| --- | --- |
| `datetime` | File names, logs, schedules, dates in a table: what a calendar and a wall clock show, in steps of a microsecond |
| [`astrobaryon.time`](astrobaryon-time.md) | Observations: leap seconds, the scales UTC, TAI, TT and TDB, Julian dates and sidereal time, to well under a nanosecond |

In `datetime` every day has 86,400 seconds, so a span across a leap second is one second short. No
`datetime` can name the leap second itself. `t.datetime` turns a `Time` into a `datetime`, and
`Time(moment)` turns one back
([To and from `datetime`](astrobaryon-time.md#to-and-from-datetime)).

## The classes

Each is a few numbers, copied like a number and never on the heap.

| Class | What it is |
| --- | --- |
| `date(year, month, day)` | A day, from year 1 to 9999 |
| `time(hour, minute, second, microsecond)` | A time of day |
| `datetime(year, month, day, hour, ..., tzinfo=None)` | A moment |
| `timedelta(days, seconds, microseconds, milliseconds, minutes, hours, weeks)` | A span, of whole numbers or of floats |
| `timezone(offset)`, `timezone.utc` | A clock's fixed distance from UTC |

They have Python's fields and methods:

- **Made from** `today`, `now`, `fromtimestamp`, `fromordinal`, `fromisoformat`, `fromisocalendar`,
  `strptime` and `combine`; `date.min` and `date.max`, and `datetime`'s.
- **Read with** `year` to `microsecond`, `weekday`, `isoweekday`, `isocalendar`, `toordinal`,
  `timestamp`, `date()`, `time()`, `utcoffset`, `tzname`, and a span's `days`, `seconds`,
  `microseconds` and `total_seconds()`.
- **Changed with** `replace`, `astimezone`, `+` and `-`; a span also with `*`, `/`, `//`, `%`, `-x`
  and `abs`. A new value is made each time.
- **Compared with** `==`, `<` and the rest, two of one class.
- **Written with** `print`, `str`, `isoformat`, `ctime`, `strftime` and `f"{day:%d %B %Y}"`.

`strftime` and `strptime` take the letters of Python 3.14 after `%`. The names of months and days
are English on every computer.

## Naive and aware moments

A `datetime` with a `tzinfo` is **aware**: it names one instant. One without is **naive**: what some
wall clock shows, without saying where. `datetime.now()` is naive and `datetime.now(timezone.utc)`
aware. Keep moments that are stored or compared between computers in UTC.

`timestamp()` and `astimezone(tz)` take a naive moment as the computer's own clock's, summer time
included.

When the clocks are put back, one hour is shown twice. `datetime.fromtimestamp` and `now` mark the
second time with `fold=1`, as Python does, and `timestamp()` reads the mark, so a moment and back is
the same moment. `datetime(2026, 11, 1, 1, 30, fold=1)` and `replace(fold=1)` set it; `==` does not
look at it.

## Reading many dates

`datetime.fromisoformat` reads 80,000 lines such as `2026-12-24T05:06:07` in about 4 ms with
`--release`, where CPython 3.14 takes 10: that form, a date alone, a fraction of a second, and `Z` or
`+02:00` after it are read where they stand. Any other ISO 8601 form, `20261224T0506` for one, takes
about six times as long, and so does text that is no date. For a log file it is the fastest way to a
`datetime`.

## Sorting, and dates as keys

A `dict` and `sorted` take numbers, text and tuples of them, not yet a struct. Give them the date's
number or its text:

```python
from datetime import date


def main() -> Raises[None, ValueError]:
    days = [date(2026, 12, 24), date(2026, 3, 1)]
    first = sorted(days, key=lambda d: d.toordinal())[0]
    print(first)                             # 2026-03-01
    counts = {days[0].isoformat(): 3}
    print(counts["2026-12-24"])              # 3
```

`isoformat()` sorts in the order of the calendar, and so do naive moments written alike.

## In a table

A struct's field `when: datetime` is a column of a `DataFrame` that sorts, filters, subtracts and
groups, and that CSV files hold: [Columns of dates](dataframes.md#columns-of-dates).

## Differences from Python

| Python | Baryon | Why |
| --- | --- | --- |
| An aware and a naive moment compared or subtracted raise `TypeError` | It panics; `==` is false, as in Python | A mistake in the program, not in its data |
| `day + span` outside the years 1 to 9999, and a span past 999,999,999 days, raise `OverflowError` | It panics | As above |
| A `time` can have a `tzinfo` and a `fold` | It has neither, and `time.fromisoformat` refuses a distance from UTC | A time of day with no day has no fixed one |
| `timezone(offset, "CEST")` | The name is always `UTC+02:00` | A clock is only its distance |
| `isocalendar()` gives a named tuple | A plain tuple of the year, the week and the weekday | Baryon has no named tuples |
| `moment.astimezone()` takes the computer's own zone | Not built; write the zone | A `datetime` with a zone says which |
| `zoneinfo.ZoneInfo("Europe/Paris")` | Not built: a fixed distance only, with no summer time | It needs the zone files of the system |
| `%Z` in `strptime` also reads the computer's own zone names | It reads `UTC` and `GMT` | A program reads one text alike everywhere |
| `date.min`, `timezone.utc` as attributes of a class | The same, but `timedelta.min`, `max` and `resolution` are not built | Few programs need them |

The messages of a `ValueError` are Python 3.14's.
