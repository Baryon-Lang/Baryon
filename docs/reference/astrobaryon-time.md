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
picoseconds where one `f64` of days would keep tens of microseconds. Beside them it keeps its scale, the format it was given in
and the precision it prints with. A `TimeDelta` holds an interval the same way, as two `f64`s
of days, with a scale or none. Both are small `Copy` structs: passing one copies 32 bytes.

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

Every form takes `scale=`, one of `"utc"` (the default), `"tai"`, `"tt"`, `"tdb"`, `"tcg"` and
`"tcb"`, and `precision=`, the digits of seconds that `iso` and `isot` print, 0 to 9 (default
3). Text is read by AstroPy's rules: a time of day may be left out, seconds may carry a
fraction, and in UTC a leap second, `23:59:60`, is accepted on the days that had one.

The constructor raises `ValueError` with AstroPy's message for text in neither form, a date
that does not exist, an unknown scale or format and a precision outside 0 to 9.

## Reading a time

| Member | Gives |
| --- | --- |
| `t.jd`, `t.mjd` | The date as one `f64`, as AstroPy's `t.jd` and `t.mjd` |
| `t.iso`, `t.isot` | The date as text, `"2025-01-15 08:00:00.500"` and `"2025-01-15T08:00:00.500"`, with `precision` digits of seconds |
| `t.scale`, `t.format` | Their names, `"utc"` and `"iso"` |
| `t.utc`, `t.tai`, `t.tt`, `t.tdb`, `t.tcg`, `t.tcb` | The same instant in another scale |

A change of scale runs the chain of ERFA routines AstroPy runs, through [`erfa`](erfa.md),
so its two parts are AstroPy's to the last bit. TDB is taken at the geocentre, as AstroPy takes
it for a time with no location. Each member is a [property](properties.md): it is worked out
each time it is read, so a program that reads `t.tdb` in a loop should keep it in a variable.

## Intervals

| Call | Makes |
| --- | --- |
| `TimeDelta(1.5)`, `format="jd"` | An interval of 1.5 days |
| `TimeDelta(30.0, format="sec")` | An interval of 30 seconds |
| `TimeDelta(1.0, 0.25)` | Two numbers whose sum is the interval |
| `scale=` | `"tai"`, `"tt"`, `"tdb"`, `"tcg"` or `"tcb"`, or `None` (the default) for an interval of no scale |

`d.jd`, `d.sec`, `d.value` (in the interval's own format), `d.scale` (a `str` or `None`) and
`d.format` read it. `d.tai`, `d.tt`, `d.tdb`, `d.tcg` and `d.tcb` give the same interval in
another scale: TAI, TT and TCG change to one another, and TDB and TCB to each other, as in
AstroPy. An interval cannot be in UTC, whose days differ in length; `scale="utc"` raises
`ValueError` with AstroPy's message.

## Arithmetic and comparisons

| Expression | Result |
| --- | --- |
| `t + d`, `d + t`, `t - d` | A `Time` in `t`'s scale and format |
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
| `t.ut1`, `Time(..., scale="ut1")` | Not yet: raises `ValueError` until the Earth-orientation table is bundled (roadmap 4.2.2.1) |
| `Time(..., location=...)` | Not yet: TDB is taken at the geocentre until `EarthLocation` exists (roadmap 4.2.4.1) |
| `TimeDelta(5 * u.min)`, `d.to(u.s)` | Not yet: use `format="sec"` and `d.sec` until the units library lands (roadmap 4.2.3.1) |
| `print(t)` | Prints the struct's fields; print `t.iso` instead |

These also differ from AstroPy, each on purpose:

- **Errors that cannot raise yet panic.** A change of scale ERFA refuses, a `TimeDelta` moved
  to a scale it cannot change to, such as TT to TDB, and a comparison of two intervals whose
  scales cannot meet stop the program with AstroPy's message, since a property and a comparison
  cannot raise yet.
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
member, scale pair, operator and error message on random inputs, each to the last bit. TDB goes through `sin` and `cos`, so on macOS, whose maths
library rounds a few results differently from glibc's, TDB and TCB may differ from AstroPy on
Linux in the last bit or two ([ERFA's Accuracy](erfa.md#accuracy)).
