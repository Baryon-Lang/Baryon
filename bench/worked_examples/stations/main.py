"""The mean temperature of each weather station in each month, in plain Python."""

import csv
import sys
from datetime import datetime


def main():
    """Reads the command line, works and prints."""
    rows = 0
    groups = {}
    with open(sys.argv[1], newline="") as file:
        for row in csv.DictReader(file):
            rows += 1
            if row["temperature"] == "":
                continue
            temperature = float(row["temperature"])
            key = (row["station"], datetime.fromisoformat(row["time"]).month)
            count, total, coldest = groups.get(key, (0, 0.0, temperature))
            groups[key] = (count + 1, total + temperature, min(coldest, temperature))
    known = sum(count for count, _, _ in groups.values())
    print(f"{rows} readings, {rows - known} without a temperature")
    monthly = [(total / count, *key, coldest) for key, (count, total, coldest) in groups.items()]
    for mean, station, month, coldest in sorted(monthly)[:5]:
        print(station, month, f"{mean:.6f}", coldest)


main()
