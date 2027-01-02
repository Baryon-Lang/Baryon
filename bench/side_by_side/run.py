"""Runs the programs of docs/guide/side-by-side.md in Baryon and in Python, and prints its table.

Usage, from the repository root, on Linux:

    cargo build --release --package driver --package runtime
    python3 bench/side_by_side/run.py [--runs N] [--baryon PATH] [NAME...]

The page is the only copy of the programs: a block after "File `orbit/main.byn`:" is Baryon's, and
one after "In Python, `orbit/main.py`:" is Python's. Both must print the same text, or the run
fails.

A time is that of a whole program, from its start to its end, so it holds the start of Python and
the import of NumPy or pandas, which the first rows show alone. The two languages run in turn, and
the fastest run of each counts, which the machine's other work disturbs least. Where the fastest two
differ by over 10%, the table says by how much, `(+12%)`: run that one again at another hour. A
program runs on one core, then on four, held there by the system's `taskset`; OpenBLAS,
`multiprocessing` and Numba use the same cores.

Where Python has Numba, a second table times the programs of the folder `with_numba`: each in a run
that compiles it, and in one that finds it compiled by an earlier run.
"""

import argparse
import importlib.util
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
NUMBA = pathlib.Path(__file__).resolve().parent / "with_numba"
PAGE = ROOT / "docs" / "guide" / "side-by-side.md"
BLOCK = re.compile(
    r"^(?:File|In Python,) `((\w+)/main\.(?:byn|py))`:\n\n```python\n(.*?)^```", re.M | re.S
)
# What a program does before its first line: a Python program pays this at each start.
STARTS = {"nothing": "", "import numpy": "import numpy\n", "import pandas": "import pandas\n"}


def once(command, cores, folder, kept="kept"):
    """The wall time of `command` on the first `cores` cores, in seconds, and what it printed. Numba
    keeps what it compiles in the folder `kept`."""
    environment = os.environ | {
        "OPENBLAS_NUM_THREADS": str(cores),
        "NUMBA_NUM_THREADS": str(cores),
        "NUMBA_CACHE_DIR": str(folder / kept),
    }
    held = ["taskset", "--cpu-list", f"0-{cores - 1}", *command]
    start = time.perf_counter()
    done = subprocess.run(
        held, check=True, capture_output=True, text=True, cwd=folder, env=environment
    )
    return time.perf_counter() - start, done.stdout


def shown(seconds):
    """`seconds` with two digits that count, in milliseconds below a second."""
    if seconds < 1.0:
        return f"{float(f'{seconds * 1000:.2g}'):g} ms"
    return f"{seconds:.1f} s"


def best(times):
    """The fastest of `times` as text, with how far the next is from it where that is over 10%."""
    first, second = sorted(times)[:2]
    return shown(first) + (f" (+{second / first - 1:.0%})" if second > 1.1 * first else "")


def row(name, runs, turn):
    """A row of a table: the best times of what `turn(cores, number)` runs, for one core and for
    four, and the one text that all of it printed."""
    cells, texts = [], set()
    for cores in (1, 4):
        turns = [turn(cores, number) for number in range(runs)]
        for column in zip(*turns):
            cells.append(best([seconds for seconds, _ in column]))
            texts |= {text for _, text in column}
    if len(texts) != 1:
        sys.exit(f"{name}: the programs print different results: {texts}")
    print(f"| `{name}` | " + " | ".join(cells) + " |", flush=True)
    return texts.pop()


def main():
    """Writes the programs to a temporary folder, builds, runs and compares them."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--runs", type=int, default=10)
    parser.add_argument("--baryon", default=str(ROOT / "target" / "release" / "baryon"))
    parser.add_argument("names", nargs="*")
    options = parser.parse_args()
    if options.runs < 2:
        parser.error("--runs must be 2 or more, to compare the fastest two")
    python = sys.executable
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        names = []
        for path, name, text in BLOCK.findall(PAGE.read_text()):
            (folder / name).mkdir(exist_ok=True)
            (folder / path).write_text(text)
            if name not in names:
                names.append(name)
        names = options.names or names
        for label, text in STARTS.items():
            (folder / "start.py").write_text(text)
            times = [once([python, "start.py"], 1, folder)[0] for _ in range(options.runs)]
            print(f"{label}: {best(times)}")
        print("| Program | Baryon, 1 core | Python, 1 core | Baryon, 4 cores | Python, 4 cores |")
        print("| --- | --- | --- | --- | --- |")
        printed = {}
        for name in names:
            home = folder / name
            subprocess.run(
                [options.baryon, "build", "--release", name, f"{name}/program"],
                check=True, capture_output=True, cwd=folder,
            )
            pair = [["./program"], [python, "main.py"]]
            printed[name] = row(
                name, options.runs, lambda cores, _: [once(one, cores, home) for one in pair]
            )
        names = [name for name in names if (NUMBA / f"{name}.py").exists()]
        if not names or importlib.util.find_spec("numba") is None:
            return
        print()
        print("| Numba | 1 core, first run | 1 core, later | 4 cores, first run | 4 cores, later |")
        print("| --- | --- | --- | --- | --- |")
        for name in names:
            command = [python, str(NUMBA / f"{name}.py")]
            text = row(
                name, options.runs, lambda cores, number: [
                    once(command, cores, folder / name, f"kept-{cores}-{number}") for _ in range(2)
                ]
            )
            if text != printed[name]:
                sys.exit(f"{name}: Numba prints {text}, not {printed[name]}")


if __name__ == "__main__":
    main()
