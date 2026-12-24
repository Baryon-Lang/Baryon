"""Compares `match_frames` with scikit-image's `phase_cross_correlation` on the same frames.

Usage: python3 run.py [path to baryon] [--count N]
"""

import argparse
import pathlib
import subprocess
import tempfile
import time

import numpy as np
from skimage.registration import phase_cross_correlation

import frames

HERE = pathlib.Path(__file__).resolve().parent


def by_scikit_image(old, new, normalization):
    """The shift from `old` to `new`, to a hundredth of a pixel."""
    shift = phase_cross_correlation(old, new, upsample_factor=100,
                                    normalization=normalization)[0]
    return -shift[::-1]


def row(found, shifts, seconds):
    """How many shifts are right, to within 2 pixels, and wrong, the median error of the right
    ones, and the time for one."""
    given = ~np.isnan(found[:, 0])
    away = np.hypot(*(found - shifts).T)
    right = given & (away < 2)
    middle = f"{np.median(away[right]):.3f}" if right.any() else "-"
    wrong = (given & ~right).sum()
    return f"{right.sum()} | {wrong} | {middle} | {1000 * seconds / len(found):.1f}"


def main():
    """Runs both and prints the table."""
    parser = argparse.ArgumentParser()
    parser.add_argument("baryon", nargs="?", default=HERE / "../../target/release/baryon")
    parser.add_argument("--count", type=int, default=50)
    options = parser.parse_args()
    print("| Pairs | Baryon right | wrong | error, pixels | ms "
          "| scikit-image, phase, right | wrong | error, pixels | ms "
          "| plain correlation, right | wrong | error, pixels | ms |")
    print("| --- |" + " --- |" * 12)
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        subprocess.run([options.baryon, "build", "--release", HERE, folder / "match"], check=True,
                       stdout=subprocess.DEVNULL)
        for kind in frames.KINDS:
            first, second, shifts = frames.pairs(kind, options.count)
            np.save(folder / "first.npy", first)
            np.save(folder / "second.npy", second)
            seconds = float(subprocess.run(
                [folder / "match", folder / "first.npy", folder / "second.npy",
                 folder / "found.bin"], check=True, capture_output=True, text=True).stdout)
            cells = [row(np.fromfile(folder / "found.bin").reshape(-1, 2), shifts, seconds)]
            for normalization in ("phase", None):
                start = time.perf_counter()
                found = [by_scikit_image(a, b, normalization) for a, b in zip(first, second)]
                cells.append(row(np.array(found), shifts, time.perf_counter() - start))
            print(f"| {kind} | " + " | ".join(cells) + " |", flush=True)


if __name__ == "__main__":
    main()
