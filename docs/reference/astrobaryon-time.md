# Times and intervals: `astrobaryon.time`

`astrobaryon.time` is AstroPy's `Time` and `TimeDelta` for one time at a time, with AstroPy's
names, scales, formats and error messages, and AstroPy's results to the last bit (roadmap
4.2.2.2). [What builds today](status.md#fundamental-astronomy) lists what is in and what is
not.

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
| `Time("2025-01-15 08:00:00.5")` | ISO text. Text holding a `T`, `"2025-01-15T08:00:00.5"`, is read as ISOT |
| `Time(text, format="iso")`, `format="isot"` | The form named |
| `Time(2460690.5, format="jd")` | A Julian date |
| `Time(60690.0, format="mjd")` | A modified Julian date |
| `Time(2460690.0, 0.25, format="jd")` | Two numbers whose sum is the date, AstroPy's `val` and `val2`, which keep a precision one `f64` cannot |

Every form takes `scale=`, one of `"utc"` (the default), `"ut1"`, `"tai"`, `"tt"`, `"tdb"`,
`"tcg"` and `"tcb"`, and `precision=`, the digits of seconds that `iso` and `isot` print, 0 to 9
(default 3). Text is read by AstroPy's rules: a time of day may be left out, seconds may carry a
fraction, and in UTC a leap second, `23:59:60`, is accepted on the days that had one.

The constructor raises `ValueError` with AstroPy's message for text in neither form, a date
that does not exist, a Julian or modified Julian date that is NaN or infinite, an unknown scale
or format and a precision outside 0 to 9.

## Reading a time

| Member | Gives |
| --- | --- |
| `t.jd`, `t.mjd` | The date as one `f64`, as AstroPy's `t.jd` and `t.mjd` |
| `t.iso`, `t.isot` | The date as text, `"2025-01-15 08:00:00.500"` and `"2025-01-15T08:00:00.500"`, with `precision` digits of seconds |
| `t.scale`, `t.format` | Their names, `"utc"` and `"iso"` |
| `t.utc`, `t.ut1`, `t.tai`, `t.tt`, `t.tdb`, `t.tcg`, `t.tcb` | The same instant in another scale |
| `t.to_scale("ut1", table)` | The same, in the scale named, with UT1 − UTC from an Earth orientation table the program read; raises `IERSRangeError` past the table's end |

A change of scale runs the chain of ERFA routines AstroPy runs, through [`erfa`](erfa.md),
so its two parts are AstroPy's to the last bit. TDB is taken at the geocentre, as AstroPy takes
it for a time with no location. Each member is a [property](properties.md): it is worked out
each time it is read, so a program that reads `t.tdb` in a loop should keep it in a variable.

## UT1

UT1 follows the Earth's rotation, which drifts from UTC by up to 0.9 s, so changing to or from
it needs UT1 − UTC, read from an [Earth orientation table](earth-orientation.md) as AstroPy
reads it, to the last bit. There are two ways (card 168):

- `t.ut1`, and any change from a time in UT1, reads the default table,
  `earth_orientation_table()`, at each use: the release's table, or the file the
  [settings file](astrobaryon-settings.md) names. That costs a few milliseconds a time. A date
  past the table's end panics with the table's message, since a property cannot raise yet,
  unless the settings set `iers_degraded_accuracy = "ignore"`.
- `t.to_scale("ut1", table)` takes a table the program read once, `IERS_A.open()` or
  `IERS_A.read(path)`, and raises `IERSRangeError` past its end. Use it in a loop, or where
  the program should handle the error.

```python
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def main() -> Raises[None, ValueError | IERSRangeError]:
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
| `scale=` | `"tai"`, `"tt"`, `"tdb"`, `"tcg"`, `"tcb"` or `"ut1"`, or `None` (the default) for an interval of no scale |

`d.jd`, `d.sec`, `d.value` (in the interval's own format), `d.scale` (a `str` or `None`),
`d.format` and `d.quantity`, the interval as a quantity of days, read it: `d.quantity.to(u.s)`
is AstroPy's `d.to(u.s)`. `d.tai`, `d.tt`, `d.tdb`, `d.tcg` and `d.tcb` give the same interval in
another scale: TAI, TT and TCG change to one another, and TDB and TCB to each other, as in
AstroPy; an interval in UT1 stays in UT1. An interval cannot be in UTC, whose days differ in
length; `scale="utc"` raises `ValueError` with AstroPy's message.

## Arithmetic and comparisons

| Expression | Result |
| --- | --- |
| `t + d`, `d + t`, `t - d` | A `Time` in `t`'s scale and format |
| `t + 90.0 * u.s`, `t - 2.0 * u.h` | The same, with the quantity as an interval of no scale, as AstroPy takes it |
| `t1 - t2` | A `TimeDelta` in days, in `t1`'s scale, or TAI when `t1` is in UTC |
| `d1 + d2`, `d1 - d2` | A `TimeDelta`; raises `ValueError` when the scales cannot meet |
| `-d`, `d * 2.0`, `2.0 * d`, `d / 2.0` | A `TimeDelta` |
| `t1 < t2`, `==`, and the rest | Whether one instant comes first, whatever the two scales |
| `d1 < d2`, `==`, and the rest | Whether one interval is shorter |

Every one follows AstroPy's rules for the scale it works in. Adding an interval of no scale
works in TAI, so a UTC time moved by `TimeDelta(60.0, format="sec")` across a leap second
lands one second earlier on the clock. Adding an interval with a scale works in the time's
scale where the interval can be given in it, and otherwise in the interval's. Sums and
products keep the two `f64`s exact with ERFA's `day_frac`, so results match AstroPy's bits.

## Many times at once

A `Time` holds one time. Holding an array of times in one `Time`, as AstroPy does, waits for
the chief designer's answer on how a struct may carry either a number or an array. Until then,
a loop over single times works, and the engine behind this module already converts arrays of
times in parallel, one `prange` across the cores.

## For AstroPy users

| AstroPy | Baryon |
| --- | --- |
| `from astropy.time import Time, TimeDelta` | `from astrobaryon.time import Time, TimeDelta` |
| `Time("2025-01-15 08:00:00")` | The same |
| `Time(2460690.5, format="jd", scale="tt")` | The same |
| `t.tt`, `t.jd`, `t.iso`, `t.mjd` | The same |
| `(t2 - t1).sec`, `TimeDelta(30, format="sec")` | The same, with `30.0`: the value is an `f64` |
| `Time(["2025-01-01", "2025-01-02"])` | Not yet: one `Time` per date ([Many times at once](#many-times-at-once)) |
| `t.ut1`, `Time(..., scale="ut1")` | The same, from the default table at each use ([UT1](#ut1)) |
| `iers.earth_orientation_table.set(table)` | `t.to_scale("ut1", table)`, or `iers_file` in the settings file |
| `Time(..., location=...)` | Not yet: TDB is taken at the geocentre until `EarthLocation` exists (roadmap 4.2.4.1) |
| `TimeDelta(5 * u.min)`, `t + 90 * u.s` | The same, with `5.0` and `90.0` |
| `d.to(u.s)`, `d.to_value(u.s)` | `d.quantity.to(u.s)` and `d.quantity.to_value(u.s)`: a method cannot take a unit yet |
| `print(t)` | Prints the struct's fields; print `t.iso` instead |

These also differ from AstroPy, each on purpose:

- **Errors that cannot raise yet panic.** A change of scale ERFA refuses, a `TimeDelta` moved
  to a scale it cannot change to, such as TT to TDB, and a comparison of two intervals whose
  scales cannot meet stop the program with AstroPy's message, and `t.ut1` past the end of the
  default Earth orientation table stops it with the table's message, since a property and a
  comparison cannot raise yet. `t.to_scale` raises instead.
- **The adding of intervals whose scales cannot meet raises `ValueError`**, with AstroPy's
  message, where AstroPy raises `TypeError`, which Baryon does not have yet.
- **The supported formats are `iso`, `isot`, `jd` and `mjd`** for a `Time`, and `jd` and `sec`
  for a `TimeDelta`. An unknown format's message lists only these.
- **A number needs its format named.** `Time(2460690.5)` raises `ValueError`, "A number needs
  its format named: format="jd" or format="mjd"", where AstroPy tries its formats in turn.
- **`t.value` is not built**, since its type would depend on the format; read `t.jd`, `t.mjd`,
  `t.iso` or `t.isot`.
- **A time remembers no earlier change of scale.** AstroPy keeps TDB − TT from a change and
  reuses it when the time changes again; Baryon works it out each time, as a fresh AstroPy
  `Time` does.

## Accuracy

Every result above is checked against AstroPy 8.0.2 by
`crates/driver/tests/build/astrobaryon_time.rs`: about 1,400 checks of every constructor,
member, scale pair, operator and error message on random inputs, each to the last bit. TDB goes
through `sin` and `cos`, so on macOS, whose maths library rounds a few results differently from
glibc's, TDB and TCB may differ from AstroPy on Linux in the last bit or two ([ERFA's
Accuracy](erfa.md#accuracy)).

A quantity reaches `TimeDelta` and `t + q` as seconds: the compiler converts it with one
multiply, then the seconds are divided by 86,400 exactly. That gives AstroPy's bits for any
number of seconds and for whole numbers of minutes, hours, days, weeks and years. AstroPy
splits a value in its own unit, keeping more digits, so for a fraction of a longer unit, such as
`3.7 * u.h`, or for a smaller unit, such as `u.ns`, the last bits of `jd2` may differ, by
picoseconds. For a unit whose day AstroPy divides by an inexact number, such as `u.ks`, Baryon's
result is the closer one. Giving AstroPy's bits for every unit needs a function generic over a
unit, a later language record ([decision 0078](../decisions/0078-units-syntax.md)).
