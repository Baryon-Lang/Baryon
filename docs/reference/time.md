# Clocks: `time`

[What works and what is coming](status.md#files-and-processes) says which parts of this page the
compiler builds into programs yet.

A simulation that reports how long each phase took needs a clock. Baryon's `time` module keeps
Python's name and functions, with Python's meanings (roadmap 1.13.19, 1.7.92 and 1.7.155). The
three clocks take no arguments and give an `f64` of seconds.

| Function | Gives | Use it for |
| --- | --- | --- |
| `time.perf_counter()` | Seconds on a clock that never goes back, with the finest resolution the system has | Timing a piece of a program |
| `time.monotonic()` | The same clock as `perf_counter` | Timeouts and intervals, as in Python |
| `time.time()` | Seconds since 1970-01-01 00:00:00 UTC, as the system's date has it | Stamping a result with when it was made |
| `time.sleep(seconds)` | Nothing: the program waits that long, or a little longer, using no processor time | Waiting between two tries, or pacing a display |

```python
import time


def main():
    start = time.perf_counter()
    total = 0.0
    for i in range(1, 10000001):
        total += 1.0 / (f64(i) * f64(i))
    elapsed = time.perf_counter() - start
    print(f"sum {total:.6f} in {elapsed:.3f} s")
```

This adds ten million terms of the series for pi squared over 6 and prints a line such as
`sum 1.644934 in 0.010 s`. The time depends on the machine and the build: that line is from a
`--release` build on a Linux x86_64 server, where a debug build took 0.09 s.

## Which clock to use

`perf_counter` and `monotonic` never go back, and setting the system's date does not move them.
Only the difference of two readings means anything: the zero is the program's first reading of
the clock, where Python's is undefined (on Linux, when the machine started). Neither counts time
the machine sleeps. The clock is `CLOCK_MONOTONIC` on Linux, the one Python reads for both
functions there, with a resolution of a nanosecond, and `CLOCK_UPTIME_RAW` on macOS.

`time()` reads the system's date, which moves when the date is set, by hand or by a time server, so
the difference of two readings can be wrong or even negative. Time a computation with
`perf_counter`, and keep `time()` for saying when it ran. An `f64` holds today's date to about a
quarter of a microsecond, as in Python.

The functions can be imported by name too: `from time import perf_counter`.

## Waiting

`time.sleep(0.5)` waits half a second. It takes an `f64`, so `time.sleep(2)` works and a variable
that holds an `int` is written `time.sleep(f64(n))`. A negative number or a NaN stops the program
with a panic, where Python raises `ValueError`. In a `prange` loop only the iteration that calls it
waits; the other cores carry on.

A line `print` ends is written at once, so it shows before the wait. Text with no line end, such as
`print(".", end="")`, is held until the line ends, as in Python; `print(".", end="", flush=True)`
shows it.

## Whole nanoseconds

`time.time_ns()`, `time.perf_counter_ns()` and `time.monotonic_ns()` read the same clocks as an `int`
of nanoseconds. An `int` keeps every digit, so two readings of `time_ns` a microsecond apart differ,
where `time.time()` may show the same number twice.

## Dates and their text

`time.localtime()` is what the computer's own clock shows now, and `time.gmtime()` what one in UTC
does. Each gives a `struct_time`, whose parts have Python's names:

```python
import time


def main() -> Raises[None, ValueError]:
    now = time.localtime()
    print(now.tm_year, now.tm_mon, now.tm_mday)          # 2026 12 25
    print(time.strftime("run-%Y%m%d-%H%M%S.csv"))        # run-20261225-051738.csv
    landing = time.gmtime(-14182940)
    print(time.strftime("%d %B %Y, %H:%M", landing))     # 20 July 1969, 20:17
```

| Function | Gives |
| --- | --- |
| `time.localtime()`, `time.localtime(secs)` | The date and time on the computer's own clock, now or `secs` seconds after 1970 began in UTC |
| `time.gmtime()`, `time.gmtime(secs)` | The same in UTC |
| `time.mktime(t)` | The seconds since 1970 at which the computer's own clock shows `t`, an `f64` |
| `time.strftime(format)`, `time.strftime(format, t)` | The date and time now, or `t`, written with [the letters of `datetime`](datetime.md) after `%` |
| `time.ctime()`, `time.ctime(secs)`, `time.asctime()`, `time.asctime(t)` | The text `Fri Dec 25 05:17:38 2026` |

The parts are `tm_year`, `tm_mon`, `tm_mday`, `tm_hour`, `tm_min`, `tm_sec`, `tm_wday` (0 for Monday),
`tm_yday` (from 1) and `tm_gmtoff`, the seconds the clock is ahead of UTC. A call with `secs` raises
`ValueError` outside the years 1 to 9999. Two things differ from Python: a `struct_time` has names
alone, so `t[0]` is written `t.tm_year`, with no `tm_isdst` or `tm_zone`; and `%Z` writes the
distance from UTC, `UTC-05:00`, where Python writes `EST`. To add days or compare dates, use
[`datetime`](datetime.md).

## Coming

`process_time`, `strptime` (use [`datetime.strptime`](datetime.md)) and the names of the time zone,
`tzname` and `timezone`, are not built. Using one is a compile error that names it. A clock read
without its call, such as `f = time.perf_counter`, is an error too: only calls of the clocks are
built.
