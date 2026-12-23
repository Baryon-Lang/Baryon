# Time series: `astrobaryon.timeseries`

`astrobaryon.timeseries` holds AstroPy's time series operations with AstroPy's names
(roadmap 4.2.15.2): `fold` folds times on a period, as `TimeSeries.fold` does;
`aggregate_downsample` bins a column in time, as AstroPy's function of that name does; and
[`TimeSeries.read`](#timeseriesread) reads a light curve of the TESS or Kepler telescope (roadmap
4.2.6.10). Every value has AstroPy 8.0.3's bits ([accuracy](#accuracy)).

A time series is a set of measurements, each taken at a time: the brightness of a star every two
minutes, say. AstroPy keeps the times and the measurements together in a `TimeSeries` table. In
Baryon that table is a [`DataFrame`](dataframes.md) whose struct has a
[column of times](astrobaryon-table.md#columns-of-times), `time: Time`
([decision 0100](../decisions/0100-frames-with-units-times-and-positions.md)), so filtering, sorting
and grouping are the frame's. The functions take the times as a [`Time`](astrobaryon-time.md)
holding many times, such as `curve.time`, and each column as an array, and give arrays back.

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

## Making and saving a series

AstroPy builds an evenly sampled series from a start, a step and a count, `TimeSeries(time_start=,
time_delta=, n_samples=)`. Here the times are a sum, `start + steps * u.min`, and go in a frame with the
measurements. The bins that `aggregate_downsample` gives go in a frame too, which is AstroPy's
`BinnedTimeSeries`:

```python
from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time
from astrobaryon.timeseries import aggregate_downsample


class Sample(Struct):
    time: Time
    flux: Quantity[u.mJy]


class Bin(Struct):
    time_bin_start: Time
    time_bin_size: Quantity[u.h]
    flux: Quantity[u.mJy]


def main() -> Raises[None, OSError | ValueError | IndexError]:
    steps = Array.arange(0.0, 12.0)
    times = Time("2025-01-01T00:00:00") + steps * 30.0 * u.min
    series: DataFrame[Sample] = DataFrame({"time": times, "flux": (10.0 + steps ** 2) * u.mJy})
    Table.write(series, "sampled.ecsv")

    bins = aggregate_downsample(series.time, series.flux.value, time_bin_size=7200.0 * u.s)
    means: DataFrame[Bin] = DataFrame({
        "time_bin_start": bins.time_bin_start.copy(),
        "time_bin_size": bins.time_bin_size.to(u.h),
        "flux": bins.values * u.mJy,
    })
    Table.write(means, "binned.ecsv")
    print(means)
```

```text
           time_bin_start  time_bin_size        flux
                                       h         mJy
0 2025-01-01T00:00:00.000            2.0   16.000000
1 2025-01-01T02:00:00.000            2.0   53.500000
2 2025-01-01T04:00:00.000            2.0  110.666667
```

The rows of both files are AstroPy's byte for byte, and AstroPy's `TimeSeries.read` and
`BinnedTimeSeries.read` take the files with `format="ascii.ecsv"`. `Table.read` gives the frames back,
from these files or from those that AstroPy's series write. A series in a CSV or
[text table](fixed-width-tables.md) whose times are text or Julian dates is read with a plain column,
and `Time(frame.date)` or `Time(frame.jd, format="jd")` makes its times.

## `TimeSeries.read`

`TimeSeries.read(path, format=, columns=)` reads a light curve, the brightness of one star over
time, as the archives of the TESS and Kepler telescopes give it:

```python
from astrobaryon import units as u
from astrobaryon.time import Time
from astrobaryon.timeseries import TimeSeries, fold


class Light(Struct):
    time: Time
    flux: Quantity[f32, u.electron / u.s]
    quality: i32


def main() -> Raises[None, OSError | ValueError]:
    curve: DataFrame[Light] = TimeSeries.read(
        "tess.fits", format="tess.fits", columns={"flux": "sap_flux"}
    )
    print(curve)
    good = curve[curve.quality == 0]
    print(fold(good.time, period=0.05 * u.day))
```

```text
                     time          flux  quality
                           electron / s
0 2018-07-25T18:00:00.000   1000.628662        0
1 2018-07-25T18:58:45.120           NaN        0
2 2018-07-25T19:28:07.680   1000.524475      128
3 2018-07-25T20:26:52.800   1001.807983        0
[   0.         -794.88        172.80000001] s
```

It does what AstroPy's reader of these files does, and gives the frame its context names, as
[`Table.read`](astrobaryon-table.md#tableread) does:

- **`format=`** is `"tess.fits"` or `"kepler.fits"`, and must be written, since no file's name says that
  it is a light curve. As in AstroPy, either reads the files of both telescopes.
- **`time`** is the file's `TIME` column, days counted from `BJDREFI + BJDREFF`, as times in TDB and the
  format `isot`. Some Kepler files name it `T`.
- **A row without a time is dropped**, from every column. AstroPy warns of it, and Baryon does not.
- **Columns have the file's names in small letters**, `PDCSAP_FLUX` as `pdcsap_flux`, and `columns=` ties
  a field to one by that name.
- **The units** `e-/s` and `pixels` are read as `electron / s` and `pix`. A column is converted to its
  field's unit, and one whose unit the field would lose is an error.
- **A missing flux** is NaN, as in a [FITS table](astrobaryon-table-fits.md).

It raises `OSError` when the file cannot be read, and `ValueError`, naming the file, when it is not
such a light curve: another telescope, a table of pixels, an `EXTVER` above 1, times not in TDB or an
infinite time, and for each reason `Table.read` gives for a column that does not fit its field. A
missing whole number is an error in a field that cannot be `None`, even in a row without a time.

A light curve kept in an ECSV file, by `Table.write(curve, "curve.ecsv")`, is read by `Table.read`.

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
| `ts = TimeSeries(time=t, data={"flux": f})`, `ts.fold(...)` | `DataFrame({"time": t, "flux": f})` with the frame's type named, `fold(ts.time, ...)` | A frame with a column of times is the time series; the functions take the times and each column |
| `ts.fold(...).time`, a `TimeDelta` | A `Quantity` in seconds, `TimeDelta(x, format="sec").sec` of AstroPy's | The functions give plain numbers with a unit; `TimeDelta(phases)` makes the intervals |
| `period`, `epoch_phase` and `wrap_phase` in any unit of time | In days; convert another unit with `.to(u.day)` | An overloaded function takes a quantity in the unit it names; a period in hours can differ from AstroPy's in the last bit |
| `normalize_phase=True` with dimensionless `epoch_phase` and `wrap_phase` | The same, as plain numbers; `normalize_phase=False` with plain numbers raises `ValueError` | The phase form and the time form are two overloads |
| `aggregate_downsample(ts, aggregate_func=np.nanmedian)` | `aggregate_downsample(t, flux, aggregate_func="nanmedian")` | A function chosen by name works without passing a `Callable`; the twelve reductions are named, `"sum"` for `np.add` |
| `TimeSeries(time_start=start, time_delta=30 * u.s, n_samples=n)` | `start + Array.arange(0.0, n) * 30.0 * u.s`, with `n` as an `f64` | [Making and saving a series](#making-and-saving-a-series) |
| `BinnedTimeSeries` | `Downsampled`, one column, or a frame of the bins | Each column is binned by its own call |
| `time_bin_size` in any unit of time, or a `TimeDelta` | In seconds | As for `fold` |
| `TypeError` for no size and no count | `ValueError`, AstroPy's message | Baryon has no `TypeError` |
| A NaN or infinite `time_bin_size` with a count of bins, or NaN among the sizes, gives bins that start at no time, all empty | Raises `ValueError` | A Baryon `Time` holds no NaN |
| A size of 0 or NaN without a count raises `OverflowError` or `ValueError` from Python's `int`; a negative size or count, NumPy's `ValueError`, or `OverflowError` for a size just below 0 | `ValueError` with the same messages | Baryon has no `OverflowError` |
| More bins than memory holds raises `MemoryError` | More than 4,294,967,296 bins raises `ValueError`; fewer that still do not fit stop the program out of memory | Baryon has no `MemoryError` |
| `ts = TimeSeries.read(path, format="tess.fits")` | `ts: DataFrame[Light] = TimeSeries.read(path, format="tess.fits")` | The program lists the columns it wants; other formats are [`Table.read`](astrobaryon-table.md#tableread)'s |
| An infinite `TIME` in a light curve gives a time that is NaN, with NumPy's warnings | Raises `ValueError` naming the row | A Baryon `Time` holds no NaN |
| `NotImplementedError` for another telescope, `EXTVER` above 1 or times not in TDB | `ValueError` from `TimeSeries.read`, `RuntimeError` from `light_curve_times`, AstroPy's message | Baryon has no `NotImplementedError` |
| The table found by its name, `LIGHTCURVE`, and a `T` column renamed `TIME` | HDU 1, which must have that name in a TESS file; `light_curve_times` reads its `TIME` column only | Every TESS and Kepler light curve has its table in HDU 1 |

## Accuracy

`TimeSeries.read` gives AstroPy 8.0.3's dates and fluxes to the last bit for one real file of each
telescope, 19,261 and 14,280 rows, and for the
[recorded light curves](../../crates/driver/tests/fixtures/light_curves/README.md).

For the functions, every value is AstroPy 8.0.3's to the last bit in the recorded cases, on macOS for the binned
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

`TimeSeries.read` reads the columns that the struct names, then copies the rows with a time. Built
with `--release` on a four-core Linux x86-64 container, five columns of a TESS file of 20,076 rows take
0.020 to 0.026 seconds; AstroPy 8.0.3 takes 0.09 for the file's twenty.
