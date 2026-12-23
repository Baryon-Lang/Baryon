# Time series tables

AstroPy 8.0.3 with NumPy 2 on Linux x86-64 wrote these files, by [`generate.py`](generate.py) in this
directory. The build tests in [`../../build/series_tables.rs`](../../build/series_tables.rs) read them
with `Table.read` and write them again (roadmap 4.2.15.7).

- `sampled.ecsv`, `sampled.fits`: a `TimeSeries` of twelve fluxes, one every half hour.
- `binned.ecsv`: the `BinnedTimeSeries` of their means over two hours each.
