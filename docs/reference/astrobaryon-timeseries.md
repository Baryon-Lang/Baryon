# Time series: `astrobaryon.timeseries`

`astrobaryon.timeseries` holds AstroPy's time series operations with AstroPy's names
(roadmap 4.2.15.2): `fold` folds times on a period, as `TimeSeries.fold` does;
`aggregate_downsample` bins a column in time, as AstroPy's function of that name does; and
`light_curve_times` reads the times of a Kepler or TESS light curve, as AstroPy's
`TimeSeries.read(..., format="tess.fits")` makes them. Every value has AstroPy 8.0.3's bits
([accuracy](#accuracy)).

A time series is a set of measurements, each taken at a time: the brightness of a star every two
minutes, say. AstroPy keeps the times and the measurements together in a `TimeSeries` table.
Which container holds them in Baryon is a later choice of the chief designer (card 221), so
these functions take the times as a [`Time`](astrobaryon-time.md) holding many times and each
column as an array, and give arrays back. A program keeps its columns where it likes, such as a
`DataFrame` read with [`fits.getdata`](fits-tables.md).

```python
from astrobaryon import units as u
from astrobaryon.time import Time
from astrobaryon.timeseries import aggregate_downsample, fold


def main() -> Raises[None, ValueError | IndexError]:
    days = Array([0.0, 0.1, 0.2, 0.7, 0.8, 1.3])
    times = Time(Array.fill(6, 2459000.5), days, format="jd", scale="tdb")
    flux = Array([1.0, 0.98, 1.0, 1.01, 0.97, 1.0])
    print(fold(times, period=0.6 * u.day))
    print(fold(times, period=0.6 * u.day, normalize_phase=True))
    binned = aggregate_downsample(times, flux, time_bin_size=43200.0 * u.s)
    print(binned.values, binned.time_bin_size)
    print(binned.time_bin_start.iso)
```

prints what AstroPy prints for the same series:

```text
[    0.  8640. 17280.  8640. 17280.  8640.] s
[0.         0.16666667 0.33333333 0.16666667 0.33333333 0.16666667]
[0.99333333 0.99       1.        ] [43200. 43200. 43200.] s
['2020-05-31 00:00:00.000' '2020-05-31 12:00:00.000'
 '2020-06-01 00:00:00.000']
```

## Functions

| Function | Gives | What it does |
| --- | --- | --- |
| `fold(time, period, epoch_time=None, epoch_phase=None, wrap_phase=None)` | `Quantity` of seconds, one per time | Each time's offset from `epoch_time` (the first time unless given), plus `epoch_phase`, wrapped into one period so that it runs from `wrap_phase - period` to `wrap_phase`, half the period unless given; `period` and the phases in days |
| `fold(time, period, epoch_time=None, epoch_phase=0.0, wrap_phase=None, normalize_phase=True)` | `Array[f64, 1]` of phases | The same fold as fractions of the period, `epoch_phase` and `wrap_phase` given as fractions too |
| `aggregate_downsample(time, values, time_bin_size=..., time_bin_start=None, n_bins=None, aggregate_func="nanmean")` | `Downsampled` | `values` reduced over bins of `time_bin_size` seconds from `time_bin_start`, the earliest time unless given; with `n_bins` and no size, the span to the last time split into that many bins; without a count, as many bins as reach the last time |
| `aggregate_downsample(time, values, time_bin_start=starts, time_bin_end=None, time_bin_size=None, aggregate_func="nanmean")` | `Downsampled` | Bins that start at each of `starts`, each lasting its `time_bin_size` or running to the next start, the last to `time_bin_end`, or to the later of the last time and the last start |
| `light_curve_times(filename)` | `LightCurveTimes` | The times of a Kepler or TESS light curve: `BJDREFI + BJDREFF` plus each `TIME` of the table in HDU 1, in TDB, for the rows that have one, and which rows those are |

`aggregate_func` names the reduction, as AstroPy takes a function: `"nanmean"`, AstroPy's
default, which leaves NaNs out, `"mean"`, `"median"`, `"nanmedian"`, `"sum"`, `"nansum"`,
`"min"`, `"max"`, `"nanmin"`, `"nanmax"`, `"std"` and `"nanstd"`. `"sum"` adds as AstroPy does
given `np.add`; given `np.sum`, AstroPy adds in another order, so the last bit can differ. The
times may be in any order: they are sorted first, as AstroPy sorts a series, equal times
keeping the order they stand in. A bin no row falls in is NaN.
A row exactly on the end of one bin and the start of the next goes to the later bin, and rows in
a gap between two bins are dropped, as in AstroPy.

`Downsampled` has `time_bin_start`, a `Time` of many times, `time_bin_size`, a `Quantity` of
seconds, `values`, and the properties `time_bin_end` and `time_bin_center`. `LightCurveTimes`
has `time`, a `Time` of many times, and `timed`, an `Array[bool, 1]` with one element per row of
the table, to pick the same rows of the other columns:

```python
lc: DataFrame[Light] = fits.getdata(path, 1)
curve = light_curve_times(path)
flux = lc.PDCSAP_FLUX[curve.timed]
```

## For AstroPy users

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `ts = TimeSeries(time=t, data={"flux": f})`, `ts.fold(...)` | `fold(t, ...)` | The container waits for card 221; the functions take the times and each column |
| `ts.fold(...).time`, a `TimeDelta` | A `Quantity` in seconds, `TimeDelta(x, format="sec").sec` of AstroPy's | A program cannot yet make a `TimeDelta` of many intervals itself |
| `period`, `epoch_phase` and `wrap_phase` in any unit of time | In days; convert another unit with `.to(u.day)` | An overloaded function takes a quantity in the unit it names; a period in hours can differ from AstroPy's in the last bit |
| `normalize_phase=True` with dimensionless `epoch_phase` and `wrap_phase` | The same, as plain numbers; `normalize_phase=False` with plain numbers raises `ValueError` | The phase form and the time form are two overloads |
| `aggregate_downsample(ts, aggregate_func=np.nanmedian)` | `aggregate_downsample(t, flux, aggregate_func="nanmedian")` | A function chosen by name works without passing a `Callable`; the twelve reductions are named, `"sum"` for `np.add` |
| `BinnedTimeSeries` | `Downsampled`, one column | The container waits for card 221 |
| `time_bin_size` in any unit of time, or a `TimeDelta` | In seconds | As for `fold` |
| `TypeError` for no size and no count | `ValueError`, AstroPy's message | Baryon has no `TypeError` |
| A NaN or infinite `time_bin_size` with a count of bins, or NaN among the sizes, gives bins that start at no time, all empty | Raises `ValueError` | A Baryon `Time` holds no NaN |
| A size of 0 or NaN without a count raises `OverflowError` or `ValueError` from Python's `int`; a negative size or count, NumPy's `ValueError`, or `OverflowError` for a size just below 0 | `ValueError` with the same messages | Baryon has no `OverflowError` |
| More bins than memory holds raises `MemoryError` | More than 4,294,967,296 bins raises `ValueError`; fewer that still do not fit stop the program out of memory | Baryon has no `MemoryError` |
| `TimeSeries.read(path, format="tess.fits")` | `light_curve_times(path)` and `fits.getdata(path, 1)` | The times here, the columns in a frame the program declares |
| An infinite `TIME` in a light curve gives a time that is NaN, with NumPy's warnings | Raises `ValueError` naming the row | A Baryon `Time` holds no NaN |
| `NotImplementedError` for another telescope, `EXTVER` above 1 or times not in TDB | `RuntimeError`, AstroPy's message | Baryon has no `NotImplementedError` |
| The table found by its name, `LIGHTCURVE`, and a `T` column renamed `TIME` | HDU 1 and its `TIME` column | Every TESS and Kepler light curve has its table in HDU 1 |
| Times in the `isot` format | The `jd` format | The same times; ask `t.isot` for the text |

## Accuracy

Every value is AstroPy 8.0.3's to the last bit in the recorded cases, on macOS for the binned
values and within 1e-14 for folds and dates (roadmap 3.31.3), since a difference between two time
scales passes through `sin` and `cos`. AstroPy was recorded on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding)
([fixtures](../../crates/driver/tests/fixtures/astrobaryon_timeseries/README.md)). AstroPy compares
a bin's edges in `long double` seconds, which hold a difference's two parts exactly; Baryon holds
the same sums exactly as two `f64`s, so it finds the same edges equal. A NumPy `reduceat` starts
each bin's total at its first value and adds the rest pairwise, and so does Baryon.

## Cost

`fold` takes one time difference per time. `aggregate_downsample` takes one difference per time
and per bin edge, a binary search per kept row and two per gap between bins, and one pass over
each bin's values; it reads a column once. Times out of order cost a pass over every time per gap
instead. `light_curve_times` reads the two headers and the `TIME` column only.
