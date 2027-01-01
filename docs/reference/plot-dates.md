# Dates on an axis

`plot` and its companions take a `date` or a `datetime` as an x or as a y, as matplotlib's do. The
axis then puts its ticks at whole years, months, days, hours or minutes and names them. This page
continues [Plotting](plotting.md), which covers the `byplot` module
([decision 0046](../decisions/0046-plotting.md)); [Dates and times](datetime.md) covers the values.

| Call | Does | matplotlib |
| --- | --- | --- |
| `ax.plot(x, y, ...)`, `ax.scatter(x, y, ...)`, `ax.fill_between(x, y1, y2, ...)` | Draws against a list of `date` or `datetime`, or an `Array[datetime, 1]` such as a column of dates | The same names |
| `ax.bar(x, height, width=0.8, ...)` | Draws bars at days or moments. `width` is in days, so bars an hour apart take a `width` below 0.04 | `Axes.bar` |
| `ax.step(x, y, ...)`, `ax.errorbar(x, y, yerr, ...)` | Draws steps, or markers with errors up and down, against the same kinds of x | The same names |
| `ax.axvline(x, ...)`, `ax.axvspan(xmin, xmax, ...)` | Draws a line up the axes at a day or a moment, or a band between two | The same names |
| `ax.set_xlim(left, right)` | Shows x from one day or moment to another | `Axes.set_xlim` |
| `ax.text(x, y, s, ...)`, `ax.annotate(text, xy, xytext, ...)` | Writes at a day or a moment. `xy` is a pair such as `(date(2026, 1, 9), 6.0)`; `xytext` is such a pair too, or two numbers with `textcoords="offset points"` | The same names |
| `ax.set_xticks(ticks, labels)` | Puts the ticks at the days or moments of a list, named `2026-01-09` unless `labels` names them | `Axes.set_xticks` |
| `ax.hist(x, bins)` | Counts days or moments in `bins` equal bins, or between the days of a list, such as the first of each month. The edges it returns are numbers of days since 1970 | `Axes.hist` |
| `ax.pcolormesh(X, Y, C, ...)` | Draws a grid of values with dates along x or along y, such as a spectrum that changes through a night | `Axes.pcolormesh` |
| `ax.plot(x, y, ...)`, `ax.scatter(x, y, ...)`, `ax.barh(y, width, ...)`, `ax.text(x, y, s)`, `ax.axhline(y)`, `ax.axhspan(ymin, ymax)`, `ax.set_ylim(bottom, top)`, `ax.set_yticks(ticks, labels)` with dates as y | Draws dates up the axes | The same names |
| `fig.autofmt_xdate(bottom=0.2, rotation=30.0, ha="right")` | Turns the names of the ticks so that they fit side by side, and makes room for them. In a figure with several rows only the lowest keeps its names | `Figure.autofmt_xdate` |
| `ax.xaxis_date()`, `ax.yaxis_date()` | Reads an axis's numbers as the days since January 1, 1970 began, and names its ticks by dates | The same names |

```python
import byplot as plt
from datetime import date, timedelta
from random import default_rng


def main() -> Raises[None, OSError | ValueError]:
    days = [date(2024, 8, 19) + timedelta(days=k) for k in range(500)]
    price = 100.0 + default_rng(3).normal(size=500).cumsum()
    fig = plt.subplots()
    fig.axes[0].plot(days, price)
    fig.axes[0].axvspan(date(2025, 1, 1), date(2025, 4, 1), color="C1", alpha=0.2)
    fig.axes[0].set_ylabel("price")
    fig.axes[0].grid()
    fig.autofmt_xdate()
    fig.savefig("price.svg")
```

A column of dates read from a file is drawn as it is, `ax.plot(table.when, table.flux)`; see
[Columns of dates](dataframes.md#columns-of-dates).

Bars, a note and ticks of your own choice, all at days:

```python
import byplot as plt
from datetime import date, timedelta


def main() -> Raises[None, OSError | ValueError]:
    nights = [date(2026, 1, 5) + timedelta(days=k) for k in range(6)]
    ax = plt.axes()
    ax.bar(nights, [3, 5, 2, 4, 6, 1])
    ax.annotate(
        "best night", xy=(nights[4], 6.0), xytext=(date(2026, 1, 6), 6.5),
        arrowprops=plt.FancyArrowPatch("->"),
    )
    ax.set_ylim(0.0, 7.0)
    ax.set_xticks([nights[0], nights[2], nights[4]])
    ax.set_ylabel("galaxies observed")
    ax.savefig("galaxies.svg")
```

Visits counted by month, between the first days of the months:

```python
import byplot as plt
from datetime import date, timedelta


def main() -> Raises[None, OSError | ValueError]:
    visits = [date(2026, 1, 3) + timedelta(days=(37 * k) % 178) for k in range(200)]
    ax = plt.axes()
    ax.hist(visits, bins=[date(2026, month, 1) for month in range(1, 8)], edgecolor="white")
    ax.set_ylabel("visits")
    ax.savefig("visits.svg")
```

## Where the ticks go

The axis takes the largest unit of which the range shown holds at least five, and a step that gives
no more than about a dozen ticks:

| The range holds five | Steps | A tick's name |
| --- | --- | --- |
| years | 1, 2, 4, 5, 10, 20, 40, 50 and so on | `2024` |
| months | 1, 2, 3, 4 or 6, counted from January | `2024-08` |
| days | 1, 2, 4, 7 or 14, counted from the first of each month | `2024-08-19` |
| hours | 1, 2, 3, 4, 6 or 12 | `08-19 14` |
| minutes | 1, 5, 10, 15 or 30 | `19 14:05` |
| seconds | 1, 5, 10, 15 or 30 | `14:05:30` |
| less | 1, 2 or 5 times a power of ten microseconds | `05:30.250000` |

These are the rules of matplotlib's `AutoDateLocator` and `AutoDateFormatter`. A range that shows all
its data at one moment reaches two years to each side of it. Names of whole days are too long to
stand side by side at the usual size, in matplotlib too: call `fig.autofmt_xdate()`, or
`ax.tick_params(axis="x", labelrotation=30)` for a plot from `plt.axes()`.

## Numbers that are dates

On an axis of dates a moment is the number of days since January 1, 1970 began in UTC, matplotlib's
`date2num` and AstroPy's `Time.plot_date`. Data in that form need one call more:

```python
import byplot as plt
from astrobaryon.time import Time


def main() -> Raises[None, OSError | ValueError]:
    first = Time("2026-03-01T20:00:00")
    hours = Array.linspace(0.0, 8.0, 50)
    ax = plt.axes()
    ax.plot(first.plot_date + hours / 24.0, 20.0 + 0.3 * hours)
    ax.xaxis_date()
    ax.set_ylabel("airmass")
    ax.savefig("night.svg")
```

An aware `datetime`, one with a `tzinfo`, is placed by its moment in UTC, and the axis shows the clock of the
first one drawn. One without is placed as if it were UTC.

## What differs from matplotlib

- One call takes dates along one axis. To draw dates against dates, give the days since 1970 for
  one of them and call `ax.xaxis_date()` or `ax.yaxis_date()`.
- The `matplotlib.dates` module is not offered: no locators or formatters of your own, and no
  `ax.xaxis`. Put other ticks with `ax.set_xticks(days, names)`.
- `stem`, `imshow`, `loglog` and the two others with a log axis, `hlines` and `vlines` take numbers
  alone, and so do `step`, `errorbar`, `fill_between` and `annotate` for a y.
- Far from 1970 a tick is named by its own moment. matplotlib names it by the nearest number it can
  hold, and writes `14:28:29` at 14:28:30 in the year 5749.
- A range outside the years 1 to 9999 has ticks only inside them, where matplotlib raises
  `ValueError`.
