"""Compares `match_stars` with astroalign 2.6.2 on the same pairs of star lists.

Usage: python3 run.py [path to baryon] [--count N] [--only WORDS]
"""

import argparse
import os
import pathlib
import subprocess
import tempfile
import time

import astroalign
import numpy as np

import fields

HERE = pathlib.Path(__file__).resolve().parent


def judged(found, matrix):
    """How far `found` puts the worst corner of the first frame from where `matrix` does."""
    corners = np.array([[x, y, 1] for x in (0, fields.WIDTH) for y in (0, fields.HEIGHT)])
    return np.hypot(*(corners @ (np.asarray(found) - matrix).T).T).max()


def by_astroalign(old, new):
    """The matrix astroalign finds, or None."""
    try:
        return astroalign.find_transform(old, new)[0].params[:2]
    except Exception:  # it raises several kinds, TypeError and ValueError among them
        return None


def row(kind, answers, truths, seconds):
    """How many answers are right and wrong, the middle error of the right ones, and the time."""
    far = [judged(a, t) for a, t in zip(answers, truths) if a is not None]
    overlap = not kind.startswith("no overlap")
    right = [f for f in far if f < 10] if overlap else []
    middle = f"{np.median(right):.2f}" if right else "-"
    return f"{len(right)} | {len(far) - len(right)} | {middle} | {1000 * seconds / len(truths):.2f}"


def main():
    """Runs both and prints the table."""
    parser = argparse.ArgumentParser()
    parser.add_argument("baryon", nargs="?", default=HERE / "../../target/release/baryon")
    parser.add_argument("--count", type=int, default=50)
    parser.add_argument("--only", default="", help="only the kinds whose name holds this")
    options = parser.parse_args()
    kinds = {}
    for kind, old, new, matrix in fields.pairs(options.count, options.only):
        kinds.setdefault(kind, []).append((old, new, matrix))
    print("| Pairs | Baryon right | wrong | error, pixels | ms | astroalign right | wrong "
          "| error, pixels | ms |")
    print("| --- |" + " --- |" * 8)
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        program = folder / "match"
        subprocess.run([options.baryon, "build", "--release", HERE, program], check=True,
                       stdout=subprocess.DEVNULL)
        for kind, cases in kinds.items():
            truths = [matrix for _, _, matrix in cases]
            lines = [" ".join(map(repr, [len(a), len(b), *a.ravel().tolist(), *b.ravel().tolist()]))
                     for a, b, _ in cases]
            (folder / "lists.txt").write_text("\n".join(lines))
            seconds = float(subprocess.run(
                [program, folder / "lists.txt", folder / "found.txt"], check=True,
                capture_output=True, text=True, env=os.environ).stdout)
            answers = [None if line == "none" else np.array(line.split(), float).reshape(2, 3)
                       for line in (folder / "found.txt").read_text().split("\n")]
            ours = row(kind, answers, truths, seconds)
            start = time.perf_counter()
            answers = [by_astroalign(a, b) for a, b, _ in cases]
            theirs = row(kind, answers, truths, time.perf_counter() - start)
            print(f"| {kind} | {ours} | {theirs} |", flush=True)


if __name__ == "__main__":
    main()
