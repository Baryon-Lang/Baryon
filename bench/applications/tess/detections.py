"""Writes `nasa-detections.csv` beside the light curves: what NASA's own search found in them.

Usage: `python3 detections.py <light curves>`

The Science Processing Operations Center (SPOC) searched every light curve of the sector with a
method of its own, a matched filter that whitens the noise, and fitted a transit to each signal
it found. The archive's public copy holds those reports beside the light curves, one per star
with a signal. This script keeps each star's strongest signal: its period and length in days,
the middle of a transit in the light curve's own time, and its depth. `kind` is `planet` for a
star of `known-planets.csv`; `eclipse` for a dip over 3% deep or one with a second dip at the
same period, as two stars eclipsing each other make; and `other` for the rest, which nothing here
vouches for: some are the star's own waves.
"""

import concurrent.futures
import csv
import pathlib
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree as xml

from fetch import BUCKET, CONNECTIONS, HERE

SPACE = "{http://www.nasa.gov/2018/TESS/DV}"
COLUMNS = ["tic", "name", "kind", "period", "middle", "length", "depth"]


def report(tic):
    """NASA's report on the star `tic` in sector 20, or `None` when it found no signal."""
    digits = f"{tic:016}"
    folder = "/".join(digits[i:i + 4] for i in range(0, 16, 4))
    query = {"list-type": "2", "prefix": f"tess/public/tid/s0020/{folder}/"}
    with urllib.request.urlopen(BUCKET + "?" + urllib.parse.urlencode(query)) as reply:
        page = xml.parse(reply).getroot()
    keys = [item.text for item in page.iter() if item.tag.endswith("}Key")]
    for key in keys:
        if key.endswith("_dvr.xml"):
            with urllib.request.urlopen(BUCKET + key) as reply:
                return xml.parse(reply).getroot()
    return None


def signals(tree):
    """The fitted period, middle, length and depth of every signal of a report, in order."""
    found = []
    for signal in tree.iter(SPACE + "planetResults"):
        fit = signal.find(SPACE + "allTransitsFit")
        value = {item.get("name"): float(item.get("value"))
                 for item in fit.iter(SPACE + "modelParameter")}
        found.append((value["orbitalPeriodDays"], value["transitEpochBtjd"],
                      value["transitDurationHours"] / 24.0, value["transitDepthPpm"] / 1e6))
    return found


def main():
    """Fetches the reports and writes the table."""
    curves = pathlib.Path(sys.argv[1])
    tics = sorted(int(path.name.split("-")[2]) for path in curves.glob("*_lc.fits"))
    with open(HERE / "known-planets.csv", newline="") as file:
        known = {int(row["tic"]): row["planet"] for row in csv.DictReader(file)}
    with concurrent.futures.ThreadPoolExecutor(CONNECTIONS) as pool:
        reports = list(pool.map(report, tics))
    with open(curves / "nasa-detections.csv", "w", newline="") as file:
        writer = csv.writer(file, lineterminator="\n")
        writer.writerow(COLUMNS)
        for tic, tree in zip(tics, reports):
            if tree is None:
                continue
            (period, middle, length, depth), *others = signals(tree)
            second = any(abs(other[0] / period - 1.0) < 0.001 for other in others)
            kind = "planet" if tic in known else "eclipse" if depth > 0.03 or second else "other"
            writer.writerow([tic, known.get(tic, f"TIC {tic}"), kind, f"{period:.6f}",
                             f"{middle:.5f}", f"{length:.5f}", f"{depth:.6f}"])


if __name__ == "__main__":
    main()
