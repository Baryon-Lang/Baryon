"""Runs the programs of docs/guide/side-by-side.md in Baryon and in Python, and prints its table.

Usage, from the repository root, on Linux:

    cargo build --release --package driver --package runtime
    python3 bench/side_by_side/run.py [--runs N] [--baryon PATH] [NAME...]

The page is the only copy of the programs: a block after "File `orbit/main.byn`:" is Baryon's, and
one after "In Python, `orbit/main.py`:" is Python's. Both must print the same text, or the run
fails.

A time is that of a whole program, from its start to its end, the fastest of several runs. So it
holds the start of Python and the import of NumPy or pandas, which the first rows show alone. A
program runs on one core, then on four, held there by the system's `taskset`; OpenBLAS and
`multiprocessing` see the same cores. Where the middle run took over 5% longer than the fastest, the
table says by how much, `(+8%)`: run it again on a quieter machine.
"""

import argparse
import os
import pathlib
import re
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs" / "guide" / "side-by-side.md"
BLOCK = re.compile(
    r"^(?:File|In Python,) `((\w+)/main\.(?:byn|py))`:\n\n```python\n(.*?)^```", re.M | re.S
)
# What a program does before its first line: a Python program pays this at each start.
STARTS = {"nothing": "", "import numpy": "import numpy\n", "import pandas": "import pandas\n"}


def fastest(command, cores, runs, folder):
    """The fastest wall time of `command` on the first `cores` cores, in seconds, how much longer
    the middle one of the runs took, as a part of it, and what the command printed."""
    environment = os.environ | {"OPENBLAS_NUM_THREADS": str(cores)}
    held = ["taskset", "--cpu-list", f"0-{cores - 1}", *command]
    times = []
    for _ in range(runs):
        start = time.perf_counter()
        done = subprocess.run(
            held, check=True, capture_output=True, text=True, cwd=folder, env=environment
        )
        times.append(time.perf_counter() - start)
    best = min(times)
    return best, statistics.median(times) / best - 1.0, done.stdout


def shown(seconds):
    """`seconds` with two digits that count, in milliseconds below a second."""
    if seconds < 1.0:
        return f"{float(f'{seconds * 1000:.2g}'):g} ms"
    return f"{seconds:.1f} s"


def main():
    """Writes the programs to a temporary folder, builds, runs and compares them."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--baryon", default=str(ROOT / "target" / "release" / "baryon"))
    parser.add_argument("names", nargs="*")
    options = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        names = []
        for path, name, text in BLOCK.findall(PAGE.read_text()):
            (folder / name).mkdir(exist_ok=True)
            (folder / path).write_text(text)
            if name not in names:
                names.append(name)
        for label, text in STARTS.items():
            (folder / "start.py").write_text(text)
            seconds = fastest([sys.executable, "start.py"], 1, options.runs, folder)[0]
            print(f"{label}: {shown(seconds)}")
        print("| Program | Baryon, 1 core | Python, 1 core | Baryon, 4 cores | Python, 4 cores |")
        print("| --- | --- | --- | --- | --- |")
        for name in options.names or names:
            home = folder / name
            subprocess.run(
                [options.baryon, "build", "--release", name, f"{name}/program"],
                check=True, capture_output=True, cwd=folder,
            )
            cells, texts = [], set()
            for cores in (1, 4):
                for command in (["./program"], [sys.executable, "main.py"]):
                    seconds, spread, text = fastest(command, cores, options.runs, home)
                    cells.append(shown(seconds))
                    if spread > 0.05:
                        cells[-1] += f" (+{spread:.0%})"
                    texts.add(text)
            if len(texts) != 1:
                sys.exit(f"{name}: the two languages print different results: {texts}")
            print(f"| `{name}` | " + " | ".join(cells) + " |", flush=True)


if __name__ == "__main__":
    main()
