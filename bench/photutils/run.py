"""Times the Photutils-Baryon benchmark (roadmap 4.7.15) in Baryon and in Photutils and prints
one table.

Usage, from the repository root, on Linux, with Photutils 3.1.1 installed, and 3.2.0 in a Python of
its own, `target/newer` here:

    cargo build --release --package driver --package runtime
    python3 bench/photutils/run.py --baryon target/release/baryon \\
        --newer target/newer/bin/python [--runs 3] [--only a,b]

Each case runs in its own process for each run and is timed inside it, around the work alone. The
fastest of `--runs` counts. Photutils runs as it comes, and Baryon once on one core and once on
every core, chosen with `taskset`. The run fails if the two sides' checksums differ by more than
one part in 10^9, with two exceptions: 10^6 for the grouped fits, where Photutils estimates the
derivatives, and 10^4 for the background, where boxes at equal distances from a rejected one tie for
a place among the ten that fill it and the two sides may take different ones.

The grouped fits are compared with Photutils 3.2.0, the rest with 3.1.1. Baryon follows 3.2.0 in
counting a pixel that two stars of a group share once, where 3.1.1 counts it twice.
"""

import argparse
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
# Each case and the relative difference its checksums may have.
CASES = {
    "background": 1e-4,
    "star_finder": 1e-9,
    "detect": 1e-9,
    "deblend": 1e-9,
    "catalog": 1e-9,
    "catalog_all": 1e-9,
    "apertures": 1e-9,
    "rectangles": 1e-9,
    "polygons": 1e-9,
    "psf_alone": 1e-9,
    "psf_groups": 1e-6,
}
# The cases whose answers follow Photutils 3.2.0, run by the Python that `--newer` names.
NEWER = {"psf_groups"}


def write_field(directory, side, stars):
    """Writes the field, `side` pixels square with 20 stars for each measured one, and first
    places for `stars` of them, a fifth of a pixel off."""
    from photutils.datasets import make_model_image
    from photutils.psf import CircularGaussianPRF
    from astropy.table import QTable

    random = np.random.default_rng(1)
    count = 20 * stars
    x = random.uniform(8, side - 9, count)
    y = random.uniform(8, side - 9, count)
    flux = 10 ** random.uniform(2.3, 4.5, count)
    table = QTable({"x_0": x, "y_0": y, "flux": flux})
    model = CircularGaussianPRF(fwhm=2.7)
    image = make_model_image((side, side), model, table, model_shape=(17, 17))
    image += random.normal(10.0, 2.0, (side, side))
    np.save(directory / "field.npy", image)
    near = np.argsort((x - side / 2) ** 2 + (y - side / 2) ** 2)[:stars]
    np.save(directory / "x.npy", x[near] + 0.2)
    np.save(directory / "y.npy", y[near] - 0.2)


def fastest(command, runs):
    """The fastest of `runs` in-process times of `command`, and its checksum."""
    best, checksum = float("inf"), 0.0
    for _ in range(runs):
        printed = subprocess.run(command, check=True, capture_output=True, text=True).stdout
        seconds, checksum = map(float, printed.split())
        best = min(best, seconds)
    return best, checksum


def main():
    """Builds the program, writes the field, and times every case."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--baryon", default="baryon")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--only", default=",".join(CASES))
    parser.add_argument("--side", type=int, default=4096, help="the field's rows and columns")
    parser.add_argument("--stars", type=int, default=1000, help="how many the fits measure")
    parser.add_argument("--newer", help="a Python with Photutils 3.2.0, for the grouped fits")
    arguments = parser.parse_args()
    cases = arguments.only.split(",")
    if arguments.newer is None and NEWER.intersection(cases):
        parser.error("psf_groups needs --newer, a Python with Photutils 3.2.0")
    cores = os.cpu_count()
    program = HERE.parents[1] / "target" / "bench" / "photutils"
    program.parent.mkdir(parents=True, exist_ok=True)
    # `HERE` also holds the survey's and the galaxies' programs, and one package has one `main.byn`,
    # so this one is built from a copy that is alone in its folder.
    with tempfile.TemporaryDirectory() as alone:
        shutil.copy(HERE / "main.byn", alone)
        subprocess.run([arguments.baryon, "build", "--release", alone, program], check=True)
    failed = False
    with tempfile.TemporaryDirectory() as temporary:
        directory = pathlib.Path(temporary)
        write_field(directory, arguments.side, arguments.stars)
        print(f"{'case':<12}{'Photutils':>11}{'Baryon':>10}{'1 core':>10}{'faster':>9}  checksum")
        for case in cases:
            ours, our_sum = fastest([program, case, directory], arguments.runs)
            alone, _ = fastest(["taskset", "-c", "0", program, case, directory], arguments.runs)
            python = arguments.newer if case in NEWER else sys.executable
            command = [python, HERE / "photutils_cases.py", case, directory]
            theirs, their_sum = fastest(command, arguments.runs)
            off = abs(our_sum - their_sum) / max(abs(their_sum), 1.0)
            failed = failed or off > CASES[case]
            verdict = "agree" if off <= CASES[case] else f"DISAGREE by {off:.1e}"
            faster = f"{theirs / ours:.1f}"
            print(f"{case:<12}{theirs:>11.3f}{ours:>10.3f}{alone:>10.3f}{faster:>9}  {verdict}")
    print(f"\nBaryon on {cores} cores and on one; seconds, fastest of {arguments.runs}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
