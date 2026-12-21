# AstroBaryon time series fixtures

These programs check `astrobaryon.timeseries` (roadmap 4.2.15.2) and its internal library files
`astrobaryon_timeseries_steps` and `astrobaryon_timeseries_bins` against AstroPy 8.0.3 with
NumPy 2. `crates/driver/tests/build/astrobaryon_timeseries.rs` builds each one, the engine's
with those files beside it, copies its data file in, and expects it to print only `done`.

| File | What it checks |
| --- | --- |
| `steps.byn` | The seconds from an epoch to many times in every pair of six scales, their fold on a period as `TimeSeries.fold` computes it, and the Julian dates of a Kepler or TESS light curve with missing times, as AstroPy's reader makes them |
| `steps.txt` | AstroPy's values for `steps.byn`: 120 folds and 40 light curves |
| `bins.byn` | The rows each time bin takes and one column reduced over each bin by each of the twelve functions `aggregate_downsample` is given by name, and AstroPy's `IndexError` where it indexes past the kept rows |
| `bins.txt` | AstroPy's values for `bins.byn`: 197 binnings |
| `public.byn` | The public `fold`, into seconds and into phases, and `aggregate_downsample`, by a bin size and by bin starts |
| `public.txt` | AstroPy's values for `public.byn`: 40 and 20 folds, 40 and 30 binnings, and as many of times out of order, some of them equal |
| `light_curve.fits` | A TESS light curve of four rows, one without a time, that AstroPy's reader reads |
| `other.fits` | The same table from a telescope AstroPy's reader refuses |
| `record.py` | The script that writes `steps.txt` |
| `record_bins.py` | The script that writes `bins.txt` |
| `record_public.py` | The script that writes `public.txt`, `light_curve.fits` and `other.fits` |

Every expected value is AstroPy's, written as the shortest decimal that reads back as the same
`f64`, and every check asks for it to the last bit: the binned values on every platform, the
seconds, folds and dates where the maths library is glibc's, as on the Linux x86_64 machine
that recorded them, since a difference between two time scales passes through `sin` and `cos`.

## Regenerating

With AstroPy 8.0.3 and NumPy 2 installed:

```sh
cd crates/driver/tests/fixtures/astrobaryon_timeseries
python3 record.py > steps.txt
python3 -W ignore record_bins.py > bins.txt
python3 -W ignore record_public.py > public.txt
```

Each script draws its cases from a fixed seed, so the files come out the same.
