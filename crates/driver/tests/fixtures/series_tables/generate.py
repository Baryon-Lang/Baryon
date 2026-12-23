"""Writes the time series that `tests/build/series_tables.rs` reads, with AstroPy 8.0.3.

Run it in this directory with `python3 generate.py`.
"""

import numpy as np
from astropy import units as u
from astropy.timeseries import TimeSeries, aggregate_downsample


def main() -> None:
    """Writes a series sampled every half hour, and the same in bins of two hours."""
    series = TimeSeries(
        time_start="2025-01-01T00:00:00", time_delta=30 * u.min, n_samples=12
    )
    series["flux"] = (10 + np.arange(12.0) ** 2) * u.mJy
    series.write("sampled.ecsv", overwrite=True)
    series.write("sampled.fits", overwrite=True)
    binned = aggregate_downsample(series, time_bin_size=2 * u.hour)
    binned.write("binned.ecsv", overwrite=True)


if __name__ == "__main__":
    main()
