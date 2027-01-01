"""Times the programs of the guide's page "Three worked examples, timed" beside the same programs
in Python, and checks that all of them find the same numbers.

Usage: python3 run.py [path to baryon] [--runs N] [--small]
"""

import argparse
import datetime
import math
import os
import pathlib
import subprocess
import tempfile
import time

HERE = pathlib.Path(__file__).resolve().parent

PLANS = {
    "planets": ("10000", "1000", ["main.py", "with_numpy.py"]),
    "mandelbrot": ("2000", "200", ["main.py", "with_numpy.py"]),
    "stations": (5_000_000, 50_000, ["main.py", "with_pandas.py"]),
}
"""For each example what it is given in a full and in a small run, for `stations` the number of
rows of its file, and its programs in Python."""


def write_readings(path, rows):
    """Writes `rows` readings of 50 stations, one from each every 315 seconds, by a formula."""
    start = datetime.datetime(2026, 1, 1)
    with open(path, "w") as file:
        file.write("station,time,temperature\n")
        for turn in range(rows // 50):
            moment = start + datetime.timedelta(seconds=315 * turn)
            season = -12 * math.cos(2 * math.pi * (moment.timetuple().tm_yday - 15) / 365)
            for station in range(50):
                row = 50 * turn + station
                value = round(0.6 * station - 10 + season + row * 7919 % 1000 / 100, 1)
                shown = "" if row * 31 % 97 == 0 else value
                file.write(f"Station {station + 1:02d},{moment},{shown}\n")


def seconds(command, runs, cores):
    """The least time of `runs` runs of `command` on `cores`, its start included, and what it
    prints."""
    least = math.inf
    for _ in range(runs):
        begun = time.perf_counter()
        done = subprocess.run(command, check=True, capture_output=True, text=True,
                              preexec_fn=lambda: os.sched_setaffinity(0, cores))
        least = min(least, time.perf_counter() - begun)
    return least, done.stdout


def numbers(text):
    """The numbers of a program's output without the row labels and headings of a table."""
    lines = [line.split() for line in text.splitlines() if "mean" not in line]
    if "Station" in text:
        lines = [lines[0]] + [line[line.index("Station"):] for line in lines[1:]]
    found = []
    for word in (word.strip(",") for line in lines for word in line):
        try:
            found.append(float(word))
        except ValueError:
            pass
    return found


def main():
    """Builds, checks and times every program, and prints the table."""
    parser = argparse.ArgumentParser()
    parser.add_argument("baryon", nargs="?", default=HERE / "../../target/release/baryon")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--small", action="store_true", help="small inputs, to try the programs")
    options = parser.parse_args()
    every = os.sched_getaffinity(0)
    one = {min(every)}
    table = [f"| Example | Baryon, {len(every)} cores | Baryon, one core | Plain Python "
             "| NumPy or pandas |", "| --- | --- | --- | --- | --- |"]
    with tempfile.TemporaryDirectory() as folder:
        for name, (full, small, others) in PLANS.items():
            given = small if options.small else full
            if name == "stations":
                write_readings(f"{folder}/readings.csv", given)
                given = f"{folder}/readings.csv"
            program = f"{folder}/{name}.out"
            subprocess.run([options.baryon, "build", "--release", HERE / name, program],
                           check=True, stdout=subprocess.DEVNULL)
            times, printed = [], []
            for cores in (every, one):
                least, text = seconds([program, given], options.runs, cores)
                times.append(least)
                printed.append(text)
            for other in others:
                least, text = seconds(["python3", HERE / name / other, given], options.runs, every)
                times.append(least)
                printed.append(text)
            for text in printed[1:]:
                near = [math.isclose(a, b, rel_tol=1e-5) for a, b in
                        zip(numbers(printed[0]), numbers(text), strict=True)]
                assert near and all(near), f"{name}: {printed[0]}\n{text}"
            cells = " | ".join(f"{least:.3g} s" for least in times)
            table.append(f"| `{name}` | {cells} |")
    print("\n".join(table))


if __name__ == "__main__":
    main()
