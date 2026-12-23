"""Times the survey benchmark (roadmap 4.7.37) in Baryon and Photutils 3.1.1, checks that both
measure the same, and prints one table.

Usage, from the repository root, on Linux, with Photutils 3.1.1 installed:

    cargo build --release --package driver --package runtime
    python3 bench/photutils/survey/run.py --baryon target/release/baryon [--runs 3] [--side 2048]

Each run is one process that measures the whole field and times its eight steps inside, after the
image is read. A step's fastest run counts. Photutils runs on one core with its libraries held to
one thread, and Baryon once on every core and once on one, chosen with `taskset`. A first run of
each side saves every result: the run fails if a value differs by more than one part in 10^12, or
10^6 for the grouped PSF fits, where Photutils estimates the derivatives, or if a source is
missing on one side.
"""

import argparse
import os
import pathlib
import subprocess
import sys
import tempfile

import numpy as np

from field import write_field

HERE = pathlib.Path(__file__).resolve().parent
TOLERANCE = 1e-12  # the relative difference two results may have
FIT_TOLERANCE = 1e-6  # the same for the PSF fits
# Below this a value counts as this in the relative difference: a background measured as zero to
# within rounding, in counts, has no digits to compare.
SMALLEST = 1e-3


def fastest(command, runs):
    """The fastest time of each step over `runs` runs of `command`, by the step's name. NumPy's
    libraries get one thread, which Baryon does not use."""
    single = {name: "1" for name in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS")}
    best = {}
    for _ in range(runs):
        printed = subprocess.run(command, check=True, capture_output=True, text=True,
                                 env=os.environ | single).stdout
        for line in printed.splitlines():
            name, seconds = line.split()
            best[name] = min(float(seconds), best.get(name, float("inf")))
    return best


def differences(directory):
    """The largest relative difference between the two sides' saved results, by the name they are
    saved under, infinite where one side has a value or a source that the other lacks; and how
    many values were compared."""
    worst, compared = {}, 0
    for path in sorted(directory.glob("photutils_*.npy")):
        name = path.stem.removeprefix("photutils_")
        theirs = np.load(path)
        ours = np.load(directory / f"baryon_{name}.npy")
        if ours.shape != theirs.shape or np.any(np.isnan(ours) != np.isnan(theirs)):
            worst[name] = float("inf")
            continue
        off = np.abs(ours - theirs) / np.maximum(np.abs(theirs), SMALLEST)
        worst[name] = float(np.nanmax(off))
        compared += theirs.size
    return worst, compared


def main():
    """Builds the program, writes the field, compares the results, and times every step."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--baryon", default="baryon")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--side", type=int, default=2048, help="the field's rows and columns")
    arguments = parser.parse_args()
    program = HERE.parents[2] / "target" / "bench" / "photutils_survey"
    program.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run([arguments.baryon, "build", "--release", HERE, program], check=True)
    with tempfile.TemporaryDirectory() as temporary:
        directory = pathlib.Path(temporary)
        write_field(directory, arguments.side)
        photutils = [sys.executable, HERE / "survey.py", directory]
        for command in (photutils, [program, directory]):
            subprocess.run([*command, "keep"], check=True, capture_output=True)
        worst, compared = differences(directory)
        theirs = fastest(["taskset", "-c", "0", *photutils], arguments.runs)
        ours = fastest([program, directory], arguments.runs)
        alone = fastest(["taskset", "-c", "0", program, directory], arguments.runs)
    print(f"{'step':<12}{'Photutils':>10}{'Baryon':>9}{'1 core':>9}{'faster':>9}{'1 core':>9}")
    for times in (theirs, ours, alone):
        times["total"] = sum(times.values())
    for step, seconds in theirs.items():
        print(f"{step:<12}{seconds:>10.3f}{ours[step]:>9.3f}{alone[step]:>9.3f}"
              f"{seconds / ours[step]:>9.1f}{seconds / alone[step]:>9.1f}")
    print(f"\nBaryon on {os.cpu_count()} cores and on one; seconds, fastest of {arguments.runs}")
    fits = worst.pop("psf")
    others = max(worst.values())
    print(f"{compared} results compared: PSF fits at most {fits:.1e} apart relative to the value, "
          f"the rest {others:.1e}")
    sys.exit(0 if others <= TOLERANCE and fits <= FIT_TOLERANCE else 1)


if __name__ == "__main__":
    main()
