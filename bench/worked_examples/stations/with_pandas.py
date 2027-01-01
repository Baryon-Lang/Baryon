"""The mean temperature of each weather station in each month, with pandas."""

import sys

import pandas as pd


def main():
    """Reads the command line, works and prints."""
    readings = pd.read_csv(sys.argv[1], parse_dates=["time"])
    known = readings.dropna()
    print(f"{len(readings)} readings, {len(readings) - len(known)} without a temperature")
    monthly = (
        known.assign(month=known.time.dt.month)
        .groupby(["station", "month"], as_index=False)
        .agg(mean=("temperature", "mean"), coldest=("temperature", "min"))
    )
    print(monthly.sort_values("mean", ignore_index=True).head(5))


main()
