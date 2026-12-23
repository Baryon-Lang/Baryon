//! Time series as frames with a column of times (decision 0100): the files `AstroPy` writes of its
//! `TimeSeries` and `BinnedTimeSeries`, the times of an evenly sampled series, and the arithmetic
//! of many times they need (roadmap 4.2.15.6).
//!
//! The files are those of `tests/fixtures/series_tables`, which `generate.py` there wrote.

use std::{fs, io};

use super::time_columns::{fixture, run};

/// `AstroPy`'s series, read and written, then made again from nothing.
const SERIES: &str = r#"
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
    sampled: DataFrame[Sample] = Table.read("sampled.ecsv")
    Table.write(sampled, "sampled_again.ecsv")
    stored: DataFrame[Sample] = Table.read("sampled.fits")
    print(stored.time.format, (stored.time - sampled.time).sec.max())
    binned: DataFrame[Bin] = Table.read("binned.ecsv")
    Table.write(binned, "binned_again.ecsv")
    print(binned)

    steps = Array.arange(0.0, 12.0)
    times = Time("2025-01-01T00:00:00") + steps * 30.0 * u.min
    made: DataFrame[Sample] = DataFrame({"time": times, "flux": (10.0 + steps ** 2) * u.mJy})
    Table.write(made, "sampled_made.ecsv")
    bins = aggregate_downsample(made.time, made.flux.value, time_bin_size=7200.0 * u.s)
    means: DataFrame[Bin] = DataFrame({
        "time_bin_start": bins.time_bin_start.copy(),
        "time_bin_size": bins.time_bin_size.to(u.h),
        "flux": bins.values * u.mJy,
    })
    Table.write(means, "binned_made.ecsv")
    print(means[means.flux > 20.0 * u.mJy])
    print(bins.time_bin_center.isot)
"#;

/// What [`SERIES`] prints.
const SERIES_PRINTED: &str = r"jd 9.592326932761353e-12
           time_bin_start  time_bin_size        flux
                                       h         mJy
0 2025-01-01T00:00:00.000            2.0   16.000000
1 2025-01-01T02:00:00.000            2.0   53.500000
2 2025-01-01T04:00:00.000            2.0  110.666667
           time_bin_start  time_bin_size        flux
                                       h         mJy
0 2025-01-01T02:00:00.000            2.0   53.500000
1 2025-01-01T04:00:00.000            2.0  110.666667
['2025-01-01T01:00:00.000' '2025-01-01T03:00:00.000'
 '2025-01-01T05:00:00.000']
";

/// A frame reads and writes `AstroPy`'s series, sampled and binned, and one made from a start, a
/// step and a count gives the same rows. The headers differ: `AstroPy` also notes that a series
/// holds each column with a unit as a `Quantity`, and a frame writes the unit alone, as `AstroPy`'s
/// `Table` does.
#[test]
fn astropy_s_time_series_are_frames() -> io::Result<()> {
    let files = [
        "series_tables/sampled.ecsv",
        "series_tables/sampled.fits",
        "series_tables/binned.ecsv",
    ];
    let kept = [
        "sampled_again.ecsv",
        "sampled_made.ecsv",
        "binned_again.ecsv",
        "binned_made.ecsv",
    ];
    let (printed, written) = run("series-tables", SERIES, &files, &kept)?;
    assert_eq!(printed, SERIES_PRINTED);
    let rows = |text: Vec<u8>| -> Vec<String> {
        String::from_utf8_lossy(&text)
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(str::to_owned)
            .collect()
    };
    let sampled = rows(fs::read(fixture("series_tables/sampled.ecsv"))?);
    let binned = rows(fs::read(fixture("series_tables/binned.ecsv"))?);
    assert_eq!(written[0], written[1]);
    assert_eq!(written[2], written[3]);
    let written: Vec<_> = written.into_iter().map(rows).collect();
    assert_eq!(written, [sampled.clone(), sampled, binned.clone(), binned]);
    Ok(())
}

/// Every sum and difference of many times and intervals against that of one time and one
/// interval, bit by bit, in scales with and without leap seconds.
const MANY: &str = r#"
from astrobaryon import units as u
from astrobaryon.time import Time, TimeDelta


def differ(many: Time[Array[f64, 1]], at: int, one: Time) -> int:
    """1 when the time at `at` has other bits, or another format, than `one`."""
    same = many.jd1[at] == one.jd1 and many.jd2[at] == one.jd2
    return 0 if same and many.format == one.format and many.precision == one.precision else 1


def apart(many: TimeDelta[Array[f64, 1]], at: int, one: TimeDelta) -> int:
    """1 when the interval at `at` has other bits, or another scale, than `one`."""
    same = many.jd1[at] == one.jd1 and many.jd2[at] == one.jd2
    return 0 if same and many.scale == one.scale and many.quantity[at] == one.quantity else 1


def main() -> Raises[None, ValueError]:
    # Around the leap second at the end of 2016.
    days = Array([57753.9, 57753.99999, 57754.0, 57754.3, 41500.7])
    steps = Array([0.0, 1.5, -86400.0, 1e-7, 3e8]) * u.s
    wrong = 0
    for scale in ["utc", "tai", "tt", "tdb"]:
        times = Time(days, format="mjd", scale=scale, precision=6)
        start = Time("2016-12-31 23:59:58", scale=scale, precision=6)
        other = Time(57754.5, format="mjd", scale="tt")
        gap = TimeDelta(2.5, format="sec")
        gaps = TimeDelta(steps, scale="tai")
        turned = times[::-1]
        for i in range(5):
            wrong += differ(start + steps, i, start + steps[i])
            wrong += differ(start - steps, i, start - steps[i])
            wrong += differ(start + gaps, i, start + gaps[i])
            wrong += differ(start - gaps, i, start - gaps[i])
            wrong += differ(times + steps, i, times[i] + steps[i])
            wrong += differ(times - steps, i, times[i] - steps[i])
            wrong += differ(times + gaps, i, times[i] + gaps[i])
            wrong += differ(times - gaps, i, times[i] - gaps[i])
            wrong += differ(times + gap, i, times[i] + gap)
            wrong += differ(times - gap, i, times[i] - gap)
            wrong += differ(times + 3.0 * u.min, i, times[i] + 3.0 * u.min)
            wrong += differ(times - 3.0 * u.min, i, times[i] - 3.0 * u.min)
            wrong += apart(TimeDelta(steps, scale="tt"), i, TimeDelta(steps[i], scale="tt"))
            for form in ["jd", "sec"]:
                plain = TimeDelta(steps.value, format=form)
                one = TimeDelta(steps.value[i], format=form)
                wrong += apart(plain, i, one)
                wrong += 0 if plain.value[i] == one.value and plain.format == one.format else 1
            wrong += apart(times - start, i, times[i] - start)
            wrong += apart(times - other, i, times[i] - other)
            wrong += apart(times - turned, i, times[i] - turned[i])
    print("wrong", wrong)
    print((Time(days[:4], format="mjd") - Time("2016-12-31")).sec)
    print(len(Time("2025-01-01") + Array.zeros(0) * u.s))
    try:
        print(len(TimeDelta(steps, scale="utc")))
    except ValueError as error:
        print(error.message)
    try:
        print(len(TimeDelta(steps.value, format="hours")))
    except ValueError as error:
        print(error.message)
"#;

/// What [`MANY`] prints: `AstroPy`'s numbers, and its message for each mistake with
/// the scales and formats Baryon has.
const MANY_PRINTED: &str = r"wrong 0
[ 77760.90000013  86400.13598971  86401.         112321.00000025]
0
Scale 'utc' is not in the allowed scales ['tai', 'tcb', 'tcg', 'tdb', 'tt', 'ut1']
Format 'hours' is not one of the allowed formats ['jd', 'sec']
";

/// Many times and intervals follow one time's rules to the bit.
#[test]
fn many_times_move_as_one_does() -> io::Result<()> {
    let (printed, _) = run("series-many", MANY, &[], &[])?;
    assert_eq!(printed, MANY_PRINTED);
    Ok(())
}
